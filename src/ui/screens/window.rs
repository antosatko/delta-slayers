//! Shared shells for in-game overlays, so every menu uses the same backdrop,
//! frame, header, and close affordance.
//!
//! - `overlay_window`: full-size screens such as Inventory, Shop, and Guild.
//! - `overlay_dialog`: compact centred dialogs such as the game menu.
//!
//! Callers attach their root marker to the returned scene, for example
//! `@overlay_window(...) InventoryRoot`; projection systems drive Visibility.

use bevy::{prelude::*, ui::RelativeCursorPosition, ui_widgets::Activate};
use delta_slayers_ui::{
    CarbonButtonTone, CarbonIcon, CarbonTheme, action_button, key_hint, page_header, panel,
};

use crate::{
    app::state::AppState,
    ui::stack::{UiLayer, UiStack},
};

/// Full-screen dimmed backdrop that centres its content and blocks gameplay
/// pointer input while visible.
pub(in crate::ui) fn overlay_backdrop(z_index: i32) -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            top: px(0),
            left: px(0),
            width: percent(100),
            height: percent(100),
            min_width: px(0),
            min_height: px(0),
            padding: UiRect::all(px(20)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().overlay)))
        bevy::ui::GlobalZIndex(z_index)
        RelativeCursorPosition
        Visibility::Hidden
        DespawnOnExit::<AppState>(AppState::InGame)
    }
}

/// Static text shown in a window's header and help card.
#[derive(Clone, Copy)]
pub(in crate::ui) struct WindowHeader {
    pub(in crate::ui) title: &'static str,
    pub(in crate::ui) help_title: &'static str,
    pub(in crate::ui) help_description: &'static str,
    pub(in crate::ui) close_key: &'static str,
    pub(in crate::ui) close_label: &'static str,
}

/// Large screen window. The Close button removes `layer` from the UiStack.
pub(in crate::ui) fn overlay_window(
    z_index: i32,
    layer: UiLayer,
    header: WindowHeader,
    contents: impl SceneList,
) -> impl Scene {
    bsn! {
        @overlay_backdrop(z_index)
        Children [
            Node {
                width: percent(100),
                height: percent(100),
                max_width: px(1160),
                max_height: px(780),
                min_width: px(0),
                min_height: px(0),
                overflow: Overflow::clip(),
                padding: UiRect::all(px(14)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: px(14),
                border_radius: BorderRadius::all(px(9)),
            }
            template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel)))
            Children [
                @page_header(header.title, header.help_title, header.help_description)
                --
                Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: px(12),
                    row_gap: px(8),
                }
                Children [
                    @key_hint(header.close_key, header.close_label)
                    --
                    @action_button("Close", CarbonIcon::Close, CarbonButtonTone::Secondary)
                    on(move |_activate: On<Activate>, mut ui: ResMut<UiStack>| {
                        ui.remove(layer);
                    })
                ]
                --
                {contents}
            ]
        ]
    }
}

/// Highlighted summary strip shown directly below a window's header, such as
/// inventory capacity or the shop balance.
pub(in crate::ui) fn window_summary(contents: impl SceneList) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            padding: UiRect::all(px(12)),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            border_radius: BorderRadius::all(px(7)),
        }
        template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel_alt)))
        Children [
            {contents}
        ]
    }
}

/// Scrollable two-column window body: a narrow sidebar and a flexible main
/// column. The columns wrap into a single stack on narrow windows.
pub(in crate::ui) fn window_columns(sidebar: impl SceneList, main: impl SceneList) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            flex_grow: 1.0,
            min_width: px(0),
            min_height: px(0),
            overflow: Overflow::scroll(),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Start,
            column_gap: px(14),
            row_gap: px(14),
        }
        Children [
            Node {
                width: px(260),
                flex_basis: px(240),
                min_width: px(190),
                flex_shrink: 1.0,
                flex_direction: FlexDirection::Column,
                row_gap: px(12),
            }
            Children [
                {sidebar}
            ]
            --
            Node {
                flex_grow: 1.0,
                flex_basis: px(420),
                min_width: px(240),
                flex_shrink: 1.0,
                flex_direction: FlexDirection::Column,
                row_gap: px(12),
            }
            Children [
                {main}
            ]
        ]
    }
}

/// Wrapping grid for `item_art_tile` / `item_art_card` tiles.
pub(in crate::ui) fn tile_grid(tiles: impl SceneList) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            min_width: px(0),
            min_height: px(112),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            align_content: AlignContent::Start,
            align_items: AlignItems::Start,
            column_gap: px(8),
            row_gap: px(8),
        }
        Children [
            {tiles}
        ]
    }
}

/// Compact centred dialog with a single content panel.
pub(in crate::ui) fn overlay_dialog(
    z_index: i32,
    width: Val,
    contents: impl SceneList,
) -> impl Scene {
    bsn! {
        @overlay_backdrop(z_index)
        Children [
            Node {
                width,
                max_width: percent(96),
                max_height: percent(94),
                min_width: px(0),
                overflow: Overflow::scroll(),
            }
            Children [
                @panel(percent(100))
                Children [
                    {contents}
                ]
            ]
        ]
    }
}
