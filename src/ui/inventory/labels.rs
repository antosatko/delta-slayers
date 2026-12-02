//! Item art paths and resource icons, glossary entries, and inline labels.

use delta_slayers_ui::{
    CarbonIcon, CarbonInline, CarbonReference, CarbonStrings, CarbonTerm, intern_label,
};

use crate::{
    gameplay::inventory::{ItemKind, ResourceKind},
    ui::{glossary, strings::resource_key},
};

/// Artwork shown for an item kind in inventory and shop tiles.
pub(in crate::ui) const fn item_art_path(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Bolas => "items/bolaso.png",
        ItemKind::Cleaver => "items/sekacek.png",
        ItemKind::Flask => "items/lahvicka.png",
        ItemKind::GoldenFork => "items/vidlicka.png",
    }
}

/// Icon shown behind a resource's name on its tile.
pub(in crate::ui) const fn resource_icon(kind: ResourceKind) -> CarbonIcon {
    match kind {
        ResourceKind::Gold => CarbonIcon::Coin,
        ResourceKind::Wood => CarbonIcon::Wood,
        ResourceKind::Stone => CarbonIcon::Stone,
    }
}

/// The reference-card entry explaining a resource.
pub(in crate::ui) fn resource_reference(kind: ResourceKind) -> &'static CarbonReference {
    match kind {
        ResourceKind::Gold => &glossary::GOLD,
        ResourceKind::Wood => &glossary::WOOD,
        ResourceKind::Stone => &glossary::STONE,
    }
}

/// How a resource appears in running text: gold as its coin icon, other
/// resources as their coloured name. Hovering it opens its reference card.
pub(in crate::ui) fn resource_term(kind: ResourceKind, strings: &CarbonStrings) -> CarbonTerm {
    let reference = resource_reference(kind);
    CarbonTerm {
        label: intern_label(&strings.text(resource_key(kind))),
        icon: (kind == ResourceKind::Gold).then_some(CarbonIcon::Coin),
        highlight: reference.highlight,
        reference: Some(reference),
    }
}

/// Stand-ins for resources planned later in development. The inventory shows
/// them dimmed with no amount so the resource grid can be judged with a
/// realistic number of entries. They are UI-only and never reach gameplay or
/// saves; remove an entry when the matching `ResourceKind` is added.
pub(in crate::ui) const PLACEHOLDER_RESOURCES: [CarbonReference; 5] = [
    glossary::placeholder_resource("placeholder_resource.iron", CarbonIcon::Anvil),
    glossary::placeholder_resource("placeholder_resource.herbs", CarbonIcon::Flask),
    glossary::placeholder_resource("placeholder_resource.crystal", CarbonIcon::Mana),
    glossary::placeholder_resource("placeholder_resource.bone", CarbonIcon::Skull),
    glossary::placeholder_resource("placeholder_resource.leather", CarbonIcon::Shield),
];

/// A resource as a highlighted term in running text.
pub(in crate::ui) fn resource_inline(kind: ResourceKind, strings: &CarbonStrings) -> CarbonInline {
    CarbonInline::Term(resource_term(kind, strings))
}
