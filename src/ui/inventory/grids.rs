//! Item tiles by source, bag cells, and growing the bag and drop grids to fit
//! their items.

use delta_slayers_ui::CarbonItemGrid;

use super::*;
use crate::{
    gameplay::inventory::{GearSlot, InventoryModel},
    ui::screens::{
        inventory::{bag_cell, drop_cell},
        shop::owned_item_offer,
    },
};

/// An item tile in the inventory window, by where its item is: carried
/// item `n`, the item in a gear slot, or item `n` marked to drop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::ui) enum ItemSource {
    #[default]
    None,
    Carried(usize),
    Gear(GearSlot),
    ToDrop(usize),
}

impl ItemSource {
    /// The id of the item this tile shows, if any.
    pub(super) fn item_id(self, model: &InventoryModel) -> Option<u64> {
        match self {
            Self::None => None,
            Self::Carried(index) => model.items().get(index).map(|item| item.id),
            Self::Gear(slot) => model.equipped(slot).map(|item| item.id),
            Self::ToDrop(index) => model.to_drop().get(index).map(|item| item.id),
        }
    }
}

/// A draggable item tile in the inventory window; hidden while its source
/// has no item. Carried tiles also carry `OwnedItemSlot`.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(in crate::ui) struct PlacedItem(pub(in crate::ui) ItemSource);

/// Artwork of a gear or "to drop" tile.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(in crate::ui) struct PlacedItemArt(pub(in crate::ui) ItemSource);

/// Name of a gear or "to drop" tile.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(in crate::ui) struct PlacedItemName(pub(in crate::ui) ItemSource);

/// Amount in a gear or "to drop" tile's stack.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(in crate::ui) struct PlacedItemAmount(pub(in crate::ui) ItemSource);

/// What a growing inventory grid holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::ui) enum GridContents {
    /// The bag: carried stacks, with room to spare (`bag_cells`).
    #[default]
    Bag,
    /// Stacks marked to drop, one cell each.
    ToDrop,
    /// The shop's "Your goods": one tile per carried stack.
    ShopGoods,
}

/// An inventory item grid that grows with its contents: `sync_item_grids`
/// adds the cells it needs.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(in crate::ui) struct GrowingGrid {
    pub(in crate::ui) contents: GridContents,
    /// Cells spawned or queued to spawn. Scenes spawn a frame or more after
    /// they are queued, so counting cells would queue the same cells again.
    cells: usize,
}

impl GrowingGrid {
    pub(in crate::ui) fn new(contents: GridContents) -> Self {
        Self { contents, cells: 0 }
    }
}

/// Cell `n` of the bag grid.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(in crate::ui) struct BagCell(pub(in crate::ui) usize);

/// Most cells per row of the inventory's item grids (the bag and "to drop");
/// a narrow grid holds fewer (`CarbonItemGrid`).
pub(in crate::ui) const ITEM_GRID_COLUMNS: u16 = 8;

/// Cells the bag grid shows for `items` carried stacks with `columns` cells
/// per row: just enough rows for the stacks, and when every cell of those
/// rows is taken (or there are none), one more empty row so the bag never
/// looks full.
pub(in crate::ui) fn bag_cells(items: usize, columns: usize) -> usize {
    let columns = columns.max(1);
    (items / columns + 1) * columns
}

/// Grows the inventory's item grids to their contents: the bag to
/// `bag_cells`, the "to drop" grid to one cell per marked stack. Adds the
/// cells a grid lacks as BSN scenes; `sync_placed_items` and this system
/// hide the cells not needed. Runs before `sync_owned_items`, which fills
/// the tiles of new cells the frame after they appear.
pub(in crate::ui) fn sync_item_grids(
    mut commands: Commands,
    view_model: Res<InventoryViewModel>,
    mut grids: Query<(Entity, &mut GrowingGrid, Option<Ref<CarbonItemGrid>>)>,
    mut bag_cells_query: Query<(&BagCell, &mut Node)>,
    added: Query<(), Added<BagCell>>,
) {
    // A grid's column count changes when it is resized (`CarbonItemGrid`);
    // the bag then needs a different number of cells to fill whole rows.
    let grid_changed = grids.iter_mut().any(|(_, grid, columns)| {
        grid.is_added() || columns.is_some_and(|columns| columns.is_changed())
    });
    if !view_model.is_changed() && added.is_empty() && !grid_changed {
        return;
    }
    let bag_columns = grids
        .iter()
        .find(|(_, grid, _)| grid.contents == GridContents::Bag)
        .and_then(|(_, _, columns)| columns.map(|columns| columns.columns))
        .unwrap_or(ITEM_GRID_COLUMNS);
    let bag_wanted = bag_cells(view_model.items.len(), usize::from(bag_columns));
    for (cell, mut node) in &mut bag_cells_query {
        set_display(&mut node, cell.0 < bag_wanted);
    }
    for (entity, mut grid, _) in &mut grids {
        let wanted = match grid.contents {
            GridContents::Bag => bag_wanted,
            GridContents::ToDrop => view_model.to_drop.len(),
            GridContents::ShopGoods => view_model.items.len(),
        };
        if wanted <= grid.cells {
            continue;
        }
        let new_cells = grid.cells..wanted;
        let mut target = commands.entity(entity);
        match grid.contents {
            GridContents::Bag => {
                target.queue_spawn_related_scenes::<Children>(
                    new_cells.map(bag_cell).collect::<Vec<_>>(),
                );
            }
            GridContents::ToDrop => {
                target.queue_spawn_related_scenes::<Children>(
                    new_cells.map(drop_cell).collect::<Vec<_>>(),
                );
            }
            GridContents::ShopGoods => {
                target.queue_spawn_related_scenes::<Children>(
                    new_cells.map(owned_item_offer).collect::<Vec<_>>(),
                );
            }
        }
        grid.cells = wanted;
    }
}
