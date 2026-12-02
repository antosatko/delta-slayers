//! NPC movement that reuses the player collision resolver.

use bevy::{
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
};

use super::{
    navmesh::{ActiveNavMesh, BlockerQuery, find_path, move_agent},
    player::{PLAYER_COLLIDER_RADIUS, PLAYER_VISUAL_HEIGHT, Player},
    spawning::WorldStartup,
};

/// How often a chasing NPC recomputes its navmesh route to the player.
const ROUTE_REFRESH_SECONDS: f32 = 0.5;
const WAYPOINT_REACHED_DISTANCE: f32 = 0.1;

/// A non-player character that follows the player. Its transform sits
/// `PLAYER_VISUAL_HEIGHT` above its ground point, like the player's visual;
/// movement and collision use the ground point.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Npc(pub(super) NpcKind);

/// The NPCs in the world. Their numbers are placeholders until NPCs have
/// real design.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NpcKind {
    /// A cheerful stranger in a purple suit.
    Dobrak,
    /// A tall, slow robot with a burning core.
    Robot,
    /// A small, quick robot.
    Robotek,
}

impl NpcKind {
    pub(super) const ALL: [Self; 3] = [Self::Dobrak, Self::Robot, Self::Robotek];

    const fn art_path(self) -> &'static str {
        match self {
            Self::Dobrak => "npc/dobrak.png",
            Self::Robot => "npc/robot.png",
            Self::Robotek => "npc/robotek.png",
        }
    }

    /// Pixel size of the artwork, for keeping its aspect ratio.
    const fn art_size(self) -> Vec2 {
        match self {
            Self::Dobrak | Self::Robot => Vec2::new(64.0, 64.0),
            Self::Robotek => Vec2::new(32.0, 32.0),
        }
    }

    /// Height of the billboard and of the body for line of sight, in metres.
    const fn height(self) -> f32 {
        match self {
            Self::Dobrak => 1.75,
            Self::Robot => 2.1,
            Self::Robotek => 0.9,
        }
    }

    /// Chase speed in metres per second.
    const fn chase_speed(self) -> f32 {
        match self {
            Self::Dobrak => 2.4,
            Self::Robot => 1.6,
            Self::Robotek => 3.2,
        }
    }

    /// How close the NPC comes to the player's ground point. Each kind keeps
    /// a different distance so they do not crowd into one spot.
    const fn stop_distance(self) -> f32 {
        let personal_space = match self {
            Self::Dobrak => 0.45,
            Self::Robot => 1.4,
            Self::Robotek => 0.9,
        };
        PLAYER_COLLIDER_RADIUS * 2.0 + personal_space
    }

    /// The NPC's transform position beside a player standing at
    /// `player_ground`, used when the world starts and after fast travel.
    pub(super) fn origin_beside(self, player_ground: Vec3) -> Vec3 {
        let offset = match self {
            Self::Dobrak => Vec3::new(3.0, 0.0, 3.0),
            Self::Robot => Vec3::new(-3.0, 0.0, 3.0),
            Self::Robotek => Vec3::new(3.0, 0.0, -3.0),
        };
        player_ground + offset + Vec3::Y * PLAYER_VISUAL_HEIGHT
    }

    fn billboard_size(self) -> Vec2 {
        let art = self.art_size();
        Vec2::new(self.height() * art.x / art.y, self.height())
    }
}

/// An NPC's current navmesh route; refreshed periodically while chasing.
#[derive(Component, Default)]
pub(super) struct NpcRoute {
    waypoints: Vec<Vec3>,
    refresh_in: f32,
}

/// Spawns every NPC beside the player's final initial position. This runs
/// after authored spawn-point placement, so new games and loaded saves both
/// start with the NPCs nearby.
pub(super) fn spawn_npcs(
    mut commands: Commands,
    startup: Res<WorldStartup>,
    player: Query<&Transform, With<Player>>,
    existing: Query<(), With<Npc>>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !startup.spawn_point_applied || !existing.is_empty() {
        return;
    }
    let Ok(player) = player.single() else {
        return;
    };

    for kind in NpcKind::ALL {
        // Pixel art: sample the nearest texel so the sprite stays crisp.
        let texture = asset_server
            .load_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.sampler = ImageSampler::nearest();
            })
            .load(kind.art_path());
        let material = materials.add(StandardMaterial {
            base_color_texture: Some(texture),
            alpha_mode: super::billboard::BILLBOARD_ALPHA_MODE,
            unlit: true,
            ..default()
        });
        // The quad stands on the ground point, below the transform origin.
        let size = kind.billboard_size();
        let quad = Mesh::from(Rectangle::from_size(size))
            .translated_by(Vec3::Y * (size.y / 2.0 - PLAYER_VISUAL_HEIGHT));
        commands.spawn((
            Mesh3d(meshes.add(quad)),
            MeshMaterial3d(material),
            Transform::from_translation(kind.origin_beside(player.translation)),
            Npc(kind),
            NpcRoute::default(),
            super::vision::VisionBody {
                height: kind.height(),
                origin_height: PLAYER_VISUAL_HEIGHT,
            },
            super::billboard::Billboard,
            super::billboard::SquashOnMove,
            DespawnOnExit(crate::app::state::AppState::InGame),
        ));
    }
}

/// Moves each NPC toward the player. On a navmesh it follows a periodically
/// refreshed route around obstacles; elsewhere it heads straight for the
/// player. Both use the same collision handling as player movement.
pub(super) fn chase_player(
    time: Res<Time>,
    navmesh: Res<ActiveNavMesh>,
    blockers: BlockerQuery,
    player: Query<&Transform, (With<Player>, Without<Npc>)>,
    mut npcs: Query<(&mut Transform, &mut NpcRoute, &Npc), Without<Player>>,
) {
    let Ok(player) = player.single() else {
        return;
    };

    let delta_secs = time.delta_secs();
    if !delta_secs.is_finite() || delta_secs <= 0.0 {
        return;
    }

    for (mut npc, mut route, &Npc(kind)) in &mut npcs {
        let ground_position = npc.translation - Vec3::Y * PLAYER_VISUAL_HEIGHT;
        let nav = navmesh.governing(ground_position);

        route.refresh_in -= delta_secs;
        match nav {
            Some(nav) if route.refresh_in <= 0.0 => {
                route.waypoints = find_path(
                    nav,
                    ground_position,
                    player.translation,
                    PLAYER_COLLIDER_RADIUS,
                )
                .unwrap_or_default();
                route.refresh_in = ROUTE_REFRESH_SECONDS;
            }
            None => route.waypoints.clear(),
            _ => {}
        }
        let reached = route
            .waypoints
            .iter()
            .take_while(|waypoint| {
                horizontal_distance(**waypoint, ground_position) <= WAYPOINT_REACHED_DISTANCE
            })
            .count();
        route.waypoints.drain(..reached);

        // Head for the next corner while one remains; the final leg (or no
        // route) approaches the player and stops at personal-space distance.
        let movement = match route.waypoints.as_slice() {
            [corner, _, ..]
                if horizontal_distance(player.translation, ground_position)
                    > kind.stop_distance() =>
            {
                step_toward(ground_position, *corner, kind.chase_speed() * delta_secs)
            }
            _ => chase_step(kind, ground_position, player.translation, delta_secs),
        };
        if movement == Vec3::ZERO {
            continue;
        }
        let next_position = move_agent(
            nav,
            &blockers,
            ground_position,
            movement,
            PLAYER_COLLIDER_RADIUS,
        );

        npc.translation.x = next_position.x;
        npc.translation.z = next_position.z;
    }
}

fn horizontal_distance(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}

fn step_toward(position: Vec3, target: Vec3, max_distance: f32) -> Vec3 {
    let mut offset = target - position;
    offset.y = 0.0;
    let distance = offset.length();
    if distance <= f32::EPSILON {
        return Vec3::ZERO;
    }
    offset / distance * distance.min(max_distance)
}

fn chase_step(kind: NpcKind, position: Vec3, target: Vec3, delta_secs: f32) -> Vec3 {
    if !delta_secs.is_finite() || delta_secs <= 0.0 {
        return Vec3::ZERO;
    }

    let mut offset = target - position;
    offset.y = 0.0;
    let distance = offset.length();
    let remaining_distance = distance - kind.stop_distance();
    if remaining_distance <= 0.0 || distance <= f32::EPSILON {
        return Vec3::ZERO;
    }

    offset / distance * (kind.chase_speed() * delta_secs).min(remaining_distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn npc_stops_at_its_personal_space_distance() {
        for kind in NpcKind::ALL {
            let target = Vec3::X * (kind.stop_distance() - 0.1);
            assert_eq!(chase_step(kind, Vec3::ZERO, target, 1.0), Vec3::ZERO);
        }
    }

    #[test]
    fn npc_chase_step_is_speed_limited_and_horizontal() {
        for kind in NpcKind::ALL {
            let movement = chase_step(kind, Vec3::ZERO, Vec3::new(100.0, 50.0, 0.0), 1.0);
            assert!((movement.length() - kind.chase_speed()).abs() < 1e-5);
            assert_eq!(movement.y, 0.0);
            assert!(movement.x > 0.0);
        }
    }

    #[test]
    fn npc_reaches_but_does_not_cross_its_stop_distance() {
        let kind = NpcKind::Dobrak;
        let target = Vec3::X * (kind.stop_distance() + 0.2);
        let movement = chase_step(kind, Vec3::ZERO, target, 1.0);
        assert!((movement.length() - 0.2).abs() < 1e-5);
    }

    #[test]
    fn npcs_keep_apart_from_each_other() {
        for (index, a) in NpcKind::ALL.into_iter().enumerate() {
            for b in NpcKind::ALL.into_iter().skip(index + 1) {
                assert_ne!(a.stop_distance(), b.stop_distance(), "{a:?} {b:?}");
                assert_ne!(a.origin_beside(Vec3::ZERO), b.origin_beside(Vec3::ZERO));
            }
        }
    }

    #[test]
    fn art_sizes_match_the_files() {
        for kind in NpcKind::ALL {
            let path = std::path::Path::new("assets").join(kind.art_path());
            let header = std::fs::read(&path).unwrap_or_else(|error| {
                panic!("{}: {error}", path.display());
            });
            // PNG: width and height are big-endian at bytes 16..24.
            let width = u32::from_be_bytes(header[16..20].try_into().unwrap());
            let height = u32::from_be_bytes(header[20..24].try_into().unwrap());
            assert_eq!(kind.art_size(), Vec2::new(width as f32, height as f32));
        }
    }
}
