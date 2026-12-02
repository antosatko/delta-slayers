//! Settings: one set of controls shown as a window in game (from the game
//! menu, `UiLayer::Settings`) and as a screen from the main menu
//! (`AppState::Settings`). Changes apply at once and are saved
//! (`gameplay::preferences`). Restoring the defaults asks for confirmation.
//! The Developer section exists only in debug builds.

use bevy::{
    feathers::controls::{
        FeathersCheckbox, FeathersNumberInput, FeathersSlider, HardLimit, NumberInputPrecision,
        NumberInputStep, NumberInputValue,
    },
    feathers::display::label,
    prelude::*,
    ui::Checked,
    ui_widgets::{Activate, SliderPrecision, SliderStep, ValueChange},
};
use delta_slayers_ui::{
    CarbonButtonTone, CarbonDropdownChanged, CarbonReference, CarbonStrings, CarbonText,
    WindowSize, WindowSpec, action_button, dropdown, eyebrow_text, section_header, tip_marker,
    window_actions,
};

use crate::{
    app::state::AppState,
    gameplay::{
        facts::CheatSettings,
        player::{GameplayCamera, PlayerSettings, UI_SCALE_RANGE, ZOOM_SPEED_RANGE},
    },
    ui::{
        components::{
            DeveloperSettingsContentRoot, DeveloperSettingsPanelState, DeveloperSettingsToggle,
            ExplorationDebugPanelState, LanguageDropdown, PlayerSettingControl,
            PlayerSettingToggle, UiScaleSlider,
        },
        confirm::{ConfirmButton, confirm_activation, confirm_button},
        stack::{UiLayer, UiStack},
        strings::select_language_at,
    },
};

use super::window::{app_window, game_window};

fn spec() -> WindowSpec {
    WindowSpec::new("settings.title", WindowSize::Medium)
        .with_help("settings.title", "settings.help")
        .closable()
}

/// The Settings screen reached from the main menu.
pub(in crate::ui) fn scene() -> impl SceneList {
    bsn_list! {
        Camera2d
        DespawnOnExit::<AppState>(AppState::Settings)
        --
        @app_window(AppState::Settings, AppState::MainMenu, spec(), settings_contents())
    }
}

/// The Settings window in game, opened from the game menu.
pub(in crate::ui) fn settings_panel() -> impl Scene {
    bsn! {
        @game_window(32, UiLayer::Settings, spec(), settings_contents())
    }
}

fn settings_contents() -> impl SceneList {
    let defaults = PlayerSettings::default();
    let developer: Vec<Box<dyn Scene>> = if cfg!(debug_assertions) {
        vec![Box::new(developer_section())]
    } else {
        Vec::new()
    };
    bsn_list! {
        @language_setting()
        --
        @section_header("settings.interface")
        --
        @ui_scale_setting()
        --
        @section_header("settings.controls")
        --
        @action_button("settings.keybinds", CarbonButtonTone::Secondary)
        on(open_keybinds)
        --
        @section_header("settings.camera")
        --
        @player_setting_control(
            "settings.zoom",
            "settings.zoom_tip",
            PlayerSettingControl::ZoomSpeed,
            defaults.camera_zoom_speed,
            *ZOOM_SPEED_RANGE.start(),
            *ZOOM_SPEED_RANGE.end(),
            0.05,
            2
        )
        --
        @player_toggle_setting(
            PlayerSettingToggle::CameraAutoLock,
            "settings.auto_lock",
            "settings.auto_lock_tip"
        )
        --
        @section_header("settings.movement")
        --
        @player_toggle_setting(
            PlayerSettingToggle::Navigation,
            "settings.navigation",
            "settings.navigation_tip"
        )
        --
        @player_toggle_setting(
            PlayerSettingToggle::AutoPickupBundles,
            "settings.auto_pickup",
            "settings.auto_pickup_tip"
        )
        --
        Node { width: percent(100), flex_direction: FlexDirection::Column, row_gap: px(8) }
        Children [ {developer} ]
        --
        @window_actions(bsn_list! {
            @confirm_button("settings.restore", "settings.restore_confirm", CarbonButtonTone::Ghost)
            on(restore_defaults)
        })
    }
}

/// Keybinds is a window over the game, or its own screen from the main menu.
fn open_keybinds(
    _activate: On<Activate>,
    state: Res<State<AppState>>,
    mut ui: ResMut<UiStack>,
    mut next: ResMut<NextState<AppState>>,
) {
    if *state.get() == AppState::InGame {
        ui.push(UiLayer::Keybinds);
    } else {
        next.set(AppState::Keybinds);
    }
}

fn restore_defaults(
    activate: On<Activate>,
    mut confirms: Query<&mut ConfirmButton>,
    mut settings: ResMut<PlayerSettings>,
) {
    if confirm_activation(&mut confirms, activate.entity) {
        *settings = default();
    }
}

/// Debugging controls, collapsed behind a button that says whether it shows
/// or hides them (`developer_settings_projection`).
fn developer_section() -> impl Scene {
    bsn! {
        Node { width: percent(100), flex_direction: FlexDirection::Column, row_gap: px(8) }
        Children [
            @action_button("settings.developer_show", CarbonButtonTone::Ghost)
            DeveloperSettingsToggle
            on(|_activate: On<Activate>, mut state: ResMut<DeveloperSettingsPanelState>| {
                state.expanded = !state.expanded;
            })
            --
            Node {
                width: percent(100),
                display: Display::None,
                padding: UiRect::all(px(10)),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
            }
            DeveloperSettingsContentRoot
            Children [
                Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(7) }
                Children [
                    @eyebrow_text("settings.developer")
                    --
                    @tip_marker(delta_slayers_ui::CarbonReference::tip(
                        "settings.developer",
                        "settings.developer_tip"
                    ))
                ]
                --
                @player_toggle_setting(
                    PlayerSettingToggle::RevealAll,
                    "settings.reveal_all",
                    "settings.reveal_all_tip"
                )
                --
                @action_button("settings.toggle_debug", CarbonButtonTone::Secondary)
                on(|_activate: On<Activate>, mut state: ResMut<ExplorationDebugPanelState>| {
                    state.visible = !state.visible;
                })
                --
                @action_button("settings.reset_camera", CarbonButtonTone::Secondary)
                on(|_activate: On<Activate>, mut cameras: Query<&mut GameplayCamera>| {
                    if let Ok(mut camera) = cameras.single_mut() {
                        camera.pan_offset = Vec3::ZERO;
                    }
                })
            ]
        ]
    }
}

/// Languages the Language dropdown can list: English plus the translations
/// in `assets/strings/`.
const LANGUAGE_SLOTS: usize = 8;

/// A setting's name (with its tip) in a fixed-width column, then its control.
fn setting_row(title: &'static str, description: &'static str, control: impl Scene) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            min_width: px(0),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            column_gap: px(14),
            row_gap: px(6),
        }
        Children [
            Node { width: px(250), min_width: px(170) }
            Children [ @tipped_label(title, description) ]
            --
            @{control}
        ]
    }
}

/// Language of game text, chosen from a dropdown of every language in its own
/// name. The choice is saved in `language.txt`.
fn language_setting() -> impl Scene {
    setting_row(
        "settings.language",
        "settings.language_tip",
        bsn! {
            @dropdown(LANGUAGE_SLOTS)
            LanguageDropdown
            on(|change: On<CarbonDropdownChanged>, mut strings: ResMut<CarbonStrings>| {
                select_language_at(&mut strings, change.index);
            })
        },
    )
}

/// Percent steps of the UI scale slider.
const UI_SCALE_STEP_PERCENT: f32 = 5.0;

/// The size of the interface in percent. `apply_ui_scale` applies it once
/// the mouse is released, so the slider does not move under the pointer
/// while it is dragged.
fn ui_scale_setting() -> impl Scene {
    let min = UI_SCALE_RANGE.start() * 100.0;
    let max = UI_SCALE_RANGE.end() * 100.0;
    setting_row(
        "settings.ui_scale",
        "settings.ui_scale_tip",
        bsn! {
            @FeathersSlider { @min: min, @max: max }
            SliderStep(UI_SCALE_STEP_PERCENT)
            SliderPrecision(0)
            UiScaleSlider
            Node { flex_grow: 1.0, min_width: px(140) }
            on(ui_scale_changed)
        },
    )
}

fn ui_scale_changed(event: On<ValueChange<f32>>, mut settings: ResMut<PlayerSettings>) {
    if !event.value.is_finite() {
        return;
    }
    let step = UI_SCALE_STEP_PERCENT;
    let percent = (event.value / step).round() * step;
    let scale = (percent / 100.0).clamp(*UI_SCALE_RANGE.start(), *UI_SCALE_RANGE.end());
    if settings.ui_scale != scale {
        settings.ui_scale = scale;
    }
}

#[allow(clippy::too_many_arguments)]
fn player_setting_control(
    title: &'static str,
    description: &'static str,
    control: PlayerSettingControl,
    value: f32,
    min: f32,
    max: f32,
    step: f64,
    precision: i32,
) -> impl Scene {
    setting_row(
        title,
        description,
        bsn! {
            @FeathersNumberInput
            template(move |_| Ok(control))
            NumberInputValue::F32(value)
            HardLimit::f32(min..=max)
            NumberInputStep(step)
            NumberInputPrecision(precision)
            Node { flex_grow: 1.0, min_width: px(140) }
            on(player_setting_value_changed)
        },
    )
}

/// A checkbox bound to one boolean `PlayerSettings` field. It starts checked;
/// `player_settings_projection` corrects it from the settings when spawned.
fn player_toggle_setting(
    toggle: PlayerSettingToggle,
    title: &'static str,
    description: &'static str,
) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            min_width: px(0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(14),
        }
        Children [
            @FeathersCheckbox
            template(move |_| Ok(toggle))
            Checked
            on(player_setting_toggle_changed)
            --
            Node { flex_grow: 1.0 }
            Children [ @tipped_label(title, description) ]
        ]
    }
}

fn player_setting_toggle_changed(
    event: On<ValueChange<bool>>,
    controls: Query<&PlayerSettingToggle, With<FeathersCheckbox>>,
    mut settings: ResMut<PlayerSettings>,
    mut cheats: ResMut<CheatSettings>,
) {
    let Ok(control) = controls.get(event.source) else {
        return;
    };
    match control {
        PlayerSettingToggle::CameraAutoLock => settings.camera_auto_lock = event.value,
        PlayerSettingToggle::Navigation => settings.navigation_enabled = event.value,
        PlayerSettingToggle::AutoPickupBundles => settings.auto_pickup_bundles = event.value,
        PlayerSettingToggle::RevealAll => cheats.reveal_all = event.value,
    }
}

fn player_setting_value_changed(
    event: On<ValueChange<f32>>,
    controls: Query<&PlayerSettingControl, With<FeathersNumberInput>>,
    mut settings: ResMut<PlayerSettings>,
) {
    if !event.value.is_finite() {
        return;
    }
    let Ok(control) = controls.get(event.source) else {
        return;
    };
    match control {
        PlayerSettingControl::ZoomSpeed => {
            settings.camera_zoom_speed = event
                .value
                .clamp(*ZOOM_SPEED_RANGE.start(), *ZOOM_SPEED_RANGE.end());
        }
    }
}

/// Keeps the developer toggle's label saying what it will do.
pub(in crate::ui) fn developer_toggle_label(expanded: bool) -> &'static str {
    if expanded {
        "settings.developer_hide"
    } else {
        "settings.developer_show"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_developer_toggle_says_what_it_will_do() {
        assert_eq!(developer_toggle_label(false), "settings.developer_show");
        assert_eq!(developer_toggle_label(true), "settings.developer_hide");
    }

    #[test]
    fn ui_scale_range_fits_the_slider_steps() {
        let steps = (UI_SCALE_RANGE.end() - UI_SCALE_RANGE.start()) * 100.0 / UI_SCALE_STEP_PERCENT;
        assert_eq!(steps.fract(), 0.0);
    }

    #[test]
    fn settings_text_uses_existing_keys() {
        // The developer toggle swaps between these keys; both must exist.
        let strings = crate::ui::strings::english_strings();
        for key in [developer_toggle_label(false), developer_toggle_label(true)] {
            assert!(strings.get(key).is_some(), "{key}");
        }
    }
}

/// A setting or parameter name with its explanation behind a `tip_marker`
/// instead of a caption underneath.
pub(in crate::ui) fn tipped_label(title: &'static str, description: &'static str) -> impl Scene {
    bsn! {
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(7),
        }
        Children [
            @label("")
            CarbonText(title)
            --
            @tip_marker(CarbonReference::tip(title, description))
        ]
    }
}
