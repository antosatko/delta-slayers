//! Inventory ViewModel and model-to-view projection. Submodules hold labels,
//! item grids, and drop mode.

use bevy::prelude::*;
use delta_slayers_ui::{CarbonItemDrag, CarbonStrings, CarbonTheme};

use crate::{
    gameplay::inventory::{
        GearSlot, InventoryModel, ItemInstance, ItemKind, ResourceKind, format_capacity,
    },
    ui::strings::{item_key, number},
};

mod drop;
mod grids;
mod labels;

pub(in crate::ui) use drop::*;
pub(in crate::ui) use grids::*;
pub(in crate::ui) use labels::*;

/// An item stack as a tile shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ShownStack {
    pub(super) kind: ItemKind,
    pub(super) count: u32,
}

impl ShownStack {
    fn of(item: &ItemInstance) -> Self {
        Self {
            kind: item.kind,
            count: item.count,
        }
    }
}

#[derive(Resource, Clone, Debug, Default)]
pub(super) struct InventoryViewModel {
    pub(super) capacity_label: String,
    pub(super) status_label: String,
    /// Quantity label per resource, in `ResourceKind::ALL` order.
    pub(super) resource_amounts: [String; ResourceKind::ALL.len()],
    /// Carried item stacks in the bag's order, one tile each.
    pub(super) items: Vec<ShownStack>,
    /// Whether the inventory is over capacity, which the status line shows
    /// in the danger colour as well as in words.
    pub(super) over_capacity: bool,
    /// The stack in each gear slot, in `GearSlot::ALL` order.
    pub(super) equipped: [Option<ShownStack>; GearSlot::ALL.len()],
    /// Stacks marked to drop, oldest first.
    pub(super) to_drop: Vec<ShownStack>,
    /// Marked amount per resource, in `ResourceKind::ALL` order.
    marked_resources: [u32; ResourceKind::ALL.len()],
    /// Anything, item or resource, is marked to drop.
    pub(super) any_marked: bool,
    /// "Dropping 4.50 capacity".
    drop_capacity_label: String,
}

impl InventoryViewModel {
    fn update(&mut self, model: &InventoryModel, strings: &CarbonStrings) {
        let used = model.used_capacity_subunits();
        let max = model.max_capacity_subunits;
        self.capacity_label = strings.plain(
            "inventory.capacity_value",
            &[
                ("used", number(format_capacity(used))),
                ("max", number(format_capacity(max))),
            ],
        );
        self.over_capacity = model.is_over_capacity();
        self.status_label = if self.over_capacity {
            strings.plain(
                "inventory.over_capacity",
                &[("amount", number(format_capacity(used - max)))],
            )
        } else {
            strings.text("inventory.within_capacity")
        };
        self.resource_amounts =
            ResourceKind::ALL.map(|kind| model.resource_amount(kind).to_string());
        self.items = model.items().iter().map(ShownStack::of).collect();
        self.equipped = GearSlot::ALL.map(|slot| model.equipped(slot).map(ShownStack::of));
        self.to_drop = model.to_drop().iter().map(ShownStack::of).collect();
        self.marked_resources = ResourceKind::ALL.map(|kind| model.resource_marked(kind));
        self.any_marked = model.has_marked();
        self.drop_capacity_label = strings.plain(
            "inventory.drop_capacity",
            &[(
                "capacity",
                number(format_capacity(model.marked_capacity_subunits())),
            )],
        );
    }

    /// The stack a tile shows.
    pub(super) fn stack(&self, source: ItemSource) -> Option<ShownStack> {
        match source {
            ItemSource::None => None,
            ItemSource::Carried(index) => self.items.get(index).copied(),
            ItemSource::Gear(slot) => GearSlot::ALL
                .iter()
                .position(|candidate| *candidate == slot)
                .and_then(|index| self.equipped[index]),
            ItemSource::ToDrop(index) => self.to_drop.get(index).copied(),
        }
    }

    /// The kind of item a tile shows.
    pub(super) fn placed(&self, source: ItemSource) -> Option<ItemKind> {
        self.stack(source).map(|stack| stack.kind)
    }

    /// "To drop" cells shown: one per marked stack.
    fn drop_cells(&self) -> usize {
        self.to_drop.len()
    }

    fn marked_resource(&self, kind: ResourceKind) -> u32 {
        ResourceKind::ALL
            .iter()
            .position(|candidate| *candidate == kind)
            .map_or(0, |index| self.marked_resources[index])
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

/// Amount in carried stack `index`.
#[derive(Component, Clone, Copy, Default)]
pub(super) struct OwnedItemAmount(pub(super) usize);

/// Shown only while no items are carried.
#[derive(Component, Clone, Copy, Default)]
pub(super) struct OwnedItemsEmptyText;

type StatusFilter = (With<InventoryStatusText>, Without<InventoryCapacityText>);
type ResourceFilter = (Without<InventoryCapacityText>, Without<InventoryStatusText>);

/// Projects the gameplay inventory into presentation-only labels.
pub(super) fn sync_inventory_view_model(
    model: Res<InventoryModel>,
    strings: Res<CarbonStrings>,
    mut view_model: ResMut<InventoryViewModel>,
    mut capacity_labels: Query<&mut Text, With<InventoryCapacityText>>,
    mut status_labels: Query<(&mut Text, &mut TextColor), StatusFilter>,
    theme: Res<CarbonTheme>,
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
    if !model.is_changed() && !strings.is_changed() && added.is_empty() {
        return;
    }
    view_model.update(&model, &strings);
    for mut text in &mut capacity_labels {
        set_text(&mut text, &view_model.capacity_label);
    }
    let status_color = if view_model.over_capacity {
        theme.danger
    } else {
        theme.muted
    };
    for (mut text, mut color) in &mut status_labels {
        set_text(&mut text, &view_model.status_label);
        if color.0 != status_color {
            color.0 = status_color;
        }
    }
    for (resource, mut text) in &mut resource_labels {
        set_text(&mut text, view_model.resource_amount(resource.0));
    }
}

type OwnedNameFilter = Without<OwnedItemAmount>;
type OwnedAmountFilter = Without<OwnedItemName>;
type ItemSlotFilter = (With<OwnedItemSlot>, Without<OwnedItemsEmptyText>);
type EmptyFilter = (With<OwnedItemsEmptyText>, Without<OwnedItemSlot>);

/// Shows one tile per carried item stack in every carried-item list: fills
/// each slot's artwork and name, hides unused slots, and toggles the empty
/// line. Runs after `sync_inventory_view_model` and `sync_item_grids`.
pub(super) fn sync_owned_items(
    view_model: Res<InventoryViewModel>,
    strings: Res<CarbonStrings>,
    asset_server: Res<AssetServer>,
    mut slots: Query<(&OwnedItemSlot, &mut Node, &mut Visibility), ItemSlotFilter>,
    mut art: Query<(&OwnedItemArt, &mut ImageNode)>,
    mut names: Query<(&OwnedItemName, &mut Text), OwnedNameFilter>,
    mut amounts: Query<(&OwnedItemAmount, &mut Text), OwnedAmountFilter>,
    mut empty_lines: Query<&mut Node, EmptyFilter>,
    added: Query<(), Added<OwnedItemSlot>>,
) {
    if !view_model.is_changed() && !strings.is_changed() && added.is_empty() {
        return;
    }
    let item = |index: usize| view_model.items.get(index).copied();
    for (slot, mut node, mut visibility) in &mut slots {
        set_shown(&mut node, &mut visibility, item(slot.0).is_some());
    }
    for (slot, mut image) in &mut art {
        if let Some(stack) = item(slot.0) {
            let handle = asset_server.load(item_art_path(stack.kind));
            if image.image != handle {
                image.image = handle;
            }
        }
    }
    for (slot, mut text) in &mut names {
        if let Some(stack) = item(slot.0) {
            set_text(&mut text, &strings.text(item_key(stack.kind)));
        }
    }
    for (slot, mut text) in &mut amounts {
        if let Some(stack) = item(slot.0) {
            set_text(&mut text, &stack.count.to_string());
        }
    }
    for mut node in &mut empty_lines {
        set_display(&mut node, view_model.items.is_empty());
    }
}

type PlacedTileFilter = (Without<DropCell>, Without<OwnedItemSlot>);

/// Fills the gear-slot and "to drop" tiles from the view model, hides tiles
/// without an item, and shows one "to drop" cell per marked item.
pub(super) fn sync_placed_items(
    view_model: Res<InventoryViewModel>,
    strings: Res<CarbonStrings>,
    asset_server: Res<AssetServer>,
    mut tiles: Query<(&PlacedItem, &mut Node, &mut Visibility), PlacedTileFilter>,
    mut art: Query<(&PlacedItemArt, &mut ImageNode)>,
    mut names: Query<(&PlacedItemName, &mut Text), Without<PlacedItemAmount>>,
    mut amounts: Query<(&PlacedItemAmount, &mut Text), Without<PlacedItemName>>,
    mut cells: Query<(&DropCell, &mut Node, &mut Visibility), Without<PlacedItem>>,
    added: Query<(), Or<(Added<PlacedItem>, Added<DropCell>)>>,
) {
    if !view_model.is_changed() && !strings.is_changed() && added.is_empty() {
        return;
    }
    for (tile, mut node, mut visibility) in &mut tiles {
        set_shown(
            &mut node,
            &mut visibility,
            view_model.placed(tile.0).is_some(),
        );
    }
    for (tile, mut image) in &mut art {
        if let Some(kind) = view_model.placed(tile.0) {
            let handle = asset_server.load(item_art_path(kind));
            if image.image != handle {
                image.image = handle;
            }
        }
    }
    for (tile, mut text) in &mut names {
        if let Some(kind) = view_model.placed(tile.0) {
            set_text(&mut text, &strings.text(item_key(kind)));
        }
    }
    for (tile, mut text) in &mut amounts {
        if let Some(stack) = view_model.stack(tile.0) {
            set_text(&mut text, &stack.count.to_string());
        }
    }
    let shown = view_model.drop_cells();
    for (cell, mut node, mut visibility) in &mut cells {
        set_shown(&mut node, &mut visibility, cell.0 < shown);
    }
}

/// Shows the drop controls for the drop mode, a drag in progress, and
/// whether anything is marked (`DropControl`).
pub(super) fn sync_drop_controls(
    view_model: Res<InventoryViewModel>,
    drag: Res<CarbonItemDrag>,
    mode: Res<DropMode>,
    mut controls: Query<(&DropControl, &mut Node, &mut Visibility)>,
    added: Query<(), Added<DropControl>>,
) {
    if !view_model.is_changed() && !drag.is_changed() && !mode.is_changed() && added.is_empty() {
        return;
    }
    let marked = view_model.any_marked;
    for (control, mut node, mut visibility) in &mut controls {
        let shown = match control {
            DropControl::OpenButton => !mode.open,
            DropControl::Zone => mode.open || drag.is_active() || marked,
            DropControl::EmptyHint => !marked,
            DropControl::Marked => marked,
            DropControl::MarkedItems => !view_model.to_drop.is_empty(),
        };
        set_shown(&mut node, &mut visibility, shown);
    }
}

type DropResourceCellFilter = (Without<DropControl>, Without<PlacedItem>, Without<DropCell>);
type DropAmountFilter = Without<DropCapacityText>;

/// Fills the drop zone's marked resources and its count of the capacity
/// being dropped.
pub(super) fn sync_drop_details(
    view_model: Res<InventoryViewModel>,
    mut cells: Query<(&DropResourceCell, &mut Node, &mut Visibility), DropResourceCellFilter>,
    mut amounts: Query<(&DropResourceAmount, &mut Text), DropAmountFilter>,
    mut counters: Query<&mut Text, (With<DropCapacityText>, Without<DropResourceAmount>)>,
    added: Query<(), Or<(Added<DropResourceCell>, Added<DropCapacityText>)>>,
) {
    if !view_model.is_changed() && added.is_empty() {
        return;
    }
    for (cell, mut node, mut visibility) in &mut cells {
        set_shown(
            &mut node,
            &mut visibility,
            view_model.marked_resource(cell.0) > 0,
        );
    }
    for (amount, mut text) in &mut amounts {
        set_text(&mut text, &view_model.marked_resource(amount.0).to_string());
    }
    for mut text in &mut counters {
        set_text(&mut text, &view_model.drop_capacity_label);
    }
}

/// Shows or hides an item tile or cell. Hidden ones leave the layout and,
/// being invisible, the tab order too.
fn set_shown(node: &mut Node, visibility: &mut Visibility, shown: bool) {
    set_display(node, shown);
    let wanted = if shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if *visibility != wanted {
        *visibility = wanted;
    }
}

/// Shows a node as a flex container, or hides it. Do not use it on a grid
/// (`item_grid`): wrap the grid and show the wrapper instead.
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
mod tests;
