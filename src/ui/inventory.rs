use bevy::prelude::*;
use delta_slayers_ui::{
    CarbonIcon, CarbonInline, CarbonItemDrag, CarbonItemDropped, CarbonItemGrid, CarbonReference,
    CarbonStrings, CarbonTerm, CarbonTheme, intern_label,
};

use crate::{
    gameplay::controls::{ActionInput, InputAction},
    gameplay::inventory::{
        GearSlot, InventoryAction, InventoryModel, InventoryRequest, ItemInstance, ItemKind,
        ItemPlace, ResourceKind, format_capacity,
    },
    ui::{
        glossary,
        screens::{
            gameplay::{bag_cell, drop_cell},
            shop::owned_item_offer,
        },
        stack::UiStack,
        strings::{item_key, number, resource_key},
    },
};

/// Artwork shown for an item kind in inventory and shop tiles.
pub(super) const fn item_art_path(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Bolas => "items/bolaso.png",
        ItemKind::Cleaver => "items/sekacek.png",
        ItemKind::Flask => "items/lahvicka.png",
        ItemKind::GoldenFork => "items/vidlicka.png",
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
pub(super) fn resource_term(kind: ResourceKind, strings: &CarbonStrings) -> CarbonTerm {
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
pub(super) const PLACEHOLDER_RESOURCES: [CarbonReference; 5] = [
    glossary::placeholder_resource("placeholder_resource.iron", CarbonIcon::Anvil),
    glossary::placeholder_resource("placeholder_resource.herbs", CarbonIcon::Flask),
    glossary::placeholder_resource("placeholder_resource.crystal", CarbonIcon::Mana),
    glossary::placeholder_resource("placeholder_resource.bone", CarbonIcon::Skull),
    glossary::placeholder_resource("placeholder_resource.leather", CarbonIcon::Shield),
];

/// A resource as a highlighted term in running text.
pub(super) fn resource_inline(kind: ResourceKind, strings: &CarbonStrings) -> CarbonInline {
    CarbonInline::Term(resource_term(kind, strings))
}

/// An item tile in the inventory window, by where its item is: carried
/// item `n`, the item in a gear slot, or item `n` marked to drop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ItemSource {
    #[default]
    None,
    Carried(usize),
    Gear(GearSlot),
    ToDrop(usize),
}

impl ItemSource {
    /// The id of the item this tile shows, if any.
    fn item_id(self, model: &InventoryModel) -> Option<u64> {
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
pub(super) struct PlacedItem(pub(super) ItemSource);

/// Artwork of a gear or "to drop" tile.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(super) struct PlacedItemArt(pub(super) ItemSource);

/// Name of a gear or "to drop" tile.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(super) struct PlacedItemName(pub(super) ItemSource);

/// Amount in a gear or "to drop" tile's stack.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(super) struct PlacedItemAmount(pub(super) ItemSource);

/// What a growing inventory grid holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum GridContents {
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
pub(super) struct GrowingGrid {
    pub(super) contents: GridContents,
    /// Cells spawned or queued to spawn. Scenes spawn a frame or more after
    /// they are queued, so counting cells would queue the same cells again.
    cells: usize,
}

impl GrowingGrid {
    pub(super) fn new(contents: GridContents) -> Self {
        Self { contents, cells: 0 }
    }
}

/// Cell `n` of the bag grid.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(super) struct BagCell(pub(super) usize);

/// Most cells per row of the inventory's item grids (the bag and "to drop");
/// a narrow grid holds fewer (`CarbonItemGrid`).
pub(super) const ITEM_GRID_COLUMNS: u16 = 8;

/// Cells the bag grid shows for `items` carried stacks with `columns` cells
/// per row: just enough rows for the stacks, and when every cell of those
/// rows is taken (or there are none), one more empty row so the bag never
/// looks full.
pub(super) fn bag_cells(items: usize, columns: usize) -> usize {
    let columns = columns.max(1);
    (items / columns + 1) * columns
}

/// Grows the inventory's item grids to their contents: the bag to
/// `bag_cells`, the "to drop" grid to one cell per marked stack. Adds the
/// cells a grid lacks as BSN scenes; `sync_placed_items` and this system
/// hide the cells not needed. Runs before `sync_owned_items`, which fills
/// the tiles of new cells the frame after they appear.
pub(super) fn sync_item_grids(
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

/// Cell `n` of the "to drop" grid, shown while stack `n` is marked to drop.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(super) struct DropCell(pub(super) usize);

/// Whether the inventory's drop zone is open. While it is, clicking an item
/// in the bag or a gear slot marks its stack to drop, and clicking a marked
/// stack puts it back in the bag. A mode of the inventory window, not a UI
/// layer; it closes with the inventory (`close_drop_mode`).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct DropMode {
    pub(super) open: bool,
}

/// Parts of the drop controls that `sync_drop_controls` shows and hides.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum DropControl {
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
pub(super) struct DropResourceCell(pub(super) ResourceKind);

/// How much of a resource is marked, in its `DropResourceCell`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct DropResourceAmount(pub(super) ResourceKind);

/// The drop zone's count of the capacity being dropped.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct DropCapacityText;

/// How many items one click or trade moves: one, or ten or a hundred while
/// `InputAction::BulkTen` or `BulkHundred` is held (the larger wins).
pub(super) fn bulk_amount(input: &ActionInput) -> u32 {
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
pub(super) fn toggle_drop_mark(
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
pub(super) fn close_drop_mode(ui: Res<UiStack>, mut mode: ResMut<DropMode>) {
    if !ui.inventory_open() && mode.open {
        mode.open = false;
    }
}

/// Requests moving the item of the dropped tile to `to`. Observed on each
/// inventory drop target (the bag grid, a gear slot, the Drop button and its
/// grid).
pub(super) fn request_item_move(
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
mod tests {
    use super::*;

    #[test]
    fn resource_amounts_follow_the_model() {
        let mut model = InventoryModel::default();
        model.add_resource_manually(ResourceKind::Stone, 7);
        let mut view_model = InventoryViewModel::default();

        view_model.update(&model, &crate::ui::strings::english_strings());

        assert_eq!(view_model.resource_amount(ResourceKind::Stone), "7");
        assert_eq!(view_model.resource_amount(ResourceKind::Gold), "0");
    }

    #[test]
    fn every_item_stack_gets_its_own_entry() {
        let mut model = InventoryModel::default();
        model.add_item_manually(ItemKind::Flask);
        let mut view_model = InventoryViewModel::default();

        view_model.update(&model, &crate::ui::strings::english_strings());

        let flasks: Vec<_> = view_model
            .items
            .iter()
            .filter(|stack| stack.kind == ItemKind::Flask)
            .collect();
        // The second flask joins the first one's stack.
        assert_eq!(flasks.len(), 1);
        assert_eq!(flasks[0].count, 2);
        assert_eq!(view_model.items.len(), model.items().len());
    }

    #[test]
    fn gear_and_marked_items_are_projected_and_the_drop_grid_grows() {
        let mut model = InventoryModel::default();
        let first = model.items()[0].clone();
        let second = model.items()[1].clone();
        model.move_item(first.id, ItemPlace::Gear(GearSlot::Legs));
        let mut view_model = InventoryViewModel::default();
        let strings = crate::ui::strings::english_strings();

        view_model.update(&model, &strings);
        assert_eq!(
            view_model.placed(ItemSource::Gear(GearSlot::Legs)),
            Some(first.kind)
        );
        assert_eq!(view_model.drop_cells(), 0);

        model.move_item(second.id, ItemPlace::ToDrop);
        view_model.update(&model, &strings);
        assert_eq!(view_model.placed(ItemSource::ToDrop(0)), Some(second.kind));
        assert_eq!(view_model.drop_cells(), 1);
    }

    #[test]
    fn a_dropped_tile_requests_moving_its_item() {
        let mut model = InventoryModel::default();
        let worn = model.items()[3].id;
        model.move_item(worn, ItemPlace::Gear(GearSlot::Neck));
        let mut world = World::new();
        let tile = world
            .spawn(PlacedItem(ItemSource::Gear(GearSlot::Neck)))
            .id();
        let mut state = bevy::ecs::system::SystemState::<Query<&PlacedItem>>::new(&mut world);
        let tiles = state.get(&world).unwrap();
        let mut request = InventoryRequest::default();
        let dropped = CarbonItemDropped {
            target: Entity::PLACEHOLDER,
            item: tile,
        };

        request_item_move(ItemPlace::ToDrop, &dropped, &tiles, &model, &mut request);

        assert_eq!(
            request.0,
            vec![InventoryAction::Move(worn, ItemPlace::ToDrop)]
        );
    }

    #[test]
    fn the_bag_fits_its_items_with_an_empty_row_when_full() {
        // Just enough rows for the items...
        assert_eq!(bag_cells(1, 6), 6);
        assert_eq!(bag_cells(5, 6), 6);
        assert_eq!(bag_cells(7, 6), 12);
        // ...plus an empty row when those rows are full, or the bag is empty.
        assert_eq!(bag_cells(0, 6), 6);
        assert_eq!(bag_cells(6, 6), 12);
        assert_eq!(bag_cells(12, 6), 18);
        assert_eq!(bag_cells(3, 0), 4);
    }
}
