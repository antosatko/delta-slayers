//! World facts: events the player has caused or witnessed. Facts are recorded
//! once, kept for the rest of the playthrough, and saved. Presentation reads
//! them to reveal content that should wait for progress (glossary text, for
//! example); `CheatSettings::reveal_all` lifts that gating for testing.

use std::collections::HashSet;

use bevy::prelude::*;

use crate::gameplay::{
    exploration::ActiveExplorationMap,
    inventory::ResourceKind,
    notifications::GameNotice,
    shop::ShopResult,
    zones::{VisitedZones, ZoneKind},
};

/// Something that has happened in this playthrough.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WorldFact {
    VisitedShop,
    VisitedGuild,
    TradedAtShop,
    GatheredGold,
    GatheredWood,
    GatheredStone,
    ExceededCapacity,
    EnteredWilderness,
}

impl WorldFact {
    pub const ALL: [Self; 8] = [
        Self::VisitedShop,
        Self::VisitedGuild,
        Self::TradedAtShop,
        Self::GatheredGold,
        Self::GatheredWood,
        Self::GatheredStone,
        Self::ExceededCapacity,
        Self::EnteredWilderness,
    ];

    /// Stable name used in saves and as the reveal key for gated UI content.
    /// Never change an existing key: saves and authored text refer to it.
    pub const fn key(self) -> &'static str {
        match self {
            Self::VisitedShop => "visited-shop",
            Self::VisitedGuild => "visited-guild",
            Self::TradedAtShop => "traded-at-shop",
            Self::GatheredGold => "gathered-gold",
            Self::GatheredWood => "gathered-wood",
            Self::GatheredStone => "gathered-stone",
            Self::ExceededCapacity => "exceeded-capacity",
            Self::EnteredWilderness => "entered-wilderness",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|fact| fact.key() == key)
    }

    const fn gathered(kind: ResourceKind) -> Self {
        match kind {
            ResourceKind::Gold => Self::GatheredGold,
            ResourceKind::Wood => Self::GatheredWood,
            ResourceKind::Stone => Self::GatheredStone,
        }
    }

    const fn visited(kind: ZoneKind) -> Self {
        match kind {
            ZoneKind::Shop => Self::VisitedShop,
            ZoneKind::Guild => Self::VisitedGuild,
        }
    }
}

/// The facts established in this playthrough. Loaded from the save, reset
/// for a new game.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct WorldFacts(HashSet<WorldFact>);

impl WorldFacts {
    pub fn knows(&self, fact: WorldFact) -> bool {
        self.0.contains(&fact)
    }

    pub fn iter(&self) -> impl Iterator<Item = WorldFact> + '_ {
        self.0.iter().copied()
    }

    /// Records `fact`; returns whether it is new.
    pub fn record(&mut self, fact: WorldFact) -> bool {
        self.0.insert(fact)
    }
}

impl FromIterator<WorldFact> for WorldFacts {
    fn from_iter<T: IntoIterator<Item = WorldFact>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

/// Global cheats, independent of the save. They last for the application
/// session and apply in game and on the main menu's screens alike.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheatSettings {
    /// Shows all progress-gated content as if every fact were known.
    pub reveal_all: bool,
}

/// The fact a gameplay notice establishes, if any.
fn fact_from_notice(notice: &GameNotice) -> Option<WorldFact> {
    match *notice {
        GameNotice::PickedUp(kind) => Some(WorldFact::gathered(kind)),
        GameNotice::Shop(ShopResult::Bought { .. } | ShopResult::Sold { .. }) => {
            Some(WorldFact::TradedAtShop)
        }
        GameNotice::OverCapacity => Some(WorldFact::ExceededCapacity),
        _ => None,
    }
}

/// Records facts from gameplay notices, visited zones, and travel. Writes the
/// resource only when a fact is new, so readers can rely on change detection.
pub(crate) fn record_world_facts(
    mut notices: MessageReader<GameNotice>,
    visited: Res<VisitedZones>,
    active_map: Res<ActiveExplorationMap>,
    mut facts: ResMut<WorldFacts>,
) {
    let mut new_facts: Vec<WorldFact> = notices.read().filter_map(fact_from_notice).collect();
    if visited.is_changed() {
        new_facts.extend(visited.0.iter().map(|kind| WorldFact::visited(*kind)));
    }
    if active_map.0.is_some() {
        new_facts.push(WorldFact::EnteredWilderness);
    }
    for fact in new_facts {
        if !facts.knows(fact) {
            facts.record(fact);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::shop::ShopGood;

    #[test]
    fn keys_are_unique_and_round_trip() {
        for (index, fact) in WorldFact::ALL.into_iter().enumerate() {
            assert_eq!(WorldFact::from_key(fact.key()), Some(fact));
            for other in &WorldFact::ALL[index + 1..] {
                assert_ne!(fact.key(), other.key());
            }
        }
        assert_eq!(WorldFact::from_key("unknown"), None);
    }

    #[test]
    fn notices_establish_facts() {
        assert_eq!(
            fact_from_notice(&GameNotice::PickedUp(ResourceKind::Wood)),
            Some(WorldFact::GatheredWood)
        );
        assert_eq!(
            fact_from_notice(&GameNotice::OverCapacity),
            Some(WorldFact::ExceededCapacity)
        );
        assert_eq!(
            fact_from_notice(&GameNotice::Shop(ShopResult::Sold {
                good: ShopGood::Resource(ResourceKind::Wood),
                price: 2,
                count: 1,
            })),
            Some(WorldFact::TradedAtShop)
        );
        assert_eq!(fact_from_notice(&GameNotice::CapacityRestored), None);
    }

    #[test]
    fn visiting_a_zone_is_recorded() {
        let mut app = App::new();
        app.add_message::<GameNotice>()
            .init_resource::<VisitedZones>()
            .init_resource::<ActiveExplorationMap>()
            .init_resource::<WorldFacts>()
            .add_systems(Update, record_world_facts);
        app.update();
        assert!(
            !app.world()
                .resource::<WorldFacts>()
                .knows(WorldFact::VisitedShop)
        );

        app.world_mut()
            .resource_mut::<VisitedZones>()
            .0
            .insert(ZoneKind::Shop);
        app.update();
        assert!(
            app.world()
                .resource::<WorldFacts>()
                .knows(WorldFact::VisitedShop)
        );
    }
}
