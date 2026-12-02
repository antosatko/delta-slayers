//! BSN placeholder screens for menu entries that are not built yet.

use bevy::prelude::*;
use delta_slayers_ui::{WindowSize, WindowSpec, muted_text};

use crate::app::state::AppState;

use super::window::app_window;

pub(in crate::ui) fn load_screen() -> impl SceneList {
    placeholder_screen(
        AppState::Load,
        "placeholder.load_title",
        "placeholder.load_text",
    )
}

pub(in crate::ui) fn credits_screen() -> impl SceneList {
    placeholder_screen(
        AppState::Credits,
        "placeholder.credits_title",
        "placeholder.credits_text",
    )
}

fn placeholder_screen(
    state: AppState,
    title: &'static str,
    description: &'static str,
) -> impl SceneList {
    bsn_list! {
        Camera2d
        DespawnOnExit::<AppState>(state)
        --
        @placeholder_content(title, description, state)
    }
}

fn placeholder_content(
    title: &'static str,
    description: &'static str,
    state: AppState,
) -> impl Scene {
    let spec = WindowSpec::new(title, WindowSize::Compact).closable();
    bsn! {
        @app_window(state, AppState::MainMenu, spec, bsn_list! {
            @muted_text(description, 13.0)
        })
    }
}
