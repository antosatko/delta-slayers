//! Drop mode: drop cells and controls, marking goods to drop, and item moves
//! requested by drag and drop.

use delta_slayers_ui::CarbonItemDropped;

use super::*;
use crate::{
    gameplay::controls::{ActionInput, InputAction},
    gameplay::inventory::{
        InventoryAction, InventoryModel, InventoryRequest, ItemPlace, ResourceKind,
    },
    ui::stack::UiStack,
};

/// Cell `n` of the "to drop" grid, shown while stack `n` is marked to drop.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(in crate::ui) struct DropCell(pub(in crate::ui) usize);

/// Whether the inventory's drop zone is open. While it is, clicking an item
/// in the bag or a gear slot marks its stack to drop, and clicking a marked
/// stack puts it back in the bag. A mode of the inventory window, not a UI
/// layer; it closes with the inventory (`close_drop_mode`).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::ui) struct DropMode {
    pub(in crate::ui) open: bool,
}

/// Parts of the drop controls that `sync_drop_controls` shows and hides.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::ui) enum DropControl {
    /// The "Drop items" button that opens the drop zone; shown while closed.
    #[default]
    OpenButton,
    /// The drop zone: shown while open, or while an item is dragged so it
    /// can be dropped there.
    Zone,
    /// What to do while nothing is marked.
    EmptyHint,
    /// What is marked and what to do with it; shown while anything is.
    Marked,
    /// The grid of marked item stacks; shown while any are.
    MarkedItems,
}

/// A marked resource in the drop zone; shown while some of it is marked.
/// Clicking it in drop mode takes some back.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::ui) struct DropResourceCell(pub(in crate::ui) ResourceKind);

/// How much of a resource is marked, in its `DropResourceCell`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::ui) struct DropResourceAmount(pub(in crate::ui) ResourceKind);

/// The drop zone's count of the capacity being dropped.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::ui) struct DropCapacityText;

/// How many items one click or trade moves: one, or ten or a hundred while
/// `InputAction::BulkTen` or `BulkHundred` is held (the larger wins).
pub(in crate::ui) fn bulk_amount(input: &ActionInput) -> u32 {
    if input.pressed(InputAction::BulkHundred) {
        100
    } else if input.pressed(InputAction::BulkTen) {
        10
    } else {
        1
    }
}

/// In drop mode, marks `amount` items of the clicked tile's stack to drop,
/// or puts them back in the bag if they are already marked. Observed on
/// item tiles.
pub(in crate::ui) fn toggle_drop_mark(
    tile: Entity,
    amount: u32,
    mode: &DropMode,
    tiles: &Query<&PlacedItem>,
    model: &InventoryModel,
    request: &mut InventoryRequest,
) {
    if !mode.open {
        return;
    }
    let Ok(PlacedItem(source)) = tiles.get(tile) else {
        return;
    };
    let Some(id) = source.item_id(model) else {
        return;
    };
    let to = match source {
        ItemSource::ToDrop(_) => ItemPlace::Carried,
        _ => ItemPlace::ToDrop,
    };
    request.0.push(InventoryAction::MoveSome(id, amount, to));
}

/// Closes the drop zone when the inventory closes; the marked stacks go back
/// to the bag then (`keep_items_not_dropped`).
pub(in crate::ui) fn close_drop_mode(ui: Res<UiStack>, mut mode: ResMut<DropMode>) {
    if !ui.inventory_open() && mode.open {
        mode.open = false;
    }
}

/// Requests moving the item of the dropped tile to `to`. Observed on each
/// inventory drop target (the bag grid, a gear slot, the Drop button and its
/// grid).
pub(in crate::ui) fn request_item_move(
    to: ItemPlace,
    dropped: &CarbonItemDropped,
    tiles: &Query<&PlacedItem>,
    model: &InventoryModel,
    request: &mut InventoryRequest,
) {
    if let Some(id) = tiles
        .get(dropped.item)
        .ok()
        .and_then(|tile| tile.0.item_id(model))
    {
        request.0.push(InventoryAction::Move(id, to));
    }
}
