use bevy::{
    app::Propagate,
    feathers::{
        controls::{
            FeathersNumberInput, HardLimit, NumberInputPrecision, NumberInputStep, NumberInputValue,
        },
        display::{label, label_dim},
        focus::FocusIndicator,
        theme::{SurfaceLevel, ThemeContext},
    },
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui::RelativeCursorPosition,
    ui_widgets::{Activate, ValueChange},
};
use delta_slayers_ui::{
    CarbonButtonTone, CarbonDropTarget, CarbonItemDrag, CarbonItemDropped, CarbonReference,
    CarbonReferenceTrigger, CarbonText, CarbonTheme, WindowSize, WindowSpec, action_button,
    eyebrow_text, item_grid, item_grid_cell, item_grid_tile, key_badge, muted_text, panel,
    paper_doll, paper_doll_slot_with, resource_cell, resource_grid, section_header,
    section_header_with_tip, tip_marker, window_actions, window_columns, window_columns_scrolling,
    window_section, window_summary,
};

use crate::{
    app::state::AppState,
    gameplay::{
        ExitRequest, ExitTarget,
        character::CharacterKind,
        controls::{ActionInput, InputAction},
        exploration::{ExplorationPortal, ExplorationTravelRequest, PortalAction},
        inventory::{
            GearSlot, InventoryAction, InventoryModel, InventoryRequest, ItemPlace, ResourceKind,
        },
        zones::ZoneKind,
    },
    ui::{
        components::{
            ActionKeyText, ExplorationDebugInfoText, ExplorationDebugPanelRoot,
            ExplorationDebugPanelState, ExplorationParameterControl, ExplorationSetupTileCountText,
            ExplorationSetupViewModel, MinimapExplorationDot, MinimapZoneDot,
            PopupConfirmRequested, PopupRoot,
        },
        glossary::RESOURCES,
        interaction::{INTERACTION_ROWS, InteractionKey, InteractionLabel, InteractionRow},
        inventory::{
            BagCell, DropCapacityText, DropCell, DropControl, DropMode, DropResourceAmount,
            DropResourceCell, GridContents, GrowingGrid, ITEM_GRID_COLUMNS, InventoryCapacityText,
            InventoryResourceAmountText, InventoryStatusText, ItemSource, OwnedItemAmount,
            OwnedItemArt, OwnedItemName, OwnedItemSlot, PLACEHOLDER_RESOURCES, PlacedItem,
            PlacedItemAmount, PlacedItemArt, PlacedItemName, bulk_amount, request_item_move,
            resource_icon, resource_reference, toggle_drop_mark,
        },
        items::ItemCard,
        paper_doll::{CharacterDoll, DOLL_SIDEBAR_WIDTH, doll_layout, gear_icon, gear_label},
        stack::{UiLayer, UiStack},
        strings::resource_key,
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
        @super::bundle::bundle_panel()
        --
        @guild_panel()
        --
        @interaction_prompt()
        --
        @super::fast_travel::fast_travel_panel()
        --
        @minimap()
        --
        @exploration_debug_panel()
        --
        @exploration_setup_panel()
        --
        @inventory_scene()
        --
        @super::settings::settings_panel()
        --
        @super::keybinds::keybinds_panel()
        --
        @super::glossary::glossary_panel()
        --
        @game_menu_modal()
        --
        @pause_overlay()
        --
        @super::notifications::notifications()
    }
}

fn guild_panel() -> impl Scene {
    let spec = WindowSpec::new("guild.title", WindowSize::Large)
        .with_help("guild.help_title", "guild.help")
        .closable();
    bsn! {
        @game_window(10, UiLayer::Panel(ZoneKind::Guild), spec, bsn_list! {
            @window_summary(bsn_list! {
                @eyebrow_text("guild.not_available")
            })
            --
            @window_columns(
                bsn_list! {
                    @panel(percent(100))
                    Children [
                        @section_header("guild.board")
                        --
                        @muted_text("guild.no_contracts", 13.0)
                    ]
                },
                bsn_list! {
                    @panel(percent(100))
                    Children [
                        @section_header("guild.services")
                        --
                        @muted_text("guild.services_text", 13.0)
                    ]
                }
            )
        })
    }
}
/// The interaction prompt at the bottom of the screen: one row per thing in
/// reach (`ui/interaction.rs`), stacked in a column.
fn interaction_prompt() -> impl Scene {
    let rows: Vec<_> = (0..INTERACTION_ROWS).map(interaction_row).collect();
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
                padding: UiRect::all(px(8)),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                border_radius: BorderRadius::all(px(8)),
            }
            template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel)))
            Children [
                {rows}
            ]
        ]
    }
}

/// Row `index` of the interaction prompt: the Interact key (on the first row
/// only, the one the key acts on), what the row does, and its Use button.
/// `sync_interaction_prompt` fills, shows, and outlines it.
fn interaction_row(index: usize) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            min_width: px(0),
            padding: UiRect::axes(px(8), px(5)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(6)),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(10),
        }
        InteractionRow(index)
        Children [
            @key_badge(bsn! { Text("E") ActionKeyText(InputAction::Interact) })
            InteractionKey(index)
            --
            Text("")
            InteractionLabel(index)
            Node { flex_grow: 1.0, min_width: px(0) }
            TextFont { font_size: px(13) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
            --
            @action_button("prompt.use", CarbonButtonTone::Primary)
            Node { flex_shrink: 0.0 }
            on(move |_activate: On<Activate>, mut request: ResMut<PopupConfirmRequested>| {
                request.0 = Some(index);
            })
        ]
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
fn exploration_setup_panel() -> impl Scene {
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
    let spec = WindowSpec::new("inventory.title", WindowSize::Large)
        .with_help("inventory.help_title", "inventory.help")
        .closable();
    bsn! {
        @game_window(12, UiLayer::Inventory, spec, bsn_list! {
            @window_summary(bsn_list! {
                Text("")
                CarbonText("inventory.capacity")
                TextFont { font_size: px(13) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                --
                Text("")
                InventoryCapacityText
                TextFont { font_size: px(20) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
                --
                Text("")
                InventoryStatusText
                TextFont { font_size: px(13) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
            })
            --
            @window_columns_scrolling(
                DOLL_SIDEBAR_WIDTH,
                bsn_list! { @character_panel() },
                bsn_list! { @resources_panel() -- @inventory_items() }
            )
        })
    }
}
fn character_panel() -> impl Scene {
    let dolls: Vec<_> = CharacterKind::ALL.into_iter().map(character_doll).collect();
    bsn! {
        @panel(percent(100))
        Children [
            @section_header("inventory.character")
            --
            {dolls}
        ]
    }
}

/// Inventory resource columns; the panel spans the window's main column.
const INVENTORY_RESOURCE_COLUMNS: u16 = 4;

/// One character's portrait with its gear slots (`doll_layout`). Every
/// character's doll is built; `sync_character_doll` shows the player's.
fn character_doll(kind: CharacterKind) -> impl Scene {
    let layout = doll_layout(kind);
    let slots: Vec<_> = layout
        .slots
        .into_iter()
        .map(|(slot, center)| gear_slot(slot, center, layout.slot_size))
        .collect();
    bsn! {
        @paper_doll(kind.art_path(), layout.canvas, layout.portrait, slots)
        CharacterDoll(kind)
    }
}

/// A gear slot over the portrait. It shows its equipped item as a draggable
/// tile and accepts items dropped on it; a taken slot swaps.
fn gear_slot(slot: GearSlot, center: Vec2, size: f32) -> impl Scene {
    let source = ItemSource::Gear(slot);
    bsn! {
        @paper_doll_slot_with(gear_label(slot), gear_icon(slot), center, size, bsn_list! {
            @placed_item_tile(source)
        })
        CarbonDropTarget
        TabIndex(0)
        FocusIndicator
        on(move |dropped: On<CarbonItemDropped>, tiles: Query<&PlacedItem>, model: Res<InventoryModel>, mut request: ResMut<InventoryRequest>| {
            request_item_move(ItemPlace::Gear(slot), &dropped, &tiles, &model, &mut request);
        })
    }
}

/// A draggable gear or "to drop" tile, filled and shown by `sync_placed_items`.
fn placed_item_tile(source: ItemSource) -> impl Scene {
    bsn! {
        @item_grid_tile(
            bsn! { PlacedItemArt(source) },
            bsn! { Text("") PlacedItemName(source) },
            bsn! { Text("") PlacedItemAmount(source) },
        )
        PlacedItem(source)
        ItemCard(source)
        @click_to_mark()
    }
}

/// In drop mode, a click on an item tile marks one item of its stack to drop
/// or, in the drop zone, puts one back; ten or a hundred with the bulk
/// modifiers held (`toggle_drop_mark`, `bulk_amount`).
fn click_to_mark() -> impl Scene {
    bsn! {
        on(|click: On<PointerClick>, input: ActionInput, mode: Res<DropMode>, tiles: Query<&PlacedItem>, model: Res<InventoryModel>, mut request: ResMut<InventoryRequest>| {
            if click.button == PointerButton::Primary {
                toggle_drop_mark(click.entity, bulk_amount(&input), &mode, &tiles, &model, &mut request);
            }
        })
    }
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
                    resource_key(kind),
                    entry.highlight,
                    bsn! { Text("0") InventoryResourceAmountText(kind) },
                )
                CarbonReferenceTrigger(trigger)
                // In drop mode, a click marks some of the resource to drop.
                on(move |click: On<PointerClick>, input: ActionInput, mode: Res<DropMode>, mut request: ResMut<InventoryRequest>| {
                    if click.button == PointerButton::Primary && mode.open {
                        request.0.push(InventoryAction::MarkResource(kind, bulk_amount(&input)));
                    }
                })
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
            @section_header_with_tip("inventory.resources", RESOURCES)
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
            @label("")
            CarbonText(title)
            --
            @tip_marker(CarbonReference::tip(title, description))
        ]
    }
}

/// Carried items as a grid of cells, one item per cell (items do not
/// stack). The bag has no slot limit: `sync_item_grids` adds cells so the grid
/// fits the items (`bag_cells`); the inventory's right column scrolls as a
/// whole. `sync_owned_items` fills the tiles and hides those without an
/// item, so empty cells stay visible. Dropping an item anywhere on the grid
/// puts it in the bag. The drop zone above the bag appears while an item is
/// dragged; items dropped in it are marked to drop and listed there until
/// Drop is pressed.
fn inventory_items() -> impl Scene {
    bsn! {
        @panel(percent(100))
        Children [
            @drop_zone()
            --
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(10),
            }
            Children [
                @section_header("inventory.carried")
                --
                @action_button("inventory.drop_open", CarbonButtonTone::Secondary)
                Node { flex_shrink: 0.0 }
                DropControl::OpenButton
                on(|_activate: On<Activate>, mut mode: ResMut<DropMode>| {
                    mode.open = true;
                })
            ]
            --
            @item_grid(ITEM_GRID_COLUMNS, bsn_list! {})
            GrowingGrid::new(GridContents::Bag)
            CarbonDropTarget
            TabIndex(0)
            FocusIndicator
            on(|dropped: On<CarbonItemDropped>, tiles: Query<&PlacedItem>, model: Res<InventoryModel>, mut request: ResMut<InventoryRequest>| {
                request_item_move(ItemPlace::Carried, &dropped, &tiles, &model, &mut request);
            })
        ]
    }
}

/// Cell `slot` of the bag, showing carried stack `slot`. `sync_item_grids`
/// adds these as the bag fills.
pub(in crate::ui) fn bag_cell(slot: usize) -> impl Scene {
    bsn! {
        @item_grid_cell(bsn_list! {
            @item_grid_tile(
                bsn! { OwnedItemArt(slot) },
                bsn! { Text("") OwnedItemName(slot) },
                bsn! { Text("") OwnedItemAmount(slot) },
            )
            OwnedItemSlot(slot)
            PlacedItem(ItemSource::Carried(slot))
            ItemCard(ItemSource::Carried(slot))
            @click_to_mark()
        })
        BagCell(slot)
    }
}

/// Items on their way out, set apart from the bag: a danger-tinted box with
/// its own title, Cancel and Drop, and the marked stacks. "Drop items" opens
/// it; then clicking items marks their stacks (`toggle_drop_mark`), and items
/// can also be dragged in. It also shows while an item is dragged, so it can
/// be dropped there. `sync_drop_controls` shows its parts.
fn drop_zone() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            flex_direction: FlexDirection::Column,
        }
        DropControl::Zone
        template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().danger_background)))
        template(|ctx| Ok(BorderColor::all(ctx.resource::<CarbonTheme>().danger)))
        Children [
            // The drop target fills the box; Carbon colours its own
            // (otherwise transparent) border while an item is over it.
            Node {
                width: percent(100),
                padding: UiRect::all(px(8)),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(7)),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
            }
            CarbonDropTarget
            on(|dropped: On<CarbonItemDropped>, tiles: Query<&PlacedItem>, model: Res<InventoryModel>, mut request: ResMut<InventoryRequest>, mut mode: ResMut<DropMode>| {
                request_item_move(ItemPlace::ToDrop, &dropped, &tiles, &model, &mut request);
                mode.open = true;
            })
            Children [
                Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(8),
                }
                Children [
                    Text("inventory.to_drop")
                    CarbonText("inventory.to_drop")
                    TextFont { font_size: px(15) }
                    template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().danger)))
                    --
                    Text("")
                    DropCapacityText
                    Node { flex_grow: 1.0 }
                    TextFont { font_size: px(13) }
                    template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                    --
                    @action_button("inventory.drop_cancel", CarbonButtonTone::Secondary)
                    Node { flex_shrink: 0.0 }
                    on(|_activate: On<Activate>, drag: Res<CarbonItemDrag>, mut request: ResMut<InventoryRequest>, mut mode: ResMut<DropMode>| {
                        if !drag.is_active() {
                            request.0.push(InventoryAction::KeepMarked);
                            mode.open = false;
                        }
                    })
                    --
                    @drop_button()
                ]
                --
                @muted_text("inventory.drop_empty", 13.0)
                DropControl::EmptyHint
                --
                @drop_panel()
            ]
        ]
    }
}

/// Drops the marked stacks and closes the drop zone. Items dragged onto it
/// land in the zone around it.
fn drop_button() -> impl Scene {
    bsn! {
        @action_button("inventory.drop", CarbonButtonTone::Danger)
        Node { flex_shrink: 0.0 }
        // A keyboard-held item activates the button to be dropped on the
        // zone; Carbon handles that, so only a plain press drops the marked
        // items.
        on(|_activate: On<Activate>, drag: Res<CarbonItemDrag>, mut request: ResMut<InventoryRequest>, mut mode: ResMut<DropMode>| {
            if !drag.is_active() {
                request.0.push(InventoryAction::DropMarked);
                mode.open = false;
            }
        })
    }
}

/// Stacks marked to drop, one cell each, and how to take one back; shown
/// while any are marked. The grid grows with them (`sync_item_grids`) and is
/// focusable so a keyboard-held item can be put down in the zone.
fn drop_panel() -> impl Scene {
    let marked_resources: Vec<_> = ResourceKind::ALL.into_iter().map(marked_resource).collect();
    bsn! {
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
        }
        DropControl::Marked
        Children [
            @muted_text("inventory.drop_hint", 13.0)
            --
            @resource_grid(INVENTORY_RESOURCE_COLUMNS, marked_resources)
            --
            // Shown and hidden through this wrapper: showing a node sets
            // `Display::Flex`, which would turn the grid into a flex row.
            Node { width: percent(100), flex_direction: FlexDirection::Column }
            DropControl::MarkedItems
            Children [
                @item_grid(ITEM_GRID_COLUMNS, bsn_list! {})
                GrowingGrid::new(GridContents::ToDrop)
                TabIndex(0)
                FocusIndicator
            ]
        ]
    }
}

/// A resource marked to drop and how much; in drop mode a click takes some
/// back (one, or ten or a hundred with the bulk modifiers).
fn marked_resource(kind: ResourceKind) -> Box<dyn Scene> {
    let entry = *resource_reference(kind);
    Box::new(bsn! {
        @resource_cell(
            resource_icon(kind),
            resource_key(kind),
            entry.highlight,
            bsn! { Text("") DropResourceAmount(kind) },
        )
        DropResourceCell(kind)
        on(move |click: On<PointerClick>, input: ActionInput, mode: Res<DropMode>, mut request: ResMut<InventoryRequest>| {
            if click.button == PointerButton::Primary && mode.open {
                request.0.push(InventoryAction::UnmarkResource(kind, bulk_amount(&input)));
            }
        })
    })
}

/// Cell `slot` of the "to drop" grid, showing marked stack `slot`.
/// `sync_item_grids` adds these as stacks are marked.
pub(in crate::ui) fn drop_cell(slot: usize) -> impl Scene {
    bsn! {
        @item_grid_cell(bsn_list! { @placed_item_tile(ItemSource::ToDrop(slot)) })
        DropCell(slot)
    }
}

fn game_menu_modal() -> impl Scene {
    let spec = WindowSpec::new("game_menu.title", WindowSize::Compact)
        .with_help("game_menu.title", "game_menu.help")
        .closable();
    bsn! {
        @game_window(30, UiLayer::GameMenu, spec, bsn_list! {
            @game_menu_action("game_menu.continue", GameMenuAction::Continue, CarbonButtonTone::Primary)
            --
            @action_button("game_menu.settings", CarbonButtonTone::Secondary)
            on(|_activate: On<Activate>, mut ui: ResMut<UiStack>| { ui.push(UiLayer::Settings); })
            --
            @action_button("game_menu.glossary", CarbonButtonTone::Secondary)
            on(|_activate: On<Activate>, mut ui: ResMut<UiStack>| { ui.push(UiLayer::Glossary); })
            --
            @game_menu_action("game_menu.exit_main", GameMenuAction::ExitToMain, CarbonButtonTone::Secondary)
            --
            @game_menu_action("game_menu.exit_desktop", GameMenuAction::ExitToDesktop, CarbonButtonTone::Danger)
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
            mut exit: ResMut<ExitRequest>| {
            ui.remove(UiLayer::GameMenu);
            // Leaving saves first; gameplay carries the exit out.
            exit.0 = match action {
                GameMenuAction::Continue => None,
                GameMenuAction::ExitToMain => Some(ExitTarget::MainMenu),
                GameMenuAction::ExitToDesktop => Some(ExitTarget::Desktop),
            };
        })

    }
}

fn pause_overlay() -> impl Scene {
    let spec = WindowSpec::new("pause.title", WindowSize::Compact)
        .with_help("pause.title", "pause.help")
        .closable();
    bsn! {
        @game_window(25, UiLayer::Pause, spec, bsn_list! {
            @action_button("pause.open_menu", CarbonButtonTone::Secondary)
            on(|_activate: On<Activate>, mut ui: ResMut<UiStack>| {
                ui.push(UiLayer::GameMenu);
            })
        })
    }
}
