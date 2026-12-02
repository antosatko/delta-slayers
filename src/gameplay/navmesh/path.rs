//! Pathfinding over a `NavMeshData`: A* across triangles, then the funnel
//! (string-pulling) algorithm to turn the triangle corridor into the shortest
//! sequence of corner waypoints.
//!
//! A* measures each step between the points where the route crosses
//! triangle edges rather than between triangle centers, so thin triangles
//! (such as a narrow ramp around a raised area) do not make a straight route
//! look longer than a detour.

use std::{cmp::Ordering, collections::BinaryHeap};

use bevy::prelude::*;

use super::mesh::NavMeshData;

/// How far from the navmesh a click may land and still be pulled onto it.
const GOAL_SNAP_DISTANCE: f32 = 40.0;
/// How far from the navmesh an agent may stand and still path from it.
const START_SNAP_DISTANCE: f32 = 4.0;
/// Extra clearance kept between waypoints and navmesh edges beyond the agent
/// radius, so an agent pushed off an edge by collision still reaches them.
const WAYPOINT_CLEARANCE_MARGIN: f32 = 0.01;
/// Correction passes when pushing a waypoint off nearby edges.
const WAYPOINT_CLEARANCE_PASSES: usize = 4;

#[derive(Clone, Copy)]
struct OpenNode {
    estimate: f32,
    triangle: u32,
}

impl PartialEq for OpenNode {
    fn eq(&self, other: &Self) -> bool {
        self.estimate == other.estimate
    }
}
impl Eq for OpenNode {}
impl PartialOrd for OpenNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for OpenNode {
    // Reversed so `BinaryHeap` pops the lowest estimate first.
    fn cmp(&self, other: &Self) -> Ordering {
        other.estimate.total_cmp(&self.estimate)
    }
}

/// Shortest walkable route from `start` to the navmesh point nearest `goal`,
/// keeping `radius` clearance at corners. The returned waypoints exclude the
/// start and end at the goal. `None` means the goal is not reachable.
pub fn find_path(nav: &NavMeshData, start: Vec3, goal: Vec3, radius: f32) -> Option<Vec<Vec3>> {
    let (start_triangle, start) = match nav.locate(start) {
        Some((triangle, height)) => (triangle, start.with_y(height)),
        None => nav.closest_point(start, START_SNAP_DISTANCE)?,
    };
    let (goal_triangle, goal) = match nav.locate(goal) {
        Some((triangle, height)) => (triangle, goal.with_y(height)),
        None => nav.closest_point(goal, GOAL_SNAP_DISTANCE)?,
    };

    let corridor = triangle_corridor(nav, start_triangle, start, goal_triangle, goal)?;
    let portals = corridor_portals(nav, &corridor, start, goal, radius);
    let mut path = string_pull(&portals);
    for point in &mut path {
        *point = clear_of_edges(nav, *point, radius);
        if let Some(height) = nav.height_at(*point) {
            point.y = height;
        }
    }
    Some(path)
}

/// Moves `point` out of `radius` reach of the navmesh's edges. Corners from
/// the funnel are shrunk only along their portal edge, which on long, thin
/// triangles can leave them closer to a wall than an agent of `radius` can
/// get, so the agent would stall short of them.
fn clear_of_edges(nav: &NavMeshData, mut point: Vec3, radius: f32) -> Vec3 {
    for _ in 0..WAYPOINT_CLEARANCE_PASSES {
        let Some(contact) = nav.contact(point, radius + WAYPOINT_CLEARANCE_MARGIN) else {
            break;
        };
        point += contact.normal * contact.penetration;
    }
    point
}

/// A* over triangle adjacency. Each triangle is entered at a point on the
/// edge it was reached through; the cost of a step is the distance between
/// consecutive entry points.
fn triangle_corridor(
    nav: &NavMeshData,
    start: u32,
    start_point: Vec3,
    goal: u32,
    goal_point: Vec3,
) -> Option<Vec<u32>> {
    let count = nav.triangles.len();
    let mut cost = vec![f32::INFINITY; count];
    let mut entry = vec![Vec3::ZERO; count];
    let mut came_from = vec![u32::MAX; count];
    let mut open = BinaryHeap::new();
    cost[start as usize] = 0.0;
    entry[start as usize] = start_point;
    open.push(OpenNode {
        estimate: start_point.distance(goal_point),
        triangle: start,
    });

    while let Some(OpenNode { triangle, .. }) = open.pop() {
        if triangle == goal {
            let mut corridor = vec![goal];
            let mut current = goal;
            while current != start {
                current = came_from[current as usize];
                corridor.push(current);
            }
            corridor.reverse();
            return Some(corridor);
        }
        let node = nav.triangles[triangle as usize];
        let from = entry[triangle as usize];
        for (edge, neighbor) in node.neighbors.into_iter().enumerate() {
            let Some(neighbor) = neighbor else {
                continue;
            };
            let next = nav.triangles[neighbor as usize];
            if (next.center.y - node.center.y).abs() > nav.max_step() * 2.0 {
                continue;
            }
            let (a, b) = edge_ends(nav, triangle, edge);
            let crossing = crossing_point(a, b, from, goal_point);
            let candidate = cost[triangle as usize] + from.distance(crossing);
            if candidate < cost[neighbor as usize] {
                cost[neighbor as usize] = candidate;
                entry[neighbor as usize] = crossing;
                came_from[neighbor as usize] = triangle;
                open.push(OpenNode {
                    estimate: candidate + crossing.distance(goal_point),
                    triangle: neighbor,
                });
            }
        }
    }
    None
}

/// Ends of `triangle`'s edge `edge`, from `vertices[edge]` to the next vertex.
fn edge_ends(nav: &NavMeshData, triangle: u32, edge: usize) -> (Vec3, Vec3) {
    let vertices = nav.triangles[triangle as usize].vertices;
    (
        nav.vertices[vertices[edge] as usize],
        nav.vertices[vertices[(edge + 1) % 3] as usize],
    )
}

/// Where a route from `from` toward `goal` crosses edge `a`-`b`: the edge's
/// intersection with the straight line in X/Z, clamped to the edge, so a
/// route that cannot go straight crosses at the nearer end.
fn crossing_point(a: Vec3, b: Vec3, from: Vec3, goal: Vec3) -> Vec3 {
    let edge = Vec2::new(b.x - a.x, b.z - a.z);
    let line = Vec2::new(goal.x - from.x, goal.z - from.z);
    let offset = Vec2::new(from.x - a.x, from.z - a.z);
    let denominator = edge.perp_dot(line);
    let t = if denominator.abs() > 1e-6 {
        offset.perp_dot(line) / denominator
    } else {
        // Parallel: take the edge point nearest the goal.
        let to_goal = Vec2::new(goal.x - a.x, goal.z - a.z);
        to_goal.dot(edge) / edge.length_squared().max(f32::EPSILON)
    };
    a.lerp(b, t.clamp(0.0, 1.0))
}

/// Left/right portal pairs along the corridor, shrunk by `radius` so the
/// path keeps clear of corners. The first and last portals are the start and
/// goal points.
fn corridor_portals(
    nav: &NavMeshData,
    corridor: &[u32],
    start: Vec3,
    goal: Vec3,
    radius: f32,
) -> Vec<(Vec3, Vec3)> {
    let mut portals = vec![(start, start)];
    for pair in corridor.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let triangle = nav.triangles[from as usize];
        let Some(edge) = triangle.neighbors.iter().position(|n| *n == Some(to)) else {
            continue;
        };
        // Triangles are counter-clockwise in X/Z, so walking out through edge
        // a→b puts b on the left and a on the right.
        let right = nav.vertices[triangle.vertices[edge] as usize];
        let left = nav.vertices[triangle.vertices[(edge + 1) % 3] as usize];
        let width = left.distance(right);
        let shrunk = if width > radius * 2.0 {
            let inward = (right - left) / width * radius;
            (left + inward, right - inward)
        } else {
            let middle = left.lerp(right, 0.5);
            (middle, middle)
        };
        portals.push(shrunk);
    }
    portals.push((goal, goal));
    portals
}

/// Twice the signed X/Z area of `apex`, `a`, `b`; positive when `b` lies to
/// the left of the ray apex→a.
fn turn(apex: Vec3, a: Vec3, b: Vec3) -> f32 {
    let (a, b) = (a - apex, b - apex);
    a.x * b.z - a.z * b.x
}

fn same_point(a: Vec3, b: Vec3) -> bool {
    Vec2::new(a.x - b.x, a.z - b.z).length_squared() < 1e-8
}

/// Simple stupid funnel algorithm. In X/Z with counter-clockwise triangles,
/// "left" is the positive side of `turn`.
fn string_pull(portals: &[(Vec3, Vec3)]) -> Vec<Vec3> {
    let mut path = Vec::new();
    let Some(&(start, _)) = portals.first() else {
        return path;
    };
    let (mut apex, mut left, mut right) = (start, start, start);
    let (mut left_index, mut right_index) = (0, 0);

    let mut index = 1;
    while index < portals.len() {
        let (portal_left, portal_right) = portals[index];

        // Tighten the right side when the new right point moves inward.
        if turn(apex, right, portal_right) >= 0.0 {
            if same_point(apex, right) || turn(apex, left, portal_right) < 0.0 {
                right = portal_right;
                right_index = index;
            } else {
                // The right side crossed the left: the left point is a corner.
                path.push(left);
                apex = left;
                let apex_index = left_index;
                (left, right) = (apex, apex);
                (left_index, right_index) = (apex_index, apex_index);
                index = apex_index + 1;
                continue;
            }
        }

        // Tighten the left side when the new left point moves inward.
        if turn(apex, left, portal_left) <= 0.0 {
            if same_point(apex, left) || turn(apex, right, portal_left) > 0.0 {
                left = portal_left;
                left_index = index;
            } else {
                path.push(right);
                apex = right;
                let apex_index = right_index;
                (left, right) = (apex, apex);
                (left_index, right_index) = (apex_index, apex_index);
                index = apex_index + 1;
                continue;
            }
        }
        index += 1;
    }

    if let Some(&(goal, _)) = portals.last()
        && path.last().is_none_or(|last| !same_point(*last, goal))
    {
        path.push(goal);
    }
    path
}
