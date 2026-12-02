//! BSN scene for the shop window: merchant stock, your goods, and trade buttons.

use bevy::{
    feathers::controls::{ButtonVariant, FeathersButton},
    prelude::*,
    ui_widgets::Activate,
};
use delta_slayers_ui::{
    CarbonReferenceTrigger, CarbonRichText, CarbonText, CarbonTextTone, CarbonTheme, WindowSize,
    WindowSpec, eyebrow_text, item_art_card, item_art_slot, muted_text, panel, resource_grid,
    resource_trade_cell, rich_text, section_header, tile_grid, tile_with_actions, window_split,
    window_summary,
};

use crate::{
    gameplay::controls::ActionInput,
    gameplay::{
        inventory::{InventoryModel, ItemKind, ResourceKind},
        shop::{BUY_OFFERS, SELL_OFFERS, ShopAction, ShopGood, ShopRequest},
        zones::ZoneKind,
    },
    ui::{
        inventory::{
            GridContents, GrowingGrid, InventoryCapacityText, ItemSource, OwnedItemAmount,
            OwnedItemArt, OwnedItemName, OwnedItemSlot, OwnedItemsEmptyText, bulk_amount,
            item_art_path, resource_icon, resource_reference,
        },
        items::{ItemCard, item_reference},
        shop::{SHOP_BUTTON_SLOTS, SHOP_DETAIL_SLOTS, ShopLabel},
        stack::UiLayer,
        strings::{item_key, resource_key},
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
    let spec = WindowSpec::new("shop.title", WindowSize::Large)
        .with_help("shop.help_title", "shop.help")
        .closable();
    bsn! {
        @game_window(10, UiLayer::Panel(ZoneKind::Shop), spec, bsn_list! {
            @window_summary(bsn_list! {
                Text("")
                CarbonText("shop.balance")
                TextFont { font_size: px(13) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                --
                @rich_text(2, 20.0, CarbonTextTone::Ink, CarbonRichText::default())
                ShopLabel::Balance
                --
                Text("")
                InventoryCapacityText
                TextFont { font_size: px(13) }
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
        let caption = bsn! { @price_caption() ShopLabel::BuyDetail(index) };
        let buy = bsn! {
            @trade_button(ShopLabel::BuyButton(index))
            on(move |_activate: On<Activate>, input: ActionInput, mut request: ResMut<ShopRequest>| {
                request.0 = Some((ShopAction::Buy(index), bulk_amount(&input)));
            })
        };
        match offer.good {
            ShopGood::Resource(kind) => resources.push(resource_offer(kind, caption, buy)),
            ShopGood::Item(kind) => items.push(item_offer(kind, caption, buy)),
        }
    }
    goods_panel("shop.stock", resources, bsn! { @tile_grid(items) })
}

/// The player's side: resources the merchant buys, then one tile per carried
/// item stack, showing its amount; Sell sells one item from the stack.
fn your_goods_panel() -> impl Scene {
    let resources: Vec<_> = SELL_OFFERS
        .iter()
        .enumerate()
        .filter_map(|(index, offer)| match offer.good {
            ShopGood::Resource(kind) => Some(resource_offer(
                kind,
                bsn! { @price_caption() ShopLabel::SellDetail(index) },
                bsn! {
                    @trade_button(ShopLabel::SellButton(index))
                    on(move |_activate: On<Activate>, input: ActionInput, mut request: ResMut<ShopRequest>| {
                        request.0 = Some((ShopAction::Sell(index), bulk_amount(&input)));
                    })
                },
            )),
            ShopGood::Item(_) => None,
        })
        .collect();
    goods_panel(
        "shop.goods",
        resources,
        bsn! {
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
            }
            Children [
                // One tile per carried stack; `sync_item_grids` adds tiles as
                // the player carries more kinds of item.
                @tile_grid(bsn_list! {})
                GrowingGrid::new(GridContents::ShopGoods)
                --
                @muted_text("shop.no_goods", 13.0)
                OwnedItemsEmptyText
            ]
        },
    )
}

/// Tile for carried stack `slot`, filled and shown by `sync_owned_items`. Its
/// Sell button sells one item from that stack.
pub(in crate::ui) fn owned_item_offer(slot: usize) -> impl Scene {
    bsn! {
        @tile_with_actions(
            item_art_slot(
                // Hovering the artwork or name shows the item's card; the
                // Sell button below does not.
                bsn! { OwnedItemArt(slot) ItemCard(ItemSource::Carried(slot)) },
                bsn! { Text("") OwnedItemName(slot) },
                bsn! { Text("") OwnedItemAmount(slot) },
            ),
            bsn_list! {
                @trade_button(ShopLabel::SellItemButton(slot))
                on(move |_activate: On<Activate>, input: ActionInput, inventory: Res<InventoryModel>, mut request: ResMut<ShopRequest>| {
                    if let Some(item) = inventory.items().get(slot) {
                        request.0 = Some((ShopAction::SellItem(item.id), bulk_amount(&input)));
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
            @eyebrow_text("shop.resources")
            --
            @resource_grid(SHOP_RESOURCE_COLUMNS, resources)
            --
            @eyebrow_text("shop.items")
            --
            @{items}
        ]
    }
}

/// A trade button labelled with the gold that changes hands, signed and
/// coloured by direction ("− 12" to buy, "+5" to sell); filled by
/// `sync_shop_view_model` through `label`.
fn trade_button(label: ShopLabel) -> impl Scene {
    bsn! {
        @FeathersButton {
            @variant: ButtonVariant::Normal,
            @caption: bsn_list! {
                @rich_text(SHOP_BUTTON_SLOTS, 13.0, CarbonTextTone::Ink, CarbonRichText::default())
                label
            }
        }
    }
}

/// Stock or amount owned and the capacity change; filled by
/// `sync_shop_view_model`.
fn price_caption() -> impl Scene {
    rich_text(
        SHOP_DETAIL_SLOTS,
        11.0,
        CarbonTextTone::Muted,
        CarbonRichText::default(),
    )
}

/// A resource offer as a compact one-line cell: icon, name over its caption,
/// and the trade button. Hovering the icon or name explains the resource.
fn resource_offer(kind: ResourceKind, caption: impl Scene, action: impl Scene) -> Box<dyn Scene> {
    let entry = *resource_reference(kind);
    Box::new(bsn! {
        @resource_trade_cell(
            resource_icon(kind),
            resource_key(kind),
            entry.highlight,
            Some(entry),
            caption,
            bsn_list! { @{action} }
        )
    })
}

/// An item offer as an artwork tile with its trade button underneath.
fn item_offer(kind: ItemKind, caption: impl Scene, action: impl Scene) -> Box<dyn Scene> {
    let card = Some(item_reference(kind));
    Box::new(tile_with_actions(
        bsn! {
            @item_art_card(item_art_path(kind), item_key(kind), caption)
            CarbonReferenceTrigger(card)
        },
        bsn_list! { @{action} },
    ))
}
