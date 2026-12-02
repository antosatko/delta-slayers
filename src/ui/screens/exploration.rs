//! BSN scenes for the exploration debug panel and the portal setup dialog with
//! its parameter controls.

use bevy::{
    app::Propagate,
    feathers::{
        controls::{
            FeathersNumberInput, HardLimit, NumberInputPrecision, NumberInputStep, NumberInputValue,
        },
        display::label_dim,
        theme::{SurfaceLevel, ThemeContext},
    },
    prelude::*,
    ui::RelativeCursorPosition,
    ui_widgets::{Activate, ValueChange},
};
use delta_slayers_ui::{
    CarbonButtonTone, CarbonText, CarbonTheme, WindowSize, WindowSpec, action_button, panel,
    section_header, window_actions, window_section,
};

use crate::{
    app::state::AppState,
    gameplay::exploration::{ExplorationPortal, ExplorationTravelRequest, PortalAction},
    ui::{
        components::{
            ExplorationDebugInfoText, ExplorationDebugPanelRoot, ExplorationDebugPanelState,
            ExplorationParameterControl, ExplorationSetupTileCountText, ExplorationSetupViewModel,
        },
        stack::{UiLayer, UiStack},
    },
};

use super::{settings::tipped_label, window::game_window};

pub(super) fn exploration_debug_panel() -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            top: px(14),
            left: px(14),
            width: px(330),
            max_width: percent(90),
            min_width: px(0),
        }
        template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().overlay)))
        bevy::ui::GlobalZIndex(16)
        ExplorationDebugPanelRoot
        RelativeCursorPosition
        Visibility::Hidden
        DespawnOnExit::<AppState>(AppState::InGame)
        Children [
            @panel(percent(100))
            Children [
                @section_header("exploration.debug_title")
                --
                Text("")
                ExplorationDebugInfoText
                TextFont { font_size: px(12) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                --
                @action_button("exploration.debug_hide", CarbonButtonTone::Secondary)
                on(|_activate: On<Activate>, mut state: ResMut<ExplorationDebugPanelState>| {
                    state.visible = false;
                })
            ]
        ]
    }
}

/// Player-facing settings shown when interacting with an exploration portal.
pub(super) fn exploration_setup_panel() -> impl Scene {
    let defaults = ExplorationPortal::default();
    let default_seed = defaults
        .seed
        .map_or(0, |seed| seed.min(i64::MAX as u64) as i64);

    let spec = WindowSpec::new("exploration.title", WindowSize::Medium)
        .with_help("exploration.help_title", "exploration.help")
        .closable();
    bsn! {
        @game_window(22, UiLayer::ExplorationSetup, spec, bsn_list! {
            @window_section(bsn_list! {
                @exploration_integer_control(
                    "exploration.seed",
                    "exploration.seed_tip",
                    ExplorationParameterControl::Seed,
                    default_seed,
                    0,
                    i64::MAX,
                    1.0
                )
                --
                @exploration_integer_control(
                    "exploration.radius",
                    "exploration.radius_tip",
                    ExplorationParameterControl::Radius,
                    defaults.radius as i64,
                    8,
                    32,
                    1.0
                )
                --
                @label_dim("") CarbonText("exploration.tile_radius")
                --
                @exploration_float_control(
                    "exploration.height",
                    "exploration.height_tip",
                    ExplorationParameterControl::HeightMultiplier,
                    defaults.height_multiplier,
                    0.0,
                    5.0,
                    0.1,
                    2
                )
                --
                @exploration_float_control(
                    "exploration.jump",
                    "exploration.jump_tip",
                    ExplorationParameterControl::MaxJumpHeight,
                    defaults.max_jump_height,
                    0.25,
                    3.5,
                    0.1,
                    2
                )
                --
                @exploration_float_control(
                    "exploration.frequency",
                    "exploration.frequency_tip",
                    ExplorationParameterControl::TerrainFrequency,
                    defaults.terrain_frequency,
                    0.01,
                    0.15,
                    0.001,
                    3
                )
                --
                @exploration_float_control(
                    "exploration.biome",
                    "exploration.biome_tip",
                    ExplorationParameterControl::BiomeScale,
                    defaults.biome_scale,
                    0.006,
                    0.12,
                    0.001,
                    3
                )

                --
                Text("")
                CarbonText("exploration.map_size")
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
                TextFont { font_size: px(13) }
                --
                Text("")
                ExplorationSetupTileCountText
                TextFont { font_size: px(13) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
            })
            Propagate::<ThemeContext>(ThemeContext(SurfaceLevel::Floating))
            --
            @window_actions(bsn_list! {
                @action_button("exploration.randomize", CarbonButtonTone::Secondary)
                on(|_activate: On<Activate>, mut draft: ResMut<ExplorationSetupViewModel>| {
                    draft.randomize_seed();
                })
                --
                @action_button("exploration.reset", CarbonButtonTone::Ghost)
                on(|_activate: On<Activate>, mut draft: ResMut<ExplorationSetupViewModel>| {
                    draft.reset();
                })
                --
                @action_button("exploration.generate", CarbonButtonTone::Primary)
                on(|_activate: On<Activate>,
                    draft: Res<ExplorationSetupViewModel>,
                    mut request: ResMut<ExplorationTravelRequest>,
                    mut ui: ResMut<UiStack>| {
                    request.0 = Some(PortalAction::Enter(draft.config.sanitized()));
                    ui.remove(UiLayer::ExplorationSetup);
                })
            })
        })
    }
}

fn exploration_integer_control(
    title: &'static str,
    description: &'static str,
    control: ExplorationParameterControl,
    value: i64,
    min: i64,
    max: i64,
    step: f64,
) -> impl Scene {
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
            Node {
                width: px(230),
                min_width: px(170),
            }
            Children [
                @tipped_label(title, description)
            ]
            --
            @FeathersNumberInput
            template(move |_| Ok(control))
            NumberInputValue::I64(value)
            HardLimit::i64(min..=max)
            NumberInputStep(step)
            NumberInputPrecision(0)
            Node {
                flex_grow: 1.0,
                min_width: px(140),
            }
            on(exploration_integer_value_changed)
        ]
    }
}

fn exploration_float_control(
    title: &'static str,
    description: &'static str,
    control: ExplorationParameterControl,
    value: f32,
    min: f32,
    max: f32,
    step: f64,
    precision: i32,
) -> impl Scene {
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
            Node {
                width: px(230),
                min_width: px(170),
            }
            Children [
                @tipped_label(title, description)
            ]
            --
            @FeathersNumberInput
            template(move |_| Ok(control))
            NumberInputValue::F32(value)
            HardLimit::f32(min..=max)
            NumberInputStep(step)
            NumberInputPrecision(precision)
            Node {
                flex_grow: 1.0,
                min_width: px(140),
            }
            on(exploration_float_value_changed)
        ]
    }
}

fn exploration_integer_value_changed(
    event: On<ValueChange<i64>>,
    controls: Query<&ExplorationParameterControl, With<FeathersNumberInput>>,
    mut draft: ResMut<ExplorationSetupViewModel>,
    mut commands: Commands,
) {
    let Ok(control) = controls.get(event.source) else {
        return;
    };

    match control {
        ExplorationParameterControl::Seed => {
            draft.config.seed = (event.value > 0).then_some(event.value as u64);
        }
        ExplorationParameterControl::Radius => {
            draft.config.radius = event.value.clamp(8, 32) as u32;
        }
        _ => return,
    }

    commands
        .entity(event.source)
        .insert(NumberInputValue::I64(event.value));
}

fn exploration_float_value_changed(
    event: On<ValueChange<f32>>,
    controls: Query<&ExplorationParameterControl, With<FeathersNumberInput>>,
    mut draft: ResMut<ExplorationSetupViewModel>,
    mut commands: Commands,
) {
    if !event.value.is_finite() {
        return;
    }
    let Ok(control) = controls.get(event.source) else {
        return;
    };

    match control {
        ExplorationParameterControl::HeightMultiplier => {
            draft.config.height_multiplier = event.value.clamp(0.0, 5.0);
        }
        ExplorationParameterControl::TerrainFrequency => {
            draft.config.terrain_frequency = event.value.clamp(0.01, 0.15);
        }
        ExplorationParameterControl::BiomeScale => {
            draft.config.biome_scale = event.value.clamp(0.006, 0.12);
        }
        ExplorationParameterControl::MaxJumpHeight => {
            draft.config.max_jump_height = event.value.clamp(0.25, 3.5);
        }
        _ => return,
    }

    commands
        .entity(event.source)
        .insert(NumberInputValue::F32(event.value));
}
