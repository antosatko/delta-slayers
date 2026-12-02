//! Save-file serialization and loading.

use bevy::{ecs::system::SystemParam, prelude::*};
use std::{collections::HashSet, io};

use crate::app::storage::{DataFile, Storage};
use crate::gameplay::character::{CharacterKind, PlayerCharacter};
use crate::gameplay::{
    exploration::ExplorationSession,
    facts::{WorldFact, WorldFacts},
    inventory::{
        DEFAULT_MAX_CAPACITY, GearSlot, InventoryModel, ItemInstance, ItemKind, ResourceKind,
    },
    player::Player,
    player::{self, CAMERA_DEFAULT_PITCH, CAMERA_MAX_PITCH, CAMERA_MIN_PITCH},
    zones::VisitedZones,
    zones::ZoneKind,
};

const SAVE_VERSION: u32 = 3;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct SaveData {
    pub(super) position: Vec3,
    pub(super) yaw: f32,
    pub(super) pitch: f32,
    pub(super) visited_zones: HashSet<ZoneKind>,
    pub(super) inventory: InventoryModel,
    pub(super) facts: WorldFacts,
    pub(super) character: CharacterKind,
}

fn zone_kind_str(kind: ZoneKind) -> &'static str {
    match kind {
        ZoneKind::Shop => "Shop",
        ZoneKind::Guild => "Guild",
    }
}

fn parse_zone_kind(value: &str) -> Option<ZoneKind> {
    match value {
        "Shop" => Some(ZoneKind::Shop),
        "Guild" => Some(ZoneKind::Guild),
        _ => None,
    }
}

/// A saved stack size. Saves from before items stacked have none: one item.
fn parse_count(field: Option<&str>) -> Option<u32> {
    match field {
        None => Some(1),
        Some(count) => count.parse().ok().filter(|count| *count > 0),
    }
}

/// Everything a save records, read from the running game.
#[derive(SystemParam)]
pub(super) struct GameSnapshot<'w, 's> {
    storage: Res<'w, Storage>,
    character: Res<'w, PlayerCharacter>,
    player: Query<'w, 's, (&'static Transform, &'static Player)>,
    exploration: Res<'w, ExplorationSession>,
    visited: Res<'w, VisitedZones>,
    inventory: Res<'w, InventoryModel>,
    facts: Res<'w, WorldFacts>,
}

impl GameSnapshot<'_, '_> {
    /// Writes the quick-save. On an exploration map the player is saved at
    /// the town portal they left from, since maps are not saved.
    pub(super) fn save(&self) -> io::Result<()> {
        let place =
            self.exploration
                .0
                .map(|anchor| (anchor.transform.translation, anchor.yaw, anchor.pitch))
                .or_else(|| {
                    self.player.single().ok().map(|(transform, player)| {
                        (transform.translation, player.yaw, player.pitch)
                    })
                });
        let Some((position, yaw, pitch)) = place else {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "there is no player to save",
            ));
        };
        save_game(
            &self.storage,
            self.character.0,
            position,
            yaw,
            pitch,
            &self.visited.0,
            &self.inventory,
            &self.facts,
        )
    }
}

/// Whether there is a save (or a backup of one) to continue from.
pub(crate) fn has_saved_game(storage: &Storage) -> bool {
    load_game(storage).is_some()
}

pub(super) fn save_game(
    storage: &Storage,
    character: CharacterKind,
    position: Vec3,
    yaw: f32,
    pitch: f32,
    visited: &HashSet<ZoneKind>,
    inventory: &InventoryModel,
    facts: &WorldFacts,
) -> io::Result<()> {
    if !position.is_finite() || !yaw.is_finite() || !pitch.is_finite() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "save contains non-finite player state",
        ));
    }

    let save = SaveData {
        position,
        yaw,
        pitch,
        visited_zones: visited.clone(),
        inventory: inventory.clone(),
        facts: facts.clone(),
        character,
    };

    storage.write(DataFile::QuickSave, &serialize_save(&save))
}

/// The quick-save, or its backup (the save before it) if the quick-save is
/// missing or unreadable, as after a crash while saving.
pub(super) fn load_game(storage: &Storage) -> Option<SaveData> {
    let path = storage.path(DataFile::QuickSave);
    let parsed = |content: io::Result<Option<String>>, what: &str| match content {
        Ok(Some(content)) => {
            let save = parse_save(&content);
            if save.is_none() {
                warn!(
                    "{what} {} is malformed or contains non-finite values",
                    path.display()
                );
            }
            save
        }
        Ok(None) => None,
        Err(error) => {
            warn!("Could not read {what} {}: {error}", path.display());
            None
        }
    };
    parsed(storage.read(DataFile::QuickSave), "save").or_else(|| {
        let backup = parsed(storage.read_backup(DataFile::QuickSave), "backup of save");
        if backup.is_some() {
            warn!("Loaded the previous save instead");
        }
        backup
    })
}

fn serialize_save(save: &SaveData) -> String {
    let mut visited_zones: Vec<&str> = save
        .visited_zones
        .iter()
        .map(|kind| zone_kind_str(*kind))
        .collect();
    visited_zones.sort_unstable();

    let resources = ResourceKind::ALL
        .into_iter()
        .map(|kind| {
            format!(
                "{} {}",
                kind.save_key(),
                save.inventory.resource_amount(kind) + save.inventory.resource_marked(kind)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    // Items marked to drop are still carried until dropped.
    let items = save
        .inventory
        .items()
        .iter()
        .chain(save.inventory.to_drop())
        .map(|item| format!("{}:{}:{}", item.id, item.kind.save_key(), item.count))
        .collect::<Vec<_>>()
        .join(",");
    let equipped = GearSlot::ALL
        .into_iter()
        .filter_map(|slot| {
            save.inventory.equipped(slot).map(|item| {
                format!(
                    "{}:{}:{}:{}",
                    slot.save_key(),
                    item.id,
                    item.kind.save_key(),
                    item.count
                )
            })
        })
        .collect::<Vec<_>>()
        .join(",");
    let mut facts: Vec<&str> = save.facts.iter().map(WorldFact::key).collect();
    facts.sort_unstable();
    let facts = facts.join(",");

    format!(
        "version {SAVE_VERSION}\npos {} {} {}\nyaw {}\npitch {}\nvisited {}\ncapacity {}\n{resources}\nitems {items}\nequipped {equipped}\nfacts {facts}\ncharacter {}\n",
        save.position.x,
        save.position.y,
        save.position.z,
        save.yaw,
        save.pitch,
        visited_zones.join(","),
        save.inventory.max_capacity_subunits,
        save.character.key(),
    )
}

/// Versionless saves predate camera pitch. Versions 1 and 2 predate inventory
/// persistence and receive the current starter inventory on migration. The
/// optional `facts` line lists world-fact keys; saves without it start with
/// no facts, and unknown keys are skipped.
fn parse_save(content: &str) -> Option<SaveData> {
    let mut version = 1;
    let mut position = None;
    let mut yaw = 0.0;
    let mut pitch = None;
    let mut visited_zones = HashSet::new();
    let mut capacity = DEFAULT_MAX_CAPACITY;
    let mut gold = 0;
    let mut wood = 0;
    let mut stone = 0;
    let mut items: Option<Vec<ItemInstance>> = None;
    let mut equipped = Vec::new();
    let mut facts = WorldFacts::default();
    // Saves from before character choice were made as Dr. Korba.
    let mut character = CharacterKind::DrKorba;

    for line in content.lines() {
        let mut parts = line.split_whitespace();
        let Some(key) = parts.next() else {
            continue;
        };

        match key {
            "version" => version = parts.next()?.parse().ok()?,
            "pos" => {
                let x = parse_finite(parts.next()?)?;
                let y = parse_finite(parts.next()?)?;
                let z = parse_finite(parts.next()?)?;
                position = Some(Vec3::new(x, y, z));
            }
            "yaw" => yaw = parse_finite(parts.next()?)?,
            "pitch" => pitch = Some(parse_finite(parts.next()?)?),
            "visited" => {
                if let Some(kinds) = parts.next() {
                    for kind in kinds.split(',') {
                        if let Some(kind) = parse_zone_kind(kind) {
                            visited_zones.insert(kind);
                        }
                    }
                }
            }
            "facts" => {
                if let Some(keys) = parts.next() {
                    facts = keys.split(',').filter_map(WorldFact::from_key).collect();
                }
            }
            "equipped" => {
                if let Some(entries) = parts.next() {
                    for entry in entries.split(',') {
                        let mut fields = entry.split(':');
                        let slot = GearSlot::from_save_key(fields.next()?)?;
                        let id = fields.next()?.parse().ok()?;
                        let kind = ItemKind::from_save_key(fields.next()?)?;
                        let count = parse_count(fields.next())?;
                        equipped.push((slot, ItemInstance { id, kind, count }));
                    }
                }
            }
            "character" => {
                if let Some(kind) = parts.next().and_then(CharacterKind::from_key) {
                    character = kind;
                }
            }
            "capacity" => capacity = parts.next()?.parse().ok()?,
            "gold" => gold = parts.next()?.parse().ok()?,
            "wood" => wood = parts.next()?.parse().ok()?,
            "stone" => stone = parts.next()?.parse().ok()?,
            "items" => {
                let mut parsed = Vec::new();
                if let Some(serialized_items) = parts.next() {
                    for entry in serialized_items.split(',') {
                        let mut fields = entry.split(':');
                        let id = fields.next()?.parse().ok()?;
                        let kind = ItemKind::from_save_key(fields.next()?)?;
                        let count = parse_count(fields.next())?;
                        parsed.push(ItemInstance { id, kind, count });
                    }
                }
                items = Some(parsed);
            }
            _ => {}
        }
    }

    if version > SAVE_VERSION {
        return None;
    }

    let position = position?;
    let pitch = match pitch {
        Some(pitch) if version < 2 => player::migrate_saved_camera_pitch(pitch),
        Some(pitch) => pitch.clamp(CAMERA_MIN_PITCH, CAMERA_MAX_PITCH),
        None => CAMERA_DEFAULT_PITCH,
    };

    let inventory = if version >= 3 {
        InventoryModel::from_saved(capacity, gold, wood, stone, items?, equipped)
    } else {
        InventoryModel::default()
    };

    Some(SaveData {
        position,
        yaw,
        pitch,
        visited_zones,
        inventory,
        facts,
        character,
    })
}

fn parse_finite(value: &str) -> Option<f32> {
    let value = value.parse::<f32>().ok()?;
    value.is_finite().then_some(value)
}

#[cfg(test)]
mod tests;
