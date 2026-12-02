//! Follow camera, pan/zoom input, pitch, and camera settings behavior.

use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollPixelsPerLine},
    prelude::*,
    ui::RelativeCursorPosition,
};

use super::{Player, PlayerSettings};
use crate::gameplay::controls::{ActionInput, InputAction};

pub const CAMERA_DISTANCE: f32 = 18.0;
pub const CAMERA_HORIZONTAL_OFFSET: f32 = 0.45;
pub const CAMERA_DEFAULT_PITCH: f32 = -0.82;
pub const CAMERA_MIN_PITCH: f32 = -0.97;
pub const CAMERA_MAX_PITCH: f32 = -0.67;
pub(in crate::gameplay) const CAMERA_MIN_DISTANCE: f32 = 14.0;
pub(in crate::gameplay) const CAMERA_MAX_DISTANCE: f32 = 22.0;
/// Pan drag distance per pixel, scaled by the current follow distance.
const CAMERA_PAN_SENSITIVITY: f32 = 0.0025;
/// Follow-distance change per scroll line at zoom speed 1.0.
pub(in crate::gameplay) const CAMERA_ZOOM_PER_SCROLL_LINE: f32 = 0.65;
/// Tilt change per scroll line at zoom speed 1.0.
pub(in crate::gameplay) const CAMERA_PITCH_PER_SCROLL_LINE: f32 = 0.02;

const CAMERA_PITCH_SAVE_ADJUSTMENT: f32 = 0.08;
const CAMERA_TARGET_HEIGHT: f32 = 0.8;
/// How quickly the camera's height catches up with the player's, per second.
/// Larger is snappier; at 8 a step is mostly caught up within a quarter second.
const CAMERA_HEIGHT_FOLLOW_RATE: f32 = 8.0;
/// Height changes larger than this (teleports, fast travel, entering a map)
/// move the camera at once instead of easing.
const CAMERA_HEIGHT_SNAP_DISTANCE: f32 = 6.0;

/// Camera transform state, kept separate from the player's movement transform.
#[derive(Component)]
pub(crate) struct GameplayCamera {
    pub(crate) distance: f32,
    /// World-space translation applied to the camera and its look target.
    pub(crate) pan_offset: Vec3,
    /// The point the camera followed last update: the player's position with
    /// its height eased toward the player's, so steps in the floor do not jolt
    /// the view. Also used to keep an unlocked camera fixed in world space.
    pub(crate) followed_position: Option<Vec3>,
}

pub(in crate::gameplay) fn adjust_camera(
    mut player: Query<&mut Player>,
    mut camera: Query<&mut GameplayCamera>,
    input: ActionInput,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
    scroll_conversion: Res<MouseScrollPixelsPerLine>,
    settings: Res<PlayerSettings>,
    ui_surfaces: Query<(&RelativeCursorPosition, &InheritedVisibility)>,
    mut pan_blocked_until_release: Local<bool>,
) {
    let pointer_over_ui = ui_surfaces
        .iter()
        .any(|(cursor, visibility)| visibility.get() && cursor.cursor_over);

    if input.just_pressed(InputAction::CameraPan) {
        *pan_blocked_until_release = pointer_over_ui;
    }
    if input.pressed(InputAction::CameraPan) && pointer_over_ui {
        *pan_blocked_until_release = true;
    }
    if input.just_released(InputAction::CameraPan) {
        *pan_blocked_until_release = false;
    }

    let motion = mouse_motion.delta;
    if input.pressed(InputAction::CameraPan)
        && !*pan_blocked_until_release
        && motion.is_finite()
        && motion != Vec2::ZERO
        && let (Ok(player), Ok(mut camera)) = (player.single_mut(), camera.single_mut())
    {
        let orientation = follow_camera_rotation(player.yaw, player.pitch);
        let right = horizontal_camera_axis(orientation * Vec3::X);
        let up = horizontal_camera_axis(orientation * Vec3::Y);
        let scale = camera.distance * CAMERA_PAN_SENSITIVITY;
        camera.pan_offset =
            camera_pan_offset_after_drag(camera.pan_offset, motion, right, up, scale);
    }

    let scroll = mouse_scroll.to_lines(&scroll_conversion).delta.y;
    if !camera_scroll_allowed(pointer_over_ui, scroll) {
        return;
    }

    if let Ok(mut player) = player.single_mut() {
        player.pitch = camera_pitch_after_scroll(
            player.pitch,
            scroll,
            CAMERA_PITCH_PER_SCROLL_LINE * settings.camera_zoom_speed,
        );
    }
    if let Ok(mut camera) = camera.single_mut() {
        camera.distance = camera_distance_after_scroll(
            camera.distance,
            scroll,
            CAMERA_ZOOM_PER_SCROLL_LINE * settings.camera_zoom_speed,
        );
    }
}

/// UI owns wheel input while the pointer is over one of its visible hit regions.
fn camera_scroll_allowed(pointer_over_ui: bool, scroll: f32) -> bool {
    !pointer_over_ui && scroll.is_finite() && scroll != 0.0
}

pub(in crate::gameplay) fn camera_pitch_after_scroll(
    pitch: f32,
    scroll: f32,
    sensitivity: f32,
) -> f32 {
    (pitch + scroll * sensitivity).clamp(CAMERA_MIN_PITCH, CAMERA_MAX_PITCH)
}

fn camera_pan_offset_after_player_movement(
    offset: Vec3,
    player_delta: Vec3,
    auto_lock: bool,
) -> Vec3 {
    if player_delta == Vec3::ZERO {
        offset
    } else if auto_lock {
        Vec3::ZERO
    } else {
        offset - player_delta
    }
}

fn horizontal_camera_axis(axis: Vec3) -> Vec3 {
    Vec3::new(axis.x, 0.0, axis.z).normalize_or_zero()
}

pub(in crate::gameplay) fn camera_pan_offset_after_drag(
    offset: Vec3,
    delta: Vec2,
    camera_right: Vec3,
    camera_up: Vec3,
    scale: f32,
) -> Vec3 {
    let offset = offset.with_y(0.0);
    offset - horizontal_camera_axis(camera_right) * delta.x * scale
        + horizontal_camera_axis(camera_up) * delta.y * scale
}

pub(in crate::gameplay) fn camera_distance_after_scroll(
    distance: f32,
    scroll: f32,
    sensitivity: f32,
) -> f32 {
    (distance - scroll * sensitivity).clamp(CAMERA_MIN_DISTANCE, CAMERA_MAX_DISTANCE)
}

/// Converts a pitch stored by the previous camera setup to the new, slightly
/// shallower default while preserving the saved zoom adjustment.
pub(in crate::gameplay) fn migrate_saved_camera_pitch(pitch: f32) -> f32 {
    (pitch + CAMERA_PITCH_SAVE_ADJUSTMENT).clamp(CAMERA_MIN_PITCH, CAMERA_MAX_PITCH)
}

/// Builds the follow-camera orientation with a slight horizontal offset from
/// the player's heading, revealing the sides of world geometry.
pub(in crate::gameplay) fn follow_camera_rotation(player_yaw: f32, pitch: f32) -> Quat {
    Quat::from_euler(
        EulerRot::YXZ,
        player_yaw + CAMERA_HORIZONTAL_OFFSET,
        pitch,
        0.0,
    )
}

/// Keeps the camera following the player while preserving a world-space pan
/// offset. The followed height eases toward the player's. With auto-lock
/// disabled, player displacement is cancelled from the offset so the camera
/// remains stationary in world space.
pub(in crate::gameplay) fn follow_camera(
    player: Query<(&Transform, &Player)>,
    mut camera: Query<
        (&mut Transform, &mut GameplayCamera),
        (With<GameplayCamera>, Without<Player>),
    >,
    settings: Res<PlayerSettings>,
    time: Res<Time>,
) {
    let Ok((player_transform, player)) = player.single() else {
        return;
    };
    let Ok((mut camera_transform, mut camera_settings)) = camera.single_mut() else {
        return;
    };

    let player_position = player_transform.translation;
    let followed_position = match camera_settings.followed_position {
        Some(previous) => {
            let height = eased_follow_height(previous.y, player_position.y, time.delta_secs());
            let followed = player_position.with_y(height);
            camera_settings.pan_offset = camera_pan_offset_after_player_movement(
                camera_settings.pan_offset,
                followed - previous,
                settings.camera_auto_lock,
            );
            followed
        }
        None => player_position,
    };
    camera_settings.followed_position = Some(followed_position);

    camera_settings.distance = camera_settings
        .distance
        .clamp(CAMERA_MIN_DISTANCE, CAMERA_MAX_DISTANCE);
    let target = followed_position + Vec3::Y * CAMERA_TARGET_HEIGHT + camera_settings.pan_offset;
    let orientation = follow_camera_rotation(player.yaw, player.pitch);
    let forward = orientation * Vec3::NEG_Z;
    camera_transform.translation = target - forward * camera_settings.distance;
    camera_transform.look_at(target, Vec3::Y);
}

/// Moves `current` toward `player_height` by a frame-rate independent
/// exponential ease; large jumps snap.
fn eased_follow_height(current: f32, player_height: f32, delta_secs: f32) -> f32 {
    let difference = player_height - current;
    if !current.is_finite()
        || !delta_secs.is_finite()
        || difference.abs() > CAMERA_HEIGHT_SNAP_DISTANCE
    {
        return player_height;
    }
    let blend = 1.0 - (-CAMERA_HEIGHT_FOLLOW_RATE * delta_secs.max(0.0)).exp();
    current + difference * blend
}

#[cfg(test)]
mod free_camera_tests {
    use super::*;

    #[test]
    fn follow_height_eases_toward_a_step_without_overshooting() {
        let first = eased_follow_height(0.0, 1.0, 1.0 / 60.0);
        assert!(first > 0.0 && first < 0.5);
        let mut height = first;
        for _ in 0..60 {
            height = eased_follow_height(height, 1.0, 1.0 / 60.0);
            assert!(height <= 1.0);
        }
        assert!((height - 1.0).abs() < 1e-2);
    }

    #[test]
    fn follow_height_snaps_on_large_jumps() {
        assert_eq!(eased_follow_height(0.0, 20.0, 1.0 / 60.0), 20.0);
    }

    #[test]
    fn pointer_over_ui_consumes_camera_wheel_input() {
        assert!(!camera_scroll_allowed(true, 1.0));
        assert!(camera_scroll_allowed(false, 1.0));
        assert!(!camera_scroll_allowed(false, 0.0));
        assert!(!camera_scroll_allowed(false, f32::NAN));
    }

    #[test]
    fn unlocked_camera_anchor_stays_fixed_when_player_moves() {
        let player_start = Vec3::new(4.0, 2.0, 7.0);
        let offset = Vec3::new(12.0, 3.0, -5.0);
        let player_delta = Vec3::new(2.5, 0.75, -1.25);
        let camera_anchor = player_start + offset;

        let next_offset = camera_pan_offset_after_player_movement(offset, player_delta, false);
        let next_anchor = player_start + player_delta + next_offset;

        assert!(next_anchor.abs_diff_eq(camera_anchor, 1e-6));
    }

    #[test]
    fn auto_lock_clears_camera_offset_after_player_moves() {
        let offset = Vec3::new(12.0, 3.0, -5.0);
        let next_offset = camera_pan_offset_after_player_movement(offset, Vec3::X, true);

        assert_eq!(next_offset, Vec3::ZERO);
    }
}
