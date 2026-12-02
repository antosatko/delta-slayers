//! Blender-authored navigation meshes. Tag a mesh object with `NavMesh` in
//! Blender (through Skein) to define where agents may walk. At runtime every
//! tagged mesh is merged into one `ActiveNavMesh`: agents are kept on its
//! surface and follow its height, and click-to-move and NPC chasing route
//! across it. Separate pieces whose rim edges line up (such as neighboring
//! exploration tiles) are stitched together when their heights differ by at
//! most the step height; in an exploration map that is its jump height.

mod mesh;
mod path;

use bevy::{mesh::Indices, prelude::*};

use mesh::MAX_STEP_HEIGHT;
pub use mesh::NavMeshData;
pub use path::find_path;

use super::exploration::ActiveExplorationMap;
use super::npc::Npc;
use super::player::{
    MovementBlocker, MovementContact, PLAYER_VISUAL_HEIGHT, Player, move_with_collisions,
    movement_collision_contact,
};

/// Within this distance of the navmesh an agent is governed by it. Farther
/// away (for example on a generated exploration map) agents move freely.
const CAPTURE_DISTANCE: f32 = 4.0;

/// Marks a Blender mesh object as walkable floor. The object's own mesh and
/// all meshes beneath it are used; it is hidden at runtime.
///
/// Author it as a low-detail surface covering every walkable area, leaving
/// gaps where props or walls stand. Edges of the mesh behave as walls.
/// Faces steeper than about 60 degrees are ignored.
#[derive(Component, Reflect, Default, Clone, Copy, Debug)]
#[reflect(Component, Default)]
#[type_path = "delta_slayers::gameplay::navmesh"]
pub struct NavMesh;

/// World-space triangles extracted from one `NavMesh` object.
#[derive(Component)]
pub(super) struct NavMeshSource {
    triangles: Vec<[Vec3; 3]>,
}

/// The merged navmesh of every loaded `NavMesh` object, if any.
#[derive(Resource, Default)]
pub struct ActiveNavMesh(pub Option<NavMeshData>);

impl ActiveNavMesh {
    /// The navmesh governing an agent standing at `ground`, if it is close
    /// enough to be on it.
    pub fn governing(&self, ground: Vec3) -> Option<&NavMeshData> {
        self.0
            .as_ref()
            .filter(|nav| nav.closest_point(ground, CAPTURE_DISTANCE).is_some())
    }
}

/// Extracts triangles from newly loaded `NavMesh` objects, hides them, and
/// rebuilds the merged navmesh whenever sources appear or disappear, or an
/// exploration map (with its own jump height) is entered or left. Runs after
/// transform propagation so world-space positions are final.
pub(super) fn build_navmeshes(
    mut commands: Commands,
    pending: Query<Entity, (With<NavMesh>, Without<NavMeshSource>)>,
    children: Query<&Children>,
    renderables: Query<(&Mesh3d, &GlobalTransform)>,
    meshes: Res<Assets<Mesh>>,
    sources: Query<&NavMeshSource>,
    mut removed: RemovedComponents<NavMeshSource>,
    mut active: ResMut<ActiveNavMesh>,
    exploration: Res<ActiveExplorationMap>,
) {
    let mut new_sources = Vec::new();
    'roots: for root in &pending {
        let mut triangles = Vec::new();
        for entity in std::iter::once(root).chain(children.iter_descendants(root)) {
            let Ok((mesh, transform)) = renderables.get(entity) else {
                continue;
            };
            // Wait until every mesh under the object has loaded.
            let Some(mesh) = meshes.get(&mesh.0) else {
                continue 'roots;
            };
            append_triangles(mesh, transform, &mut triangles);
        }
        if triangles.is_empty() {
            warn!("NavMesh object {root:?} has no triangle meshes; it will be ignored");
        }
        new_sources.push((root, triangles));
    }

    if new_sources.is_empty() && removed.read().count() == 0 && !exploration.is_changed() {
        return;
    }

    let mut all: Vec<[Vec3; 3]> = sources
        .iter()
        .flat_map(|source| source.triangles.iter().copied())
        .collect();
    for (root, triangles) in new_sources {
        all.extend_from_slice(&triangles);
        commands
            .entity(root)
            .insert((Visibility::Hidden, NavMeshSource { triangles }));
    }
    active.0 = NavMeshData::build_with_max_step(&all, max_step(&exploration));
    match &active.0 {
        Some(nav) => info!(
            "Navmesh ready: {} walkable triangles from {} source triangles",
            nav.triangles.len(),
            all.len()
        ),
        None if !all.is_empty() => warn!("NavMesh objects contain no walkable triangles"),
        None => {}
    }
}

/// Exploration tiles are joined wherever the map lets the player jump between
/// them; elsewhere agents use the default step height.
fn max_step(exploration: &ActiveExplorationMap) -> f32 {
    exploration.0.map_or(MAX_STEP_HEIGHT, |map| {
        map.config.max_jump_height.max(MAX_STEP_HEIGHT)
    })
}

fn append_triangles(mesh: &Mesh, transform: &GlobalTransform, out: &mut Vec<[Vec3; 3]>) {
    if mesh.primitive_topology() != bevy::mesh::PrimitiveTopology::TriangleList {
        return;
    }
    let Some(positions) = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|attribute| attribute.as_float3())
    else {
        return;
    };
    let affine = transform.affine();
    let world: Vec<Vec3> = positions
        .iter()
        .map(|position| affine.transform_point3(Vec3::from(*position)))
        .collect();
    let corner = |index: usize| world.get(index).copied();
    let mut push = |a: usize, b: usize, c: usize| {
        if let (Some(a), Some(b), Some(c)) = (corner(a), corner(b), corner(c)) {
            out.push([a, b, c]);
        }
    };
    match mesh.indices() {
        Some(Indices::U16(indices)) => indices
            .chunks_exact(3)
            .for_each(|t| push(t[0] as usize, t[1] as usize, t[2] as usize)),
        Some(Indices::U32(indices)) => indices
            .chunks_exact(3)
            .for_each(|t| push(t[0] as usize, t[1] as usize, t[2] as usize)),
        None => (0..world.len() / 3).for_each(|t| push(t * 3, t * 3 + 1, t * 3 + 2)),
    }
}

/// Forgets the previous session's navmesh; the new world's `NavMesh` objects
/// rebuild it once they load.
pub(super) fn reset_navmesh(mut active: ResMut<ActiveNavMesh>) {
    active.0 = None;
}

/// Moves a circular agent from `start` by `delta`. When a navmesh governs it,
/// the navmesh's edges are its only walls; otherwise it is kept out of
/// internal blockers such as generated exploration walls. Blockers are ignored
/// on a navmesh because routes follow the navmesh's edges exactly, and the
/// generated cliff walls overlap tile corners, which would snag an agent
/// walking around a corner. Height is left to `settle_agents_on_navmesh`.
pub(super) fn move_agent<'a>(
    nav: Option<&NavMeshData>,
    blockers: impl IntoIterator<Item = &'a GlobalTransform> + Copy,
    start: Vec3,
    delta: Vec3,
    radius: f32,
) -> Vec3 {
    move_with_collisions(start, delta, |candidate, intended| {
        let into = |normal: Vec3| intended.dot(normal) < -1e-5;
        if let Some(nav) = nav {
            return nav
                .contact(candidate, radius)
                .filter(|contact| contact.off_mesh || into(contact.normal))
                .map(|contact| MovementContact {
                    normal: contact.normal,
                    penetration: contact.penetration,
                });
        }
        blockers.into_iter().find_map(|blocker| {
            let contact = movement_collision_contact(candidate, blocker)?;
            into(contact.normal).then_some(contact)
        })
    })
}

/// Keeps agents on the navmesh: places them at its surface height and pulls
/// any agent that ended up just off it (after spawning, loading, or fast
/// travel) onto the nearest floor.
pub(super) fn settle_agents_on_navmesh(
    active: Res<ActiveNavMesh>,
    mut player: Query<&mut Transform, (With<Player>, Without<Npc>)>,
    mut npcs: Query<&mut Transform, (With<Npc>, Without<Player>)>,
) {
    if active.0.is_none() {
        return;
    }
    let settle = |ground: Vec3| -> Option<Vec3> {
        let nav = active.governing(ground)?;
        match nav.locate(ground) {
            Some((_, height)) => Some(ground.with_y(height)),
            None => nav
                .closest_point(ground, CAPTURE_DISTANCE)
                .map(|(_, point)| point),
        }
    };

    for mut transform in &mut player {
        if let Some(ground) = settle(transform.translation)
            && transform.translation.distance_squared(ground) > 1e-8
        {
            transform.translation = ground;
        }
    }
    for mut transform in &mut npcs {
        let ground = transform.translation - Vec3::Y * PLAYER_VISUAL_HEIGHT;
        if let Some(settled) = settle(ground)
            && ground.distance_squared(settled) > 1e-8
        {
            transform.translation = settled + Vec3::Y * PLAYER_VISUAL_HEIGHT;
        }
    }
}

/// Internal blockers, which only exploration generation spawns.
pub(super) type BlockerQuery<'w, 's> =
    Query<'w, 's, &'static GlobalTransform, With<MovementBlocker>>;

#[cfg(test)]
mod tests;
