use super::{collect::*, *};
use crate::gameplay::player::MovementBlocker;

#[test]
fn size_ranks_have_increasing_order() {
    assert_eq!(ObjectSizeRank::Small.units(), 1);
    assert_eq!(ObjectSizeRank::Medium.units(), 2);
    assert_eq!(ObjectSizeRank::Large.units(), 3);
}

#[test]
fn all_authored_spawn_points_keep_nested_transforms_and_ignore_ancestors() {
    let mut world = World::new();
    let scene_root = world
        .spawn((Transform::IDENTITY, ObjectSpawner::default()))
        .id();
    let root = world
        .spawn((
            Transform::from_xyz(10.0, 1.0, -4.0).with_scale(Vec3::new(2.0, 1.0, 2.0)),
            ChildOf(scene_root),
        ))
        .id();

    world.spawn((
        Transform::from_xyz(1.0, 0.0, 2.0),
        ObjectSpawner {
            capacity: ObjectSizeRank::Small,
            spawn_chance: 0.5,
        },
        ChildOf(root),
    ));
    world.spawn((
        Transform::from_xyz(-2.0, 0.0, 0.0),
        ObjectSpawner {
            capacity: ObjectSizeRank::Large,
            spawn_chance: 1.0,
        },
        ChildOf(root),
    ));

    let points = collect_object_spawn_points(&world, root);

    assert_eq!(points.len(), 2);
    assert!(
        points
            .iter()
            .any(|point| { point.position.abs_diff_eq(Vec3::new(12.0, 1.0, 0.0), 1e-5) })
    );
    assert!(
        points
            .iter()
            .any(|point| { point.position.abs_diff_eq(Vec3::new(6.0, 1.0, -4.0), 1e-5) })
    );
}

#[test]
fn marker_only_empty_nodes_are_removed_but_mesh_hierarchy_is_kept() {
    let mut world = World::new();
    let root = world
        .spawn((
            Name::new("Tile"),
            Transform::IDENTITY,
            Mesh3d(Handle::<Mesh>::default()),
            ObjectSpawner::default(),
        ))
        .id();
    let marker = world
        .spawn((
            Name::new("Spawn marker"),
            Transform::from_xyz(2.0, 0.0, 1.0),
            ObjectSpawner::default(),
            ChildOf(root),
        ))
        .id();
    let group = world
        .spawn((Name::new("Mesh group"), Transform::IDENTITY, ChildOf(root)))
        .id();
    let mesh_child = world
        .spawn((
            Transform::IDENTITY,
            Mesh3d(Handle::<Mesh>::default()),
            ChildOf(group),
        ))
        .id();
    let empty_branch = world
        .spawn((
            Name::new("Unsupported empty"),
            Transform::IDENTITY,
            ChildOf(root),
        ))
        .id();
    let blocker_parent = world
        .spawn((
            Name::new("Authored blocker parent"),
            Transform::from_xyz(0.0, 0.0, 2.0),
            ChildOf(root),
        ))
        .id();
    let blocker = world
        .spawn((
            Name::new("Authored movement blocker"),
            Transform::from_xyz(1.0, 0.0, 0.0),
            MovementBlocker,
            ChildOf(blocker_parent),
        ))
        .id();

    let removed = strip_prototype_markers(&mut world, root);

    assert_eq!(removed, 2);
    assert!(world.get::<ObjectSpawner>(root).is_none());
    assert!(world.get::<ObjectSpawner>(marker).is_none());
    assert!(world.get::<Transform>(marker).is_none());
    assert!(world.get::<Transform>(empty_branch).is_none());
    assert!(world.get::<Transform>(blocker_parent).is_some());
    assert!(world.get::<Transform>(blocker).is_some());
    assert!(world.get::<MovementBlocker>(blocker).is_some());
    assert!(world.get::<Transform>(group).is_some());
    assert!(world.get::<Mesh3d>(mesh_child).is_some());
}

#[test]
fn prototype_mesh_bottom_includes_mesh_and_ancestor_transforms() {
    let mut meshes = Assets::<Mesh>::default();
    let mesh_handle = meshes.add(Cuboid::new(2.0, 1.0, 4.0));

    let mut world = World::new();
    let root = world
        .spawn(Transform::from_xyz(10.0, 3.0, 4.0).with_scale(Vec3::new(2.0, 1.0, 1.0)))
        .id();
    world.spawn((
        Mesh3d(mesh_handle),
        Transform::from_xyz(1.0, 0.0, 0.0),
        ChildOf(root),
    ));

    let mesh_bottom = prototype_mesh_bottom(&world, &meshes).unwrap();

    assert!((mesh_bottom - 2.5).abs() < 1e-5);
}

#[test]
fn normalize_prototype_root_removes_collection_ancestors() {
    let mut world = World::new();
    let scene = world.spawn(Transform::IDENTITY).id();
    let collection = world.spawn((Transform::IDENTITY, ChildOf(scene))).id();
    let root = world
        .spawn((
            Name::new("Prototype"),
            Transform::from_xyz(12.0, 3.0, -11.0),
            ChildOf(collection),
        ))
        .id();
    let mut asset = WorldAsset::new(world);

    assert_eq!(
        normalize_prototype_root(&mut asset, Some(&Name::new("Prototype")), "test.glb"),
        Some(root)
    );

    assert!(asset.world.get::<ChildOf>(root).is_none());
    assert!(asset.world.get::<Transform>(scene).is_none());
    assert!(asset.world.get::<Transform>(collection).is_none());
    assert_eq!(
        asset.world.get::<Transform>(root).unwrap().translation,
        Vec3::ZERO
    );
}

#[test]
fn default_spawner_has_large_capacity_and_a_bounded_spawn_chance() {
    let spawner = ObjectSpawner::default();

    assert_eq!(spawner.capacity, ObjectSizeRank::Large);
    assert!((0.0..=1.0).contains(&spawner.effective_spawn_chance()));
}

#[test]
fn prototype_root_translation_is_reset_without_changing_rotation_or_scale() {
    let rotation = Quat::from_rotation_y(0.7);
    let scale = Vec3::new(1.2, 0.8, 1.4);
    let mut world = World::new();
    let root = world
        .spawn((
            Name::new("Prototype"),
            Transform {
                translation: Vec3::new(12.0, 3.0, -11.0),
                rotation,
                scale,
            },
        ))
        .id();
    let mut asset = WorldAsset::new(world);

    assert_eq!(
        normalize_prototype_root(&mut asset, Some(&Name::new("Prototype")), "test.glb"),
        Some(root)
    );

    let transform = asset.world.get::<Transform>(root).unwrap();
    assert_eq!(transform.translation, Vec3::ZERO);
    assert_eq!(transform.rotation, rotation);
    assert_eq!(transform.scale, scale);
}

#[test]
fn invalid_spawn_chance_uses_the_default() {
    let spawner = ObjectSpawner {
        spawn_chance: f32::NAN,
        ..default()
    };

    assert_eq!(
        spawner.effective_spawn_chance(),
        ObjectSpawner::default().spawn_chance
    );
}
