//! Height-aware line of sight.
//!
//! Every body has a ground position and a height. A viewer looks from its eye
//! (ground + effective height) to the top of the target (ground + effective
//! height). Because both ends have their own height, the sight line rises or
//! falls with distance, and a wall blocks it only where the line passes over
//! the wall's footprint lower than the wall's top. Tall bodies therefore see
//! over low walls, and a low wall close to a tall target hides less than the
//! same wall close to a short viewer.
//!
//! Volumes are upright prisms built from a default Blender cube: the cube's
//! transformed local X/Z square (-1 to 1) is the footprint, and the vertical
//! span runs from the cube's lowest corner up by the authored height.
//!
//! - [`VolumeKind::Wall`] blocks sight lines that cross it below its top.
//! - [`VolumeKind::Brush`] does not block sight lines. A body standing in a
//!   brush has its height lowered to the brush height (if it was taller), and
//!   it is concealed from every viewer not standing in that same brush.
//!
//! The crate holds only the model so the game and the `vision_lab` example
//! share it; Blender-authored components live in the game's gameplay module.

use bevy::math::{Affine3A, Vec3};

/// How far below a volume's bottom a ground point may sit and still count as
/// standing in it, so a brush resting slightly above uneven ground still
/// contains the bodies walking through it.
pub const GROUND_TOLERANCE: f32 = 0.5;

const PARALLEL_EPSILON: f32 = 1e-8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumeKind {
    Wall,
    Brush,
}

/// One wall or brush in world space.
#[derive(Clone, Copy, Debug)]
pub struct VisionVolume {
    pub kind: VolumeKind,
    local_from_world: Affine3A,
    bottom: f32,
    top: f32,
}

impl VisionVolume {
    /// `world_from_local` is the cube's global transform; `height` is measured
    /// upward from the cube's lowest corner.
    pub fn new(kind: VolumeKind, world_from_local: Affine3A, height: f32) -> Self {
        let bottom = cube_corners()
            .map(|corner| world_from_local.transform_point3(corner).y)
            .into_iter()
            .fold(f32::INFINITY, f32::min);
        Self {
            kind,
            local_from_world: world_from_local.inverse(),
            bottom,
            top: bottom + height.max(0.0),
        }
    }

    pub fn wall(world_from_local: Affine3A, height: f32) -> Self {
        Self::new(VolumeKind::Wall, world_from_local, height)
    }

    pub fn brush(world_from_local: Affine3A, height: f32) -> Self {
        Self::new(VolumeKind::Brush, world_from_local, height)
    }

    pub fn bottom(&self) -> f32 {
        self.bottom
    }

    pub fn top(&self) -> f32 {
        self.top
    }

    pub fn height(&self) -> f32 {
        self.top - self.bottom
    }

    /// Whether a body standing at `ground` is inside this volume.
    pub fn contains_ground(&self, ground: Vec3) -> bool {
        if ground.y < self.bottom - GROUND_TOLERANCE || ground.y > self.top {
            return false;
        }
        let local = self.local_from_world.transform_point3(ground);
        local.x.abs() <= 1.0 && local.z.abs() <= 1.0
    }

    /// Whether the segment passes over the footprint at a height within the
    /// volume's vertical span.
    pub fn blocks_segment(&self, from: Vec3, to: Vec3) -> bool {
        let Some((enter, exit)) = self.footprint_interval(from, to) else {
            return false;
        };
        let y_at = |t: f32| from.y + (to.y - from.y) * t;
        let (a, b) = (y_at(enter), y_at(exit));
        a.min(b) < self.top && a.max(b) > self.bottom
    }

    /// Parametric range (0..=1) of the segment that lies over the footprint.
    /// The affine map is linear, so the parameter is the same in local space.
    fn footprint_interval(&self, from: Vec3, to: Vec3) -> Option<(f32, f32)> {
        let start = self.local_from_world.transform_point3(from);
        let delta = self.local_from_world.transform_point3(to) - start;
        let (mut enter, mut exit) = (0.0_f32, 1.0_f32);
        for (origin, direction) in [(start.x, delta.x), (start.z, delta.z)] {
            if direction.abs() < PARALLEL_EPSILON {
                if origin.abs() > 1.0 {
                    return None;
                }
                continue;
            }
            let a = (-1.0 - origin) / direction;
            let b = (1.0 - origin) / direction;
            enter = enter.max(a.min(b));
            exit = exit.min(a.max(b));
            if enter > exit {
                return None;
            }
        }
        Some((enter, exit))
    }
}

fn cube_corners() -> [Vec3; 8] {
    let mut corners = [Vec3::ZERO; 8];
    for (index, corner) in corners.iter_mut().enumerate() {
        *corner = Vec3::new(
            if index & 1 == 0 { -1.0 } else { 1.0 },
            if index & 2 == 0 { -1.0 } else { 1.0 },
            if index & 4 == 0 { -1.0 } else { 1.0 },
        );
    }
    corners
}

/// A body that can see or be seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    /// World position of the point the body stands on.
    pub ground: Vec3,
    /// Height of the body's eye (as a viewer) and top (as a target) above
    /// its ground point, before any brush lowers it.
    pub height: f32,
}

impl Body {
    pub fn new(ground: Vec3, height: f32) -> Self {
        Self { ground, height }
    }
}

/// Result of one sight check. Indices refer to [`VisionWorld::volumes`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sight {
    Visible,
    /// The target stands in this brush and the viewer does not.
    Concealed(usize),
    /// This wall crosses the sight line below its top.
    Blocked(usize),
}

impl Sight {
    pub fn is_visible(self) -> bool {
        self == Sight::Visible
    }
}

/// All walls and brushes that affect sight. Rebuild or update it when the
/// volumes change; checks only read it.
#[derive(Clone, Debug, Default)]
pub struct VisionWorld {
    volumes: Vec<VisionVolume>,
}

impl VisionWorld {
    pub fn clear(&mut self) {
        self.volumes.clear();
    }

    pub fn push(&mut self, volume: VisionVolume) {
        self.volumes.push(volume);
    }

    pub fn volumes(&self) -> &[VisionVolume] {
        &self.volumes
    }

    fn brushes_containing(&self, ground: Vec3) -> impl Iterator<Item = (usize, &VisionVolume)> {
        self.volumes.iter().enumerate().filter(move |(_, volume)| {
            volume.kind == VolumeKind::Brush && volume.contains_ground(ground)
        })
    }

    /// The body's height after any brush it stands in lowers it.
    pub fn effective_height(&self, body: Body) -> f32 {
        self.brushes_containing(body.ground)
            .map(|(_, brush)| brush.height())
            .fold(body.height.max(0.0), f32::min)
    }

    /// World point the body sees from, and the point a viewer must reach to
    /// see it.
    pub fn eye(&self, body: Body) -> Vec3 {
        body.ground + Vec3::Y * self.effective_height(body)
    }

    pub fn sight(&self, viewer: Body, target: Body) -> Sight {
        if let Some((index, _)) = self
            .brushes_containing(target.ground)
            .find(|(_, brush)| !brush.contains_ground(viewer.ground))
        {
            return Sight::Concealed(index);
        }
        let (from, to) = (self.eye(viewer), self.eye(target));
        self.volumes
            .iter()
            .enumerate()
            .find(|(_, volume)| volume.kind == VolumeKind::Wall && volume.blocks_segment(from, to))
            .map_or(Sight::Visible, |(index, _)| Sight::Blocked(index))
    }

    pub fn can_see(&self, viewer: Body, target: Body) -> bool {
        self.sight(viewer, target).is_visible()
    }
}

#[cfg(test)]
mod tests {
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
}
