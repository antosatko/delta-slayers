//! Player line of sight against Blender-authored walls and brushes.
//!
//! The sight model itself lives in the `delta-slayers-vision` crate so the
//! `vision_lab` example can share it. This module owns the authored
//! components, keeps a `VisionModel` built from them, and hides bodies the
//! player cannot see.

use bevy::prelude::*;
use delta_slayers_vision::{Body, Sight, VisionVolume, VisionWorld};

use super::player::Player;

/// Authored on a default Blender cube. Hides bodies behind it: a sight line
/// crossing the cube's footprint lower than `height` is blocked. Bodies
/// taller than the wall see, and are seen, over it.
#[derive(Component, Reflect, Clone, Copy, Debug)]
#[reflect(Component, Default)]
#[type_path = "delta_slayers::gameplay::vision"]
pub struct Wall {
    /// Top of the wall, measured up from the cube's lowest corner.
    pub height: f32,
}

impl Default for Wall {
    fn default() -> Self {
        Self { height: 2.0 }
    }
}

/// Authored on a default Blender cube. Bodies standing in its footprint are
/// lowered to `height` (if taller) and hidden from viewers outside the same
/// brush. It does not block sight lines passing through it.
#[derive(Component, Reflect, Clone, Copy, Debug)]
#[reflect(Component, Default)]
#[type_path = "delta_slayers::gameplay::vision"]
pub struct Brush {
    /// Height bodies inside are lowered to, measured up from the cube's
    /// lowest corner.
    pub height: f32,
}

impl Default for Brush {
    fn default() -> Self {
        Self { height: 1.0 }
    }
}

/// A body that sees or can be seen.
#[derive(Component, Clone, Copy, Debug)]
pub struct VisionBody {
    /// Eye and top height above the body's ground point.
    pub height: f32,
    /// How far the entity's transform sits above its ground point (NPC
    /// billboards are positioned at their visual center).
    pub origin_height: f32,
}

impl VisionBody {
    fn at(&self, transform: &Transform) -> Body {
        Body::new(
            transform.translation - Vec3::Y * self.origin_height,
            self.height,
        )
    }
}

/// Walls and brushes in world space, rebuilt only when one is added,
/// removed, changed, or moved.
#[derive(Resource, Default, Deref)]
pub struct VisionModel(VisionWorld);

pub(super) fn rebuild_vision_model(
    mut model: ResMut<VisionModel>,
    walls: Query<(&GlobalTransform, &Wall)>,
    brushes: Query<(&GlobalTransform, &Brush)>,
    changed_walls: Query<(), (With<Wall>, Or<(Changed<Wall>, Changed<GlobalTransform>)>)>,
    changed_brushes: Query<(), (With<Brush>, Or<(Changed<Brush>, Changed<GlobalTransform>)>)>,
    mut removed_walls: RemovedComponents<Wall>,
    mut removed_brushes: RemovedComponents<Brush>,
) {
    let removed = removed_walls.read().count() + removed_brushes.read().count() > 0;
    if !removed && changed_walls.is_empty() && changed_brushes.is_empty() {
        return;
    }
    let world = &mut model.0;
    world.clear();
    for (transform, wall) in &walls {
        world.push(VisionVolume::wall(transform.affine(), wall.height));
    }
    for (transform, brush) in &brushes {
        world.push(VisionVolume::brush(transform.affine(), brush.height));
    }
}

/// Shows bodies the player can see and hides the rest.
pub(super) fn hide_bodies_out_of_sight(
    model: Res<VisionModel>,
    player: Query<(&Transform, &VisionBody), With<Player>>,
    mut bodies: Query<(&Transform, &VisionBody, &mut Visibility), Without<Player>>,
) {
    let Ok((viewer_transform, viewer)) = player.single() else {
        return;
    };
    let viewer = viewer.at(viewer_transform);
    for (transform, body, mut visibility) in &mut bodies {
        let next = match model.sight(viewer, body.at(transform)) {
            Sight::Visible => Visibility::Inherited,
            Sight::Concealed(_) | Sight::Blocked(_) => Visibility::Hidden,
        };
        visibility.set_if_neq(next);
    }
}
