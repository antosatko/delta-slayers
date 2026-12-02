//! Gameplay actions such as fast travel, and leaving the game (`ExitRequest`:
//! save, then go to the main menu or quit).

use bevy::{prelude::*, window::WindowCloseRequested};

use crate::{
    app::state::AppState,
    gameplay::controls::{ActionInput, InputAction},
    gameplay::{
        exploration::ActiveExplorationMap,
        inventory::InventoryModel,
        notifications::{FastTravelBlock, GameNotice},
        persistence::GameSnapshot,
        player::{MovementTarget, Player},
        zones::{FastTravelRequest, TriggerBox},
    },
    ui::stack::UiStack,
};

/// Where leaving the current game goes. Leaving always saves first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitTarget {
    MainMenu,
    Desktop,
}

/// Asks gameplay to save and leave the current game; `exit_game` carries it
/// out. The game menu writes it, as do the Save and quit key and closing the
/// game window.
#[derive(Resource, Debug, Default)]
pub struct ExitRequest(pub Option<ExitTarget>);

pub(super) fn fast_travel(
    mut request: ResMut<FastTravelRequest>,
    mut movement_target: ResMut<MovementTarget>,
    mut player: Query<&mut Transform, With<Player>>,
    zones: Query<(&GlobalTransform, &TriggerBox)>,
    active_map: Res<ActiveExplorationMap>,
    inventory: Res<InventoryModel>,
    mut notices: MessageWriter<GameNotice>,
) {
    let Some(kind) = request.0.take() else {
        return;
    };
    if let Some(reason) = fast_travel_block(&active_map, &inventory) {
        notices.write(GameNotice::FastTravelBlocked(reason));
        return;
    }

    let destination = zones
        .iter()
        .find(|(_, zone)| zone.kind == kind)
        .map(|(transform, _)| transform.translation());
    let Some(destination) = destination else {
        notices.write(GameNotice::FastTravelBlocked(
            FastTravelBlock::UnknownDestination,
        ));
        return;
    };
    movement_target.clear();
    if let Ok(mut player_transform) = player.single_mut() {
        let player_height = player_transform.translation.y;
        player_transform.translation = fast_travel_spawn_position(destination, player_height);
    }
}

/// Why fast travel is not possible right now, if it is not. The fast travel
/// window shows the same reason.
pub(crate) fn fast_travel_block(
    active_map: &ActiveExplorationMap,
    inventory: &InventoryModel,
) -> Option<FastTravelBlock> {
    if active_map.0.is_some() {
        Some(FastTravelBlock::InExplorationMap)
    } else if !inventory.can_use_portal() {
        Some(FastTravelBlock::OverCapacity)
    } else {
        None
    }
}

fn fast_travel_spawn_position(destination: Vec3, player_height: f32) -> Vec3 {
    // Use the destination's horizontal position, but retain the player's
    // current elevation. Trigger-box height must not move the player vertically.
    Vec3::new(destination.x, player_height, destination.z + 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_travel_preserves_player_height_regardless_of_destination_height() {
        let player_heights = [-12.0, 0.0, 3.5, 48.0];
        let destination_heights = [-30.0, 0.0, 7.5, 120.0];

        for (player_height, destination_height) in
            player_heights.into_iter().zip(destination_heights)
        {
            let destination = Vec3::new(12.0, destination_height, -4.0);
            let spawn = fast_travel_spawn_position(destination, player_height);

            assert_eq!(spawn.y, player_height);
            assert_eq!(spawn.x, destination.x);
            assert_eq!(spawn.z, destination.z + 2.0);
        }
    }

    #[test]
    fn fast_travel_does_not_inherit_trigger_height() {
        let destination = Vec3::new(-3.0, 100.0, 8.0);
        let player_height = 2.25;

        let spawn = fast_travel_spawn_position(destination, player_height);

        assert_eq!(spawn.y, 2.25);
        assert_ne!(spawn.y, destination.y);
    }
}

/// The Save and quit key (unbound by default) saves and returns to the main
/// menu. With a window open it closes that window instead, so the key is
/// never pressed by accident while reading a window.
pub(super) fn save_and_quit_key(
    input: ActionInput,
    mut ui_state: ResMut<UiStack>,
    mut exit: ResMut<ExitRequest>,
) {
    if !input.just_pressed(InputAction::SaveAndQuit) {
        return;
    }
    if ui_state.pop_top().is_none() {
        exit.0 = Some(ExitTarget::MainMenu);
    }
}

/// Closing the game window during play saves first (`ExitTarget::Desktop`);
/// on any other screen it quits at once. The window plugin leaves closing to
/// this system (`close_when_requested` is off).
pub(crate) fn exit_on_window_close(
    mut requests: MessageReader<WindowCloseRequested>,
    state: Res<State<AppState>>,
    mut exit: ResMut<ExitRequest>,
    mut app_exit: MessageWriter<AppExit>,
) {
    if requests.read().count() == 0 {
        return;
    }
    if *state.get() == AppState::InGame {
        exit.0 = Some(ExitTarget::Desktop);
    } else {
        app_exit.write(AppExit::Success);
    }
}

/// Saves the game and leaves it as `ExitRequest` asks. A failed save is
/// logged and does not keep the player in the game.
pub(super) fn exit_game(
    mut request: ResMut<ExitRequest>,
    snapshot: GameSnapshot,
    mut ui_state: ResMut<UiStack>,
    mut next_state: ResMut<NextState<AppState>>,
    mut app_exit: MessageWriter<AppExit>,
) {
    let Some(target) = request.0.take() else {
        return;
    };
    if let Err(error) = snapshot.save() {
        warn!("Could not save the current game: {error}");
    }
    match target {
        ExitTarget::MainMenu => {
            ui_state.reset();
            next_state.set(AppState::MainMenu);
        }
        ExitTarget::Desktop => {
            app_exit.write(AppExit::Success);
        }
    }
}
