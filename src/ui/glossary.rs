//! Reference-card entries for game terms. Entries link to each other, so the
//! card can be followed from one term to the next (Gold → Shop → Wood …).
//!
//! The wording describes current gameplay rules from `gameplay/`; keep it in
//! step when those rules change. Weight facts are checked by a test.

use delta_slayers_ui::{
    CarbonHighlight, CarbonIcon, CarbonReference, ReferenceBody, ReferenceSpan,
    ReferenceSpan::{Link, Text},
};

pub(super) static GOLD: CarbonReference = CarbonReference {
    title: "Gold",
    category: "Resource / Currency",
    icon: CarbonIcon::Coin,
    highlight: CarbonHighlight::Gold,
    body: ReferenceBody::Paragraphs(&[
        &[
            Text("Coins the "),
            Link("merchant", &SHOP),
            Text(
                " takes for every trade. They weigh almost nothing, so carrying a lot barely affects your ",
            ),
            Link("capacity", &CAPACITY),
            Text("."),
        ],
        &[
            Text("Collect gold from "),
            Link("pickups", &PICKUPS),
            Text(" in the world, or sell "),
            Link("wood", &WOOD),
            Text(", "),
            Link("stone", &STONE),
            Text(" and items at the shop."),
        ],
    ]),
    facts_title: "Resource record",
    facts: &[
        ("Weight", "100 coins per capacity unit"),
        ("Sources", "Pickups, selling goods"),
        ("Used for", "Buying at the shop"),
    ],
    related: &[&SHOP, &WOOD, &STONE],
};

pub(super) static WOOD: CarbonReference = CarbonReference {
    title: "Wood",
    category: "Resource / Material",
    icon: CarbonIcon::Wood,
    highlight: CarbonHighlight::Wood,
    body: ReferenceBody::Paragraphs(&[
        &[
            Text("Common building material. Each piece counts toward your "),
            Link("capacity", &CAPACITY),
            Text("."),
        ],
        &[
            Text("Gather it from wood "),
            Link("pickups", &PICKUPS),
            Text(", or buy it at the "),
            Link("shop", &SHOP),
            Text(". The merchant also buys it for "),
            Link("gold", &GOLD),
            Text("."),
        ],
    ]),
    facts_title: "Resource record",
    facts: &[
        ("Weight", "1 capacity unit each"),
        ("Sources", "Pickups, the shop"),
    ],
    related: &[&STONE, &GOLD, &CAPACITY],
};

pub(super) static STONE: CarbonReference = CarbonReference {
    title: "Stone",
    category: "Resource / Material",
    icon: CarbonIcon::Stone,
    highlight: CarbonHighlight::Stone,
    body: ReferenceBody::Paragraphs(&[
        &[
            Text("Sturdy building material, heavier to carry than "),
            Link("wood", &WOOD),
            Text("."),
        ],
        &[
            Text("Gather it from stone "),
            Link("pickups", &PICKUPS),
            Text(", or buy it at the "),
            Link("shop", &SHOP),
            Text(". The merchant also buys it for "),
            Link("gold", &GOLD),
            Text("."),
        ],
    ]),
    facts_title: "Resource record",
    facts: &[
        ("Weight", "1.5 capacity units each"),
        ("Sources", "Pickups, the shop"),
    ],
    related: &[&WOOD, &GOLD, &CAPACITY],
};

pub(super) static CAPACITY: CarbonReference = CarbonReference {
    title: "Capacity",
    category: "Inventory rule",
    icon: CarbonIcon::Inventory,
    highlight: CarbonHighlight::Accent,
    body: ReferenceBody::Paragraphs(&[
        &[
            Text("How much you can carry. Every "),
            Link("resource", &RESOURCES),
            Text(" and item you hold adds its weight."),
        ],
        &[
            Text(
                "Over capacity you cannot move, use portals, or fast travel until you drop or sell something. ",
            ),
            Link("Pickups", &PICKUPS),
            Text(" that would take you over are refused, but purchases at the "),
            Link("shop", &SHOP),
            Text(" are not."),
        ],
    ]),
    facts_title: "Inventory rule",
    facts: &[
        ("Limit", "100 capacity units"),
        ("Over the limit", "Movement and travel blocked"),
        ("Pickups", "Refused past the limit"),
        ("Purchases", "Allowed past the limit"),
    ],
    related: &[&RESOURCES, &GOLD, &WOOD, &STONE],
};

pub(super) static SHOP: CarbonReference = CarbonReference {
    title: "Shop",
    category: "Location / Town",
    icon: CarbonIcon::Trade,
    highlight: CarbonHighlight::Accent,
    body: ReferenceBody::Paragraphs(&[
        &[
            Text("The merchant sells "),
            Link("wood", &WOOD),
            Text(", "),
            Link("stone", &STONE),
            Text(" and a few items, and buys your goods. Every trade is paid in "),
            Link("gold", &GOLD),
            Text("."),
        ],
        &[
            Text(
                "Stand inside the shop and press E to trade. Stock is restored each session. Buying can take you over ",
            ),
            Link("capacity", &CAPACITY),
            Text("."),
        ],
    ]),
    facts_title: "Location record",
    facts: &[("Currency", "Gold"), ("Open with", "E inside the shop")],
    related: &[&GOLD, &CAPACITY],
};

pub(super) static PICKUPS: CarbonReference = CarbonReference {
    title: "Pickups",
    category: "World object",
    icon: CarbonIcon::Search,
    highlight: CarbonHighlight::Accent,
    body: ReferenceBody::Paragraphs(&[
        &[
            Text(
                "Objects in the world you can gather from. Stand next to one and press E to take one ",
            ),
            Link("gold", &GOLD),
            Text(", "),
            Link("wood", &WOOD),
            Text(" or "),
            Link("stone", &STONE),
            Text("."),
        ],
        &[
            Text(
                "Some run out, others refill after a short cooldown. A pickup is refused if it would take you over ",
            ),
            Link("capacity", &CAPACITY),
            Text("."),
        ],
    ]),
    facts_title: "",
    facts: &[],
    related: &[&GOLD, &WOOD, &STONE, &CAPACITY],
};

pub(super) static RESOURCES: CarbonReference = CarbonReference {
    title: "Resources",
    category: "Inventory",
    icon: CarbonIcon::Inventory,
    highlight: CarbonHighlight::Accent,
    body: ReferenceBody::Paragraphs(&[
        &[
            Text("Resources stack by type, and their quantities count toward your "),
            Link("capacity", &CAPACITY),
            Text("."),
        ],
        &[
            Text("Current resources are "),
            Link("gold", &GOLD),
            Text(", "),
            Link("wood", &WOOD),
            Text(" and "),
            Link("stone", &STONE),
            Text(". Dimmed entries are placeholders for resources planned later."),
        ],
    ]),
    facts_title: "",
    facts: &[],
    related: &[&GOLD, &WOOD, &STONE, &CAPACITY],
};

static PLACEHOLDER_BODY: &[&[ReferenceSpan]] = &[&[
    Text(
        "A resource planned for later in development, shown only to preview the inventory layout. It cannot be obtained yet. See ",
    ),
    Link("resources", &RESOURCES),
    Text("."),
]];

/// Entry for a placeholder resource in the inventory grid.
pub(super) const fn placeholder_resource(label: &'static str, icon: CarbonIcon) -> CarbonReference {
    CarbonReference {
        title: label,
        category: "Placeholder resource",
        icon,
        highlight: CarbonHighlight::Quiet,
        body: ReferenceBody::Paragraphs(PLACEHOLDER_BODY),
        facts_title: "",
        facts: &[],
        related: &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::inventory::{
        CAPACITY_SUBUNITS_PER_UNIT, DEFAULT_MAX_CAPACITY, ResourceKind, format_capacity,
    };

    fn fact(entry: &CarbonReference, label: &str) -> &'static str {
        entry
            .facts
            .iter()
            .find(|(name, _)| *name == label)
            .map(|(_, value)| *value)
            .unwrap_or_default()
    }

    #[test]
    fn weight_facts_match_inventory_rules() {
        assert_eq!(
            ResourceKind::Gold.capacity_subunits_per_unit() * 100,
            CAPACITY_SUBUNITS_PER_UNIT
        );
        assert!(fact(&GOLD, "Weight").starts_with("100 coins"));
        for (entry, kind) in [(&WOOD, ResourceKind::Wood), (&STONE, ResourceKind::Stone)] {
            let units = format_capacity(kind.capacity_subunits_per_unit());
            let units = units.trim_end_matches('0').trim_end_matches('.');
            assert!(
                fact(entry, "Weight").starts_with(&format!("{units} capacity unit")),
                "{} weight fact should say {units}",
                entry.title
            );
        }
        let limit = format_capacity(DEFAULT_MAX_CAPACITY);
        let limit = limit.trim_end_matches('0').trim_end_matches('.');
        assert!(fact(&CAPACITY, "Limit").starts_with(limit));
    }
}
