//! Movement-path and destination indicators.

use bevy::{camera::visibility::RenderLayers, gizmos::config::GizmoConfigGroup, prelude::*};

use super::{MovementTarget, Player};

/// Dedicated depth configuration so path indicators can render through scene geometry.
#[derive(Default, Reflect)]
pub struct TrajectoryGizmoConfigGroup;

impl GizmoConfigGroup for TrajectoryGizmoConfigGroup {}

/// Render layer shared only by the trajectory gizmos and the gameplay camera.
/// Gizmos draw on every camera whose layers overlap theirs, so keeping them off
/// the default layer stops the UI's 2D camera from drawing the 3D route as a
/// flat line across the middle of the screen.
pub(crate) const TRAJECTORY_RENDER_LAYER: usize = 1;

pub(crate) fn trajectory_render_layers() -> RenderLayers {
    RenderLayers::layer(TRAJECTORY_RENDER_LAYER)
}

/// Layers for the gameplay camera: the default scene layer plus trajectory gizmos.
pub(crate) fn gameplay_camera_render_layers() -> RenderLayers {
    RenderLayers::from_layers(&[0, TRAJECTORY_RENDER_LAYER])
}

const TRAJECTORY_HEIGHT: f32 = 0.12;

pub(in crate::gameplay) const TRAJECTORY_ARROW_SPACING: f32 = 1.2;
pub(in crate::gameplay) const TRAJECTORY_ARROW_LENGTH: f32 = 0.72;
pub(in crate::gameplay) const TRAJECTORY_ARROW_SPEED: f32 = 0.85;
pub(in crate::gameplay) const DESTINATION_RING_RADIUS: f32 = 0.48;
pub(in crate::gameplay) const DESTINATION_BEACON_HEIGHT: f32 = 0.72;

/// Draws a sequence of small 3D arrows from the player along the remaining
/// route to the selected destination. The route follows the character as it
/// moves and bends at navmesh corners.
pub(in crate::gameplay) fn draw_move_trajectory(
    mut gizmos: Gizmos<TrajectoryGizmoConfigGroup>,
    player: Query<&Transform, With<Player>>,
    target: Res<MovementTarget>,
    time: Res<Time>,
) {
    let Some(destination) = target.destination() else {
        return;
    };
    let Ok(player_transform) = player.single() else {
        return;
    };

    let lift = Vec3::Y * TRAJECTORY_HEIGHT;
    let points: Vec<Vec3> = std::iter::once(player_transform.translation)
        .chain(target.path.iter().copied())
        .map(|point| point + lift)
        .collect();

    // Arrows advance from the player toward the destination, then re-enter
    // from behind to create a continuous, slowly flowing trajectory. Each
    // arrow is clipped to the route segment it starts on.
    let arrow_color = Color::srgb(0.38, 0.78, 1.0);
    let mut arrow_start_distance = trajectory_arrow_phase(time.elapsed_secs());
    let mut segment_start_distance = 0.0;
    for segment in points.windows(2) {
        let (start, end) = (segment[0], segment[1]);
        let mut offset = end - start;
        offset.y = 0.0;
        let length = offset.length();
        if length <= 1e-4 {
            continue;
        }
        let direction = (end - start) / length;
        let segment_end_distance = segment_start_distance + length;
        while arrow_start_distance < segment_end_distance {
            let local_start = arrow_start_distance - segment_start_distance;
            let local_end = (local_start + TRAJECTORY_ARROW_LENGTH).min(length);
            if local_end - local_start >= 0.12 {
                gizmos
                    .arrow(
                        start + direction * local_start,
                        start + direction * local_end,
                        arrow_color,
                    )
                    .with_tip_length(0.18);
            }
            arrow_start_distance += TRAJECTORY_ARROW_SPACING;
        }
        segment_start_distance = segment_end_distance;
    }

    // The ground ring and vertical beacon distinguish the selected endpoint.
    let end = destination + lift;
    let destination_color = Color::srgb(1.0, 0.78, 0.28);
    gizmos
        .circle(
            Isometry3d::new(
                end + Vec3::Y * 0.025,
                Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            ),
            DESTINATION_RING_RADIUS,
            destination_color,
        )
        .resolution(48);
    gizmos.line(
        end + Vec3::Y * 0.08,
        end + Vec3::Y * DESTINATION_BEACON_HEIGHT,
        destination_color,
    );
}

pub(in crate::gameplay) fn trajectory_arrow_phase(elapsed_secs: f32) -> f32 {
    (elapsed_secs * TRAJECTORY_ARROW_SPEED).rem_euclid(TRAJECTORY_ARROW_SPACING)
}
