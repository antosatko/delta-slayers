//! Reflected object-spawn authoring types, Blender collection loading, and
//! prototype catalog.

use std::collections::HashMap;

use bevy::{gltf::GltfAssetLabel, prelude::*, world_serialization::WorldAsset};

use super::exploration::Biome;

mod collect;

pub(super) use collect::collect_assets;

const BIOME_FILES: [(Biome, &str); 4] = [
    (Biome::Grassland, "grassland"),
    (Biome::Woodland, "woodland"),
    (Biome::Dryland, "dryland"),
    (Biome::Highlands, "highlands"),
];

const GENERAL_OBJECTS_FILE: &str = "enviroment/general.glb";

/// Relative object size used by authored spawn points.
///
/// S = 1, M = 2, and L = 3. A spawn point's capacity is the largest size
/// rank that it can host.
#[derive(Reflect, Default, Clone, Copy, Debug, PartialEq, Eq)]
#[reflect(Default)]
#[type_path = "delta_slayers::gameplay::environment"]
pub enum ObjectSizeRank {
    #[default]
    Small,
    Medium,
    Large,
}

impl ObjectSizeRank {
    pub(crate) const fn units(self) -> u8 {
        match self {
            Self::Small => 1,
            Self::Medium => 2,
            Self::Large => 3,
        }
    }
}

/// Weighted spawn frequency. Rarer objects remain possible at points whose
/// maximum size allows them, but common objects are selected more often.
#[derive(Reflect, Default, Clone, Copy, Debug, PartialEq, Eq)]
#[reflect(Default)]
#[type_path = "delta_slayers::gameplay::environment"]
pub enum ObjectRarity {
    #[default]
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl ObjectRarity {
    fn selection_weight(self) -> f32 {
        match self {
            Self::Common => 100.0,
            Self::Uncommon => 35.0,
            Self::Rare => 12.0,
            Self::Epic => 4.0,
            Self::Legendary => 1.0,
        }
    }
}

/// Metadata for an object prototype in a biome's objects collection or in
/// the shared general objects collection.
///
/// Attach this component to the root Blender object that should be eligible
/// for placement. Its size rank is compared with the maximum size allowed by
/// each tile's authored spawn point. It does not add interaction behavior.
#[derive(Component, Reflect, Default, Clone, Copy, Debug)]
#[reflect(Component, Default)]
#[type_path = "delta_slayers::gameplay::environment"]
pub struct SpawnableObject {
    pub size: ObjectSizeRank,
    pub rarity: ObjectRarity,
}

/// Marks one authored object spawn point on a tile prototype.
///
/// Attach it to the tile root for a center spawn point, or to an Empty child
/// to place a point elsewhere on the tile. Each marked entity is an
/// independent point; capacity is the largest object size that may use it.
#[derive(Component, Reflect, Clone, Copy, Debug)]
#[reflect(Component, Default)]
#[type_path = "delta_slayers::gameplay::environment"]
pub struct ObjectSpawner {
    /// Largest object size that can use this point.
    pub capacity: ObjectSizeRank,
    /// Probability that an object is placed at this point, from 0 to 1.
    pub spawn_chance: f32,
}

impl Default for ObjectSpawner {
    fn default() -> Self {
        Self {
            capacity: ObjectSizeRank::Large,
            spawn_chance: 0.65,
        }
    }
}

impl ObjectSpawner {
    pub(crate) fn effective_spawn_chance(self) -> f32 {
        if self.spawn_chance.is_finite() {
            self.spawn_chance.clamp(0.0, 1.0)
        } else {
            Self::default().spawn_chance
        }
    }
}

#[derive(Clone, Copy)]
enum AssetSourceKind {
    Biome(Biome),
    General,
}

struct AssetSource {
    kind: AssetSourceKind,
    path: String,
    handle: Handle<WorldAsset>,
    processed: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ObjectSpawnPoint {
    pub(crate) position: Vec3,
    pub(crate) rotation: Quat,
    pub(crate) spawner: ObjectSpawner,
}

pub(crate) struct TilePrototype {
    pub(crate) handle: Handle<WorldAsset>,
    pub(crate) spawn_points: Vec<ObjectSpawnPoint>,
}

pub(crate) struct SpawnablePrototype {
    pub(crate) handle: Handle<WorldAsset>,
    pub(crate) definition: SpawnableObject,
    pub(crate) mesh_bottom: f32,
}

/// Loaded prototype pools extracted from named Blender collection nodes.
///
/// Each biome GLB provides both its tile variants and its biome-specific
/// spawnable objects. The shared general GLB contributes a second, global
/// object pool that is eligible in every biome.
#[derive(Resource, Default)]
pub(crate) struct EnvironmentAssets {
    sources: Vec<AssetSource>,
    tiles: HashMap<Biome, Vec<TilePrototype>>,
    biome_objects: HashMap<Biome, Vec<SpawnablePrototype>>,
    general_objects: Vec<SpawnablePrototype>,
}

impl EnvironmentAssets {
    pub(crate) fn is_ready(&self) -> bool {
        !self.sources.is_empty() && self.sources.iter().all(|source| source.processed)
    }

    pub(crate) fn tiles_for(&self, biome: Biome) -> &[TilePrototype] {
        self.tiles.get(&biome).map_or(&[], Vec::as_slice)
    }

    pub(crate) fn choose_spawnable(
        &self,
        biome: Biome,
        max_size_units: u8,
        roll: f32,
    ) -> Option<&SpawnablePrototype> {
        let biome_objects = self
            .biome_objects
            .get(&biome)
            .map_or(&[][..], Vec::as_slice);

        choose_spawnable(biome_objects, &self.general_objects, max_size_units, roll)
    }
}

/// Starts loading one GLB per biome and the shared general-object GLB.
/// Each biome GLB contains named tiles and objects collections.
pub(super) fn load_assets(
    mut environment: ResMut<EnvironmentAssets>,
    asset_server: Res<AssetServer>,
) {
    if !environment.sources.is_empty() {
        return;
    }

    for (biome, file_stem) in BIOME_FILES {
        let path = format!("enviroment/biomes/{file_stem}.glb");
        let handle = asset_server.load(GltfAssetLabel::Scene(0).from_asset(path.clone()));
        environment.sources.push(AssetSource {
            kind: AssetSourceKind::Biome(biome),
            path,
            handle,
            processed: false,
        });
    }

    environment.sources.push(AssetSource {
        kind: AssetSourceKind::General,
        path: GENERAL_OBJECTS_FILE.to_owned(),
        handle: asset_server.load(GltfAssetLabel::Scene(0).from_asset(GENERAL_OBJECTS_FILE)),
        processed: false,
    });
}

/// Selects from the current biome's object prototypes and the shared general
/// prototypes. Objects larger than a spawn point's maximum size are excluded.
fn choose_spawnable<'a>(
    biome_objects: &'a [SpawnablePrototype],
    general_objects: &'a [SpawnablePrototype],
    max_size_units: u8,
    roll: f32,
) -> Option<&'a SpawnablePrototype> {
    let total_weight = biome_objects
        .iter()
        .chain(general_objects.iter())
        .filter(|object| object.definition.size.units() <= max_size_units)
        .map(|object| object.definition.rarity.selection_weight())
        .sum::<f32>();

    if total_weight <= 0.0 || !total_weight.is_finite() {
        return None;
    }

    let mut target = roll.clamp(0.0, 1.0 - f32::EPSILON) * total_weight;
    for object in biome_objects
        .iter()
        .chain(general_objects.iter())
        .filter(|object| object.definition.size.units() <= max_size_units)
    {
        let weight = object.definition.rarity.selection_weight();
        if target < weight {
            return Some(object);
        }
        target -= weight;
    }

    None
}

#[cfg(test)]
mod tests;
