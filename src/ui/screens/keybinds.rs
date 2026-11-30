use bevy::{
    feathers::{
        controls::{ButtonVariant, FeathersButton},
        display::caption,
    },
    prelude::*,
};
use delta_slayers_ui::{
    CarbonButtonTone, CarbonTheme, WindowSize, WindowSpec, action_button, eyebrow_text,
    section_header, window_actions,
};

use crate::{
    app::state::AppState,
    gameplay::controls::InputAction,
    ui::{
        keybinds::{
            KeybindSlot, KeybindSlotLabel, KeybindsStatusText, capture_key_binding,
            record_slot_press, reset_keybinds, start_capture,
        },
        stack::UiLayer,
    },
};

use super::window::{app_window, game_window};

const HELP: &str = "Select a binding, then press a key or mouse button. Each action has two bindings. Delete clears the selected one and Escape cancels. A key bound to another action moves here. Escape and the left mouse button are fixed. Changes are saved at once.";

fn spec() -> WindowSpec {
    WindowSpec::new("Keybinds", WindowSize::Medium)
        .with_help("Keybinds", HELP)
        .closable()
}

/// In-game keybinds window, opened from the Settings panel.
pub(in crate::ui) fn keybinds_panel() -> impl Scene {
    bsn! {
        @game_window(34, UiLayer::Keybinds, spec(), keybinds_contents())
    }
}

/// Keybinds screen reached from the main menu's Settings; Close returns there.
pub(in crate::ui) fn scene() -> impl SceneList {
    bsn_list! {
        Camera2d
        DespawnOnExit::<AppState>(AppState::Keybinds)
        --
        @app_window(AppState::Keybinds, AppState::Settings, spec(), keybinds_contents())
    }
}

fn keybinds_contents() -> impl SceneList {
    let rows: Vec<_> = InputAction::ALL.into_iter().map(binding_row).collect();
    bsn_list! {
        Text("")
        KeybindsStatusText
        TextFont { font_size: px(12) }
        template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
        --
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Row,
            column_gap: px(8),
        }
        Children [
            Node { flex_grow: 1.0 }
            Children [ @eyebrow_text("ACTION") ]
            --
            Node { width: px(136) }
            Children [ @eyebrow_text("PRIMARY") ]
            --
            Node { width: px(136) }
            Children [ @eyebrow_text("SECONDARY") ]
        ]
        --
        {rows}
        --
        @section_header("Fixed")
        --
        @fixed_row("Game menu, close window, cancel", "Escape")
        --
        @fixed_row("Move to cursor, use the interface", "Left mouse")
        --
        @window_actions(bsn_list! {
            @action_button("Reset to defaults", CarbonButtonTone::Ghost)
            on(reset_keybinds)
        })
    }
}

fn binding_row(action: InputAction) -> impl Scene {
    let label = action.label();
    bsn! {
        Node {
            width: percent(100),
            min_height: px(32),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(8),
        }
        Children [
            Text(label)
            Node { flex_grow: 1.0, min_width: px(0) }
            TextFont { font_size: px(13) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
            --
            @slot_button(KeybindSlot { action, slot: 0 })
            --
            @slot_button(KeybindSlot { action, slot: 1 })
        ]
    }
}

/// A binding slot: shows the bound input and captures a new one when
/// activated.
fn slot_button(slot: KeybindSlot) -> impl Scene {
    bsn! {
        @FeathersButton {
            @variant: ButtonVariant::Normal,
            @caption: bsn! { @caption("") KeybindSlotLabel(slot) }
        }
        template(move |_| Ok(slot))
        Node { width: px(136) }
        on(record_slot_press)
        on(start_capture)
        on(capture_key_binding)
    }
}

fn fixed_row(action: &'static str, input: &'static str) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            min_height: px(28),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(8),
        }
        Children [
            Text(action)
            Node { flex_grow: 1.0, min_width: px(0) }
            TextFont { font_size: px(13) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
            --
            Text(input)
            Node { width: px(280) }
            TextFont { font_size: px(13) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().quiet)))
        ]
    }
}
