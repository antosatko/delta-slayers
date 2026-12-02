//! Turns loaded Blender collections into tile and object prototypes: root
//! extraction, normalization, spawn points, and marker stripping.

use bevy::{
    asset::LoadState,
    camera::primitives::MeshAabb,
    ecs::reflect::AppTypeRegistry,
    world_serialization::{DynamicWorld, DynamicWorldBuilder, WorldAsset},
};

use super::super::{pickups::Pickup, player::MovementBlocker};
use super::*;

/// Extracts tile and object prototypes from the named collection subtrees.
///
/// Blender's glTF exporter must preserve the collection hierarchy so the
/// tiles and objects collection names are present as empty root nodes.
pub(in crate::gameplay) fn collect_assets(
    mut environment: ResMut<EnvironmentAssets>,
    mut world_assets: ResMut<Assets<WorldAsset>>,
    app_type_registry: Res<AppTypeRegistry>,
    meshes: Res<Assets<Mesh>>,
    asset_server: Res<AssetServer>,
) {
    let type_registry = app_type_registry.read();

    for index in 0..environment.sources.len() {
        if environment.sources[index].processed {
            continue;
        }

        let handle = environment.sources[index].handle.clone();
        let kind = environment.sources[index].kind;
        let path = environment.sources[index].path.clone();

        let extracted = {
            let Some(collection) = world_assets.get(&handle) else {
                if let Some(LoadState::Failed(error)) = asset_server.get_load_state(&handle) {
                    warn!("Failed to load environment asset {path}: {error}");
                    environment.sources[index].processed = true;
                }
                continue;
            };

            match kind {
                AssetSourceKind::Biome(_) => (
                    extract_collection_roots(
                        collection,
                        &type_registry,
                        "tiles",
                        PrototypeKind::Tile,
                    ),
                    extract_collection_roots(
                        collection,
                        &type_registry,
                        "objects",
                        PrototypeKind::Spawnable,
                    ),
                ),
                AssetSourceKind::General => (
                    Vec::new(),
                    extract_collection_roots(
                        collection,
                        &type_registry,
                        "objects",
                        PrototypeKind::Spawnable,
                    ),
                ),
            }
        };

        let tile_roots = extracted.0;
        let object_roots = extracted.1;
        let mut tile_count = 0;
        let mut tile_mesh_count = 0;
        let mut tile_spawn_point_count = 0;
        let mut removed_authoring_nodes = 0;
        for root in tile_roots {
            let Ok(mut asset) = WorldAsset::from_dynamic_world(&root.world, &type_registry) else {
                warn!("Could not create a tile prototype from {path}");
                continue;
            };
            let Some(root_entity) =
                normalize_prototype_root(&mut asset, root.root_name.as_ref(), &path)
            else {
                continue;
            };
            let spawn_points = collect_object_spawn_points(&asset.world, root_entity);
            let mesh_count = count_meshes(&asset.world);
            if mesh_count == 0 {
                warn!("Tile prototype from {path} lost all Mesh3d components during extraction");
                continue;
            }

            removed_authoring_nodes += strip_prototype_markers(&mut asset.world, root_entity);
            let handle = world_assets.add(asset);
            if let AssetSourceKind::Biome(biome) = kind {
                environment
                    .tiles
                    .entry(biome)
                    .or_default()
                    .push(TilePrototype {
                        handle,
                        spawn_points: spawn_points.clone(),
                    });
                tile_count += 1;
                tile_mesh_count += mesh_count;
                tile_spawn_point_count += spawn_points.len();
            }
        }

        let mut object_count = 0;
        let mut object_mesh_count = 0;
        for root in object_roots {
            let Some(definition) = root.spawnable else {
                continue;
            };
            let Ok(mut asset) = WorldAsset::from_dynamic_world(&root.world, &type_registry) else {
                warn!("Could not create a spawnable object prototype from {path}");
                continue;
            };
            let Some(root_entity) =
                normalize_prototype_root(&mut asset, root.root_name.as_ref(), &path)
            else {
                continue;
            };
            // Preserve the authored pickup explicitly on the extracted root.
            if let Some(pickup) = root.pickup {
                asset.world.entity_mut(root_entity).insert(pickup);
            }
            let Some(mesh_bottom) = prototype_mesh_bottom(&asset.world, &meshes) else {
                warn!("Could not calculate the mesh bottom for spawnable object in {path}");
                continue;
            };
            let mesh_count = count_meshes(&asset.world);
            if mesh_count == 0 {
                warn!(
                    "Spawnable object prototype from {path} lost all Mesh3d components during extraction"
                );
                continue;
            }
            let pickup_count = asset
                .world
                .iter_entities()
                .filter(|entity| entity.get::<Pickup>().is_some())
                .count();
            if pickup_count > 0 {
                info!(
                    "Extracted {pickup_count} Pickup component(s) from an object prototype in {path}"
                );
            }

            removed_authoring_nodes += strip_prototype_markers(&mut asset.world, root_entity);
            let handle = world_assets.add(asset);
            let prototype = SpawnablePrototype {
                handle,
                definition,
                mesh_bottom,
            };

            match kind {
                AssetSourceKind::Biome(biome) => {
                    environment
                        .biome_objects
                        .entry(biome)
                        .or_default()
                        .push(prototype);
                }
                AssetSourceKind::General => environment.general_objects.push(prototype),
            }
            object_count += 1;
            object_mesh_count += mesh_count;
        }

        if tile_count == 0 && matches!(kind, AssetSourceKind::Biome(_)) {
            warn!("No tile prototypes were found in the tiles collection of {path}");
        }
        if object_count == 0 {
            warn!("No SpawnableObject prototypes were found in the objects collection of {path}");
        }

        info!(
            "Loaded {tile_count} tile variants ({tile_mesh_count} meshes, {tile_spawn_point_count} authored object spawn points) and {object_count} object prototypes ({object_mesh_count} meshes); removed {removed_authoring_nodes} authoring-only nodes from {path}"
        );
        environment.sources[index].processed = true;
    }

    if environment.is_ready() {
        for (biome, _) in BIOME_FILES {
            if environment.tiles_for(biome).is_empty() {
                warn!("No tile variants were loaded for biome {biome:?}");
            }
        }
    }
}

pub(super) fn normalize_prototype_root(
    asset: &mut WorldAsset,
    root_name: Option<&Name>,
    path: &str,
) -> Option<Entity> {
    let Some(root_name) = root_name else {
        warn!("Cannot normalize an unnamed prototype root from {path}");
        return None;
    };
    let Some(root_entity) = asset
        .world
        .iter_entities()
        .find(|entity| entity.get::<Name>() == Some(root_name))
        .map(|entity| entity.id())
    else {
        warn!("Cannot find prototype root {root_name} in extracted asset {path}");
        return None;
    };

    if let Some(mut transform) = asset.world.get_mut::<Transform>(root_entity) {
        transform.translation = Vec3::ZERO;
    }

    let mut ancestors = Vec::new();
    let mut ancestor = asset.world.get::<ChildOf>(root_entity).map(ChildOf::parent);
    while let Some(entity) = ancestor {
        ancestors.push(entity);
        ancestor = asset.world.get::<ChildOf>(entity).map(ChildOf::parent);
    }
    asset.world.entity_mut(root_entity).remove::<ChildOf>();
    for entity in ancestors {
        let _ = asset.world.despawn(entity);
    }

    Some(root_entity)
}

fn asset_world_transform(world: &World, entity: Entity) -> GlobalTransform {
    let mut ancestry = Vec::new();
    let mut current = Some(entity);

    while let Some(entity) = current {
        ancestry.push(entity);
        current = world.get::<ChildOf>(entity).map(ChildOf::parent);
    }

    let mut transform = GlobalTransform::IDENTITY;
    for ancestor in ancestry.into_iter().rev() {
        let local = world
            .get::<Transform>(ancestor)
            .copied()
            .unwrap_or_default();
        transform = transform.mul_transform(local);
    }

    transform
}

/// Reads spawn markers only from the selected prototype subtree. Collection
/// and scene metadata must never become additional object spawn points.
pub(super) fn collect_object_spawn_points(
    world: &World,
    prototype_root: Entity,
) -> Vec<ObjectSpawnPoint> {
    let mut pending = vec![(prototype_root, GlobalTransform::IDENTITY)];
    let mut points = Vec::new();

    while let Some((entity, parent_transform)) = pending.pop() {
        let local = world.get::<Transform>(entity).copied().unwrap_or_default();
        let transform = parent_transform.mul_transform(local);

        if let Some(spawner) = world.get::<ObjectSpawner>(entity).copied() {
            let world_transform = transform.compute_transform();
            points.push(ObjectSpawnPoint {
                position: world_transform.translation,
                rotation: world_transform.rotation,
                spawner,
            });
        }

        if let Some(children) = world.get::<Children>(entity) {
            pending.extend(children.iter().map(|child| (child, transform)));
        }
    }

    // Stable ordering keeps seed-based placement independent of entity IDs.
    points.sort_by(|a, b| {
        a.position
            .x
            .total_cmp(&b.position.x)
            .then(a.position.y.total_cmp(&b.position.y))
            .then(a.position.z.total_cmp(&b.position.z))
            .then(a.rotation.x.total_cmp(&b.rotation.x))
            .then(a.rotation.y.total_cmp(&b.rotation.y))
            .then(a.rotation.z.total_cmp(&b.rotation.z))
            .then(a.rotation.w.total_cmp(&b.rotation.w))
            .then(a.spawner.capacity.units().cmp(&b.spawner.capacity.units()))
            .then(a.spawner.spawn_chance.total_cmp(&b.spawner.spawn_chance))
    });

    points
}

/// Finds the lowest mesh point after applying the full descendant transform
/// hierarchy. This is used only to place spawned object geometry on terrain.
pub(super) fn prototype_mesh_bottom(world: &World, meshes: &Assets<Mesh>) -> Option<f32> {
    let mut minimum_y = f32::INFINITY;
    let mut found_mesh = false;

    for entity in world.iter_entities() {
        let Some(mesh_3d) = entity.get::<Mesh3d>() else {
            continue;
        };
        let Some(mesh) = meshes.get(&mesh_3d.0) else {
            continue;
        };
        let Some(aabb) = mesh.get_aabb() else {
            continue;
        };

        let center = Vec3::new(aabb.center.x, aabb.center.y, aabb.center.z);
        let half_extents = Vec3::new(
            aabb.half_extents.x,
            aabb.half_extents.y,
            aabb.half_extents.z,
        );
        let transform = asset_world_transform(world, entity.id());

        for x in [-1.0, 1.0] {
            for y in [-1.0, 1.0] {
                for z in [-1.0, 1.0] {
                    let corner = center + half_extents * Vec3::new(x, y, z);
                    minimum_y = minimum_y.min(transform.transform_point(corner).y);
                }
            }
        }

        found_mesh = true;
    }

    (found_mesh && minimum_y.is_finite()).then_some(minimum_y)
}

/// Removes spawn metadata and unrelated Empty-only branches while retaining
/// rendered meshes and explicitly authored movement blockers.
pub(super) fn strip_prototype_markers(world: &mut World, root: Entity) -> usize {
    let entities = world
        .iter_entities()
        .map(|entity| entity.id())
        .collect::<Vec<_>>();

    for entity in entities {
        world.entity_mut(entity).remove::<ObjectSpawner>();
        world.entity_mut(entity).remove::<SpawnableObject>();
    }

    prune_non_rendering_descendants(world, root)
}

fn prune_non_rendering_descendants(world: &mut World, parent: Entity) -> usize {
    let children = world
        .get::<Children>(parent)
        .map(|children| children.iter().collect::<Vec<_>>())
        .unwrap_or_default();
    let mut removed = 0;

    for child in children {
        if hierarchy_contains_runtime_content(world, child) {
            removed += prune_non_rendering_descendants(world, child);
        } else {
            removed += despawn_subtree(world, child);
        }
    }

    removed
}

fn despawn_subtree(world: &mut World, entity: Entity) -> usize {
    let children = world
        .get::<Children>(entity)
        .map(|children| children.iter().collect::<Vec<_>>())
        .unwrap_or_default();
    let mut removed = 1;

    for child in children {
        removed += despawn_subtree(world, child);
    }

    let _ = world.despawn(entity);
    removed
}

fn hierarchy_contains_runtime_content(world: &World, entity: Entity) -> bool {
    world.get::<Mesh3d>(entity).is_some()
        || world.get::<MovementBlocker>(entity).is_some()
        || world.get::<Children>(entity).is_some_and(|children| {
            children
                .iter()
                .any(|child| hierarchy_contains_runtime_content(world, child))
        })
}

fn count_meshes(world: &World) -> usize {
    world
        .iter_entities()
        .filter(|entity| entity.get::<Mesh3d>().is_some())
        .count()
}

#[derive(Clone, Copy)]
enum PrototypeKind {
    Tile,
    Spawnable,
}

struct ExtractedRoot {
    world: DynamicWorld,
    root_name: Option<Name>,
    spawnable: Option<SpawnableObject>,
    pickup: Option<Pickup>,
}

/// Extracts direct object roots from a named Blender collection. The
/// collection container is included in each extracted world to preserve its
/// transform while other sibling objects remain outside that prototype.
fn extract_collection_roots(
    source: &WorldAsset,
    type_registry: &bevy::reflect::TypeRegistry,
    collection_name: &str,
    prototype_kind: PrototypeKind,
) -> Vec<ExtractedRoot> {
    let collection_root = source
        .world
        .iter_entities()
        .find(|entity| {
            entity
                .get::<Name>()
                .is_some_and(|name| name.as_str() == collection_name)
                && entity.get::<Children>().is_some()
        })
        .map(|entity| entity.id());

    let Some(collection_root) = collection_root else {
        warn!("GLB is missing the named {collection_name} collection node");
        return Vec::new();
    };

    let roots = source
        .world
        .get::<Children>(collection_root)
        .map(|children| children.iter().collect::<Vec<_>>())
        .unwrap_or_default();

    roots
        .into_iter()
        .filter_map(|root| {
            if matches!(prototype_kind, PrototypeKind::Tile)
                && !hierarchy_contains_mesh(&source.world, root)
            {
                warn!(
                    "Ignoring a tile entry in {collection_name} because its hierarchy contains no mesh"
                );
                return None;
            }

            let root_name = source.world.get::<Name>(root).cloned();
            let spawnable = source.world.get::<SpawnableObject>(root).copied();
            let pickup = source.world.get::<Pickup>(root).copied();

            if matches!(prototype_kind, PrototypeKind::Spawnable) && spawnable.is_none() {
                return None;
            }

            // Preserve the collection root's ancestors as well. Its ChildOf
            // reference must not point outside the extracted WorldAsset.
            let mut hierarchy = Vec::new();
            let mut ancestor = Some(collection_root);
            while let Some(entity) = ancestor {
                hierarchy.push(entity);
                ancestor = source.world.get::<ChildOf>(entity).map(ChildOf::parent);
            }
            hierarchy.reverse();
            collect_hierarchy_entities(&source.world, root, &mut hierarchy);

            let world = DynamicWorldBuilder::from_world(&source.world, type_registry)
                .extract_entities(hierarchy.into_iter())
                .remove_empty_entities()
                .build();

            Some(ExtractedRoot {
                world,
                root_name,
                spawnable,
                pickup,
            })
        })
        .collect()
}

fn hierarchy_contains_mesh(world: &World, entity: Entity) -> bool {
    world.get::<Mesh3d>(entity).is_some()
        || world.get::<Children>(entity).is_some_and(|children| {
            children
                .iter()
                .any(|child| hierarchy_contains_mesh(world, child))
        })
}

fn collect_hierarchy_entities(world: &World, entity: Entity, output: &mut Vec<Entity>) {
    output.push(entity);
    if let Some(children) = world.get::<Children>(entity) {
        for child in children.iter() {
            collect_hierarchy_entities(world, child, output);
        }
    }
}
