//! Cursor targeting, keyboard movement, and destination state.

use bevy::{prelude::*, ui::RelativeCursorPosition, window::PrimaryWindow};

use crate::{
    gameplay::{
        inventory::InventoryModel,
        navmesh::{ActiveNavMesh, BlockerQuery, find_path, move_agent},
        notifications::{GameNotice, WeightBlock},
    },
    ui::stack::UiStack,
};

use super::collision::PLAYER_COLLIDER_RADIUS;
use super::{GameplayCamera, Player, PlayerSettings};
use crate::gameplay::controls::{ActionInput, InputAction};

const MOVE_TARGET_HOLD_DELAY: f32 = 0.3;
const MOVE_TARGET_REFRESH_INTERVAL: f32 = 0.1;
const MIN_CLICK_MOVE_SPEED: f32 = 0.5;
const WALK_SPEED: f32 = 5.0;
const SPRINT_SPEED: f32 = 8.0;
/// The keyboard movement actions.
const MOVE_ACTIONS: [InputAction; 4] = [
    InputAction::MoveForward,
    InputAction::MoveBackward,
    InputAction::MoveLeft,
    InputAction::MoveRight,
];
/// A waypoint counts as reached within this horizontal distance.
const WAYPOINT_REACHED_DISTANCE: f32 = 0.03;

/// The active click route and click-and-hold retargeting state.
#[derive(Resource, Default)]
pub(in crate::gameplay) struct MovementTarget {
    /// Remaining waypoints; the last one is the destination. Without a
    /// navmesh it holds only the destination.
    pub(in crate::gameplay) path: Vec<Vec3>,
    /// The route came from the navmesh pathfinder. Only a direct route (no
    /// navmesh, or navigation disabled) is dropped when the player stalls;
    /// a navigated route keeps going at any speed.
    navigated: bool,
    hold_elapsed: f32,
    refresh_elapsed: f32,
    ignore_click_until_release: bool,
}

impl MovementTarget {
    pub(in crate::gameplay) fn destination(&self) -> Option<Vec3> {
        self.path.last().copied()
    }

    pub(in crate::gameplay) fn clear(&mut self) {
        self.path.clear();
        self.navigated = false;
        self.hold_elapsed = 0.0;
        self.refresh_elapsed = 0.0;
        self.ignore_click_until_release = false;
    }

    fn cancel_destination_until_release(&mut self) {
        self.path.clear();
        self.navigated = false;
        self.hold_elapsed = 0.0;
        self.refresh_elapsed = 0.0;
        self.ignore_click_until_release = true;
    }

    pub(in crate::gameplay) fn should_update_from_cursor(
        &mut self,
        pressed: bool,
        just_pressed: bool,
        delta_secs: f32,
        blocked_by_ui: bool,
    ) -> bool {
        if just_pressed {
            self.hold_elapsed = 0.0;
            self.refresh_elapsed = 0.0;
            self.ignore_click_until_release = blocked_by_ui;
            return !blocked_by_ui;
        }

        if !pressed {
            self.hold_elapsed = 0.0;
            self.refresh_elapsed = 0.0;
            self.ignore_click_until_release = false;
            return false;
        }

        if blocked_by_ui {
            self.ignore_click_until_release = true;
            return false;
        }
        if self.ignore_click_until_release {
            return false;
        }

        self.hold_elapsed += delta_secs;
        if self.hold_elapsed < MOVE_TARGET_HOLD_DELAY {
            return false;
        }

        self.refresh_elapsed += delta_secs;
        if self.refresh_elapsed + 1e-5 >= MOVE_TARGET_REFRESH_INTERVAL {
            self.refresh_elapsed = (self.refresh_elapsed - MOVE_TARGET_REFRESH_INTERVAL).max(0.0);
            return true;
        }

        false
    }
}

/// A quick click sets one destination. Holding the button for a short
/// delay switches to periodic retargeting from the current cursor position.
pub(in crate::gameplay) fn set_move_target_from_cursor(
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &Transform), With<GameplayCamera>>,
    player: Query<&Transform, With<Player>>,
    mut target: ResMut<MovementTarget>,
    time: Res<Time>,
    ui_state: Res<UiStack>,
    inventory: Res<InventoryModel>,
    ui_surfaces: Query<(&RelativeCursorPosition, &InheritedVisibility)>,
    navmesh: Res<ActiveNavMesh>,
    settings: Res<PlayerSettings>,
    mut notices: MessageWriter<GameNotice>,
) {
    let just_pressed = mouse.just_pressed(MouseButton::Left);
    let pressed = mouse.pressed(MouseButton::Left);
    let pointer_over_ui = ui_surfaces
        .iter()
        .any(|(cursor, visibility)| visibility.get() && cursor.cursor_over);
    let blocked_by_ui = pointer_over_ui
        || ui_state.paused()
        || ui_state.inventory_open()
        || ui_state.game_menu_open();
    if !inventory.can_move() {
        target.clear();
        // Say why a click into the world does not move the player.
        if just_pressed && !blocked_by_ui {
            notices.write(GameNotice::TooHeavy(WeightBlock::Move));
        }
        return;
    }
    if !target.should_update_from_cursor(pressed, just_pressed, time.delta_secs(), blocked_by_ui) {
        return;
    }

    let Some(cursor_position) = window.cursor_position() else {
        return;
    };
    let Ok(player_transform) = player.single() else {
        return;
    };

    let (camera, camera_transform) = *camera;
    let camera_global = GlobalTransform::from(*camera_transform);
    let Ok(ray) = camera.viewport_to_world(&camera_global, cursor_position) else {
        return;
    };

    let ground = player_transform.translation;
    let plane_hit = ray
        .plane_intersection_point(Vec3::new(0.0, ground.y, 0.0), InfinitePlane3d::new(Vec3::Y))
        .filter(|point| point.is_finite());

    // On a navmesh, aim at the clicked floor. With navigation enabled the
    // route goes around obstacles and an unreachable click leaves the current
    // route unchanged; with it disabled the player heads straight for the click.
    let (path, navigated) = match navmesh.governing(ground) {
        Some(nav) => {
            let goal = nav.raycast(ray).or(plane_hit);
            if settings.navigation_enabled {
                (
                    goal.and_then(|goal| find_path(nav, ground, goal, PLAYER_COLLIDER_RADIUS)),
                    true,
                )
            } else {
                (goal.map(|goal| vec![goal]), false)
            }
        }
        None => (
            plane_hit.map(|destination| vec![destination.with_y(ground.y)]),
            false,
        ),
    };
    if let Some(path) = path.filter(|path| !path.is_empty()) {
        target.path = path;
        target.navigated = navigated;
    }
}

/// Drops waypoints the player has reached.
fn advance_route(path: &mut Vec<Vec3>, position: Vec3) {
    let reached = path
        .iter()
        .take_while(|waypoint| {
            Vec2::new(waypoint.x - position.x, waypoint.z - position.z).length()
                <= WAYPOINT_REACHED_DISTANCE
        })
        .count();
    path.drain(..reached);
}

/// Moves with WASD/arrows when pressed, otherwise follows the last clicked
/// destination. Keyboard movement takes priority and cancels the current path.
pub(in crate::gameplay) fn move_player_to_target(
    mut player: Query<&mut Transform, With<Player>>,
    camera: Query<&Transform, (With<GameplayCamera>, Without<Player>)>,
    mut camera_settings: Query<&mut GameplayCamera, Without<Player>>,
    blockers: BlockerQuery,
    navmesh: Res<ActiveNavMesh>,
    mut target: ResMut<MovementTarget>,
    settings: Res<PlayerSettings>,
    input: ActionInput,
    mouse_input: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    inventory: Res<InventoryModel>,
    mut notices: MessageWriter<GameNotice>,
) {
    let Ok(mut transform) = player.single_mut() else {
        target.clear();
        return;
    };

    if !inventory.can_move() {
        target.clear();
        // Say why a movement key does nothing.
        if MOVE_ACTIONS
            .into_iter()
            .any(|action| input.just_pressed(action))
        {
            notices.write(GameNotice::TooHeavy(WeightBlock::Move));
        }
        return;
    }

    let sprinting = input.pressed(InputAction::Sprint);
    let speed = if sprinting { SPRINT_SPEED } else { WALK_SPEED };
    let delta_secs = time.delta_secs();
    if !delta_secs.is_finite() || delta_secs <= 0.0 {
        return;
    }
    let step = speed * delta_secs;

    let keyboard_direction = camera.iter().next().and_then(|camera_transform| {
        keyboard_movement_direction(
            |action| input.pressed(action),
            camera_transform.forward().as_vec3(),
        )
    });
    let click_move_active = keyboard_direction.is_none() && !target.path.is_empty();
    let direct_click_move = click_move_active && !target.navigated;

    // A movement input recenters the follow camera by default. Disabling
    // auto-lock leaves the free-camera offset untouched.
    if settings.camera_auto_lock && (keyboard_direction.is_some() || click_move_active) {
        if let Ok(mut camera) = camera_settings.single_mut() {
            camera.pan_offset = Vec3::ZERO;
        }
    }

    let movement = keyboard_direction
        .map(|direction| {
            target.clear();
            direction * step
        })
        .or_else(|| {
            advance_route(&mut target.path, transform.translation);
            let waypoint = *target.path.first()?;
            let mut offset = waypoint - transform.translation;
            offset.y = 0.0;
            let distance = offset.length();
            Some(offset / distance * distance.min(step))
        });

    let Some(movement) = movement else {
        return;
    };

    let start_position = transform.translation;
    let next_position = move_agent(
        navmesh.governing(start_position),
        &blockers,
        start_position,
        movement,
        PLAYER_COLLIDER_RADIUS,
    );

    let moved = Vec2::new(
        next_position.x - start_position.x,
        next_position.z - start_position.z,
    )
    .length();
    let actual_speed = moved / delta_secs;

    transform.translation.x = next_position.x;
    transform.translation.z = next_position.z;

    if should_cancel_stalled_click_path(
        direct_click_move,
        actual_speed,
        mouse_input.pressed(MouseButton::Left),
    ) {
        target.cancel_destination_until_release();
    }

    if click_move_active && target.navigated {
        skip_blocked_waypoint(&mut target.path, transform.translation, movement, moved);
    }
    advance_route(&mut target.path, transform.translation);
}

/// Drops the next waypoint of a navigated route when collision keeps the
/// player from closing in on it although it is already within the collider
/// radius. Waypoints are placed clear of walls, but a stall here would
/// otherwise stop the player for good, since navigated routes never cancel.
fn skip_blocked_waypoint(path: &mut Vec<Vec3>, position: Vec3, intended: Vec3, moved: f32) {
    let intended = Vec2::new(intended.x, intended.z).length();
    let Some(waypoint) = path.first() else {
        return;
    };
    let distance = Vec2::new(waypoint.x - position.x, waypoint.z - position.z).length();
    if path.len() > 1 && moved < intended * 0.5 && distance <= PLAYER_COLLIDER_RADIUS {
        path.remove(0);
    }
}

/// A direct click route that has stalled against an obstacle is dropped once
/// the mouse is released. Navigated routes are never passed here as active.
fn should_cancel_stalled_click_path(
    direct_click_move: bool,
    actual_speed: f32,
    left_mouse_pressed: bool,
) -> bool {
    direct_click_move && actual_speed < MIN_CLICK_MOVE_SPEED && !left_mouse_pressed
}

/// Advances in small increments so a fast frame or sprint cannot tunnel
/// through a thin authored wall. Overlapping steps are corrected to the wall
/// surface, preserving tangential movement so the player can slide along it.

/// Camera-relative movement from the held movement actions.
pub(in crate::gameplay) fn keyboard_movement_direction(
    pressed: impl Fn(InputAction) -> bool,
    camera_forward: Vec3,
) -> Option<Vec3> {
    let left = pressed(InputAction::MoveLeft);
    let right = pressed(InputAction::MoveRight);
    let forward = pressed(InputAction::MoveForward);
    let backward = pressed(InputAction::MoveBackward);

    let local_direction = Vec3::new(
        (right as i8 - left as i8) as f32,
        0.0,
        (backward as i8 - forward as i8) as f32,
    );
    if local_direction == Vec3::ZERO {
        return None;
    }

    let forward = Vec3::new(camera_forward.x, 0.0, camera_forward.z).normalize_or_zero();
    if forward == Vec3::ZERO {
        return None;
    }
    let right = forward.cross(Vec3::Y);

    Some((right * local_direction.x - forward * local_direction.z).normalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointer_over_ui_consumes_click_to_move_until_release() {
        let mut target = MovementTarget::default();

        assert!(!target.should_update_from_cursor(true, true, 0.016, true));
        assert!(!target.should_update_from_cursor(true, false, 0.5, false));
        assert!(!target.should_update_from_cursor(false, false, 0.0, false));
        assert!(target.should_update_from_cursor(true, true, 0.016, false));
    }

    #[test]
    fn a_blocked_nearby_waypoint_is_skipped_but_the_destination_is_kept() {
        let corner = Vec3::new(0.2, 0.0, 0.0);
        let goal = Vec3::new(5.0, 0.0, 0.0);
        let step = Vec3::new(0.08, 0.0, 0.0);

        let mut path = vec![corner, goal];
        skip_blocked_waypoint(&mut path, Vec3::ZERO, step, 0.0);
        assert_eq!(path, vec![goal]);

        // Still making progress, or too far away: keep the corner.
        let mut path = vec![corner, goal];
        skip_blocked_waypoint(&mut path, Vec3::ZERO, step, 0.08);
        skip_blocked_waypoint(&mut path, Vec3::new(-1.0, 0.0, 0.0), step, 0.0);
        assert_eq!(path, vec![corner, goal]);

        // The destination itself is never skipped.
        let mut path = vec![goal];
        skip_blocked_waypoint(&mut path, goal - Vec3::X * 0.1, step, 0.0);
        assert_eq!(path, vec![goal]);
    }

    #[test]
    fn stalled_click_path_is_cancelled_only_after_mouse_release() {
        assert!(!should_cancel_stalled_click_path(true, 0.0, true));
        assert!(should_cancel_stalled_click_path(true, 0.0, false));
        assert!(!should_cancel_stalled_click_path(false, 0.0, false));
        assert!(!should_cancel_stalled_click_path(
            true,
            MIN_CLICK_MOVE_SPEED,
            false
        ));
    }

    #[test]
    fn cancelling_a_stalled_click_path_does_not_disable_keyboard_movement() {
        let mut target = MovementTarget {
            path: vec![Vec3::new(10.0, 0.0, 0.0)],
            ..default()
        };
        target.cancel_destination_until_release();

        let mut input = ButtonInput::<KeyCode>::default();
        input.press(KeyCode::KeyW);

        assert!(target.destination().is_none());
        let keybinds = crate::gameplay::controls::Keybinds::default();
        let mouse = ButtonInput::<MouseButton>::default();
        assert!(
            keyboard_movement_direction(
                |action| keybinds.pressed_in(action, &input, &mouse),
                Vec3::NEG_Z
            )
            .is_some()
        );
        assert!(!target.should_update_from_cursor(true, false, 1.0, false));
    }
}
