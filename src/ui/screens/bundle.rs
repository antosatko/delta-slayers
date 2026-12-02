//! BSN scene for the bundle window: goods on the ground and Take buttons.

use bevy::{prelude::*, ui_widgets::Activate};
use delta_slayers_ui::{
    CarbonButtonTone, CarbonReferenceTrigger, CarbonTheme, WindowSize, WindowSpec, action_button,
    eyebrow_text, item_art_card, panel, resource_grid, resource_trade_cell, tile_grid,
    tile_with_actions, window_actions, window_single_column, window_summary,
};

use crate::{
    gameplay::{
        bundles::{BundleAction, BundleRequest},
        controls::ActionInput,
        inventory::{ItemKind, ResourceKind},
        shop::ShopGood,
    },
    ui::{
        bundle::{BundleAmount, BundleEntry, BundleText},
        inventory::{bulk_amount, item_art_path, resource_icon, resource_reference},
        items::item_reference,
        stack::UiLayer,
        strings::{item_key, resource_key},
    },
};

use super::window::game_window;

/// The bundle window, open while `UiLayer::Bundle` is: what the bundle next
/// to the player holds, each good with a Take button (one, or ten or a
/// hundred with the bulk modifiers), and Take all. `sync_bundle_view` fills
/// it and hides goods the bundle does not hold.
pub(in crate::ui) fn bundle_panel() -> impl Scene {
    let spec = WindowSpec::new("bundle.title", WindowSize::Medium)
        .with_help("bundle.help_title", "bundle.help")
        .closable();
    let resources: Vec<_> = ResourceKind::ALL.into_iter().map(resource_entry).collect();
    let items: Vec<_> = ItemKind::ALL.into_iter().map(item_entry).collect();
    bsn! {
        @game_window(14, UiLayer::Bundle, spec, bsn_list! {
            @window_summary(bsn_list! {
                Text("")
                BundleText::Weight
                TextFont { font_size: px(16) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
                --
                Text("")
                BundleText::Fit
                TextFont { font_size: px(13) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
            })
            --
            @window_single_column(bsn_list! {
                @panel(percent(100))
                Children [
                    @eyebrow_text("bundle.resources")
                    --
                    @resource_grid(2, resources)
                    --
                    @eyebrow_text("bundle.items")
                    --
                    @tile_grid(items)
                    --
                    @window_actions(bsn_list! {
                        @action_button("bundle.take_all", CarbonButtonTone::Primary)
                        on(|_activate: On<Activate>, mut request: ResMut<BundleRequest>| {
                            request.0.push(BundleAction::TakeAll);
                        })
                    })
                ]
            })
        })
    }
}

/// A Take button for `good`: takes one, or ten or a hundred with the bulk
/// modifiers held.
fn take_button(good: ShopGood) -> impl Scene {
    bsn! {
        @action_button("bundle.take", CarbonButtonTone::Secondary)
        on(move |_activate: On<Activate>, input: ActionInput, mut request: ResMut<BundleRequest>| {
            request.0.push(BundleAction::Take(good, bulk_amount(&input)));
        })
    }
}

fn resource_entry(kind: ResourceKind) -> Box<dyn Scene> {
    let entry = *resource_reference(kind);
    let good = ShopGood::Resource(kind);
    Box::new(bsn! {
        @resource_trade_cell(
            resource_icon(kind),
            resource_key(kind),
            entry.highlight,
            Some(entry),
            bsn! { Text("") BundleAmount(good) },
            bsn_list! { @take_button(good) },
        )
        BundleEntry(good)
    })
}

fn item_entry(kind: ItemKind) -> Box<dyn Scene> {
    let good = ShopGood::Item(kind);
    let card = Some(item_reference(kind));
    Box::new(bsn! {
        @tile_with_actions(
            bsn! {
                @item_art_card(item_art_path(kind), item_key(kind), bsn! { Text("") BundleAmount(good) })
                CarbonReferenceTrigger(card)
            },
            bsn_list! { @take_button(good) },
        )
        BundleEntry(good)
    })
}
