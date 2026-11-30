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
