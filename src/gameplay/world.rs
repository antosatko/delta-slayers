//! In-game world setup and the world-ready transition.

use bevy::{
    gltf::GltfAssetLabel,
    prelude::*,
    world_serialization::{WorldAssetRoot, WorldInstanceReady},
};

use crate::gameplay::character::{CharacterKind, PlayerCharacter};
use crate::{
    app::state::AppState,
    gameplay::{
        billboard::{BILLBOARD_ALPHA_MODE, Billboard, SquashOnMove},
        exploration::{
            ActiveExplorationMap, ExplorationSession, ExplorationTravelRequest,
            NearbyExplorationPortal,
        },
        facts::WorldFacts,
        inventory::InventoryModel,
        persistence::load_game,
        player::{self, GameplayCamera, Player, PlayerVisual},
        spawning::WorldStartup,
        zones::{FastTravelRequest, NearbyZone, VisitedZones},
    },
    ui::stack::UiStack,
};

/// Eye height used for the player's line of sight, matching the billboard.
const PLAYER_EYE_HEIGHT: f32 = 1.68;
/// Height of the player's billboard; its width follows the character art.
const PLAYER_BILLBOARD_HEIGHT: f32 = PLAYER_EYE_HEIGHT;

pub(super) fn setup_game(
    mut commands: Commands,
    (start_mode, storage, mut character): (
        Res<super::GameStartMode>,
        Res<crate::app::storage::Storage>,
        ResMut<PlayerCharacter>,
    ),
    mut nearby: ResMut<NearbyZone>,
    mut request: ResMut<FastTravelRequest>,
    mut nearby_portal: ResMut<NearbyExplorationPortal>,
    mut travel_request: ResMut<ExplorationTravelRequest>,
    mut active_map: ResMut<ActiveExplorationMap>,
    mut exploration_session: ResMut<ExplorationSession>,
    (mut visited, mut facts): (ResMut<VisitedZones>, ResMut<WorldFacts>),
    mut ui_state: ResMut<UiStack>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut startup: ResMut<WorldStartup>,
    mut movement_target: ResMut<player::MovementTarget>,
    mut inventory: ResMut<InventoryModel>,
) {
    nearby.0 = None;
    movement_target.clear();
    ui_state.reset();
    request.0 = None;
    nearby_portal.0 = None;
    travel_request.0 = None;
    active_map.0 = None;
    exploration_session.0 = None;

    let loaded_game = match *start_mode {
        super::GameStartMode::QuickLoad => load_game(&storage),
        super::GameStartMode::NewGame(_) => None,
    };
    startup.spawn_point_applied = loaded_game.is_some();
    // A quick load without a save starts a new game as the default character.
    *character = PlayerCharacter(match (&loaded_game, *start_mode) {
        (Some(save), _) => save.character,
        (None, super::GameStartMode::NewGame(kind)) => kind,
        (None, super::GameStartMode::QuickLoad) => CharacterKind::default(),
    });

    let (spawn_pos, saved_yaw, initial_pitch, saved_visited, saved_inventory, saved_facts) =
        loaded_game
            .map(|save| {
                (
                    save.position,
                    save.yaw,
                    save.pitch,
                    save.visited_zones,
                    save.inventory,
                    save.facts,
                )
            })
            .unwrap_or_else(|| {
                (
                    Vec3::ZERO,
                    0.0,
                    player::CAMERA_DEFAULT_PITCH,
                    std::collections::HashSet::new(),
                    InventoryModel::default(),
                    WorldFacts::default(),
                )
            });
    visited.0 = saved_visited;
    *inventory = saved_inventory;
    *facts = saved_facts;

    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.95, 0.85),
            illuminance: 12000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
        DespawnOnExit::<AppState>(AppState::InGame),
    ));

    // Preserve the full saved world position, including its elevation.
    let player_rotation = Quat::from_rotation_y(saved_yaw);
    let camera_rotation = player::follow_camera_rotation(saved_yaw, initial_pitch);
    let camera_target = spawn_pos + Vec3::Y * 0.8;
    let camera_position = camera_target - camera_rotation * Vec3::NEG_Z * player::CAMERA_DISTANCE;

    // The player model owns the world-space ground position. The camera and
    // billboard are separate entities so neither affects gameplay queries.
    commands.spawn((
        Transform::from_translation(spawn_pos).with_rotation(player_rotation),
        Player {
            yaw: saved_yaw,
            pitch: initial_pitch,
        },
        super::vision::VisionBody {
            height: PLAYER_EYE_HEIGHT,
            origin_height: 0.0,
        },
        DespawnOnExit::<AppState>(AppState::InGame),
    ));

    commands.spawn((
        Camera3d::default(),
        player::gameplay_camera_render_layers(),
        GameplayCamera {
            distance: player::CAMERA_DISTANCE,
            pan_offset: Vec3::ZERO,
            followed_position: None,
        },
        Transform::from_translation(camera_position).looking_at(camera_target, Vec3::Y),
        DespawnOnExit::<AppState>(AppState::InGame),
    ));

    let billboard = character.0.billboard_size(PLAYER_BILLBOARD_HEIGHT);
    let player_mesh = meshes.add(Rectangle::new(billboard.x, billboard.y));
    let player_material = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load(character.0.art_path())),
        alpha_mode: BILLBOARD_ALPHA_MODE,
        unlit: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(player_mesh),
        MeshMaterial3d(player_material),
        Transform::from_translation(spawn_pos + Vec3::Y * 0.8),
        PlayerVisual,
        Billboard,
        SquashOnMove,
        DespawnOnExit::<AppState>(AppState::InGame),
    ));

    commands
        .spawn((
            WorldAssetRoot(
                asset_server.load(GltfAssetLabel::Scene(0).from_asset("worlds/town-map.glb")),
            ),
            DespawnOnExit::<AppState>(AppState::InGame),
        ))
        .observe(world_instance_ready);
}

fn world_instance_ready(
    _event: On<WorldInstanceReady>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    info!("World scene is ready; entering gameplay");
    next_state.set(AppState::InGame);
}
