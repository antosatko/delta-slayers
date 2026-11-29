use bevy::{prelude::*, ui_widgets::Activate};
use delta_slayers_ui::{
    CarbonButtonTone, CarbonIcon, CarbonTheme, action_button, item_art_card, muted_text, panel,
    section_header,
};

use crate::{
    gameplay::{
        inventory::{ItemKind, ResourceKind},
        shop::{BUY_OFFERS, SELL_OFFERS, ShopAction, ShopGood, ShopRequest},
        zones::ZoneKind,
    },
    ui::{
        components::PanelRoot,
        inventory::{InventoryCapacityText, item_art_path},
        shop::{ShopBalanceText, ShopBuyDetailText, ShopSellDetailText, ShopStatusText},
        stack::UiLayer,
    },
};

use super::window::{WindowHeader, overlay_window, tile_grid, window_columns, window_summary};

/// Merchant window shown while `UiLayer::Panel(ZoneKind::Shop)` is active.
/// Its layout mirrors the inventory window: summary strip, resources in the
/// sidebar, and item artwork tiles in the main column.
pub(in crate::ui) fn shop_panel() -> impl Scene {
    let header = WindowHeader {
        title: "Shop",
        help_title: "Merchant",
        help_description: "Prices are in gold. Each button buys or sells one unit. Purchases may take you over capacity; sell or leave goods to recover.",
        close_key: "ESC",
        close_label: "Leave the shop",
    };
    bsn! {
        @overlay_window(10, UiLayer::Panel(ZoneKind::Shop), header, bsn_list! {
            @window_summary(bsn_list! {
                Text("Balance")
                TextFont { font_size: px(13) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                --
                Text("0 gold")
                ShopBalanceText
                TextFont { font_size: px(20) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
                --
                Text("")
                ShopStatusText
                TextFont { font_size: px(12) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                --
                Text("")
                InventoryCapacityText
                TextFont { font_size: px(12) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().quiet)))
            })
            --
            @window_columns(
                bsn_list! { @resources_panel() },
                bsn_list! { @merchant_items_panel() -- @carried_items_panel() }
            )
        })
        PanelRoot(ZoneKind::Shop)
    }
}

fn resources_panel() -> impl Scene {
    let rows: Vec<_> = ResourceKind::ALL
        .into_iter()
        .filter_map(resource_row)
        .collect();
    bsn! {
        @panel(percent(100))
        Children [
            @section_header(CarbonIcon::Coin, "Resources")
            --
            {rows}
            --
            @muted_text("Resources trade one unit at a time.", 11.0)
        ]
    }
}

/// A resource with both a buy and a sell offer, shown as two trade lines.
fn resource_row(kind: ResourceKind) -> Option<impl Scene> {
    let good = ShopGood::Resource(kind);
    let buy = BUY_OFFERS.iter().position(|offer| offer.good == good)?;
    let sell = SELL_OFFERS.iter().position(|offer| offer.good == good)?;
    let name = kind.name();
    Some(bsn! {
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
        }
        Children [
            Text(name)
            TextFont { font_size: px(13) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
            --
            @trade_line(
                bsn! { Text("") ShopBuyDetailText(buy) },
                buy_button(buy)
            )
            --
            @trade_line(
                bsn! { Text("") ShopSellDetailText(sell) },
                sell_button(sell)
            )
        ]
    })
}

fn trade_line(detail: impl Scene, button: impl Scene) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            column_gap: px(8),
            row_gap: px(4),
        }
        Children [
            @{detail}
            Node { min_width: px(0), flex_shrink: 1.0 }
            TextFont { font_size: px(11) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
            --
            @{button}
        ]
    }
}

fn merchant_items_panel() -> impl Scene {
    let tiles: Vec<_> = BUY_OFFERS
        .iter()
        .enumerate()
        .filter_map(|(index, offer)| match offer.good {
            ShopGood::Item(kind) => Some(item_card(
                kind,
                bsn! { Text("") ShopBuyDetailText(index) },
                buy_button(index),
            )),
            ShopGood::Resource(_) => None,
        })
        .collect();
    bsn! {
        @panel(percent(100))
        Children [
            @section_header(CarbonIcon::Trade, "Merchant stock")
            --
            @tile_grid(tiles)
        ]
    }
}

fn carried_items_panel() -> impl Scene {
    let tiles: Vec<_> = SELL_OFFERS
        .iter()
        .enumerate()
        .filter_map(|(index, offer)| match offer.good {
            ShopGood::Item(kind) => Some(item_card(
                kind,
                bsn! { Text("") ShopSellDetailText(index) },
                sell_button(index),
            )),
            ShopGood::Resource(_) => None,
        })
        .collect();
    bsn! {
        @panel(percent(100))
        Children [
            @section_header(CarbonIcon::Inventory, "Your items")
            --
            @tile_grid(tiles)
        ]
    }
}

/// Inventory-style art tile with its trade button underneath.
fn item_card(kind: ItemKind, caption: impl Scene, button: impl Scene) -> impl Scene {
    let art = item_art_path(kind);
    let name = kind.name();
    bsn! {
        Node {
            width: px(112),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            row_gap: px(6),
        }
        Children [
            @item_art_card(art, name, caption)
            --
            @{button}
        ]
    }
}

fn buy_button(index: usize) -> impl Scene {
    bsn! {
        @action_button("Buy", CarbonIcon::Add, CarbonButtonTone::Primary)
        on(move |_activate: On<Activate>, mut request: ResMut<ShopRequest>| {
            request.0 = Some(ShopAction::Buy(index));
        })
    }
}

fn sell_button(index: usize) -> impl Scene {
    bsn! {
        @action_button("Sell", CarbonIcon::Coin, CarbonButtonTone::Secondary)
        on(move |_activate: On<Activate>, mut request: ResMut<ShopRequest>| {
            request.0 = Some(ShopAction::Sell(index));
        })
    }
}
