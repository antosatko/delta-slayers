//! The fast travel window. `ui/fast_travel.rs` fills it.

use bevy::{prelude::*, ui_widgets::Activate};
use delta_slayers_ui::{
    CarbonButtonTone, CarbonTheme, WindowSize, WindowSpec, action_button, muted_text,
};

use crate::{
    gameplay::zones::{FastTravelRequest, ZoneKind},
    ui::{
        components::FastTravelButton,
        fast_travel::{DESTINATIONS, FastTravelBlockedText, FastTravelEmptyText},
        stack::{UiLayer, UiStack},
    },
};

use super::window::game_window;

pub(in crate::ui) fn fast_travel_panel() -> impl Scene {
    let spec = WindowSpec::new("travel.title", WindowSize::Compact)
        .with_help("travel.title", "travel.help")
        .closable();
    let buttons: Vec<_> = DESTINATIONS.into_iter().map(destination_button).collect();
    bsn! {
        @game_window(16, UiLayer::FastTravel, spec, bsn_list! {
            Text("")
            FastTravelBlockedText
            Node { display: Display::None }
            TextFont { font_size: px(13) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().warning)))
            --
            @muted_text("travel.none", 13.0)
            FastTravelEmptyText
            --
            Node { width: percent(100), flex_direction: FlexDirection::Column, row_gap: px(8) }
            Children [ {buttons} ]
        })
    }
}

/// A destination's button; travelling closes the window.
fn destination_button(kind: ZoneKind) -> impl Scene {
    let label = match kind {
        ZoneKind::Shop => "travel.shop",
        ZoneKind::Guild => "travel.guild",
    };
    bsn! {
        @action_button(label, CarbonButtonTone::Secondary)
        FastTravelButton(kind)
        Node { display: Display::None }
        on(move |_activate: On<Activate>, mut request: ResMut<FastTravelRequest>, mut ui: ResMut<UiStack>| {
            request.0 = Some(kind);
            ui.remove(UiLayer::FastTravel);
        })
    }
}
