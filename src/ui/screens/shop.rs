use bevy::{prelude::*, ui_widgets::Activate};
use delta_slayers_ui::{
    CarbonButtonTone, CarbonTheme, WindowSize, WindowSpec, action_button, item_art_card,
    item_icon_card, panel, section_header, tile_grid, tile_with_actions, window_split,
    window_summary,
};

use crate::{
    gameplay::{
        shop::{BUY_OFFERS, SELL_OFFERS, ShopAction, ShopGood, ShopRequest},
        zones::ZoneKind,
    },
    ui::{
        inventory::{InventoryCapacityText, item_art_path, resource_icon},
        shop::{ShopBalanceText, ShopBuyDetailText, ShopSellDetailText},
        stack::UiLayer,
    },
};

use super::window::game_window;

/// Merchant window shown while `UiLayer::Panel(ZoneKind::Shop)` is active.
/// Like the inventory it has a summary strip and tile grids: merchant stock and
/// the player's goods side by side. Resources are icon tiles and items are
/// artwork tiles, each with its trade button below.
pub(in crate::ui) fn shop_panel() -> impl Scene {
    let spec = WindowSpec::new("Shop", WindowSize::Large)
        .with_help(
            "Merchant",
            "Prices are in gold. Each button buys or sells one unit. Purchases may take you over capacity; sell or leave goods to recover.",
        )
        .closable(Some(("ESC", "Leave the shop")));
    bsn! {
        @game_window(10, UiLayer::Panel(ZoneKind::Shop), spec, bsn_list! {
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
    let tiles: Vec<_> = BUY_OFFERS
        .iter()
        .enumerate()
        .map(|(index, offer)| {
            tile_with_actions(
                good_tile(offer.good, bsn! { Text("") ShopBuyDetailText(index) }),
                bsn! {
                    @action_button("Buy", CarbonButtonTone::Primary)
                    on(move |_activate: On<Activate>, mut request: ResMut<ShopRequest>| {
                        request.0 = Some(ShopAction::Buy(index));
                    })
                },
            )
        })
        .collect();
    bsn! {
        @panel(percent(100))
        Children [
            @section_header("Merchant stock")
            --
            @tile_grid(tiles)
        ]
    }
}

fn your_goods_panel() -> impl Scene {
    let tiles: Vec<_> = SELL_OFFERS
        .iter()
        .enumerate()
        .map(|(index, offer)| {
            tile_with_actions(
                good_tile(offer.good, bsn! { Text("") ShopSellDetailText(index) }),
                bsn! {
                    @action_button("Sell", CarbonButtonTone::Secondary)
                    on(move |_activate: On<Activate>, mut request: ResMut<ShopRequest>| {
                        request.0 = Some(ShopAction::Sell(index));
                    })
                },
            )
        })
        .collect();
    bsn! {
        @panel(percent(100))
        Children [
            @section_header("Your goods")
            --
            @tile_grid(tiles)
        ]
    }
}

/// Resources use their icon as the tile background; items use their artwork.
fn good_tile(good: ShopGood, caption: impl Scene) -> Box<dyn Scene> {
    match good {
        ShopGood::Resource(kind) => {
            Box::new(item_icon_card(resource_icon(kind), kind.name(), caption))
        }
        ShopGood::Item(kind) => Box::new(item_art_card(item_art_path(kind), kind.name(), caption)),
    }
}
