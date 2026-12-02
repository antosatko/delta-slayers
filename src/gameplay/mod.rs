//! Gameplay plugin composition and system ordering.

mod billboard;
pub mod bundles;
pub mod controls;
mod environment;
pub(crate) mod exploration;
pub mod facts;
mod npc;
mod occlusion;
mod persistence;
pub(crate) mod pickups;
mod preferences;
mod spawning;
mod systems;
mod vision;
mod world;

pub mod character;
pub mod inventory;
pub mod navmesh;
pub mod notifications;
pub mod player;
pub mod shop;
pub mod zones;

use bevy::{
    gizmos::{AppGizmoBuilder, config::GizmoConfig},
    prelude::*,
};

use crate::{
    app::state::AppState,
    ui::{UiSet, stack::UiStack},
};

pub(crate) use persistence::has_saved_game;
pub(crate) use systems::{ExitRequest, ExitTarget, fast_travel_block};

/// Selects whether a new gameplay session restores the quick-save or starts
/// fresh as the character chosen on the character creation screen.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum GameStartMode {
    #[default]
    QuickLoad,
    NewGame(character::CharacterKind),
}

pub struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.insert_gizmo_config(
            player::TrajectoryGizmoConfigGroup,
            GizmoConfig {
                depth_bias: -1.0,
                render_layers: player::trajectory_render_layers(),
                ..default()
            },
        )
        .register_type::<Name>()
        .register_type::<Mesh3d>()
        .register_type::<MeshMaterial3d<StandardMaterial>>()
        .register_type::<Transform>()
        .register_type::<ChildOf>()
        .register_type::<occlusion::PlayerOccluder>()
        .register_type::<environment::ObjectSizeRank>()
        .register_type::<environment::ObjectRarity>()
        .register_type::<environment::SpawnableObject>()
        .register_type::<environment::ObjectSpawner>()
        .register_type::<inventory::InventoryItem>()
        .register_type::<pickups::PickupAction>()
        .register_type::<pickups::Pickup>()
        .register_type::<zones::ZoneKind>()
        .register_type::<zones::TriggerBox>()
        .register_type::<exploration::ExplorationPortal>()
        .register_type::<navmesh::NavMesh>()
        .register_type::<spawning::SpawnPointKind>()
        .register_type::<spawning::SpawnPoint>()
        .register_type::<billboard::Billboard>()
        .register_type::<billboard::SquashOnMove>()
        .register_type::<vision::Wall>()
        .register_type::<vision::Brush>()
        .init_resource::<vision::VisionModel>()
        .init_resource::<spawning::WorldStartup>()
        .init_resource::<environment::EnvironmentAssets>()
        .init_resource::<zones::NearbyZone>()
        .init_resource::<zones::VisitedZones>()
        .init_resource::<zones::FastTravelRequest>()
        .init_resource::<exploration::NearbyExplorationPortal>()
        .init_resource::<exploration::ExplorationTravelRequest>()
        .init_resource::<exploration::ActiveExplorationMap>()
        .init_resource::<exploration::ExplorationSession>()
        .init_resource::<inventory::InventoryModel>()
        .init_resource::<character::PlayerCharacter>()
        .init_resource::<inventory::InventoryRequest>()
        .init_resource::<facts::WorldFacts>()
        .init_resource::<facts::CheatSettings>()
        .init_resource::<pickups::NearbyPickup>()
        .init_resource::<pickups::PickupRequest>()
        .init_resource::<bundles::NearbyBundle>()
        .init_resource::<bundles::BundleRequest>()
        .add_message::<inventory::GoodsDropped>()
        .add_message::<notifications::GameNotice>()
        .init_resource::<navmesh::ActiveNavMesh>()
        .init_resource::<shop::ShopModel>()
        .init_resource::<shop::ShopRequest>()
        .init_resource::<GameStartMode>()
        .init_resource::<player::MovementTarget>()
        .init_resource::<player::PlayerSettings>()
        .init_resource::<controls::Keybinds>()
        .init_resource::<ExitRequest>()
        .add_systems(Update, systems::exit_on_window_close)
        .add_systems(
            Startup,
            (controls::load_keybinds, preferences::load_settings),
        )
        .add_systems(Last, (controls::save_keybinds, preferences::save_settings))
        .add_systems(Startup, environment::load_assets)
        .add_systems(Update, environment::collect_assets)
        // Navmesh sources need final world-space transforms.
        .add_systems(
            PostUpdate,
            navmesh::build_navmeshes
                .after(bevy::transform::TransformSystems::Propagate)
                .run_if(in_state(AppState::InGame)),
        )
        .add_systems(
            OnEnter(AppState::Loading),
            (world::setup_game, shop::reset_shop, navmesh::reset_navmesh),
        )
        .add_systems(
            Update,
            (
                inventory::apply_inventory_request,
                inventory::keep_items_not_dropped,
                bundles::spawn_dropped_goods,
                bundles::apply_bundle_requests,
                shop::apply_shop_request,
                notifications::notify_capacity_changes,
                facts::record_world_facts,
            )
                .chain()
                .after(UiSet::Input)
                .before(UiSet::Projection)
                .run_if(in_state(AppState::InGame)),
        )
        .add_systems(
            Update,
            spawning::apply_player_spawn_point
                .before(player::follow_camera)
                .run_if(in_state(AppState::InGame)),
        )
        .add_systems(
            Update,
            npc::spawn_npcs
                .after(spawning::apply_player_spawn_point)
                .before(npc::chase_player)
                .run_if(in_state(AppState::InGame)),
        )
        .add_systems(
            Update,
            player::set_move_target_from_cursor
                .after(UiSet::Input)
                .before(player::move_player_to_target)
                .run_if(in_state(AppState::InGame)),
        )
        .add_systems(
            Update,
            (
                player::adjust_camera.run_if(camera_input_enabled),
                player::move_player_to_target.run_if(gameplay_simulation_enabled),
                npc::chase_player.run_if(gameplay_simulation_enabled),
                navmesh::settle_agents_on_navmesh,
                vision::rebuild_vision_model,
                vision::hide_bodies_out_of_sight,
                exploration::apply_tile_materials,
                exploration::sync_ground_height,
                player::follow_camera,
                occlusion::fade_occluding_objects,
                player::draw_move_trajectory.run_if(gameplay_simulation_enabled),
                player::sync_player_visual,
                billboard::animate_moving_sprites,
                billboard::billboard_system,
                zones::zone_detection_system.run_if(gameplay_simulation_enabled),
                exploration::detect_portal.run_if(gameplay_simulation_enabled),
                pickups::update_pickup_states.run_if(gameplay_simulation_enabled),
                pickups::detect_nearby_pickup.run_if(gameplay_simulation_enabled),
                pickups::handle_pickup_request.run_if(gameplay_simulation_enabled),
                (
                    bundles::arm_dropped_bundles,
                    bundles::detect_nearby_bundle,
                    bundles::auto_pickup_bundles,
                )
                    .chain()
                    .run_if(gameplay_simulation_enabled),
            )
                .chain()
                .after(UiSet::Input)
                .before(UiSet::Projection)
                .run_if(in_state(AppState::InGame)),
        )
        .add_systems(
            Update,
            systems::fast_travel
                .run_if(in_state(AppState::InGame))
                .after(player::move_player_to_target)
                .before(UiSet::Projection),
        )
        .add_systems(
            Update,
            exploration::process_travel_request
                .after(exploration::detect_portal)
                .after(systems::fast_travel)
                .after(UiSet::Input)
                .before(UiSet::Projection)
                .run_if(gameplay_simulation_enabled)
                .run_if(in_state(AppState::InGame)),
        )
        .add_systems(
            Update,
            (systems::save_and_quit_key, systems::exit_game)
                .chain()
                .run_if(in_state(AppState::InGame))
                .after(exploration::process_travel_request)
                .after(systems::exit_on_window_close)
                .after(UiSet::Input),
        );
    }
}

fn gameplay_simulation_enabled(ui_state: Res<UiStack>) -> bool {
    gameplay_simulation_allowed(&ui_state)
}

fn camera_input_enabled(ui_state: Res<UiStack>) -> bool {
    camera_input_allowed(&ui_state)
}

fn gameplay_simulation_allowed(ui_state: &UiStack) -> bool {
    !ui_state.paused()
        && !ui_state.game_menu_open()
        && !ui_state.exploration_setup_open()
        && !ui_state.inventory_open()
        && !ui_state.glossary_open()
        && ui_state.active_panel().is_none()
        && !ui_state.bundle_open()
        && !ui_state.fast_travel_open()
}

fn camera_input_allowed(ui_state: &UiStack) -> bool {
    gameplay_simulation_allowed(ui_state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::stack::UiLayer;

    #[test]
    fn opening_inventory_pauses_gameplay_and_camera_input() {
        let mut ui = UiStack::default();
        ui.push(UiLayer::Inventory);

        assert!(!gameplay_simulation_allowed(&ui));
        assert!(!camera_input_allowed(&ui));
    }

    #[test]
    fn pause_and_game_menu_still_suspend_gameplay() {
        let mut ui = UiStack::default();
        ui.push(UiLayer::Pause);
        assert!(!gameplay_simulation_allowed(&ui));

        ui.reset();
        ui.push(UiLayer::GameMenu);
        assert!(!gameplay_simulation_allowed(&ui));
    }

    #[test]
    fn zone_windows_pause_gameplay_like_the_inventory() {
        let mut ui = UiStack::default();
        ui.push(UiLayer::Panel(zones::ZoneKind::Shop));
        assert!(!gameplay_simulation_allowed(&ui));

        ui.remove(UiLayer::Panel(zones::ZoneKind::Shop));
        assert!(gameplay_simulation_allowed(&ui));
    }

    #[test]
    fn the_glossary_pauses_gameplay_until_closed() {
        let mut ui = UiStack::default();
        ui.push(UiLayer::Glossary);
        assert!(!gameplay_simulation_allowed(&ui));

        ui.remove(UiLayer::Glossary);
        assert!(gameplay_simulation_allowed(&ui));
    }

    #[test]
    fn the_fast_travel_window_pauses_gameplay_until_closed() {
        let mut ui = UiStack::default();
        ui.push(UiLayer::FastTravel);
        assert!(!gameplay_simulation_allowed(&ui));

        ui.remove(UiLayer::FastTravel);
        assert!(gameplay_simulation_allowed(&ui));
    }

    #[test]
    fn exploration_setup_suspends_gameplay_until_closed() {
        let mut ui = UiStack::default();
        ui.push(UiLayer::ExplorationSetup);

        assert!(ui.exploration_setup_open());
        assert!(!gameplay_simulation_allowed(&ui));

        ui.remove(UiLayer::ExplorationSetup);
        assert!(gameplay_simulation_allowed(&ui));
    }
}
