use super::*;
use bevy::math::Quat;

/// A box standing on y = 0, centered at (x, z), with half extents.
fn box_at(x: f32, z: f32, half_x: f32, half_z: f32) -> Affine3A {
    Affine3A::from_scale_rotation_translation(
        Vec3::new(half_x, 1.0, half_z),
        Quat::IDENTITY,
        Vec3::new(x, 1.0, z),
    )
}

fn world(volumes: impl IntoIterator<Item = VisionVolume>) -> VisionWorld {
    let mut world = VisionWorld::default();
    for volume in volumes {
        world.push(volume);
    }
    world
}

fn body(x: f32, z: f32, height: f32) -> Body {
    Body::new(Vec3::new(x, 0.0, z), height)
}

#[test]
fn open_ground_is_visible() {
    let world = VisionWorld::default();
    assert!(world.can_see(body(0.0, 0.0, 1.7), body(10.0, 0.0, 1.7)));
}

#[test]
fn wall_taller_than_both_bodies_blocks() {
    let world = world([VisionVolume::wall(box_at(5.0, 0.0, 0.2, 3.0), 3.0)]);
    assert_eq!(
        world.sight(body(0.0, 0.0, 1.7), body(10.0, 0.0, 1.7)),
        Sight::Blocked(0)
    );
}

#[test]
fn bodies_taller_than_a_wall_see_over_it() {
    let world = world([VisionVolume::wall(box_at(5.0, 0.0, 0.2, 3.0), 1.0)]);
    assert!(world.can_see(body(0.0, 0.0, 1.7), body(10.0, 0.0, 1.7)));
}

#[test]
fn sight_line_height_depends_on_distance_to_the_wall() {
    // Viewer eye 3.0, target top 0.5, wall 1.5 high. The line is 1.75
    // high halfway, so a wall in the middle does not block, but the same
    // wall close to the short target does.
    let viewer = body(0.0, 0.0, 3.0);
    let target = body(10.0, 0.0, 0.5);
    let middle = world([VisionVolume::wall(box_at(5.0, 0.0, 0.1, 3.0), 1.5)]);
    let near_target = world([VisionVolume::wall(box_at(9.0, 0.0, 0.1, 3.0), 1.5)]);
    assert!(middle.can_see(viewer, target));
    assert!(!near_target.can_see(viewer, target));
}

#[test]
fn wall_beside_the_line_does_not_block() {
    let world = world([VisionVolume::wall(box_at(5.0, 4.0, 0.5, 0.5), 5.0)]);
    assert!(world.can_see(body(0.0, 0.0, 1.7), body(10.0, 0.0, 1.7)));
}

#[test]
fn rotated_wall_uses_its_oriented_footprint() {
    // A thin wall along X, rotated 90 degrees so it runs along Z and
    // crosses the line between the bodies.
    let wall = Affine3A::from_scale_rotation_translation(
        Vec3::new(3.0, 1.0, 0.2),
        Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
        Vec3::new(5.0, 1.0, 0.0),
    );
    let world = world([VisionVolume::wall(wall, 3.0)]);
    assert!(!world.can_see(body(0.0, 0.0, 1.7), body(10.0, 0.0, 1.7)));
}

#[test]
fn brush_conceals_bodies_inside_from_outside_viewers() {
    let world = world([VisionVolume::brush(box_at(10.0, 0.0, 2.0, 2.0), 0.8)]);
    assert_eq!(
        world.sight(body(0.0, 0.0, 1.7), body(10.0, 0.0, 1.7)),
        Sight::Concealed(0)
    );
}

#[test]
fn bodies_in_the_same_brush_see_each_other() {
    let world = world([VisionVolume::brush(box_at(10.0, 0.0, 2.0, 2.0), 0.8)]);
    assert!(world.can_see(body(9.0, 0.0, 1.7), body(11.0, 0.0, 1.7)));
}

#[test]
fn brush_does_not_block_sight_through_it() {
    let world = world([VisionVolume::brush(box_at(5.0, 0.0, 1.0, 1.0), 2.5)]);
    assert!(world.can_see(body(0.0, 0.0, 1.7), body(10.0, 0.0, 1.7)));
}

#[test]
fn brush_lowers_height_so_a_wall_hides_the_viewer_inside() {
    // Standing in a 0.8 high brush lowers the viewer's eye below a 1.2
    // wall it could otherwise see over.
    let world = world([
        VisionVolume::brush(box_at(0.0, 0.0, 1.0, 1.0), 0.8),
        VisionVolume::wall(box_at(5.0, 0.0, 0.2, 3.0), 1.2),
    ]);
    let viewer = body(0.0, 0.0, 1.7);
    assert!((world.effective_height(viewer) - 0.8).abs() < 1e-6);
    assert_eq!(world.sight(viewer, body(10.0, 0.0, 1.0)), Sight::Blocked(1));
    assert!(world.can_see(body(-3.0, 0.0, 1.7), body(10.0, 0.0, 1.7)));
}

#[test]
fn brush_does_not_raise_short_bodies() {
    let world = world([VisionVolume::brush(box_at(0.0, 0.0, 1.0, 1.0), 2.0)]);
    assert!((world.effective_height(body(0.0, 0.0, 0.5)) - 0.5).abs() < 1e-6);
}

#[test]
fn wall_height_is_measured_from_the_cube_bottom() {
    let wall = VisionVolume::wall(box_at(0.0, 0.0, 1.0, 1.0), 2.5);
    assert!((wall.bottom() - 0.0).abs() < 1e-6);
    assert!((wall.top() - 2.5).abs() < 1e-6);
}
