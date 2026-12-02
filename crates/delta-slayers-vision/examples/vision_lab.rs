//! Interactive sandbox for developing the vision system. Run from the
//! workspace root:
//!
//!     cargo run -p delta-slayers-vision --example vision_lab
//!
//! A viewer (blue) looks at a ring of target bodies of different heights.
//! Grey boxes are walls of different heights; green boxes are brushes. Each
//! sight line and target is coloured by the result:
//!
//! - green: visible
//! - red: blocked by a wall (the wall that blocks turns red too)
//! - purple: concealed in a brush the viewer is not in
//!
//! The white sphere on each body marks its effective eye/top height after any
//! brush lowers it.
//!
//! Controls (fixed keys; this lab is outside the game's rebindable input):
//! - WASD: move the viewer
//! - Q / E: lower / raise the viewer's height
//! - Arrow keys: move the selected target, Tab: select the next target
//! - Z / X: lower / raise the selected target's height
//! - 1 / 2: lower / raise every wall's height

use bevy::prelude::*;
use delta_slayers_vision::{Body, Sight, VisionVolume, VisionWorld, VolumeKind};

const MOVE_SPEED: f32 = 5.0;
const HEIGHT_SPEED: f32 = 1.5;
const BODY_RADIUS: f32 = 0.3;
const MIN_HEIGHT: f32 = 0.2;
const MAX_HEIGHT: f32 = 5.0;

const VISIBLE: Color = Color::srgb(0.3, 0.85, 0.4);
const BLOCKED: Color = Color::srgb(0.95, 0.3, 0.25);
const CONCEALED: Color = Color::srgb(0.7, 0.35, 0.95);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Vision lab".into(),
                resolution: (1360, 900).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.12, 0.13, 0.15)))
        .init_resource::<LabVision>()
        .init_resource::<SelectedTarget>()
        .add_systems(Startup, (setup_world, hud.spawn()))
        .add_systems(
            Update,
            (
                (move_viewer, edit_targets, edit_walls),
                rebuild_vision,
                (sync_body_meshes, sync_volume_meshes),
                (draw_sight, update_hud),
            )
                .chain(),
        )
        .run();
}

/// A body in the lab. Its transform origin is its ground point.
#[derive(Component)]
struct LabBody {
    height: f32,
}

#[derive(Component)]
struct Viewer;

#[derive(Component)]
struct Target {
    index: usize,
}

/// A wall or brush. Its transform is a Blender-style default cube scaled to
/// the footprint; the mesh's vertical size follows `height`.
#[derive(Component)]
struct LabVolume {
    kind: VolumeKind,
    height: f32,
    half_extents: Vec2,
}

impl LabVolume {
    fn transform(&self, center: Vec2, yaw: f32) -> Transform {
        Transform::from_xyz(center.x, self.height * 0.5, center.y)
            .with_rotation(Quat::from_rotation_y(yaw))
            .with_scale(Vec3::new(
                self.half_extents.x,
                self.height * 0.5,
                self.half_extents.y,
            ))
    }
}

#[derive(Component)]
struct BodyMaterial(Handle<StandardMaterial>);

#[derive(Component)]
struct VolumeMaterial(Handle<StandardMaterial>);

#[derive(Component, Default, Clone)]
struct HudText;

#[derive(Resource, Default)]
struct LabVision {
    world: VisionWorld,
    /// Volume entity for each index in `world.volumes()`.
    volume_entities: Vec<Entity>,
}

#[derive(Resource, Default)]
struct SelectedTarget(usize);

fn setup_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 24.0, 18.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 9000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(6.0, 12.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(40.0, 40.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.32, 0.33, 0.3))),
    ));

    let cube = meshes.add(Cuboid::new(2.0, 2.0, 2.0));
    let volumes = [
        (
            VolumeKind::Wall,
            Vec2::new(-4.0, -3.0),
            Vec2::new(3.0, 0.2),
            0.0,
            2.5,
        ),
        (
            VolumeKind::Wall,
            Vec2::new(4.0, -2.0),
            Vec2::new(0.2, 2.5),
            0.0,
            1.2,
        ),
        (
            VolumeKind::Wall,
            Vec2::new(0.0, 5.0),
            Vec2::new(2.5, 0.2),
            0.0,
            0.7,
        ),
        (
            VolumeKind::Wall,
            Vec2::new(-6.0, 4.0),
            Vec2::new(2.0, 0.2),
            0.8,
            1.8,
        ),
        (
            VolumeKind::Brush,
            Vec2::new(6.0, 5.0),
            Vec2::new(2.0, 2.0),
            0.0,
            0.8,
        ),
        (
            VolumeKind::Brush,
            Vec2::new(-8.0, -6.0),
            Vec2::new(2.5, 1.5),
            0.3,
            0.6,
        ),
    ];
    for (kind, center, half_extents, yaw, height) in volumes {
        let volume = LabVolume {
            kind,
            height,
            half_extents,
        };
        let material = materials.add(volume_material(kind, false));
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(material.clone()),
            VolumeMaterial(material),
            volume.transform(center, yaw),
            volume,
        ));
    }

    let body_mesh = meshes.add(Cylinder::new(BODY_RADIUS, 1.0));
    let mut spawn_body = |commands: &mut Commands, position: Vec2, height: f32, color: Color| {
        let material = materials.add(color);
        commands
            .spawn((
                Transform::from_xyz(position.x, 0.0, position.y),
                Visibility::default(),
                LabBody { height },
                BodyMaterial(material.clone()),
            ))
            .with_child((
                Mesh3d(body_mesh.clone()),
                MeshMaterial3d(material),
                Transform::from_xyz(0.0, height * 0.5, 0.0).with_scale(Vec3::new(1.0, height, 1.0)),
            ))
            .id()
    };

    let viewer = spawn_body(
        &mut commands,
        Vec2::new(0.0, 0.0),
        1.7,
        Color::srgb(0.3, 0.5, 1.0),
    );
    commands.entity(viewer).insert(Viewer);

    let targets = [
        (Vec2::new(-4.0, -7.0), 1.7),
        (Vec2::new(-4.0, -7.0) + Vec2::new(4.0, 0.0), 3.0),
        (Vec2::new(8.0, -2.0), 1.0),
        (Vec2::new(0.0, 8.0), 0.5),
        (Vec2::new(6.0, 5.0), 1.7),
        (Vec2::new(-8.0, -6.0), 1.7),
        (Vec2::new(-9.0, 6.0), 1.7),
    ];
    for (index, (position, height)) in targets.into_iter().enumerate() {
        let target = spawn_body(&mut commands, position, height, VISIBLE);
        commands.entity(target).insert(Target { index });
    }
}

fn volume_material(kind: VolumeKind, blocking: bool) -> StandardMaterial {
    match (kind, blocking) {
        (VolumeKind::Wall, false) => Color::srgb(0.62, 0.62, 0.66).into(),
        (VolumeKind::Wall, true) => Color::srgb(0.85, 0.35, 0.3).into(),
        (VolumeKind::Brush, _) => StandardMaterial {
            base_color: Color::srgba(0.25, 0.7, 0.3, 0.45),
            alpha_mode: AlphaMode::Blend,
            ..default()
        },
    }
}

fn hud() -> impl SceneList {
    bsn_list! {
        Node {
            position_type: PositionType::Absolute,
            left: px(12),
            top: px(12),
            padding: UiRect::all(px(10)),
        }
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6))
        Children [
            Text("")
            HudText
            TextFont { font_size: px(14) }
        ]
    }
}

fn move_viewer(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut viewer: Single<(&mut Transform, &mut LabBody), With<Viewer>>,
) {
    let dt = time.delta_secs();
    let (transform, body) = &mut *viewer;
    let direction = key_axis(
        &keys,
        [KeyCode::KeyA, KeyCode::KeyD, KeyCode::KeyW, KeyCode::KeyS],
    );
    transform.translation += direction * MOVE_SPEED * dt;
    body.height = adjust_height(&keys, body.height, KeyCode::KeyQ, KeyCode::KeyE, dt);
}

fn edit_targets(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut selected: ResMut<SelectedTarget>,
    mut targets: Query<(&Target, &mut Transform, &mut LabBody)>,
) {
    let count = targets.iter().count();
    if count == 0 {
        return;
    }
    if keys.just_pressed(KeyCode::Tab) {
        selected.0 = (selected.0 + 1) % count;
    }
    let dt = time.delta_secs();
    let direction = key_axis(
        &keys,
        [
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
        ],
    );
    for (target, mut transform, mut body) in &mut targets {
        if target.index != selected.0 {
            continue;
        }
        transform.translation += direction * MOVE_SPEED * dt;
        body.height = adjust_height(&keys, body.height, KeyCode::KeyZ, KeyCode::KeyX, dt);
    }
}

fn edit_walls(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut volumes: Query<(&mut LabVolume, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (mut volume, mut transform) in &mut volumes {
        if volume.kind != VolumeKind::Wall {
            continue;
        }
        let height = adjust_height(&keys, volume.height, KeyCode::Digit1, KeyCode::Digit2, dt);
        if height != volume.height {
            volume.height = height;
            transform.translation.y = height * 0.5;
            transform.scale.y = height * 0.5;
        }
    }
}

/// [left, right, up, down] keys to a horizontal direction on the ground.
fn key_axis(keys: &ButtonInput<KeyCode>, [left, right, up, down]: [KeyCode; 4]) -> Vec3 {
    let axis = |negative, positive| {
        keys.pressed(positive) as i32 as f32 - keys.pressed(negative) as i32 as f32
    };
    Vec3::new(axis(left, right), 0.0, axis(up, down)).normalize_or_zero()
}

fn adjust_height(
    keys: &ButtonInput<KeyCode>,
    height: f32,
    lower: KeyCode,
    raise: KeyCode,
    dt: f32,
) -> f32 {
    let change = keys.pressed(raise) as i32 as f32 - keys.pressed(lower) as i32 as f32;
    (height + change * HEIGHT_SPEED * dt).clamp(MIN_HEIGHT, MAX_HEIGHT)
}

fn rebuild_vision(mut vision: ResMut<LabVision>, volumes: Query<(Entity, &Transform, &LabVolume)>) {
    let LabVision {
        world,
        volume_entities,
    } = &mut *vision;
    world.clear();
    volume_entities.clear();
    for (entity, transform, volume) in &volumes {
        world.push(VisionVolume::new(
            volume.kind,
            transform.compute_affine(),
            volume.height,
        ));
        volume_entities.push(entity);
    }
}

fn body_of(transform: &Transform, body: &LabBody) -> Body {
    Body::new(transform.translation, body.height)
}

fn sync_body_meshes(
    bodies: Query<(&LabBody, &Children), Changed<LabBody>>,
    mut meshes: Query<&mut Transform, With<Mesh3d>>,
) {
    for (body, children) in &bodies {
        for child in children {
            if let Ok(mut transform) = meshes.get_mut(*child) {
                transform.translation.y = body.height * 0.5;
                transform.scale.y = body.height;
            }
        }
    }
}

fn sync_volume_meshes(
    vision: Res<LabVision>,
    viewer: Single<(&Transform, &LabBody), With<Viewer>>,
    targets: Query<(&Transform, &LabBody, &BodyMaterial), With<Target>>,
    volumes: Query<(Entity, &LabVolume, &VolumeMaterial)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let viewer = body_of(viewer.0, viewer.1);
    let mut blocking = Vec::new();
    for (transform, body, material) in &targets {
        let sight = vision.world.sight(viewer, body_of(transform, body));
        if let Sight::Blocked(index) = sight {
            blocking.push(vision.volume_entities[index]);
        }
        set_color(&mut materials, &material.0, sight_color(sight));
    }
    for (entity, volume, material) in &volumes {
        let wanted = volume_material(volume.kind, blocking.contains(&entity)).base_color;
        set_color(&mut materials, &material.0, wanted);
    }
}

/// Changes a material only when its colour differs, so settled frames do not
/// re-upload assets.
fn set_color(
    materials: &mut Assets<StandardMaterial>,
    handle: &Handle<StandardMaterial>,
    color: Color,
) {
    if materials.get(handle).is_some_and(|m| m.base_color != color)
        && let Some(mut material) = materials.get_mut(handle)
    {
        material.base_color = color;
    }
}

fn sight_color(sight: Sight) -> Color {
    match sight {
        Sight::Visible => VISIBLE,
        Sight::Blocked(_) => BLOCKED,
        Sight::Concealed(_) => CONCEALED,
    }
}

fn draw_sight(
    mut gizmos: Gizmos,
    vision: Res<LabVision>,
    viewer: Single<(&Transform, &LabBody), With<Viewer>>,
    targets: Query<(&Target, &Transform, &LabBody)>,
    selected: Res<SelectedTarget>,
) {
    let viewer = body_of(viewer.0, viewer.1);
    let eye = vision.world.eye(viewer);
    gizmos.sphere(Isometry3d::from_translation(eye), 0.12, Color::WHITE);
    for (target, transform, body) in &targets {
        let body = body_of(transform, body);
        let top = vision.world.eye(body);
        gizmos.line(eye, top, sight_color(vision.world.sight(viewer, body)));
        gizmos.sphere(Isometry3d::from_translation(top), 0.1, Color::WHITE);
        if target.index == selected.0 {
            gizmos.circle(
                Isometry3d::new(
                    body.ground + Vec3::Y * 0.02,
                    Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
                ),
                BODY_RADIUS + 0.25,
                Color::srgb(1.0, 0.85, 0.3),
            );
        }
    }
}

fn update_hud(
    vision: Res<LabVision>,
    viewer: Single<(&Transform, &LabBody), With<Viewer>>,
    targets: Query<(&Target, &Transform, &LabBody)>,
    selected: Res<SelectedTarget>,
    mut text: Single<&mut Text, With<HudText>>,
) {
    let viewer_body = body_of(viewer.0, viewer.1);
    let mut lines = vec![
        "WASD move viewer, Q/E viewer height".to_string(),
        "Arrows move target, Tab next target, Z/X target height".to_string(),
        "1/2 wall heights".to_string(),
        String::new(),
        format!(
            "Viewer height {:.2} (effective {:.2})",
            viewer_body.height,
            vision.world.effective_height(viewer_body)
        ),
    ];
    let mut targets: Vec<_> = targets.iter().collect();
    targets.sort_by_key(|(target, ..)| target.index);
    for (target, transform, body) in targets {
        let body = body_of(transform, body);
        let marker = if target.index == selected.0 { ">" } else { " " };
        let state = match vision.world.sight(viewer_body, body) {
            Sight::Visible => "visible",
            Sight::Blocked(_) => "blocked by wall",
            Sight::Concealed(_) => "concealed in brush",
        };
        lines.push(format!(
            "{marker} target {} height {:.2}: {state}",
            target.index + 1,
            body.height,
        ));
    }
    let next = lines.join("\n");
    if text.0 != next {
        text.0 = next;
    }
}
