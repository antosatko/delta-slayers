use bevy::{prelude::*, ui_widgets::Activate};
use delta_slayers_ui::{CarbonButtonTone, WindowSize, WindowSpec, action_button, section_header};

use crate::{
    app::state::AppState, gameplay::player::PlayerSettings, ui::components::PlayerSettingControl,
};

use super::{
    gameplay::{player_auto_lock_setting, player_setting_control},
    window::app_window,
};

pub(in crate::ui) fn scene() -> impl SceneList {
    bsn_list! {
        Camera2d
        DespawnOnExit::<AppState>(AppState::Settings)
        --
        @settings_screen()
    }
}

fn settings_screen() -> impl Scene {
    let defaults = PlayerSettings::default();

    let spec = WindowSpec::new("Settings", WindowSize::Medium)
        .with_help("Settings", "Changes apply immediately.")
        .closable();
    bsn! {
        @app_window(AppState::Settings, AppState::MainMenu, spec, bsn_list! {
            @action_button("Keybinds", CarbonButtonTone::Secondary)
            on(|_activate: On<Activate>, mut next: ResMut<NextState<AppState>>| {
                next.set(AppState::Keybinds);
            })
            --
            @action_button("Restore defaults", CarbonButtonTone::Ghost)
            on(|_activate: On<Activate>, mut settings: ResMut<PlayerSettings>| {
                *settings = default();
            })
            --
            @section_header("Camera")
            --
            @player_setting_control(
                "Pan sensitivity",
                "Camera pan drag speed.",
                PlayerSettingControl::PanSensitivity,
                defaults.camera_pan_sensitivity,
                0.0002,
                0.01,
                0.0001,
                4
            )
            --
            @player_setting_control(
                "Zoom sensitivity",
                "Scroll-wheel zoom per line.",
                PlayerSettingControl::ZoomSensitivity,
                defaults.camera_zoom_sensitivity,
                0.1,
                2.0,
                0.05,
                2
            )
            --
            @player_setting_control(
                "Tilt scroll speed",
                "Camera tilt change per scroll line.",
                PlayerSettingControl::PitchSensitivity,
                defaults.camera_pitch_sensitivity,
                0.002,
                0.06,
                0.002,
                3
            )
            --
            @player_auto_lock_setting()
            --
            @section_header("Movement")
            --
            @player_setting_control(
                "Walk speed",
                "Normal keyboard and click-to-move speed.",
                PlayerSettingControl::WalkSpeed,
                defaults.walk_speed,
                1.0,
                12.0,
                0.25,
                2
            )
            --
            @player_setting_control(
                "Sprint speed",
                "Speed while holding Shift.",
                PlayerSettingControl::SprintSpeed,
                defaults.sprint_speed,
                1.0,
                20.0,
                0.25,
                2
            )
        })
    }
}
