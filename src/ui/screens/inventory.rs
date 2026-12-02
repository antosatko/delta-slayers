//! BSN scene for the inventory window: character doll, gear slots, resources,
//! bag grid, and drop zone.

use bevy::{
    feathers::focus::FocusIndicator, input_focus::tab_navigation::TabIndex, prelude::*,
    ui_widgets::Activate,
};
use delta_slayers_ui::{
    CarbonButtonTone, CarbonDropTarget, CarbonItemDrag, CarbonItemDropped, CarbonReferenceTrigger,
    CarbonText, CarbonTheme, WindowSize, WindowSpec, action_button, item_grid, item_grid_cell,
    item_grid_tile, muted_text, panel, paper_doll, paper_doll_slot_with, resource_cell,
    resource_grid, section_header, section_header_with_tip, window_columns_scrolling,
    window_summary,
};

use crate::{
    gameplay::{
        character::CharacterKind,
        controls::ActionInput,
        inventory::{
            GearSlot, InventoryAction, InventoryModel, InventoryRequest, ItemPlace, ResourceKind,
        },
    },
    ui::{
        glossary::RESOURCES,
        inventory::{
            BagCell, DropCapacityText, DropCell, DropControl, DropMode, DropResourceAmount,
            DropResourceCell, GridContents, GrowingGrid, ITEM_GRID_COLUMNS, InventoryCapacityText,
            InventoryResourceAmountText, InventoryStatusText, ItemSource, OwnedItemAmount,
            OwnedItemArt, OwnedItemName, OwnedItemSlot, PLACEHOLDER_RESOURCES, PlacedItem,
            PlacedItemAmount, PlacedItemArt, PlacedItemName, bulk_amount, request_item_move,
            resource_icon, resource_reference, toggle_drop_mark,
        },
        items::ItemCard,
        paper_doll::{CharacterDoll, DOLL_SIDEBAR_WIDTH, doll_layout, gear_icon, gear_label},
        stack::UiLayer,
        strings::resource_key,
    },
};

use super::window::game_window;

pub(super) fn inventory_scene() -> impl Scene {
    let spec = WindowSpec::new("inventory.title", WindowSize::Large)
        .with_help("inventory.help_title", "inventory.help")
        .closable();
    bsn! {
        @game_window(12, UiLayer::Inventory, spec, bsn_list! {
            @window_summary(bsn_list! {
                Text("")
                CarbonText("inventory.capacity")
                TextFont { font_size: px(13) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                --
                Text("")
                InventoryCapacityText
                TextFont { font_size: px(20) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
                --
                Text("")
                InventoryStatusText
                TextFont { font_size: px(13) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
            })
            --
            @window_columns_scrolling(
                DOLL_SIDEBAR_WIDTH,
                bsn_list! { @character_panel() },
                bsn_list! { @resources_panel() -- @inventory_items() }
            )
        })
    }
}
fn character_panel() -> impl Scene {
    let dolls: Vec<_> = CharacterKind::ALL.into_iter().map(character_doll).collect();
    bsn! {
        @panel(percent(100))
        Children [
            @section_header("inventory.character")
            --
            {dolls}
        ]
    }
}

/// Inventory resource columns; the panel spans the window's main column.
const INVENTORY_RESOURCE_COLUMNS: u16 = 4;

/// One character's portrait with its gear slots (`doll_layout`). Every
/// character's doll is built; `sync_character_doll` shows the player's.
fn character_doll(kind: CharacterKind) -> impl Scene {
    let layout = doll_layout(kind);
    let slots: Vec<_> = layout
        .slots
        .into_iter()
        .map(|(slot, center)| gear_slot(slot, center, layout.slot_size))
        .collect();
    bsn! {
        @paper_doll(kind.art_path(), layout.canvas, layout.portrait, slots)
        CharacterDoll(kind)
    }
}

/// A gear slot over the portrait. It shows its equipped item as a draggable
/// tile and accepts items dropped on it; a taken slot swaps.
fn gear_slot(slot: GearSlot, center: Vec2, size: f32) -> impl Scene {
    let source = ItemSource::Gear(slot);
    bsn! {
        @paper_doll_slot_with(gear_label(slot), gear_icon(slot), center, size, bsn_list! {
            @placed_item_tile(source)
        })
        CarbonDropTarget
        TabIndex(0)
        FocusIndicator
        on(move |dropped: On<CarbonItemDropped>, tiles: Query<&PlacedItem>, model: Res<InventoryModel>, mut request: ResMut<InventoryRequest>| {
            request_item_move(ItemPlace::Gear(slot), &dropped, &tiles, &model, &mut request);
        })
    }
}

/// A draggable gear or "to drop" tile, filled and shown by `sync_placed_items`.
fn placed_item_tile(source: ItemSource) -> impl Scene {
    bsn! {
        @item_grid_tile(
            bsn! { PlacedItemArt(source) },
            bsn! { Text("") PlacedItemName(source) },
            bsn! { Text("") PlacedItemAmount(source) },
        )
        PlacedItem(source)
        ItemCard(source)
        @click_to_mark()
    }
}

/// In drop mode, a click on an item tile marks one item of its stack to drop
/// or, in the drop zone, puts one back; ten or a hundred with the bulk
/// modifiers held (`toggle_drop_mark`, `bulk_amount`).
fn click_to_mark() -> impl Scene {
    bsn! {
        on(|click: On<PointerClick>, input: ActionInput, mode: Res<DropMode>, tiles: Query<&PlacedItem>, model: Res<InventoryModel>, mut request: ResMut<InventoryRequest>| {
            if click.button == PointerButton::Primary {
                toggle_drop_mark(click.entity, bulk_amount(&input), &mode, &tiles, &model, &mut request);
            }
        })
    }
}

fn resources_panel() -> impl Scene {
    let mut cells: Vec<Box<dyn Scene>> = ResourceKind::ALL
        .into_iter()
        .map(|kind| -> Box<dyn Scene> {
            let entry = *resource_reference(kind);
            let trigger = Some(entry);
            Box::new(bsn! {
                @resource_cell(
                    resource_icon(kind),
                    resource_key(kind),
                    entry.highlight,
                    bsn! { Text("0") InventoryResourceAmountText(kind) },
                )
                CarbonReferenceTrigger(trigger)
                // In drop mode, a click marks some of the resource to drop.
                on(move |click: On<PointerClick>, input: ActionInput, mode: Res<DropMode>, mut request: ResMut<InventoryRequest>| {
                    if click.button == PointerButton::Primary && mode.open {
                        request.0.push(InventoryAction::MarkResource(kind, bulk_amount(&input)));
                    }
                })
            })
        })
        .collect();
    cells.extend(PLACEHOLDER_RESOURCES.map(|entry| -> Box<dyn Scene> {
        let trigger = Some(entry);
        Box::new(bsn! {
            @resource_cell(entry.icon, entry.title, entry.highlight, bsn! { Text("-") })
            CarbonReferenceTrigger(trigger)
        })
    }));
    bsn! {
        @panel(percent(100))
        Children [
            @section_header_with_tip("inventory.resources", RESOURCES)
            --
            @resource_grid(INVENTORY_RESOURCE_COLUMNS, cells)
        ]
    }
}

/// Carried items as a grid of cells, one item per cell (items do not
/// stack). The bag has no slot limit: `sync_item_grids` adds cells so the grid
/// fits the items (`bag_cells`); the inventory's right column scrolls as a
/// whole. `sync_owned_items` fills the tiles and hides those without an
/// item, so empty cells stay visible. Dropping an item anywhere on the grid
/// puts it in the bag. The drop zone above the bag appears while an item is
/// dragged; items dropped in it are marked to drop and listed there until
/// Drop is pressed.
fn inventory_items() -> impl Scene {
    bsn! {
        @panel(percent(100))
        Children [
            @drop_zone()
            --
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(10),
            }
            Children [
                @section_header("inventory.carried")
                --
                @action_button("inventory.drop_open", CarbonButtonTone::Secondary)
                Node { flex_shrink: 0.0 }
                DropControl::OpenButton
                on(|_activate: On<Activate>, mut mode: ResMut<DropMode>| {
                    mode.open = true;
                })
            ]
            --
            @item_grid(ITEM_GRID_COLUMNS, bsn_list! {})
            GrowingGrid::new(GridContents::Bag)
            CarbonDropTarget
            TabIndex(0)
            FocusIndicator
            on(|dropped: On<CarbonItemDropped>, tiles: Query<&PlacedItem>, model: Res<InventoryModel>, mut request: ResMut<InventoryRequest>| {
                request_item_move(ItemPlace::Carried, &dropped, &tiles, &model, &mut request);
            })
        ]
    }
}

/// Cell `slot` of the bag, showing carried stack `slot`. `sync_item_grids`
/// adds these as the bag fills.
pub(in crate::ui) fn bag_cell(slot: usize) -> impl Scene {
    bsn! {
        @item_grid_cell(bsn_list! {
            @item_grid_tile(
                bsn! { OwnedItemArt(slot) },
                bsn! { Text("") OwnedItemName(slot) },
                bsn! { Text("") OwnedItemAmount(slot) },
            )
            OwnedItemSlot(slot)
            PlacedItem(ItemSource::Carried(slot))
            ItemCard(ItemSource::Carried(slot))
            @click_to_mark()
        })
        BagCell(slot)
    }
}

/// Items on their way out, set apart from the bag: a danger-tinted box with
/// its own title, Cancel and Drop, and the marked stacks. "Drop items" opens
/// it; then clicking items marks their stacks (`toggle_drop_mark`), and items
/// can also be dragged in. It also shows while an item is dragged, so it can
/// be dropped there. `sync_drop_controls` shows its parts.
fn drop_zone() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            flex_direction: FlexDirection::Column,
        }
        DropControl::Zone
        template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().danger_background)))
        template(|ctx| Ok(BorderColor::all(ctx.resource::<CarbonTheme>().danger)))
        Children [
            // The drop target fills the box; Carbon colours its own
            // (otherwise transparent) border while an item is over it.
            Node {
                width: percent(100),
                padding: UiRect::all(px(8)),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(7)),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
            }
            CarbonDropTarget
            on(|dropped: On<CarbonItemDropped>, tiles: Query<&PlacedItem>, model: Res<InventoryModel>, mut request: ResMut<InventoryRequest>, mut mode: ResMut<DropMode>| {
                request_item_move(ItemPlace::ToDrop, &dropped, &tiles, &model, &mut request);
                mode.open = true;
            })
            Children [
                Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(8),
                }
                Children [
                    Text("inventory.to_drop")
                    CarbonText("inventory.to_drop")
                    TextFont { font_size: px(15) }
                    template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().danger)))
                    --
                    Text("")
                    DropCapacityText
                    Node { flex_grow: 1.0 }
                    TextFont { font_size: px(13) }
                    template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                    --
                    @action_button("inventory.drop_cancel", CarbonButtonTone::Secondary)
                    Node { flex_shrink: 0.0 }
                    on(|_activate: On<Activate>, drag: Res<CarbonItemDrag>, mut request: ResMut<InventoryRequest>, mut mode: ResMut<DropMode>| {
                        if !drag.is_active() {
                            request.0.push(InventoryAction::KeepMarked);
                            mode.open = false;
                        }
                    })
                    --
                    @drop_button()
                ]
                --
                @muted_text("inventory.drop_empty", 13.0)
                DropControl::EmptyHint
                --
                @drop_panel()
            ]
        ]
    }
}

/// Drops the marked stacks and closes the drop zone. Items dragged onto it
/// land in the zone around it.
fn drop_button() -> impl Scene {
    bsn! {
        @action_button("inventory.drop", CarbonButtonTone::Danger)
        Node { flex_shrink: 0.0 }
        // A keyboard-held item activates the button to be dropped on the
        // zone; Carbon handles that, so only a plain press drops the marked
        // items.
        on(|_activate: On<Activate>, drag: Res<CarbonItemDrag>, mut request: ResMut<InventoryRequest>, mut mode: ResMut<DropMode>| {
            if !drag.is_active() {
                request.0.push(InventoryAction::DropMarked);
                mode.open = false;
            }
        })
    }
}

/// Stacks marked to drop, one cell each, and how to take one back; shown
/// while any are marked. The grid grows with them (`sync_item_grids`) and is
/// focusable so a keyboard-held item can be put down in the zone.
fn drop_panel() -> impl Scene {
    let marked_resources: Vec<_> = ResourceKind::ALL.into_iter().map(marked_resource).collect();
    bsn! {
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
        }
        DropControl::Marked
        Children [
            @muted_text("inventory.drop_hint", 13.0)
            --
            @resource_grid(INVENTORY_RESOURCE_COLUMNS, marked_resources)
            --
            // Shown and hidden through this wrapper: showing a node sets
            // `Display::Flex`, which would turn the grid into a flex row.
            Node { width: percent(100), flex_direction: FlexDirection::Column }
            DropControl::MarkedItems
            Children [
                @item_grid(ITEM_GRID_COLUMNS, bsn_list! {})
                GrowingGrid::new(GridContents::ToDrop)
                TabIndex(0)
                FocusIndicator
            ]
        ]
    }
}

/// A resource marked to drop and how much; in drop mode a click takes some
/// back (one, or ten or a hundred with the bulk modifiers).
fn marked_resource(kind: ResourceKind) -> Box<dyn Scene> {
    let entry = *resource_reference(kind);
    Box::new(bsn! {
        @resource_cell(
            resource_icon(kind),
            resource_key(kind),
            entry.highlight,
            bsn! { Text("") DropResourceAmount(kind) },
        )
        DropResourceCell(kind)
        on(move |click: On<PointerClick>, input: ActionInput, mode: Res<DropMode>, mut request: ResMut<InventoryRequest>| {
            if click.button == PointerButton::Primary && mode.open {
                request.0.push(InventoryAction::UnmarkResource(kind, bulk_amount(&input)));
            }
        })
    })
}

/// Cell `slot` of the "to drop" grid, showing marked stack `slot`.
/// `sync_item_grids` adds these as stacks are marked.
pub(in crate::ui) fn drop_cell(slot: usize) -> impl Scene {
    bsn! {
        @item_grid_cell(bsn_list! { @placed_item_tile(ItemSource::ToDrop(slot)) })
        DropCell(slot)
    }
}
