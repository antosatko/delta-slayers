//! The glossary: game terms and their reference-card entries. Each term has
//! a stable key (`GlossaryId::key`) used as its strings key
//! (`glossary.<key>.*` in `assets/strings/`) and as its id in `[label](id)`
//! links. The text (title, category, description, facts) lives in the
//! strings database; this module keeps what is not text: icon, colour,
//! related terms, and the world fact that must be known before the term is
//! listed (`requires`, a `WorldFact` key; see `gameplay/facts.rs`).
//!
//! The wording describes current gameplay rules from `gameplay/`; keep it in
//! step when those rules change. Weight facts are checked by a test.

use delta_slayers_ui::{CarbonHighlight, CarbonIcon, CarbonReference, ReferenceBody};

use crate::gameplay::facts::WorldFact;

/// Stable identity of a glossary term. Its text lives in the strings database
/// under `glossary.<key>`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum GlossaryId {
    #[default]
    Gold,
    Wood,
    Stone,
    Resources,
    Capacity,
    Pickups,
    Shop,
    FastTravel,
    Portals,
}

impl GlossaryId {
    /// Every term, in the order the glossary window lists them.
    pub(super) const ALL: [Self; 9] = [
        Self::Capacity,
        Self::FastTravel,
        Self::Gold,
        Self::Pickups,
        Self::Portals,
        Self::Resources,
        Self::Shop,
        Self::Stone,
        Self::Wood,
    ];

    /// Stable identifier, strings key, and link id. Never change it: strings
    /// files and links refer to it.
    pub(super) const fn key(self) -> &'static str {
        match self {
            Self::Gold => "gold",
            Self::Wood => "wood",
            Self::Stone => "stone",
            Self::Resources => "resources",
            Self::Capacity => "capacity",
            Self::Pickups => "pickups",
            Self::Shop => "shop",
            Self::FastTravel => "fast-travel",
            Self::Portals => "portals",
        }
    }

    pub(super) const fn entry(self) -> &'static CarbonReference {
        match self {
            Self::Gold => &GOLD,
            Self::Wood => &WOOD,
            Self::Stone => &STONE,
            Self::Resources => &RESOURCES,
            Self::Capacity => &CAPACITY,
            Self::Pickups => &PICKUPS,
            Self::Shop => &SHOP,
            Self::FastTravel => &FAST_TRAVEL,
            Self::Portals => &PORTALS,
        }
    }

    /// The term a reference-card entry explains, if it is in the glossary.
    pub(super) fn of(entry: &CarbonReference) -> Option<Self> {
        Self::ALL.into_iter().find(|id| id.entry() == entry)
    }
}

const fn localized(
    key: &'static str,
    icon: CarbonIcon,
    highlight: CarbonHighlight,
) -> CarbonReference {
    CarbonReference::localized(key, icon, highlight)
}

pub(super) static GOLD: CarbonReference = CarbonReference {
    related: &[&SHOP, &WOOD, &STONE],
    ..localized("glossary.gold", CarbonIcon::Coin, CarbonHighlight::Gold)
};

pub(super) static WOOD: CarbonReference = CarbonReference {
    related: &[&STONE, &GOLD, &CAPACITY],
    ..localized("glossary.wood", CarbonIcon::Wood, CarbonHighlight::Wood)
};

pub(super) static STONE: CarbonReference = CarbonReference {
    related: &[&WOOD, &GOLD, &CAPACITY],
    ..localized("glossary.stone", CarbonIcon::Stone, CarbonHighlight::Stone)
};

pub(super) static CAPACITY: CarbonReference = CarbonReference {
    related: &[&RESOURCES, &GOLD, &WOOD, &STONE],
    ..localized(
        "glossary.capacity",
        CarbonIcon::Inventory,
        CarbonHighlight::Accent,
    )
};

pub(super) static SHOP: CarbonReference = CarbonReference {
    related: &[&GOLD, &CAPACITY],
    requires: Some(WorldFact::VisitedShop.key()),
    ..localized("glossary.shop", CarbonIcon::Trade, CarbonHighlight::Accent)
};

pub(super) static PICKUPS: CarbonReference = CarbonReference {
    related: &[&GOLD, &WOOD, &STONE, &CAPACITY],
    ..localized(
        "glossary.pickups",
        CarbonIcon::Search,
        CarbonHighlight::Accent,
    )
};

pub(super) static RESOURCES: CarbonReference = CarbonReference {
    related: &[&GOLD, &WOOD, &STONE, &CAPACITY],
    ..localized(
        "glossary.resources",
        CarbonIcon::Inventory,
        CarbonHighlight::Accent,
    )
};

pub(super) static FAST_TRAVEL: CarbonReference = CarbonReference {
    related: &[&PORTALS, &CAPACITY, &SHOP],
    ..localized(
        "glossary.fast-travel",
        CarbonIcon::Map,
        CarbonHighlight::Accent,
    )
};

pub(super) static PORTALS: CarbonReference = CarbonReference {
    related: &[&FAST_TRAVEL, &PICKUPS, &CAPACITY],
    ..localized(
        "glossary.portals",
        CarbonIcon::Compass,
        CarbonHighlight::Accent,
    )
};

/// Entry for a placeholder resource in the inventory grid. `title_key` names
/// the resource in the strings database; the shared category and description
/// are `placeholder_resource.category` and `.body`.
pub(super) const fn placeholder_resource(
    title_key: &'static str,
    icon: CarbonIcon,
) -> CarbonReference {
    CarbonReference {
        title: title_key,
        category: "placeholder_resource.category",
        icon,
        highlight: CarbonHighlight::Quiet,
        body: ReferenceBody::Plain("placeholder_resource.body"),
        facts_title: "",
        facts: &[],
        related: &[],
        requires: None,
        details: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        gameplay::inventory::{
            CAPACITY_SUBUNITS_PER_UNIT, DEFAULT_MAX_CAPACITY, ResourceKind, format_capacity,
        },
        ui::strings::TestText,
    };

    fn fact(id: GlossaryId, label: &str) -> String {
        let mut text = TestText::english();
        text.reveal.reveal_all = true;
        id.entry()
            .resolve(&text.text())
            .facts
            .into_iter()
            .find(|(name, _)| name == label)
            .map(|(_, value)| value)
            .unwrap_or_default()
    }

    #[test]
    fn every_term_has_a_unique_key_and_english_text() {
        let text = TestText::english();
        let english = text.strings.base();
        for (index, id) in GlossaryId::ALL.into_iter().enumerate() {
            let key = id.entry().strings_key().unwrap();
            assert_eq!(key, format!("glossary.{}", id.key()));
            for part in ["title", "category", "body"] {
                assert!(
                    english.values.contains_key(&format!("{key}.{part}")),
                    "en.json lacks {key}.{part}"
                );
            }
            for other in &GlossaryId::ALL[index + 1..] {
                assert_ne!(id.key(), other.key());
                assert_ne!(
                    id.entry().resolved_title(&text.text()),
                    other.entry().resolved_title(&text.text())
                );
            }
        }
    }

    #[test]
    fn entries_map_back_to_their_terms() {
        for id in GlossaryId::ALL {
            assert_eq!(GlossaryId::of(id.entry()), Some(id));
        }
        let tip = CarbonReference::tip("Fast travel", "Not a glossary entry.");
        assert_eq!(GlossaryId::of(&tip), None);
    }

    #[test]
    fn related_entries_and_requirements_are_valid() {
        for id in GlossaryId::ALL {
            let entry = id.entry();
            for target in entry.related {
                assert!(
                    GlossaryId::of(target).is_some(),
                    "{} relates outside the glossary",
                    id.key()
                );
            }
            if let Some(key) = entry.requires {
                assert!(
                    WorldFact::from_key(key).is_some(),
                    "{} requires an unknown fact",
                    id.key()
                );
            }
        }
    }

    #[test]
    fn weight_facts_match_inventory_rules() {
        assert_eq!(
            ResourceKind::Gold.capacity_subunits_per_unit() * 100,
            CAPACITY_SUBUNITS_PER_UNIT
        );
        assert!(fact(GlossaryId::Gold, "Weight").starts_with("100 coins"));
        for (id, kind) in [
            (GlossaryId::Wood, ResourceKind::Wood),
            (GlossaryId::Stone, ResourceKind::Stone),
        ] {
            let units = format_capacity(kind.capacity_subunits_per_unit());
            let units = units.trim_end_matches('0').trim_end_matches('.');
            assert!(
                fact(id, "Weight").starts_with(&format!("{units} capacity unit")),
                "{} weight fact should say {units}",
                id.key()
            );
        }
        let limit = format_capacity(DEFAULT_MAX_CAPACITY);
        let limit = limit.trim_end_matches('0').trim_end_matches('.');
        assert!(fact(GlossaryId::Capacity, "Limit").starts_with(limit));
    }
}
