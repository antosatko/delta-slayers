//! Visibility, cursor, and minimap projection.

use std::collections::HashMap;

use bevy::{
    feathers::controls::{FeathersCheckbox, FeathersNumberInput, NumberInputValue},
    prelude::*,
    ui::Checked,
    ui_widgets::SliderValue,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use delta_slayers_ui::{CarbonStrings, CarbonText};

use crate::{
    app::state::AppState,
    gameplay::{
        bundles::NearbyBundle,
        exploration::{
            ActiveExplorationMap, Biome, ExplorationTile, NearbyExplorationPortal,
            TILE_RADIUS_METERS, UnreachableTile, hex_center, world_to_axial,
        },
        pickups::NearbyPickup,
        player::{Player, PlayerSettings},
        zones::{NearbyZone, TriggerBox},
    },
    ui::{
        components::{
            DeveloperSettingsContentRoot, DeveloperSettingsPanelState, DeveloperSettingsToggle,
            ExplorationDebugInfoText, ExplorationDebugPanelRoot, ExplorationDebugPanelState,
            ExplorationParameterControl, ExplorationSetupTileCountText, ExplorationSetupViewModel,
            MinimapExplorationDot, MinimapZoneDot, OverlayRoot, PlayerSettingControl,
            PlayerSettingToggle, PopupRoot, UiScaleSlider,
        },
        screens::settings::developer_toggle_label,
        stack::{UiLayer, UiStack},
        strings::number,
    },
};

/// Projection systems run every frame; writing only on change keeps Bevy from
/// re-propagating visibility and re-running layout for unchanged UI.
fn shown(visible: bool) -> Visibility {
    if visible {
        Visibility::Visible
    } else {
        Visibility::Hidden
    }
}

/// Shows each window exactly while its layer is on the UiStack.
pub fn overlay_visibility_projection(
    ui: Res<UiStack>,
    mut roots: Query<(&OverlayRoot, &mut Visibility)>,
    added: Query<(), Added<OverlayRoot>>,
) {
    if !ui.is_changed() && added.is_empty() {
        return;
    }
    for (root, mut visibility) in &mut roots {
        visibility.set_if_neq(shown(ui.contains(root.0)));
    }
}

pub fn popup_visibility_system(
    nearby: Res<NearbyZone>,
    nearby_portal: Res<NearbyExplorationPortal>,
    nearby_pickup: Res<NearbyPickup>,
    nearby_bundle: Res<NearbyBundle>,
    ui: Res<UiStack>,
    mut popups: Query<&mut Visibility, With<PopupRoot>>,
) {
    let visible = (nearby.0.is_some()
        || nearby_portal.0.is_some()
        || nearby_pickup.0.is_some()
        || nearby_bundle.0.is_some())
        && ui.is_empty();
    for mut visibility in &mut popups {
        visibility.set_if_neq(shown(visible));
    }
}

/// Shows the generated map's actual parameters after entering it in debug builds.
pub fn exploration_debug_panel_projection(
    active_map: Res<ActiveExplorationMap>,
    mut panel_state: ResMut<ExplorationDebugPanelState>,
    mut was_active: Local<bool>,
    mut panels: Query<&mut Visibility, With<ExplorationDebugPanelRoot>>,
    mut labels: Query<&mut Text, With<ExplorationDebugInfoText>>,
    strings: Res<CarbonStrings>,
) {
    let is_active = active_map.0.is_some();

    if is_active && !*was_active {
        panel_state.visible = cfg!(debug_assertions);

        if let Some(map) = active_map.0 {
            let config = map.config;
            let tile_count = 1 + 3 * config.radius * (config.radius + 1);
            let details = strings.plain(
                "exploration.debug_details",
                &[
                    ("seed", number(map.seed)),
                    ("radius", number(config.radius)),
                    ("tiles", number(tile_count)),
                    ("tile_radius", number(format!("{TILE_RADIUS_METERS:.2}"))),
                    ("height", number(format!("{:.2}", config.height_multiplier))),
                    ("jump", number(format!("{:.2}", config.max_jump_height))),
                    (
                        "frequency",
                        number(format!("{:.3}", config.terrain_frequency)),
                    ),
                    ("biome", number(format!("{:.3}", config.biome_scale))),
                ],
            );

            for mut label in &mut labels {
                label.0.clone_from(&details);
            }
        }
    }

    if !is_active && panel_state.visible {
        panel_state.visible = false;
    }
    *was_active = is_active;

    for mut panel in &mut panels {
        panel.set_if_neq(shown(panel_state.visible));
    }
}

/// Synchronizes the portal setup window's summary and Feathers inputs with
/// its ViewModel. Its visibility comes from `overlay_visibility_projection`.
pub fn exploration_setup_projection(
    view_model: Res<ExplorationSetupViewModel>,
    mut commands: Commands,
    controls: Query<
        (Entity, &ExplorationParameterControl, &NumberInputValue),
        With<FeathersNumberInput>,
    >,
    mut summaries: Query<&mut Text, With<ExplorationSetupTileCountText>>,
    added: Query<(), Added<ExplorationSetupTileCountText>>,
    strings: Res<CarbonStrings>,
) {
    if !view_model.is_changed() && !strings.is_changed() && added.is_empty() {
        return;
    }

    let config = view_model.config;
    let tile_count = 1 + 3 * config.radius * (config.radius + 1);
    let summary = strings.plain(
        "exploration.map_summary",
        &[
            ("tiles", number(tile_count)),
            (
                "across",
                number(format!(
                    "{:.0}",
                    config.radius as f32 * TILE_RADIUS_METERS * 3.0
                )),
            ),
        ],
    );
    for mut text in &mut summaries {
        if text.0 != summary {
            text.0.clone_from(&summary);
        }
    }

    for (entity, control, current) in &controls {
        let next = match control {
            ExplorationParameterControl::Seed => NumberInputValue::I64(
                config
                    .seed
                    .map_or(0, |seed| seed.min(i64::MAX as u64) as i64),
            ),
            ExplorationParameterControl::Radius => NumberInputValue::I64(config.radius as i64),
            ExplorationParameterControl::HeightMultiplier => {
                NumberInputValue::F32(config.height_multiplier)
            }
            ExplorationParameterControl::TerrainFrequency => {
                NumberInputValue::F32(config.terrain_frequency)
            }
            ExplorationParameterControl::BiomeScale => NumberInputValue::F32(config.biome_scale),
            ExplorationParameterControl::MaxJumpHeight => {
                NumberInputValue::F32(config.max_jump_height)
            }
        };

        if *current != next {
            commands.entity(entity).insert(next);
        }
    }
}

/// Whether Settings is showing: the in-game window or the main menu's screen.
fn settings_open(ui: &UiStack, state: AppState) -> bool {
    match state {
        AppState::InGame => ui.contains(UiLayer::Settings),
        AppState::Settings => true,
        _ => false,
    }
}

/// Shows the Developer section while it is expanded and names what its
/// toggle does; it collapses whenever Settings is not showing.
pub fn developer_settings_projection(
    ui: Res<UiStack>,
    app_state: Res<State<AppState>>,
    mut state: ResMut<DeveloperSettingsPanelState>,
    mut content: Query<&mut Node, With<DeveloperSettingsContentRoot>>,
    mut toggles: Query<&mut CarbonText, With<DeveloperSettingsToggle>>,
) {
    if !settings_open(&ui, *app_state.get()) && state.expanded {
        state.expanded = false;
    }
    let display = if state.expanded {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut content {
        if node.display != display {
            node.display = display;
        }
    }
    let label = developer_toggle_label(state.expanded);
    for mut text in &mut toggles {
        if text.0 != label {
            text.0 = label;
        }
    }
}

/// Applies the UI scale setting, but not while the left mouse button is
/// held: dragging the UI scale slider would otherwise resize the slider
/// under the pointer on every step.
pub fn apply_ui_scale(
    settings: Res<PlayerSettings>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut scale: ResMut<UiScale>,
) {
    if mouse.pressed(MouseButton::Left) {
        return;
    }
    if scale.0 != settings.ui_scale {
        scale.0 = settings.ui_scale;
    }
}

pub fn player_settings_projection(
    settings: Res<PlayerSettings>,
    cheats: Res<crate::gameplay::facts::CheatSettings>,
    controls: Query<(Entity, &PlayerSettingControl, &NumberInputValue), With<FeathersNumberInput>>,
    toggles: Query<(Entity, &PlayerSettingToggle, Has<Checked>), With<FeathersCheckbox>>,
    sliders: Query<(Entity, &SliderValue), With<UiScaleSlider>>,
    added: Query<(), Or<(Added<PlayerSettingControl>, Added<UiScaleSlider>)>>,
    added_toggles: Query<(), Added<PlayerSettingToggle>>,
    mut commands: Commands,
) {
    if !settings.is_changed()
        && !cheats.is_changed()
        && added.is_empty()
        && added_toggles.is_empty()
    {
        return;
    }
    let percent = settings.ui_scale * 100.0;
    for (entity, value) in &sliders {
        if value.0 != percent {
            commands.entity(entity).insert(SliderValue(percent));
        }
    }
    for (entity, control, current) in &controls {
        let value = match control {
            PlayerSettingControl::ZoomSpeed => settings.camera_zoom_speed,
        };
        let next = NumberInputValue::F32(value);
        if *current != next {
            commands.entity(entity).insert(next);
        }
    }

    for (entity, control, is_checked) in &toggles {
        let should_be_checked = match control {
            PlayerSettingToggle::CameraAutoLock => settings.camera_auto_lock,
            PlayerSettingToggle::Navigation => settings.navigation_enabled,
            PlayerSettingToggle::AutoPickupBundles => settings.auto_pickup_bundles,
            PlayerSettingToggle::RevealAll => cheats.reveal_all,
        };
        if is_checked != should_be_checked {
            if should_be_checked {
                commands.entity(entity).insert(Checked);
            } else {
                commands.entity(entity).remove::<Checked>();
            }
        }
    }
}

pub fn sync_cursor(mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>) {
    cursor.visible = true;
    cursor.grab_mode = CursorGrabMode::None;
}

/// Exploration tiles by axial coordinate, rebuilt only when tiles are spawned
/// or despawned instead of every frame.
#[derive(Default)]
pub struct MinimapTileIndex {
    tiles: HashMap<(i32, i32), (Biome, bool)>,
}

fn set_node_position(node: &mut Mut<Node>, left: f32, top: f32) {
    let (left, top) = (px(left), px(top));
    if node.left != left || node.top != top {
        node.left = left;
        node.top = top;
    }
}

pub fn update_minimap(
    player: Query<&Transform, With<Player>>,
    zones: Query<(&GlobalTransform, &TriggerBox)>,
    active_map: Res<ActiveExplorationMap>,
    exploration_tiles: Query<(&ExplorationTile, Has<UnreachableTile>)>,
    changed_tiles: Query<(), Or<(Added<ExplorationTile>, Added<UnreachableTile>)>>,
    mut removed_tiles: RemovedComponents<ExplorationTile>,
    mut tile_index: Local<MinimapTileIndex>,
    mut town_dots: Query<
        (
            &MinimapZoneDot,
            &mut Node,
            &mut Visibility,
            &mut Text,
            &mut TextColor,
        ),
        Without<MinimapExplorationDot>,
    >,
    mut exploration_dots: Query<
        (
            &MinimapExplorationDot,
            &mut Node,
            &mut Visibility,
            &mut BackgroundColor,
        ),
        Without<MinimapZoneDot>,
    >,
) {
    if !changed_tiles.is_empty() || removed_tiles.read().count() > 0 {
        tile_index.tiles = exploration_tiles
            .iter()
            .map(|(tile, unreachable)| ((tile.q, tile.r), (tile.biome, unreachable)))
            .collect();
    }

    let Ok(player_transform) = player.single() else {
        for (_, _, mut visibility, _, _) in &mut town_dots {
            visibility.set_if_neq(Visibility::Hidden);
        }
        for (_, _, mut visibility, _) in &mut exploration_dots {
            visibility.set_if_neq(Visibility::Hidden);
        }
        return;
    };

    let player_position = player_transform.translation;
    let player_forward = *player_transform.forward();
    let map = active_map.0;

    for (dot, mut node, mut visibility, mut text, mut color) in &mut town_dots {
        let zone = map
            .is_none()
            .then(|| zones.iter().find(|(_, zone)| zone.kind == dot.0))
            .flatten();
        let Some((transform, _)) = zone else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };

        let relative = transform.translation() - player_position;
        let distance = Vec2::new(relative.x, relative.z).length();
        let (x, y) = minimap_position(relative, player_forward);
        let marker_center = Vec2::new(x + 7.0, y + 7.0);
        let direction = Vec2::new(
            relative.dot(minimap_right(player_forward)),
            -relative.dot(minimap_forward(player_forward)),
        )
        .normalize_or_zero();

        let inside_minimap = marker_center.distance(Vec2::splat(60.0)) <= MINIMAP_POI_RADIUS;
        let (position, glyph) = if inside_minimap {
            (marker_center, "•")
        } else {
            (
                Vec2::splat(60.0) + direction * MINIMAP_POI_RADIUS,
                minimap_direction_glyph(relative, player_forward),
            )
        };

        visibility.set_if_neq(Visibility::Visible);
        set_node_position(
            &mut node,
            position.x - MINIMAP_POI_MARKER_HALF_SIZE,
            position.y - MINIMAP_POI_MARKER_HALF_SIZE,
        );
        if text.0 != glyph {
            text.0 = glyph.to_owned();
        }
        let next_color = color.0.with_alpha(poi_marker_opacity(distance));
        if color.0 != next_color {
            color.0 = next_color;
        }
    }

    let Some(map) = map else {
        for (_, _, mut visibility, _) in &mut exploration_dots {
            visibility.set_if_neq(Visibility::Hidden);
        }
        return;
    };

    let local_player = player_position - map.origin;
    let (center_q, center_r) = world_to_axial(
        Vec2::new(local_player.x, local_player.z),
        TILE_RADIUS_METERS,
    );

    for (dot, mut node, mut visibility, mut background) in &mut exploration_dots {
        let coordinates = (center_q + dot.0, center_r + dot.1);
        let Some((biome, unreachable)) = tile_index.tiles.get(&coordinates) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };

        let center = hex_center(coordinates.0, coordinates.1, TILE_RADIUS_METERS);
        let relative = Vec3::new(center.x - local_player.x, 0.0, center.y - local_player.z);
        let (x, y) = minimap_position_with_scale(relative, player_forward, 1.55);

        let marker_center = Vec2::new(x + 3.0, y + 3.0);
        if !(0.0..=114.0).contains(&x)
            || !(0.0..=114.0).contains(&y)
            || marker_center.distance(Vec2::splat(60.0)) > 53.0
        {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }

        visibility.set_if_neq(Visibility::Visible);
        set_node_position(&mut node, x, y);
        background.set_if_neq(BackgroundColor(if *unreachable {
            Color::srgb(0.82, 0.18, 0.16)
        } else {
            biome.minimap_color()
        }));
    }
}

const MINIMAP_POI_RADIUS: f32 = 48.0;
const MINIMAP_POI_MARKER_HALF_SIZE: f32 = 7.0;
const POI_FULL_OPACITY_DISTANCE: f32 = 24.0;
const POI_FADE_DISTANCE: f32 = 100.0;
const POI_MIN_OPACITY: f32 = 0.18;

fn poi_marker_opacity(distance: f32) -> f32 {
    if distance <= POI_FULL_OPACITY_DISTANCE {
        return 1.0;
    }

    let fade = ((distance - POI_FULL_OPACITY_DISTANCE)
        / (POI_FADE_DISTANCE - POI_FULL_OPACITY_DISTANCE))
        .clamp(0.0, 1.0);
    1.0 - fade * (1.0 - POI_MIN_OPACITY)
}

fn minimap_forward(player_forward: Vec3) -> Vec3 {
    let horizontal = Vec3::new(player_forward.x, 0.0, player_forward.z);
    if horizontal.length_squared() < 1e-6 {
        Vec3::NEG_Z
    } else {
        horizontal.normalize()
    }
}

fn minimap_right(player_forward: Vec3) -> Vec3 {
    minimap_forward(player_forward).cross(Vec3::Y).normalize()
}

/// Returns an eight-way arrow in minimap coordinates, where north is up.
fn minimap_direction_glyph(relative: Vec3, player_forward: Vec3) -> &'static str {
    const ARROWS: [&str; 8] = ["↑", "↗", "→", "↘", "↓", "↙", "←", "↖"];

    let forward = minimap_forward(player_forward);
    let right = forward.cross(Vec3::Y).normalize();
    let screen_direction = Vec2::new(relative.dot(right), -relative.dot(forward));
    if screen_direction.length_squared() < 1e-6 {
        return ARROWS[0];
    }

    let angle = screen_direction.x.atan2(-screen_direction.y);
    let sector = (angle / std::f32::consts::FRAC_PI_4).round() as i32;
    ARROWS[sector.rem_euclid(8) as usize]
}

/// Projects a world-space offset into a player-oriented minimap.
///
/// The player's horizontal forward direction always points toward the top
/// edge of the map; the right vector defines its horizontal axis.
fn minimap_position(relative: Vec3, player_forward: Vec3) -> (f32, f32) {
    let (x, y) = minimap_position_with_scale(relative, player_forward, 3.0);
    (x - 4.0, y - 4.0)
}

fn minimap_position_with_scale(relative: Vec3, player_forward: Vec3, scale: f32) -> (f32, f32) {
    let mut forward = player_forward;
    forward.y = 0.0;
    if forward.length_squared() < 1e-6 {
        forward = Vec3::NEG_Z;
    } else {
        forward = forward.normalize();
    }

    let right = forward.cross(Vec3::Y).normalize();
    let map_x = 60.0 + relative.dot(right) * scale - 3.0;
    let map_y = 60.0 - relative.dot(forward) * scale - 3.0;
    (map_x, map_y)
}

#[cfg(test)]
mod minimap_tests {
    use super::*;

    #[test]
    fn forward_is_always_at_the_top_of_the_minimap() {
        let north_facing = Vec3::NEG_Z;
        let east_facing = Vec3::X;

        let north = minimap_position(Vec3::NEG_Z * 10.0, north_facing);
        let east = minimap_position(Vec3::X * 10.0, east_facing);

        assert!(north.1 < 60.0);
        assert!(east.1 < 60.0);
    }

    #[test]
    fn right_of_player_is_always_on_the_right_of_the_minimap() {
        let north_facing = Vec3::NEG_Z;
        let east_facing = Vec3::X;

        let north_right = minimap_position(Vec3::X * 10.0, north_facing);
        let east_right = minimap_position(Vec3::Z * 10.0, east_facing);

        assert!(north_right.0 > 60.0);
        assert!(east_right.0 > 60.0);
    }

    #[test]
    fn poi_arrow_points_toward_north_relative_to_player_heading() {
        assert_eq!(minimap_direction_glyph(Vec3::NEG_Z, Vec3::NEG_Z), "↑");
        assert_eq!(minimap_direction_glyph(Vec3::NEG_Z, Vec3::X), "←");
    }

    #[test]
    fn poi_arrow_points_right_for_a_point_east_of_north_facing_player() {
        assert_eq!(minimap_direction_glyph(Vec3::X, Vec3::NEG_Z), "→");
    }

    #[test]
    fn poi_opacity_is_full_below_threshold_and_fades_with_distance() {
        assert_eq!(poi_marker_opacity(POI_FULL_OPACITY_DISTANCE), 1.0);
        assert!(poi_marker_opacity(60.0) < 1.0);
        assert_eq!(poi_marker_opacity(POI_FADE_DISTANCE), POI_MIN_OPACITY);
        assert_eq!(poi_marker_opacity(500.0), POI_MIN_OPACITY);
    }
}

#[cfg(test)]
mod developer_settings_tests {
    use super::*;

    #[test]
    fn settings_count_as_open_in_game_only_while_the_window_is() {
        let mut ui = UiStack::default();
        assert!(!settings_open(&ui, AppState::InGame));
        assert!(settings_open(&ui, AppState::Settings));
        assert!(!settings_open(&ui, AppState::MainMenu));

        ui.push(UiLayer::Settings);
        assert!(settings_open(&ui, AppState::InGame));
    }
}
