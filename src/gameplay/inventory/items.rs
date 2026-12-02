//! Inventory item catalog: resources, rarities, stats, item kinds, item
//! instances, and gear slots.

use super::*;

#[derive(Reflect, Default, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[reflect(Default)]
#[type_path = "delta_slayers::gameplay::inventory"]
pub enum InventoryItem {
    #[default]
    Gold,
    Wood,
    Stone,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ResourceKind {
    #[default]
    Gold,
    Wood,
    Stone,
}

impl ResourceKind {
    pub const ALL: [Self; 3] = [Self::Gold, Self::Wood, Self::Stone];

    pub const fn save_key(self) -> &'static str {
        match self {
            Self::Gold => "gold",
            Self::Wood => "wood",
            Self::Stone => "stone",
        }
    }

    pub const fn capacity_subunits_per_unit(self) -> u32 {
        match self {
            // 100 coins occupy one capacity unit.
            Self::Gold => 1,
            Self::Wood => CAPACITY_SUBUNITS_PER_UNIT,
            Self::Stone => 150,
        }
    }

    pub(super) fn index(self) -> usize {
        match self {
            Self::Gold => 0,
            Self::Wood => 1,
            Self::Stone => 2,
        }
    }
}

impl From<InventoryItem> for ResourceKind {
    fn from(item: InventoryItem) -> Self {
        match item {
            InventoryItem::Gold => Self::Gold,
            InventoryItem::Wood => Self::Wood,
            InventoryItem::Stone => Self::Stone,
        }
    }
}

/// How rare an item is, from most to least common.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
}

impl Rarity {
    /// Stable id for strings keys (`item.rarity.<key>`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Common => "common",
            Self::Uncommon => "uncommon",
            Self::Rare => "rare",
            Self::Epic => "epic",
        }
    }
}

/// A stat an item changes. Stats are shown on item cards; no game system
/// applies them yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemStat {
    Attack,
    Defense,
    Vitality,
    Luck,
}

impl ItemStat {
    /// Stable id for strings keys (`item.stat.<key>`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Attack => "attack",
            Self::Defense => "defense",
            Self::Vitality => "vitality",
            Self::Luck => "luck",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemKind {
    Bolas,
    Cleaver,
    Flask,
    GoldenFork,
}

impl ItemKind {
    pub const ALL: [Self; 4] = [Self::GoldenFork, Self::Bolas, Self::Flask, Self::Cleaver];

    /// Placeholder values until items have real design.
    pub const fn rarity(self) -> Rarity {
        match self {
            Self::Flask => Rarity::Common,
            Self::Bolas => Rarity::Uncommon,
            Self::Cleaver => Rarity::Rare,
            Self::GoldenFork => Rarity::Epic,
        }
    }

    /// Stat changes while carried or worn, as (stat, amount). Placeholder
    /// values; no game system applies them yet.
    pub const fn stats(self) -> &'static [(ItemStat, i32)] {
        match self {
            Self::Flask => &[(ItemStat::Vitality, 3)],
            Self::Bolas => &[(ItemStat::Attack, 2), (ItemStat::Luck, 1)],
            Self::Cleaver => &[(ItemStat::Attack, 4), (ItemStat::Defense, 1)],
            Self::GoldenFork => &[
                (ItemStat::Attack, 5),
                (ItemStat::Luck, 3),
                (ItemStat::Defense, -1),
            ],
        }
    }

    pub const fn save_key(self) -> &'static str {
        match self {
            Self::Bolas => "bolaso",
            Self::Cleaver => "sekacek",
            Self::Flask => "lahvicka",
            Self::GoldenFork => "vidlicka",
        }
    }

    pub fn from_save_key(value: &str) -> Option<Self> {
        match value {
            "bolaso" => Some(Self::Bolas),
            "sekacek" => Some(Self::Cleaver),
            "lahvicka" => Some(Self::Flask),
            "vidlicka" => Some(Self::GoldenFork),
            // Items of older saves, replaced by the current set.
            "salad" => Some(Self::Flask),
            "maurice" => Some(Self::Bolas),
            "theo" => Some(Self::Cleaver),
            "scooby" | "evil-pup" => Some(Self::GoldenFork),
            _ => None,
        }
    }

    pub const fn capacity_subunits(self) -> u32 {
        match self {
            Self::Bolas => 250,
            Self::Cleaver => 300,
            Self::Flask => 100,
            Self::GoldenFork => 450,
        }
    }
}

/// A stack of `count` items of one kind (at least one; stacks have no
/// limit). The id names the stack, so the UI and saves can refer to it.
/// Stacks move whole between the bag, gear slots, and the drop grid, or in
/// part (`move_some`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemInstance {
    pub id: u64,
    pub kind: ItemKind,
    pub count: u32,
}

impl ItemInstance {
    /// Capacity the whole stack uses.
    pub fn capacity_subunits(&self) -> u64 {
        u64::from(self.kind.capacity_subunits()) * u64::from(self.count)
    }
}

/// An equipment slot on the character. Items have no equipment rules yet,
/// so any item fits any slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GearSlot {
    Head,
    Neck,
    Shoulders,
    Torso,
    RightArm,
    LeftArm,
    Legs,
    Boots,
}

impl GearSlot {
    pub const ALL: [Self; 8] = [
        Self::Head,
        Self::Neck,
        Self::Shoulders,
        Self::Torso,
        Self::RightArm,
        Self::LeftArm,
        Self::Legs,
        Self::Boots,
    ];

    pub(super) const fn index(self) -> usize {
        self as usize
    }

    pub const fn save_key(self) -> &'static str {
        match self {
            Self::Head => "head",
            Self::Neck => "neck",
            Self::Shoulders => "shoulders",
            Self::Torso => "torso",
            Self::RightArm => "right-arm",
            Self::LeftArm => "left-arm",
            Self::Legs => "legs",
            Self::Boots => "boots",
        }
    }

    pub fn from_save_key(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|slot| slot.save_key() == value)
    }
}
