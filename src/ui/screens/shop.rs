use bevy::{prelude::*, ui_widgets::Activate};
use delta_slayers_ui::{
    CarbonButtonTone, CarbonReferenceTrigger, CarbonRichText, CarbonTextTone, CarbonTheme,
    WindowSize, WindowSpec, action_button, eyebrow_text, item_art_card, item_art_slot, muted_text,
    panel, resource_grid, resource_trade_cell, rich_text, section_header, tile_grid,
    tile_with_actions, window_split, window_summary,
};

use crate::{
    gameplay::{
        inventory::{InventoryModel, ItemKind, ResourceKind},
        shop::{BUY_OFFERS, SELL_OFFERS, ShopAction, ShopGood, ShopRequest},
        zones::ZoneKind,
    },
    ui::{
        inventory::{
            InventoryCapacityText, OWNED_ITEM_SLOTS, OwnedItemArt, OwnedItemName, OwnedItemSlot,
            OwnedItemsEmptyText, OwnedItemsOverflowText, item_art_path, resource_icon,
            resource_reference,
        },
        shop::{
            SHOP_DETAIL_SLOTS, ShopBalanceText, ShopBuyDetailText, ShopSellDetailText,
            ShopSellItemText,
        },
        stack::UiLayer,
    },
};

use super::window::game_window;

/// Merchant window shown while `UiLayer::Panel(ZoneKind::Shop)` is active.
/// Like the inventory it has a summary strip, then merchant stock and the
/// player's goods side by side. In each, resources are compact one-line cells
/// in a two-column grid and items are artwork tiles with their trade button
/// below. "Your goods" lists only carried items, one tile per instance.
/// Prices show the coin icon; hovering it or a resource cell explains it.
pub(in crate::ui) fn shop_panel() -> impl Scene {
    let spec = WindowSpec::new("Shop", WindowSize::Large)
        .with_help(
            "Merchant",
            "Each button buys or sells one unit at the price shown. Purchases may take you over capacity; sell or leave goods to recover. Hover a coin or resource to see what it is and how to get it.",
        )
        .closable();
    bsn! {
        @game_window(10, UiLayer::Panel(ZoneKind::Shop), spec, bsn_list! {
            @window_summary(bsn_list! {
                Text("Balance")
                TextFont { font_size: px(13) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                --
                @rich_text(2, 20.0, CarbonTextTone::Ink, CarbonRichText::default())
                ShopBalanceText
                --
                Text("")
                InventoryCapacityText
                TextFont { font_size: px(12) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().quiet)))
            })
            --
            @window_split(bsn_list! { @merchant_stock_panel() }, bsn_list! { @your_goods_panel() })
        })
    }
}

fn merchant_stock_panel() -> impl Scene {
    let mut resources = Vec::new();
    let mut items = Vec::new();
    for (index, offer) in BUY_OFFERS.iter().enumerate() {
        let caption = bsn! { @price_caption() ShopBuyDetailText(index) };
        let buy = bsn! {
            @action_button("Buy", CarbonButtonTone::Primary)
            on(move |_activate: On<Activate>, mut request: ResMut<ShopRequest>| {
                request.0 = Some(ShopAction::Buy(index));
            })
        };
        match offer.good {
            ShopGood::Resource(kind) => resources.push(resource_offer(kind, caption, buy)),
            ShopGood::Item(kind) => items.push(item_offer(kind, caption, buy)),
        }
    }
    goods_panel("Merchant stock", resources, bsn! { @tile_grid(items) })
}

/// The player's side: resources the merchant buys, then one tile per carried
/// item instance (items do not stack), each sold individually.
fn your_goods_panel() -> impl Scene {
    let resources: Vec<_> = SELL_OFFERS
        .iter()
        .enumerate()
        .filter_map(|(index, offer)| match offer.good {
            ShopGood::Resource(kind) => Some(resource_offer(
                kind,
                bsn! { @price_caption() ShopSellDetailText(index) },
                bsn! {
                    @action_button("Sell", CarbonButtonTone::Secondary)
                    on(move |_activate: On<Activate>, mut request: ResMut<ShopRequest>| {
                        request.0 = Some(ShopAction::Sell(index));
                    })
                },
            )),
            ShopGood::Item(_) => None,
        })
        .collect();
    let items: Vec<_> = (0..OWNED_ITEM_SLOTS).map(owned_item_offer).collect();
    goods_panel(
        "Your goods",
        resources,
        bsn! {
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
            }
            Children [
                @tile_grid(items)
                --
                @muted_text("You are not carrying any items to sell.", 11.0)
                OwnedItemsEmptyText
                --
                @muted_text("", 11.0)
                OwnedItemsOverflowText
            ]
        },
    )
}

/// Tile for carried item `slot`, filled and shown by `sync_owned_items`. Its
/// Sell button sells exactly that item instance.
fn owned_item_offer(slot: usize) -> impl Scene {
    bsn! {
        @tile_with_actions(
            item_art_slot(
                bsn! { OwnedItemArt(slot) },
                bsn! { Text("") OwnedItemName(slot) },
                bsn! { @price_caption() ShopSellItemText(slot) },
            ),
            bsn_list! {
                @action_button("Sell", CarbonButtonTone::Secondary)
                on(move |_activate: On<Activate>, inventory: Res<InventoryModel>, mut request: ResMut<ShopRequest>| {
                    if let Some(item) = inventory.items().get(slot) {
                        request.0 = Some(ShopAction::SellItem(item.id));
                    }
                })
            },
        )
        OwnedItemSlot(slot)
    }
}

/// Resource columns in each half-width trade panel; two keep each compact
/// cell (icon, name over price, button) on one line.
const SHOP_RESOURCE_COLUMNS: u16 = 2;

/// A trade panel: a grid of compact resource cells above the items.
fn goods_panel(
    title: &'static str,
    resources: Vec<Box<dyn Scene>>,
    items: impl Scene,
) -> impl Scene {
    bsn! {
        @panel(percent(100))
        Children [
            @section_header(title)
            --
            @eyebrow_text("RESOURCES")
            --
            @resource_grid(SHOP_RESOURCE_COLUMNS, resources)
            --
            @eyebrow_text("ITEMS")
            --
            @{items}
        ]
    }
}

/// Price and stock line, filled by `sync_shop_view_model`.
fn price_caption() -> impl Scene {
    rich_text(
        SHOP_DETAIL_SLOTS,
        11.0,
        CarbonTextTone::Muted,
        CarbonRichText::default(),
    )
}

/// A resource offer as a compact one-line cell: icon, name over price, and the
/// trade button. Hovering the cell explains the resource.
fn resource_offer(kind: ResourceKind, caption: impl Scene, action: impl Scene) -> Box<dyn Scene> {
    let entry = *resource_reference(kind);
    let trigger = Some(entry);
    Box::new(bsn! {
        @resource_trade_cell(resource_icon(kind), kind.name(), entry.highlight, caption, bsn_list! { @{action} })
        CarbonReferenceTrigger(trigger)
    })
}

/// An item offer as an artwork tile with its trade button underneath.
fn item_offer(kind: ItemKind, caption: impl Scene, action: impl Scene) -> Box<dyn Scene> {
    Box::new(tile_with_actions(
        item_art_card(item_art_path(kind), kind.name(), caption),
        bsn_list! { @{action} },
    ))
}
