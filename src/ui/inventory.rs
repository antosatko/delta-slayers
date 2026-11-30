use bevy::prelude::*;
use delta_slayers_ui::{CarbonIcon, CarbonInline, CarbonReference, CarbonTerm};

use crate::{
    gameplay::inventory::{InventoryModel, ItemKind, ResourceKind, format_capacity},
    ui::glossary,
};

/// Artwork shown for an item kind in inventory and shop tiles.
pub(super) const fn item_art_path(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::EvilPup => "items/evil-pup.png",
        ItemKind::Maurice => "items/maurice.webp",
        ItemKind::Salad => "items/salad.jpg",
        ItemKind::Scooby => "items/scooby.webp",
        ItemKind::Theo => "items/theo.jpg",
    }
}

/// Icon shown behind a resource's name on its tile.
pub(super) const fn resource_icon(kind: ResourceKind) -> CarbonIcon {
    match kind {
        ResourceKind::Gold => CarbonIcon::Coin,
        ResourceKind::Wood => CarbonIcon::Wood,
        ResourceKind::Stone => CarbonIcon::Stone,
    }
}

/// The reference-card entry explaining a resource.
pub(super) fn resource_reference(kind: ResourceKind) -> &'static CarbonReference {
    match kind {
        ResourceKind::Gold => &glossary::GOLD,
        ResourceKind::Wood => &glossary::WOOD,
        ResourceKind::Stone => &glossary::STONE,
    }
}

/// How a resource appears in running text: gold as its coin icon, other
/// resources as their coloured name. Hovering it opens its reference card.
pub(super) fn resource_term(kind: ResourceKind) -> CarbonTerm {
    let reference = resource_reference(kind);
    CarbonTerm {
        label: kind.name(),
        icon: (kind == ResourceKind::Gold).then_some(CarbonIcon::Coin),
        highlight: reference.highlight,
        reference: Some(reference),
    }
}

/// Stand-ins for resources planned later in development. The inventory shows
/// them dimmed with no amount so the resource grid can be judged with a
/// realistic number of entries. They are UI-only and never reach gameplay or
/// saves; remove an entry when the matching `ResourceKind` is added.
pub(super) const PLACEHOLDER_RESOURCES: [CarbonReference; 5] = [
    glossary::placeholder_resource("Iron", CarbonIcon::Anvil),
    glossary::placeholder_resource("Herbs", CarbonIcon::Flask),
    glossary::placeholder_resource("Crystal", CarbonIcon::Mana),
    glossary::placeholder_resource("Bone", CarbonIcon::Skull),
    glossary::placeholder_resource("Leather", CarbonIcon::Shield),
];

/// A resource as a highlighted term in running text.
pub(super) fn resource_inline(kind: ResourceKind) -> CarbonInline {
    CarbonInline::Term(resource_term(kind))
}

/// Item tile slots authored for each list of carried items (the inventory
/// and the shop's "Your goods"). Each carried item instance gets its own
/// tile; items beyond this many are summarised in an overflow line.
pub(super) const OWNED_ITEM_SLOTS: usize = 32;

#[derive(Resource, Clone, Debug, Default)]
pub(super) struct InventoryViewModel {
    pub(super) capacity_label: String,
    pub(super) status_label: String,
    /// Quantity label per resource, in `ResourceKind::ALL` order.
    pub(super) resource_amounts: [String; ResourceKind::ALL.len()],
    /// Carried item instances in acquisition order, one tile each.
    pub(super) items: Vec<ItemKind>,
    /// Shown when more items are carried than there are tile slots.
    pub(super) overflow_label: String,
}

impl InventoryViewModel {
    fn update(&mut self, model: &InventoryModel) {
        let used = model.used_capacity_subunits();
        let max = model.max_capacity_subunits;
        self.capacity_label = format!(
            "Capacity: {} / {}",
            format_capacity(used),
            format_capacity(max)
        );
        self.status_label = if model.is_over_capacity() {
            format!("OVER CAPACITY by {}", format_capacity(used - max))
        } else {
            "Within capacity".to_owned()
        };
        self.resource_amounts =
            ResourceKind::ALL.map(|kind| model.resource_amount(kind).to_string());
        self.items = model.items().iter().map(|item| item.kind).collect();
        self.overflow_label = match self.items.len().saturating_sub(OWNED_ITEM_SLOTS) {
            0 => String::new(),
            1 => "+1 more item not shown".to_owned(),
            hidden => format!("+{hidden} more items not shown"),
        };
    }

    fn resource_amount(&self, kind: ResourceKind) -> &str {
        ResourceKind::ALL
            .iter()
            .position(|candidate| *candidate == kind)
            .map_or("", |index| &self.resource_amounts[index])
    }
}

#[derive(Component, Clone, Copy, Default)]
pub(super) struct InventoryCapacityText;

#[derive(Component, Clone, Copy, Default)]
pub(super) struct InventoryStatusText;

/// Quantity caption on a resource tile.
#[derive(Component, Clone, Copy, Default)]
pub(super) struct InventoryResourceAmountText(pub(super) ResourceKind);

/// Root of the tile showing carried item `index`; hidden when there is none.
#[derive(Component, Clone, Copy, Default)]
pub(super) struct OwnedItemSlot(pub(super) usize);

/// Artwork of carried item `index`.
#[derive(Component, Clone, Copy, Default)]
pub(super) struct OwnedItemArt(pub(super) usize);

/// Name of carried item `index`.
#[derive(Component, Clone, Copy, Default)]
pub(super) struct OwnedItemName(pub(super) usize);

/// Shown only while no items are carried.
#[derive(Component, Clone, Copy, Default)]
pub(super) struct OwnedItemsEmptyText;

/// Says how many carried items did not fit the tile slots; hidden otherwise.
#[derive(Component, Clone, Copy, Default)]
pub(super) struct OwnedItemsOverflowText;

type StatusFilter = (With<InventoryStatusText>, Without<InventoryCapacityText>);
type ResourceFilter = (Without<InventoryCapacityText>, Without<InventoryStatusText>);

/// Projects the gameplay inventory into presentation-only labels.
pub(super) fn sync_inventory_view_model(
    model: Res<InventoryModel>,
    mut view_model: ResMut<InventoryViewModel>,
    mut capacity_labels: Query<&mut Text, With<InventoryCapacityText>>,
    mut status_labels: Query<&mut Text, StatusFilter>,
    mut resource_labels: Query<(&InventoryResourceAmountText, &mut Text), ResourceFilter>,
    added: Query<
        (),
        Or<(
            Added<InventoryCapacityText>,
            Added<InventoryStatusText>,
            Added<InventoryResourceAmountText>,
        )>,
    >,
) {
    if !model.is_changed() && added.is_empty() {
        return;
    }
    view_model.update(&model);
    for mut text in &mut capacity_labels {
        set_text(&mut text, &view_model.capacity_label);
    }
    for mut text in &mut status_labels {
        set_text(&mut text, &view_model.status_label);
    }
    for (resource, mut text) in &mut resource_labels {
        set_text(&mut text, view_model.resource_amount(resource.0));
    }
}

type ItemSlotFilter = (
    With<OwnedItemSlot>,
    Without<OwnedItemsEmptyText>,
    Without<OwnedItemsOverflowText>,
);
type EmptyFilter = (
    With<OwnedItemsEmptyText>,
    Without<OwnedItemSlot>,
    Without<OwnedItemsOverflowText>,
);
type OverflowFilter = (
    With<OwnedItemsOverflowText>,
    Without<OwnedItemSlot>,
    Without<OwnedItemsEmptyText>,
);

/// Shows one tile per carried item instance in every carried-item list: fills
/// each slot's artwork and name, hides unused slots, and toggles the empty and
/// overflow lines. Runs after `sync_inventory_view_model`.
pub(super) fn sync_owned_items(
    view_model: Res<InventoryViewModel>,
    asset_server: Res<AssetServer>,
    mut slots: Query<(&OwnedItemSlot, &mut Node), ItemSlotFilter>,
    mut art: Query<(&OwnedItemArt, &mut ImageNode)>,
    mut names: Query<(&OwnedItemName, &mut Text), Without<OwnedItemsOverflowText>>,
    mut empty_lines: Query<&mut Node, EmptyFilter>,
    mut overflow_lines: Query<(&mut Node, &mut Text), OverflowFilter>,
    added: Query<(), Or<(Added<OwnedItemSlot>, Added<OwnedItemsOverflowText>)>>,
) {
    if !view_model.is_changed() && added.is_empty() {
        return;
    }
    let item = |index: usize| view_model.items.get(index).copied();
    for (slot, mut node) in &mut slots {
        set_display(&mut node, item(slot.0).is_some());
    }
    for (slot, mut image) in &mut art {
        if let Some(kind) = item(slot.0) {
            let handle = asset_server.load(item_art_path(kind));
            if image.image != handle {
                image.image = handle;
            }
        }
    }
    for (slot, mut text) in &mut names {
        if let Some(kind) = item(slot.0) {
            set_text(&mut text, kind.name());
        }
    }
    for mut node in &mut empty_lines {
        set_display(&mut node, view_model.items.is_empty());
    }
    for (mut node, mut text) in &mut overflow_lines {
        set_display(&mut node, !view_model.overflow_label.is_empty());
        set_text(&mut text, &view_model.overflow_label);
    }
}

fn set_display(node: &mut Node, shown: bool) {
    let display = if shown { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
}

fn set_text(text: &mut Text, value: &str) {
    if text.0 != value {
        text.0 = value.to_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resource_amounts_follow_the_model() {
        let mut model = InventoryModel::default();
        model.add_resource_manually(ResourceKind::Stone, 7);
        let mut view_model = InventoryViewModel::default();

        view_model.update(&model);

        assert_eq!(view_model.resource_amount(ResourceKind::Stone), "7");
        assert_eq!(view_model.resource_amount(ResourceKind::Gold), "0");
    }

    #[test]
    fn every_item_instance_gets_its_own_entry() {
        let mut model = InventoryModel::default();
        model.add_item_manually(ItemKind::Salad);
        let mut view_model = InventoryViewModel::default();

        view_model.update(&model);

        let salads = view_model
            .items
            .iter()
            .filter(|kind| **kind == ItemKind::Salad)
            .count();
        assert_eq!(salads, 2);
        assert_eq!(view_model.items.len(), model.items().len());
        assert!(view_model.overflow_label.is_empty());
    }

    #[test]
    fn items_beyond_the_slots_are_summarised() {
        let mut model = InventoryModel::default();
        while model.items().len() < OWNED_ITEM_SLOTS + 3 {
            model.add_item_manually(ItemKind::Salad);
        }
        let mut view_model = InventoryViewModel::default();

        view_model.update(&model);

        assert_eq!(view_model.overflow_label, "+3 more items not shown");
    }
}
