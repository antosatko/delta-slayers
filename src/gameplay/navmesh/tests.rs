use super::*;

/// Two triangles forming an axis-aligned rectangle at `height`.
fn quad(min: Vec2, max: Vec2, height: f32) -> [[Vec3; 3]; 2] {
    let a = Vec3::new(min.x, height, min.y);
    let b = Vec3::new(max.x, height, min.y);
    let c = Vec3::new(max.x, height, max.y);
    let d = Vec3::new(min.x, height, max.y);
    [[a, b, c], [a, c, d]]
}

/// An L-shaped floor: a corridor along +X from (0,0) to (10,2), then up +Z
/// from (8,2) to (10,10). Built from shared-edge quads.
fn l_shape() -> NavMeshData {
    let mut triangles = Vec::new();
    triangles.extend(quad(Vec2::new(0.0, 0.0), Vec2::new(8.0, 2.0), 0.0));
    triangles.extend(quad(Vec2::new(8.0, 0.0), Vec2::new(10.0, 2.0), 0.0));
    triangles.extend(quad(Vec2::new(8.0, 2.0), Vec2::new(10.0, 10.0), 0.0));
    NavMeshData::build(&triangles).expect("walkable")
}

#[test]
fn steep_and_degenerate_faces_are_not_walkable() {
    let wall = [
        Vec3::ZERO,
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
    ];
    let sliver = [Vec3::ZERO, Vec3::X, Vec3::X * 2.0];
    assert!(NavMeshData::build(&[wall, sliver]).is_none());
}

#[test]
fn locating_points_reports_the_surface_height() {
    // A ramp rising 2 m over 4 m along X.
    let ramp = [
        [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(4.0, 2.0, 0.0),
            Vec3::new(4.0, 2.0, 4.0),
        ],
        [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(4.0, 2.0, 4.0),
            Vec3::new(0.0, 0.0, 4.0),
        ],
    ];
    let nav = NavMeshData::build(&ramp).unwrap();

    let height = nav.height_at(Vec3::new(2.0, 1.2, 1.0)).unwrap();
    assert!((height - 1.0).abs() < 1e-4);
    assert!(nav.height_at(Vec3::new(5.0, 0.0, 1.0)).is_none());
}

#[test]
fn stacked_floors_resolve_to_the_one_nearest_the_agent() {
    let mut triangles = quad(Vec2::ZERO, Vec2::splat(4.0), 0.0).to_vec();
    triangles.extend(quad(Vec2::ZERO, Vec2::splat(4.0), 3.0));
    let nav = NavMeshData::build(&triangles).unwrap();

    assert_eq!(nav.height_at(Vec3::new(1.0, 0.2, 1.0)), Some(0.0));
    assert_eq!(nav.height_at(Vec3::new(1.0, 2.9, 1.0)), Some(3.0));
}

#[test]
fn edges_push_an_agent_back_inside() {
    let nav = l_shape();
    // 0.1 m from the corridor's lower wall (z = 0) with a 0.3 m radius.
    let contact = nav.contact(Vec3::new(4.0, 0.0, 0.1), 0.3).unwrap();
    assert!(!contact.off_mesh);
    assert!((contact.normal - Vec3::Z).length() < 1e-5);
    assert!((contact.penetration - 0.2).abs() < 1e-5);

    // Shared interior edges never block.
    assert!(nav.contact(Vec3::new(8.0, 0.0, 1.0), 0.3).is_none());
}

#[test]
fn agents_off_the_mesh_are_pulled_back_on() {
    let nav = l_shape();
    let contact = nav.contact(Vec3::new(4.0, 0.0, -0.5), 0.3).unwrap();
    assert!(contact.off_mesh);
    assert!((contact.normal - Vec3::Z).length() < 1e-5);
}

#[test]
fn movement_slides_along_navmesh_edges() {
    let nav = l_shape();
    let start = Vec3::new(2.0, 0.0, 1.0);
    // Push diagonally into the wall at z = 0.
    let end = move_agent(Some(&nav), &[], start, Vec3::new(2.0, 0.0, -2.0), 0.3);
    assert!(end.z >= 0.3 - 1e-3, "kept clear of the wall: {end}");
    assert!(end.x > start.x + 1.5, "slid along the wall: {end}");
}

#[test]
fn paths_turn_the_corner_instead_of_cutting_through_walls() {
    let nav = l_shape();
    let path = find_path(
        &nav,
        Vec3::new(1.0, 0.0, 1.0),
        Vec3::new(9.0, 0.0, 9.0),
        0.3,
    )
    .unwrap();

    // The route bends only around the inner corner at (8, 2), keeping the
    // agent radius of clearance, then heads straight for the goal.
    let (goal, corners) = path.split_last().unwrap();
    assert_eq!(*goal, Vec3::new(9.0, 0.0, 9.0));
    assert!(!corners.is_empty(), "{path:?}");
    let inner_corner = Vec3::new(8.0, 0.0, 2.0);
    for corner in corners {
        let clearance = corner.distance(inner_corner);
        assert!((0.29..0.45).contains(&clearance), "{corner} in {path:?}");
    }
}

#[test]
fn straight_paths_have_no_intermediate_waypoints() {
    let nav = l_shape();
    let path = find_path(
        &nav,
        Vec3::new(1.0, 0.0, 1.0),
        Vec3::new(9.0, 0.0, 1.0),
        0.3,
    )
    .unwrap();
    assert_eq!(path, vec![Vec3::new(9.0, 0.0, 1.0)]);
}

#[test]
fn goals_off_the_mesh_snap_to_the_nearest_floor() {
    let nav = l_shape();
    let path = find_path(
        &nav,
        Vec3::new(1.0, 0.0, 1.0),
        Vec3::new(4.0, 0.0, 6.0),
        0.3,
    )
    .unwrap();
    let goal = *path.last().unwrap();
    assert!(nav.height_at(goal).is_some());
    assert!((goal - Vec3::new(4.0, 0.0, 2.0)).length() < 1e-3, "{goal}");
}

#[test]
fn disconnected_islands_are_unreachable() {
    let mut triangles = quad(Vec2::ZERO, Vec2::splat(2.0), 0.0).to_vec();
    triangles.extend(quad(Vec2::new(5.0, 0.0), Vec2::new(7.0, 2.0), 0.0));
    let nav = NavMeshData::build(&triangles).unwrap();
    assert!(
        find_path(
            &nav,
            Vec3::new(1.0, 0.0, 1.0),
            Vec3::new(6.0, 0.0, 1.0),
            0.3
        )
        .is_none()
    );
}

#[test]
fn clicks_raycast_onto_the_surface() {
    let nav = l_shape();
    let ray = Ray3d::new(Vec3::new(4.0, 10.0, 1.0), Dir3::NEG_Y);
    assert_eq!(nav.raycast(ray), Some(Vec3::new(4.0, 0.0, 1.0)));
    let miss = Ray3d::new(Vec3::new(4.0, 10.0, 6.0), Dir3::NEG_Y);
    assert!(nav.raycast(miss).is_none());
}

#[test]
fn agents_far_from_the_navmesh_are_not_governed_by_it() {
    let active = ActiveNavMesh(Some(l_shape()));
    assert!(active.governing(Vec3::new(4.0, 0.0, 1.0)).is_some());
    assert!(active.governing(Vec3::new(512.0, 0.0, 512.0)).is_none());
}

/// Two flat tiles side by side whose shared rim edge (x = 4) is at different
/// heights, as neighboring exploration tiles are.
fn stepped_tiles(step: f32) -> Vec<[Vec3; 3]> {
    let mut triangles = quad(Vec2::ZERO, Vec2::new(4.0, 4.0), 0.0).to_vec();
    triangles.extend(quad(Vec2::new(4.0, 0.0), Vec2::new(8.0, 4.0), step));
    triangles
}

#[test]
fn matching_rim_edges_within_the_step_height_are_stitched() {
    let nav = NavMeshData::build_with_max_step(&stepped_tiles(1.4), 1.5).unwrap();

    // The seam no longer blocks an agent standing on it.
    assert!(nav.contact(Vec3::new(3.9, 0.0, 2.0), 0.3).is_none());
    // Stepping across reaches the higher tile's floor.
    assert_eq!(nav.height_at(Vec3::new(4.2, 0.0, 2.0)), Some(1.4));

    let path = find_path(
        &nav,
        Vec3::new(1.0, 0.0, 2.0),
        Vec3::new(7.0, 1.4, 2.0),
        0.3,
    )
    .expect("the tiles are connected");
    let goal = *path.last().unwrap();
    assert!((goal - Vec3::new(7.0, 1.4, 2.0)).length() < 1e-4);
}

#[test]
fn rim_edges_beyond_the_step_height_stay_walls() {
    let nav = NavMeshData::build_with_max_step(&stepped_tiles(2.0), 1.5).unwrap();

    let contact = nav.contact(Vec3::new(3.9, 0.0, 2.0), 0.3).unwrap();
    assert!((contact.normal - Vec3::NEG_X).length() < 1e-5);
    assert!(
        find_path(
            &nav,
            Vec3::new(1.0, 0.0, 2.0),
            Vec3::new(7.0, 2.0, 2.0),
            0.3
        )
        .is_none()
    );
}

/// A hexagonal tile like the exploration tile models: a flat outer ring, a
/// thin ramp, and a slightly raised center plateau.
fn tile_with_plateau() -> NavMeshData {
    let corner = |radius: f32, index: usize, height: f32| {
        let angle = std::f32::consts::FRAC_PI_3 * index as f32;
        Vec3::new(radius * angle.sin(), height, radius * angle.cos())
    };
    let mut triangles = Vec::new();
    for side in 0..6 {
        let next = (side + 1) % 6;
        let (outer, outer_next) = (corner(6.0, side, 0.0), corner(6.0, next, 0.0));
        let (inner, inner_next) = (corner(2.3, side, 0.0), corner(2.3, next, 0.0));
        let (top, top_next) = (corner(2.2, side, 0.1), corner(2.2, next, 0.1));
        triangles.push([outer, outer_next, inner_next]);
        triangles.push([outer, inner_next, inner]);
        triangles.push([inner, inner_next, top_next]);
        triangles.push([inner, top_next, top]);
    }
    for [a, b, c] in [[0, 1, 2], [0, 2, 3], [0, 3, 4], [0, 4, 5]] {
        triangles.push([
            corner(2.2, a, 0.1),
            corner(2.2, b, 0.1),
            corner(2.2, c, 0.1),
        ]);
    }
    NavMeshData::build(&triangles).unwrap()
}

#[test]
fn routes_cross_a_gentle_rise_instead_of_going_around_it() {
    let nav = tile_with_plateau();
    let start = Vec3::new(-4.5, 0.0, 0.3);
    let goal = Vec3::new(4.5, 0.0, -0.3);
    let path = find_path(&nav, start, goal, 0.32).unwrap();

    // Walkable all the way, so the route is a straight line to the goal.
    assert_eq!(path.len(), 1, "unexpected detour: {path:?}");
}

#[test]
fn generated_blockers_do_not_snag_agents_on_a_navmesh() {
    let nav = l_shape();
    // A cliff wall poking past a corner, as generated exploration walls do.
    let blocker = GlobalTransform::from(
        Transform::from_xyz(4.0, 0.0, 1.0).with_scale(Vec3::new(0.18, 3.0, 0.5)),
    );
    let start = Vec3::new(3.0, 0.0, 1.0);
    let end = move_agent(Some(&nav), &[blocker], start, Vec3::new(2.0, 0.0, 0.0), 0.3);
    assert!((end - Vec3::new(5.0, 0.0, 1.0)).length() < 1e-4);

    // Without a navmesh the blocker still stops the agent.
    let end = move_agent(None, &[blocker], start, Vec3::new(2.0, 0.0, 0.0), 0.3);
    assert!(end.x < 4.0);
}

/// Follows `path` the way the player does: fixed steps toward the next
/// waypoint through `move_agent`, dropping waypoints within 3 cm. Returns
/// where the agent ends up after a bounded number of frames.
fn walk_route(nav: &NavMeshData, start: Vec3, mut path: Vec<Vec3>, radius: f32) -> Vec3 {
    let step = 5.0 / 60.0;
    let mut position = start;
    for _ in 0..2000 {
        while path
            .first()
            .is_some_and(|waypoint| (xz_of(*waypoint) - xz_of(position)).length() <= 0.03)
        {
            path.remove(0);
        }
        let Some(waypoint) = path.first().copied() else {
            break;
        };
        let mut offset = waypoint - position;
        offset.y = 0.0;
        let distance = offset.length();
        let next = move_agent(
            Some(nav),
            &[],
            position,
            offset / distance * distance.min(step),
            radius,
        );
        position.x = next.x;
        position.z = next.z;
    }
    position
}

fn xz_of(point: Vec3) -> Vec2 {
    Vec2::new(point.x, point.z)
}

#[test]
fn agents_following_a_route_reach_every_corner() {
    let nav = l_shape();
    let start = Vec3::new(1.0, 0.0, 1.0);
    for goal in [
        Vec3::new(8.4, 0.0, 9.0),
        Vec3::new(8.35, 0.0, 6.0),
        Vec3::new(9.0, 0.0, 9.0),
        Vec3::new(8.5, 0.0, 3.0),
    ] {
        let path = find_path(&nav, start, goal, 0.32).unwrap();
        let end = walk_route(&nav, start, path.clone(), 0.32);
        let target = *path.last().unwrap();
        assert!(
            (xz_of(end) - xz_of(target)).length() <= 0.05,
            "stuck at {end} on the way to {target} via {path:?}"
        );
    }
}

/// The town's authored navmesh: long, thin triangles around two holes, the
/// larger one (x -12.55..-10.14, z -2.04..2.76) where a tank stands.
fn town_navmesh() -> NavMeshData {
    NavMeshData::build(&[
        [
            Vec3::new(5.0590, 0.1269, 13.9983),
            Vec3::new(27.0985, 0.1269, 27.0985),
            Vec3::new(26.9510, 0.2066, -27.0247),
        ],
        [
            Vec3::new(5.0590, 0.1269, 15.9157),
            Vec3::new(27.0985, 0.1269, 27.0985),
            Vec3::new(5.0590, 0.1269, 13.9983),
        ],
        [
            Vec3::new(-27.0985, 0.1269, 27.0985),
            Vec3::new(3.0450, 0.1269, 15.9157),
            Vec3::new(3.0450, 0.1269, 13.9983),
        ],
        [
            Vec3::new(-27.0985, 0.1269, 27.0985),
            Vec3::new(3.0450, 0.1269, 13.9983),
            Vec3::new(-10.1421, 0.1431, 2.7610),
        ],
        [
            Vec3::new(-10.1421, 0.1431, 2.7610),
            Vec3::new(3.0450, 0.1269, 13.9983),
            Vec3::new(26.9510, 0.2066, -27.0247),
        ],
        [
            Vec3::new(-10.1421, 0.1431, 2.7610),
            Vec3::new(26.9510, 0.2066, -27.0247),
            Vec3::new(-10.1447, 0.1269, -2.0392),
        ],
        [
            Vec3::new(-27.0985, 0.1269, 27.0985),
            Vec3::new(-12.5498, 0.1431, 2.7610),
            Vec3::new(-12.5524, 0.1269, -2.0392),
        ],
        [
            Vec3::new(-27.0985, 0.1269, 27.0985),
            Vec3::new(-12.5524, 0.1269, -2.0392),
            Vec3::new(-27.0985, 0.1269, -27.0985),
        ],
        [
            Vec3::new(-27.0985, 0.1269, -27.0985),
            Vec3::new(-12.5524, 0.1269, -2.0392),
            Vec3::new(26.9510, 0.2066, -27.0247),
        ],
        [
            Vec3::new(-27.0985, 0.1269, 27.0985),
            Vec3::new(27.0985, 0.1269, 27.0985),
            Vec3::new(5.0590, 0.1269, 15.9157),
        ],
        [
            Vec3::new(-27.0985, 0.1269, 27.0985),
            Vec3::new(5.0590, 0.1269, 15.9157),
            Vec3::new(3.0450, 0.1269, 15.9157),
        ],
        [
            Vec3::new(3.0450, 0.1269, 13.9983),
            Vec3::new(5.0590, 0.1269, 13.9983),
            Vec3::new(26.9510, 0.2066, -27.0247),
        ],
        [
            Vec3::new(-27.0985, 0.1269, 27.0985),
            Vec3::new(-10.1421, 0.1431, 2.7610),
            Vec3::new(-12.5498, 0.1431, 2.7610),
        ],
        [
            Vec3::new(-12.5524, 0.1269, -2.0392),
            Vec3::new(-10.1447, 0.1269, -2.0392),
            Vec3::new(26.9510, 0.2066, -27.0247),
        ],
    ])
    .expect("walkable")
}

/// Funnel corners on thin triangles used to sit closer to the tank than the
/// agent radius, so agents stalled at its corners.
#[test]
fn agents_walk_around_the_town_tank_without_stalling_at_its_corners() {
    let nav = town_navmesh();
    let center = Vec3::new(-11.35, 0.13, 0.36);
    let mut points = Vec::new();
    for i in 0..24 {
        let angle = i as f32 / 24.0 * std::f32::consts::TAU;
        for distance in [3.2, 4.5, 7.0] {
            points.push(
                center + Vec3::new(angle.cos() * distance * 0.7, 0.0, angle.sin() * distance),
            );
        }
    }
    let mut failures = Vec::new();
    for &start in &points {
        let Some((_, h)) = nav.locate(start) else {
            continue;
        };
        let start = start.with_y(h);
        if nav.contact(start, 0.32).is_some() {
            continue;
        }
        for &goal in &points {
            let Some(path) = find_path(&nav, start, goal, 0.32) else {
                continue;
            };
            let end = walk_route(&nav, start, path.clone(), 0.32);
            let target = *path.last().unwrap();
            if (xz_of(end) - xz_of(target)).length() > 0.05 {
                failures.push(format!("{start} -> {goal}: stuck at {end} via {path:?}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} stalls:
{}",
        failures.len(),
        failures[..failures.len().min(6)].join(
            "
"
        )
    );
}
