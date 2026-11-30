use bevy::{prelude::*, ui_widgets::Activate};
use delta_slayers_ui::{CarbonButtonTone, WindowSize, WindowSpec, action_button, section_header};

use crate::{app::state::AppState, gameplay::GameStartMode};

use super::window::app_window;

pub(in crate::ui) fn scene() -> impl SceneList {
    bsn_list! {
        Camera2d
        DespawnOnExit::<AppState>(AppState::MainMenu)
        --
        @main_menu()
    }
}

fn main_menu() -> impl Scene {
    let spec = WindowSpec::new("Delta Slayers", WindowSize::Compact);
    bsn! {
        @app_window(AppState::MainMenu, AppState::MainMenu, spec, bsn_list! {
            @section_header("Start a journey")
            --
            @start_game_button("Quick Load", GameStartMode::QuickLoad)
            --
            @start_game_button("New game", GameStartMode::NewGame)
            --
            @menu_button("Settings", AppState::Settings)
            --
            @menu_button("Load Save", AppState::Load)
            --
            @menu_button("Credits", AppState::Credits)
            --
            @exit_button()
        })
    }
}

fn start_game_button(label: &'static str, mode: GameStartMode) -> impl Scene {
    bsn! {
        @action_button(label, CarbonButtonTone::Secondary)
        on(move |_activate: On<Activate>,
            mut start_mode: ResMut<GameStartMode>,
            mut next_state: ResMut<NextState<AppState>>| {
            *start_mode = mode;
            next_state.set(AppState::Loading);
        })
    }
}

fn menu_button(label: &'static str, target: AppState) -> impl Scene {
    bsn! {
        @action_button(label, CarbonButtonTone::Secondary)
        on(move |_activate: On<Activate>, mut next_state: ResMut<NextState<AppState>>| {
            info!("Transition: Moving to {:?}", target);
            next_state.set(target);
        })
    }
}

fn exit_button() -> impl Scene {
    bsn! {
        @action_button("Exit to Desktop", CarbonButtonTone::Secondary)
        on(|_activate: On<Activate>, mut app_exit: MessageWriter<AppExit>| {
            app_exit.write(AppExit::Success);
        })
    }
}
