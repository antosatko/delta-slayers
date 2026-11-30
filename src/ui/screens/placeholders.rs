use bevy::prelude::*;
use delta_slayers_ui::{WindowSize, WindowSpec, muted_text};

use crate::app::state::AppState;

use super::window::app_window;

pub(in crate::ui) fn load_screen() -> impl SceneList {
    placeholder_screen(
        AppState::Load,
        "Load Save",
        "Saved-game selection and loading are not connected yet.",
    )
}

pub(in crate::ui) fn credits_screen() -> impl SceneList {
    placeholder_screen(
        AppState::Credits,
        "Credits",
        "Project credits and acknowledgements will be listed here.",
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
