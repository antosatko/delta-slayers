//! Player model and tuning settings; stable façade for the player module API.

use bevy::prelude::*;

mod camera;
mod collision;
mod destination;
mod movement;
mod visual;

#[cfg(test)]
use camera::{
    camera_distance_after_scroll, camera_pan_offset_after_drag, camera_pitch_after_scroll,
};

pub(crate) use camera::GameplayCamera;
pub use camera::{CAMERA_DEFAULT_PITCH, CAMERA_DISTANCE, CAMERA_MAX_PITCH, CAMERA_MIN_PITCH};
pub(super) use camera::{
    adjust_camera, follow_camera, follow_camera_rotation, migrate_saved_camera_pitch,
};
pub use collision::MovementBlocker;
pub(super) use collision::{
    MovementContact, PLAYER_COLLIDER_RADIUS, move_with_collisions, movement_collision_contact,
};
pub(super) use destination::{
    TrajectoryGizmoConfigGroup, draw_move_trajectory, gameplay_camera_render_layers,
    trajectory_render_layers,
};
pub(super) use movement::{MovementTarget, move_player_to_target, set_move_target_from_cursor};
pub(super) use visual::{PLAYER_VISUAL_HEIGHT, PlayerVisual, sync_player_visual};

pub const INTERACTION_HEIGHT: f32 = 1.7;

/// Player preferences, changed in Settings and saved to `settings.txt`
/// (`gameplay::preferences`).
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct PlayerSettings {
    /// Multiplier for how far one scroll line zooms; scrolling moves the
    /// camera closer and tilts it together.
    pub camera_zoom_speed: f32,
    pub camera_auto_lock: bool,
    /// Click-to-move routes along the navmesh around obstacles. When false,
    /// the destination is the clicked point and the player walks straight
    /// toward it (still kept on the walkable area by collision).
    pub navigation_enabled: bool,
    /// Walking up to a bundle that fits in the inventory picks it up; one
    /// the player dropped only after they have walked away and come back.
    pub auto_pickup_bundles: bool,
    /// Size of the whole interface: 1.0 is 100 %, within `UI_SCALE_RANGE`.
    pub ui_scale: f32,
}

/// Allowed values of `PlayerSettings::camera_zoom_speed`.
pub const ZOOM_SPEED_RANGE: std::ops::RangeInclusive<f32> = 0.25..=3.0;
/// Allowed values of `PlayerSettings::ui_scale`.
pub const UI_SCALE_RANGE: std::ops::RangeInclusive<f32> = 0.75..=1.5;

impl Default for PlayerSettings {
    fn default() -> Self {
        Self {
            camera_zoom_speed: 1.0,
            camera_auto_lock: true,
            navigation_enabled: true,
            auto_pickup_bundles: false,
            ui_scale: 1.25,
        }
    }
}

#[derive(Component)]
pub struct Player {
    pub yaw: f32,
    /// Vertical angle of the follow camera. Negative values look down.
    pub pitch: f32,
}

#[cfg(test)]
mod tests;
