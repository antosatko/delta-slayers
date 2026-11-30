use bevy::{
    app::Propagate,
    feathers::{
        controls::{
            FeathersCheckbox, FeathersNumberInput, HardLimit, NumberInputPrecision,
            NumberInputStep, NumberInputValue,
        },
        display::{label, label_dim},
        theme::{SurfaceLevel, ThemeContext},
    },
    prelude::*,
    ui::{Checked, RelativeCursorPosition},
    ui_widgets::{Activate, ValueChange},
};
use delta_slayers_ui::{
    CarbonButtonTone, CarbonIcon, CarbonReference, CarbonReferenceTrigger, CarbonTheme, WindowSize,
    WindowSpec, action_button, eyebrow_text, item_art_slot, key_hint_with, muted_text, panel,
    paper_doll, paper_doll_slot, resource_cell, resource_grid, section_header,
    section_header_with_tip, tile_grid, tip_marker, window_actions, window_columns, window_section,
    window_summary,
};

use crate::{
    app::state::AppState,
    gameplay::{
        controls::InputAction,
        exploration::{ExplorationPortal, ExplorationTravelRequest, PortalAction},
        inventory::ResourceKind,
        zones::{FastTravelRequest, ZoneKind},
    },
    ui::{
        components::{
            ActionKeyText, DeveloperSettingsContentRoot, DeveloperSettingsPanelState,
            ExplorationDebugInfoText, ExplorationDebugPanelRoot, ExplorationDebugPanelState,
            ExplorationParameterControl, ExplorationSetupTileCountText, ExplorationSetupViewModel,
            FastTravelButton, FastTravelMenu, MinimapExplorationDot, MinimapZoneDot,
            PlayerSettingControl, PlayerSettingToggle, PopupConfirmRequested, PopupRoot,
        },
        glossary::RESOURCES,
        inventory::{
            InventoryCapacityText, InventoryResourceAmountText, InventoryStatusText,
            OWNED_ITEM_SLOTS, OwnedItemArt, OwnedItemName, OwnedItemSlot, OwnedItemsEmptyText,
            OwnedItemsOverflowText, PLACEHOLDER_RESOURCES, resource_icon, resource_reference,
        },
        stack::{UiLayer, UiStack},
    },
};

use super::window::game_window;

/// All in-game UI is declared as BSN scenes. Gameplay setup must not spawn UI.
pub(in crate::ui) fn scene() -> impl SceneList {
    bsn_list! {
        Camera2d
        Camera {
            order: 1,
        }
        IsDefaultUiCamera
        DespawnOnExit::<AppState>(AppState::InGame)
        --
        @super::shop::shop_panel()
        --
        @guild_panel()
        --
        @interaction_prompt()
        --
        @fast_travel_menu()
        --
        @minimap()
        --
        @exploration_debug_panel()
        --
        @exploration_setup_panel()
        --
        @inventory_scene()
        --
        @player_settings_panel()
        --
        @super::keybinds::keybinds_panel()
        --
        @game_menu_modal()
        --
        @pause_overlay()
        --
        @super::notifications::notifications()
    }
}

fn guild_panel() -> impl Scene {
    let spec = WindowSpec::new("Guild", WindowSize::Large)
        .with_help(
            "Guild board",
            "Guild contracts and party services will be shown here when those systems are implemented.",
        )
        .closable();
    bsn! {
        @game_window(10, UiLayer::Panel(ZoneKind::Guild), spec, bsn_list! {
            @window_summary(bsn_list! {
                @eyebrow_text("NOT AVAILABLE YET")
            })
            --
            @window_columns(
                bsn_list! {
                    @panel(percent(100))
                    Children [
                        @section_header("Guild board")
                        --
                        @muted_text("No contracts are posted.", 12.0)
                    ]
                },
                bsn_list! {
                    @panel(percent(100))
                    Children [
                        @section_header("Party services")
                        --
                        @muted_text("Party services are not implemented yet.", 12.0)
                    ]
                }
            )
        })
    }
}
fn interaction_prompt() -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            bottom: px(28),
            width: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        bevy::ui::GlobalZIndex(8)
        PopupRoot
        RelativeCursorPosition
        Visibility::Hidden
        DespawnOnExit::<AppState>(AppState::InGame)
        Children [
            Node {
                width: px(330),
                max_width: percent(90),
                min_width: px(0),
                padding: UiRect::all(px(10)),
                border_radius: BorderRadius::all(px(8)),
            }
            template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel)))
            Children [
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
                    @key_hint_with(
                        bsn! { Text("E") ActionKeyText(InputAction::Interact) },
                        "Interact"
                    )
                    --
                    @action_button("Use", CarbonButtonTone::Primary)
                    on(|_activate: On<Activate>, mut request: ResMut<PopupConfirmRequested>| {
                        request.0 = true;
                    })
                ]
            ]
        ]
    }
}

fn fast_travel_menu() -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            right: px(12),
            width: px(224),
            max_width: percent(60),
            min_width: px(0),
        }
        bevy::ui::GlobalZIndex(18)
        FastTravelMenu
        RelativeCursorPosition
        Visibility::Hidden
        DespawnOnExit::<AppState>(AppState::InGame)
        Children [
            @panel(percent(100))
            Children [
                @section_header_with_tip(
                    "Fast travel",
                    CarbonReference::tip("Fast travel", "Travel to places you have already visited.")
                )
                --
                @fast_travel_button(ZoneKind::Shop, "Shop")
                --
                @fast_travel_button(ZoneKind::Guild, "Guild")
            ]
        ]
    }
}

fn fast_travel_button(kind: ZoneKind, label: &'static str) -> impl Scene {
    bsn! {
        @action_button(label, CarbonButtonTone::Secondary)
        FastTravelButton(kind)
        Visibility::Hidden
        on(move |_activate: On<Activate>, mut request: ResMut<FastTravelRequest>| {
            request.0 = Some(kind);
        })
    }
}

fn exploration_debug_panel() -> impl Scene {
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
                @section_header("Exploration settings (DEV)")
                --
                Text("Generated map parameters")
                ExplorationDebugInfoText
                TextFont { font_size: px(12) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                --
                @action_button("Hide details", CarbonButtonTone::Secondary)
                on(|_activate: On<Activate>, mut state: ResMut<ExplorationDebugPanelState>| {
                    state.visible = false;
                })
            ]
        ]
    }
}

/// Player-facing settings shown when interacting with an exploration portal.
fn exploration_setup_panel() -> impl Scene {
    let defaults = ExplorationPortal::default();
    let default_seed = defaults
        .seed
        .map_or(0, |seed| seed.min(i64::MAX as u64) as i64);

    let spec = WindowSpec::new("Explore the wilderness", WindowSize::Medium)
        .with_help(
            "Exploration setup",
            "Adjust the map before entering. Seed 0 is always random; Randomize seed picks a value you can reuse.",
        )
        .closable();
    bsn! {
        @game_window(22, UiLayer::ExplorationSetup, spec, bsn_list! {
            @window_section(bsn_list! {
                @exploration_integer_control(
                    "Seed",
                    "0 = random; a positive value reproduces the same map",
                    ExplorationParameterControl::Seed,
                    default_seed,
                    0,
                    i64::MAX,
                    1.0
                )
                --
                @exploration_integer_control(
                    "Hex radius",
                    "Tiles from the center to each edge (8–32)",
                    ExplorationParameterControl::Radius,
                    defaults.radius as i64,
                    8,
                    32,
                    1.0
                )
                --
                @label_dim("Tile radius: 6 m (fixed)")
                --
                @exploration_float_control(
                    "Height multiplier",
                    "Maximum terrain elevation scale",
                    ExplorationParameterControl::HeightMultiplier,
                    defaults.height_multiplier,
                    0.0,
                    5.0,
                    0.1,
                    2
                )
                --
                @exploration_float_control(
                    "Maximum jump height (m)",
                    "Largest elevation difference the player can jump between adjacent tiles",
                    ExplorationParameterControl::MaxJumpHeight,
                    defaults.max_jump_height,
                    0.25,
                    3.5,
                    0.1,
                    2
                )
                --
                @exploration_float_control(
                    "Terrain frequency",
                    "Scale of hills and elevation features",
                    ExplorationParameterControl::TerrainFrequency,
                    defaults.terrain_frequency,
                    0.01,
                    0.15,
                    0.001,
                    3
                )
                --
                @exploration_float_control(
                    "Biome scale",
                    "Scale of woodland, grassland, and dryland regions",
                    ExplorationParameterControl::BiomeScale,
                    defaults.biome_scale,
                    0.006,
                    0.12,
                    0.001,
                    3
                )

                --
                Text("Estimated map size")
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
                TextFont { font_size: px(13) }
                --
                Text("469 hexes")
                ExplorationSetupTileCountText
                TextFont { font_size: px(11) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
            })
            Propagate::<ThemeContext>(ThemeContext(SurfaceLevel::Floating))
            --
            @window_actions(bsn_list! {
                @action_button("Randomize seed", CarbonButtonTone::Secondary)
                on(|_activate: On<Activate>, mut draft: ResMut<ExplorationSetupViewModel>| {
                    draft.randomize_seed();
                })
                --
                @action_button("Reset", CarbonButtonTone::Ghost)
                on(|_activate: On<Activate>, mut draft: ResMut<ExplorationSetupViewModel>| {
                    draft.reset();
                })
                --
                @action_button("Generate map", CarbonButtonTone::Primary)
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

fn minimap() -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            bottom: px(16),
            right: px(16),
            width: px(144),
            height: px(144),
            padding: UiRect::all(px(8)),
            border_radius: BorderRadius::all(px(72)),
        }
        template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel)))
        bevy::ui::GlobalZIndex(2)
        RelativeCursorPosition
        DespawnOnExit::<AppState>(AppState::InGame)
        Children [
            Node {
                position_type: PositionType::Relative,
                width: px(120),
                height: px(120),
                overflow: Overflow::clip(),
                border_radius: BorderRadius::all(px(60)),
            }
            template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().surface_deep)))
            Children [
                @minimap_exploration_tiles()
                --
                Node {
                    position_type: PositionType::Absolute,
                    left: px(56),
                    top: px(56),
                    width: px(8),
                    height: px(8),
                    border_radius: BorderRadius::all(px(4)),
                }
                template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().ink)))
                --
                @minimap_zone_dot(ZoneKind::Shop)
                --
                @minimap_zone_dot(ZoneKind::Guild)
            ]
        ]
    }
}

fn minimap_exploration_tiles() -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: px(120),
            height: px(120),
        }
        Children [
                @minimap_exploration_dot(-3, 0)
                --
                @minimap_exploration_dot(-3, 1)
                --
                @minimap_exploration_dot(-3, 2)
                --
                @minimap_exploration_dot(-3, 3)
                --
                @minimap_exploration_dot(-2, -1)
                --
                @minimap_exploration_dot(-2, 0)
                --
                @minimap_exploration_dot(-2, 1)
                --
                @minimap_exploration_dot(-2, 2)
                --
                @minimap_exploration_dot(-2, 3)
                --
                @minimap_exploration_dot(-1, -2)
                --
                @minimap_exploration_dot(-1, -1)
                --
                @minimap_exploration_dot(-1, 0)
                --
                @minimap_exploration_dot(-1, 1)
                --
                @minimap_exploration_dot(-1, 2)
                --
                @minimap_exploration_dot(-1, 3)
                --
                @minimap_exploration_dot(0, -3)
                --
                @minimap_exploration_dot(0, -2)
                --
                @minimap_exploration_dot(0, -1)
                --
                @minimap_exploration_dot(0, 0)
                --
                @minimap_exploration_dot(0, 1)
                --
                @minimap_exploration_dot(0, 2)
                --
                @minimap_exploration_dot(0, 3)
                --
                @minimap_exploration_dot(1, -3)
                --
                @minimap_exploration_dot(1, -2)
                --
                @minimap_exploration_dot(1, -1)
                --
                @minimap_exploration_dot(1, 0)
                --
                @minimap_exploration_dot(1, 1)
                --
                @minimap_exploration_dot(1, 2)
                --
                @minimap_exploration_dot(2, -3)
                --
                @minimap_exploration_dot(2, -2)
                --
                @minimap_exploration_dot(2, -1)
                --
                @minimap_exploration_dot(2, 0)
                --
                @minimap_exploration_dot(2, 1)
                --
                @minimap_exploration_dot(3, -3)
                --
                @minimap_exploration_dot(3, -2)
                --
                @minimap_exploration_dot(3, -1)
                --
                @minimap_exploration_dot(3, 0)
        ]
    }
}

fn minimap_exploration_dot(q_offset: i32, r_offset: i32) -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: px(6),
            height: px(6),
            border_radius: BorderRadius::all(px(3)),
        }
        MinimapExplorationDot(q_offset, r_offset)
        BackgroundColor(Color::WHITE)
        Visibility::Hidden
    }
}

fn minimap_zone_dot(kind: ZoneKind) -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: px(14),
            height: px(14),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        Text("•")
        TextFont { font_size: px(14) }
        MinimapZoneDot(kind)
        Visibility::Hidden
        template(move |ctx| {
            let theme = ctx.resource::<CarbonTheme>();
            let color = match kind {
                ZoneKind::Shop => theme.accent,
                ZoneKind::Guild => theme.warning,
            };
            Ok(TextColor(color))
        })
    }
}

fn inventory_scene() -> impl Scene {
    let spec = WindowSpec::new("Inventory", WindowSize::Large)
        .with_help(
            "Carried inventory",
            "Resources are stored in stacks. Items are individual pieces of loot. Both contribute to capacity. The Inventory key (right-click by default) or Escape closes the inventory.",
        )
        .closable();
    bsn! {
        @game_window(12, UiLayer::Inventory, spec, bsn_list! {
            @window_summary(bsn_list! {
                Text("Capacity")
                TextFont { font_size: px(13) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                --
                Text("Capacity: 0.00 / 100.00")
                InventoryCapacityText
                TextFont { font_size: px(20) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
                --
                Text("Within capacity")
                InventoryStatusText
                TextFont { font_size: px(12) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
            })
            --
            @window_columns(
                bsn_list! { @character_panel() },
                bsn_list! { @resources_panel() -- @inventory_items() }
            )
        })
    }
}
fn character_panel() -> impl Scene {
    bsn! {
        @panel(percent(100))
        Children [
            @section_header("Character")
            --
            @paper_doll("character/portrait.png", PORTRAIT_SIZE, gear_slots())
        ]
    }
}

/// Inventory resource columns; the panel spans the window's main column.
const INVENTORY_RESOURCE_COLUMNS: u16 = 4;

/// Character portrait size in the inventory: the source image's aspect ratio
/// (267 x 473) at the sidebar's width.
const PORTRAIT_SIZE: Vec2 = Vec2::new(210.0, 372.0);

/// Equipment slots on the portrait, centred on the body part they equip, in
/// `PORTRAIT_SIZE` coordinates. The character faces the viewer, so its right
/// arm is on the left of the screen; Shoulders sits on its right shoulder.
const GEAR_SLOTS: [(&str, CarbonIcon, Vec2); 8] = [
    ("Head", CarbonIcon::Helmet, Vec2::new(118.0, 30.0)),
    ("Neck", CarbonIcon::Amulet, Vec2::new(116.0, 80.0)),
    ("Shoulders", CarbonIcon::Pauldrons, Vec2::new(63.0, 110.0)),
    ("Torso", CarbonIcon::Cuirass, Vec2::new(122.0, 150.0)),
    ("R Arm", CarbonIcon::GauntletRight, Vec2::new(35.0, 181.0)),
    ("L Arm", CarbonIcon::GauntletLeft, Vec2::new(185.0, 157.0)),
    ("Legs", CarbonIcon::Greaves, Vec2::new(114.0, 260.0)),
    ("Boots", CarbonIcon::Boots, Vec2::new(110.0, 338.0)),
];

fn gear_slots() -> Vec<impl Scene> {
    GEAR_SLOTS
        .into_iter()
        .map(|(label, icon, center)| paper_doll_slot(label, icon, center))
        .collect()
}

fn resources_panel() -> impl Scene {
    let mut cells: Vec<Box<dyn Scene>> = ResourceKind::ALL
        .into_iter()
        .map(|kind| -> Box<dyn Scene> {
            let entry = *resource_reference(kind);
            let trigger = Some(entry);
            Box::new(bsn! {
                @resource_cell(
                    resource_icon(kind),
                    kind.name(),
                    entry.highlight,
                    bsn! { Text("0") InventoryResourceAmountText(kind) },
                )
                CarbonReferenceTrigger(trigger)
            })
        })
        .collect();
    cells.extend(PLACEHOLDER_RESOURCES.map(|entry| -> Box<dyn Scene> {
        let trigger = Some(entry);
        Box::new(bsn! {
            @resource_cell(entry.icon, entry.title, entry.highlight, bsn! { Text("-") })
            CarbonReferenceTrigger(trigger)
        })
    }));
    bsn! {
        @panel(percent(100))
        Children [
            @section_header_with_tip("Resources", RESOURCES)
            --
            @resource_grid(INVENTORY_RESOURCE_COLUMNS, cells)
        ]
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
            @label(title)
            --
            @tip_marker(CarbonReference::tip(title, description))
        ]
    }
}

/// Carried items, one tile per instance (items do not stack), filled and
/// shown by `sync_owned_items`.
fn inventory_items() -> impl Scene {
    let tiles: Vec<_> = (0..OWNED_ITEM_SLOTS)
        .map(|slot| {
            bsn! {
                @item_art_slot(
                    bsn! { OwnedItemArt(slot) },
                    bsn! { Text("") OwnedItemName(slot) },
                    bsn! { Text("") },
                )
                OwnedItemSlot(slot)
            }
        })
        .collect();
    bsn! {
        @panel(percent(100))
        Children [
            @section_header("Carried items")
            --
            @tile_grid(tiles)
            --
            @muted_text("You are not carrying any items.", 11.0)
            OwnedItemsEmptyText
            --
            @muted_text("", 11.0)
            OwnedItemsOverflowText
        ]
    }
}

fn player_settings_panel() -> impl Scene {
    let defaults = crate::gameplay::player::PlayerSettings::default();
    let spec = WindowSpec::new("Settings", WindowSize::Medium).closable();
    bsn! {
        @game_window(32, UiLayer::Settings, spec, bsn_list! {
            @action_button("Keybinds", CarbonButtonTone::Secondary)
            on(|_activate: On<Activate>, mut ui: ResMut<UiStack>| { ui.push(UiLayer::Keybinds); })
            --
            @action_button("Restore defaults", CarbonButtonTone::Ghost)
            on(|_activate: On<Activate>, mut settings: ResMut<crate::gameplay::player::PlayerSettings>| { *settings = default(); })
            --
            @section_header("Camera")
            --
            @player_setting_control("Pan sensitivity", "Camera pan drag speed.", PlayerSettingControl::PanSensitivity, defaults.camera_pan_sensitivity, 0.0002, 0.01, 0.0001, 4)
            --
            @player_setting_control("Zoom sensitivity", "Scroll-wheel zoom per line.", PlayerSettingControl::ZoomSensitivity, defaults.camera_zoom_sensitivity, 0.1, 2.0, 0.05, 2)
            --
            @player_setting_control("Tilt scroll speed", "Camera tilt change per scroll line.", PlayerSettingControl::PitchSensitivity, defaults.camera_pitch_sensitivity, 0.002, 0.06, 0.002, 3)
            --
            @player_auto_lock_setting()
            --
            @section_header("Movement")
            --
            @player_setting_control("Walk speed", "Normal keyboard and click-to-move speed.", PlayerSettingControl::WalkSpeed, defaults.walk_speed, 1.0, 12.0, 0.25, 2)
            --
            @player_setting_control("Sprint speed", "Speed while holding Shift.", PlayerSettingControl::SprintSpeed, defaults.sprint_speed, 1.0, 20.0, 0.25, 2)
            --
            @action_button("Developer settings", CarbonButtonTone::Secondary)
            on(|_activate: On<Activate>, mut state: ResMut<DeveloperSettingsPanelState>| { state.expanded = !state.expanded; })
            --
            Node { width: percent(100), padding: UiRect::all(px(10)), flex_direction: FlexDirection::Column, row_gap: px(8) }
            DeveloperSettingsContentRoot
            Visibility::Hidden
            Children [
                Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(7) }
                Children [
                    @eyebrow_text("DEVELOPER")
                    --
                    @tip_marker(CarbonReference::tip(
                        "Developer settings",
                        "Experimental controls for debugging the current session."
                    ))
                ]
                --
                @action_button("Toggle exploration debug panel", CarbonButtonTone::Secondary)
                on(|_activate: On<Activate>, mut state: ResMut<ExplorationDebugPanelState>| { state.visible = !state.visible; })
                --
                @action_button("Reset free-camera offset", CarbonButtonTone::Secondary)
                on(|_activate: On<Activate>, mut cameras: Query<&mut crate::gameplay::player::GameplayCamera>| { if let Ok(mut camera) = cameras.single_mut() { camera.pan_offset = Vec3::ZERO; } })
            ]
        })
    }
}

pub(in crate::ui) fn player_setting_control(
    title: &'static str,
    description: &'static str,
    control: PlayerSettingControl,
    value: f32,
    min: f32,
    max: f32,
    step: f64,
    precision: i32,
) -> impl Scene {
    bsn! {
        Node { width: percent(100), min_width: px(0), flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, align_items: AlignItems::Center, column_gap: px(14), row_gap: px(6) }
        Children [
            Node { width: px(250), min_width: px(170) }
            Children [ @tipped_label(title, description) ]
            --
            @FeathersNumberInput
            template(move |_| Ok(control))
            NumberInputValue::F32(value)
            HardLimit::f32(min..=max)
            NumberInputStep(step)
            NumberInputPrecision(precision)
            Node { flex_grow: 1.0, min_width: px(140) }
            on(player_setting_value_changed)
        ]
    }
}

pub(in crate::ui) fn player_auto_lock_setting() -> impl Scene {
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
            PlayerSettingToggle::CameraAutoLock
            Checked
            on(player_setting_toggle_changed)
            --
            Node { flex_grow: 1.0 }
            Children [
                @tipped_label(
                    "Auto-lock camera while moving",
                    "Recenters the camera when keyboard or click movement begins."
                )
            ]
        ]
    }
}

pub(in crate::ui) fn player_setting_toggle_changed(
    event: On<ValueChange<bool>>,
    controls: Query<&PlayerSettingToggle, With<FeathersCheckbox>>,
    mut settings: ResMut<crate::gameplay::player::PlayerSettings>,
) {
    let Ok(control) = controls.get(event.source) else {
        return;
    };
    match control {
        PlayerSettingToggle::CameraAutoLock => settings.camera_auto_lock = event.value,
    }
}

pub(in crate::ui) fn player_setting_value_changed(
    event: On<ValueChange<f32>>,
    controls: Query<&PlayerSettingControl, With<FeathersNumberInput>>,
    mut settings: ResMut<crate::gameplay::player::PlayerSettings>,
) {
    if !event.value.is_finite() {
        return;
    }
    let Ok(control) = controls.get(event.source) else {
        return;
    };
    match control {
        PlayerSettingControl::PanSensitivity => {
            settings.camera_pan_sensitivity = event.value.clamp(0.0002, 0.01)
        }
        PlayerSettingControl::ZoomSensitivity => {
            settings.camera_zoom_sensitivity = event.value.clamp(0.1, 2.0)
        }
        PlayerSettingControl::PitchSensitivity => {
            settings.camera_pitch_sensitivity = event.value.clamp(0.002, 0.06)
        }
        PlayerSettingControl::WalkSpeed => settings.walk_speed = event.value.clamp(1.0, 12.0),
        PlayerSettingControl::SprintSpeed => settings.sprint_speed = event.value.clamp(1.0, 20.0),
    }
}
fn game_menu_modal() -> impl Scene {
    let spec = WindowSpec::new("Game menu", WindowSize::Compact)
        .with_help(
            "Game menu",
            "The current session is suspended while this menu is open.",
        )
        .closable();
    bsn! {
        @game_window(30, UiLayer::GameMenu, spec, bsn_list! {
            @game_menu_action("Continue", GameMenuAction::Continue, CarbonButtonTone::Primary)
            --
            @action_button("Settings", CarbonButtonTone::Secondary)
            on(|_activate: On<Activate>, mut ui: ResMut<UiStack>| { ui.push(UiLayer::Settings); })
            --
            @game_menu_action("Exit to main menu", GameMenuAction::ExitToMain, CarbonButtonTone::Secondary)
            --
            @game_menu_action("Exit to desktop", GameMenuAction::ExitToDesktop, CarbonButtonTone::Danger)
        })
    }
}

#[derive(Clone, Copy)]
enum GameMenuAction {
    Continue,
    ExitToMain,
    ExitToDesktop,
}

fn game_menu_action(
    label: &'static str,
    action: GameMenuAction,
    tone: CarbonButtonTone,
) -> impl Scene {
    bsn! {
        @action_button(label, tone)
        on(move |_activate: On<Activate>,
            mut ui: ResMut<UiStack>,
            mut next: ResMut<NextState<AppState>>,
            mut exit: MessageWriter<AppExit>| {
            ui.remove(UiLayer::GameMenu);
            match action {
                GameMenuAction::Continue => {}
                GameMenuAction::ExitToMain => {
                    ui.reset();
                    next.set(AppState::MainMenu);
                }
                GameMenuAction::ExitToDesktop => {
                    exit.write(AppExit::Success);
                }
            }
        })
    }
}

fn pause_overlay() -> impl Scene {
    let spec = WindowSpec::new("Paused", WindowSize::Compact)
        .with_help(
            "Paused",
            "The game is paused. Close this window or press the Pause key (P by default) to resume.",
        )
        .closable();
    bsn! {
        @game_window(25, UiLayer::Pause, spec, bsn_list! {
            @action_button("Open game menu", CarbonButtonTone::Secondary)
            on(|_activate: On<Activate>, mut ui: ResMut<UiStack>| {
                ui.push(UiLayer::GameMenu);
            })
        })
    }
}
