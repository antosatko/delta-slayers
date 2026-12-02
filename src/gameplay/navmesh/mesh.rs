//! Navmesh geometry: a welded triangle surface with adjacency, boundary edges,
//! and a uniform grid for fast spatial queries. Everything works on the
//! horizontal X/Z plane, with heights interpolated from the triangles, so
//! ramps, stairs, and bridges authored in the mesh lift agents.

use std::collections::HashMap;

use bevy::prelude::*;

/// Triangles steeper than about 60 degrees are walls, not floor, and are
/// ignored.
const MIN_WALKABLE_NORMAL_Y: f32 = 0.5;
/// Vertices closer than this are merged, so separately exported pieces join.
const WELD_DISTANCE: f32 = 0.01;
/// Side length of a spatial grid cell in metres.
const CELL_SIZE: f32 = 2.0;
/// Default largest height difference between an agent and a surface it
/// stands on, and between rim edges that are stitched together.
pub(super) const MAX_STEP_HEIGHT: f32 = 1.0;
/// How far beyond the step height a boundary edge may be above or below an
/// agent and still block it.
const BOUNDARY_VERTICAL_MARGIN: f32 = 0.5;
/// Rim edges of separate pieces whose ends lie this close in X/Z are joined,
/// so tiles or pieces at different heights connect along matching edges.
const STITCH_DISTANCE: f32 = 0.05;

#[derive(Clone, Copy, Debug)]
pub(super) struct NavTriangle {
    /// Vertex indices, counter-clockwise when viewed in X/Z.
    pub(super) vertices: [u32; 3],
    /// Neighbor across edge `i`, which runs from `vertices[i]` to
    /// `vertices[(i + 1) % 3]`.
    pub(super) neighbors: [Option<u32>; 3],
    pub(super) center: Vec3,
}

/// An edge with walkable floor on one side only.
#[derive(Clone, Copy, Debug)]
pub(super) struct BoundaryEdge {
    pub(super) a: Vec3,
    pub(super) b: Vec3,
}

/// A horizontal contact that pushes an agent back onto walkable floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct NavContact {
    pub(super) normal: Vec3,
    pub(super) penetration: f32,
    /// True when the agent is off the navmesh and must be pushed back on,
    /// whatever direction it is moving in.
    pub(super) off_mesh: bool,
}

#[derive(Debug, Default)]
pub struct NavMeshData {
    pub(super) vertices: Vec<Vec3>,
    pub(super) triangles: Vec<NavTriangle>,
    boundary: Vec<BoundaryEdge>,
    grid_origin: Vec2,
    grid_size: UVec2,
    triangle_cells: Vec<Vec<u32>>,
    boundary_cells: Vec<Vec<u32>>,
    /// Largest height change an agent may step up or down, including across
    /// stitched edges.
    max_step: f32,
}

fn xz(point: Vec3) -> Vec2 {
    Vec2::new(point.x, point.z)
}

/// Twice the signed area of a triangle in X/Z; positive means
/// counter-clockwise.
fn signed_area(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    (b - a).perp_dot(c - a)
}

/// Closest point to `point` on segment `a`-`b` in X/Z, with its height
/// interpolated along the segment.
fn closest_on_segment(point: Vec2, a: Vec3, b: Vec3) -> Vec3 {
    let (a2, b2) = (xz(a), xz(b));
    let edge = b2 - a2;
    let length_squared = edge.length_squared();
    let t = if length_squared <= f32::EPSILON {
        0.0
    } else {
        ((point - a2).dot(edge) / length_squared).clamp(0.0, 1.0)
    };
    a.lerp(b, t)
}

impl NavMeshData {
    /// Builds a navmesh from world-space triangles with the default step
    /// height. See [`Self::build_with_max_step`].
    #[cfg(test)]
    pub fn build(source: &[[Vec3; 3]]) -> Option<Self> {
        Self::build_with_max_step(source, MAX_STEP_HEIGHT)
    }

    /// Builds a navmesh from world-space triangles. Degenerate and steep
    /// triangles are dropped. Rim edges of separate pieces that match in X/Z
    /// and differ in height by at most `max_step` are joined, so agents can
    /// step between them. Returns `None` when nothing walkable remains.
    pub fn build_with_max_step(source: &[[Vec3; 3]], max_step: f32) -> Option<Self> {
        let max_step = if max_step.is_finite() {
            max_step.max(0.0)
        } else {
            MAX_STEP_HEIGHT
        };
        let mut vertices = Vec::new();
        let mut welded: HashMap<(i64, i64, i64), u32> = HashMap::new();
        let mut weld = |point: Vec3| -> u32 {
            let key = (
                (point.x / WELD_DISTANCE).round() as i64,
                (point.y / WELD_DISTANCE).round() as i64,
                (point.z / WELD_DISTANCE).round() as i64,
            );
            *welded.entry(key).or_insert_with(|| {
                vertices.push(point);
                (vertices.len() - 1) as u32
            })
        };

        let mut triangles = Vec::new();
        for corners in source {
            if !corners.iter().all(|corner| corner.is_finite()) {
                continue;
            }
            let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
            let length = normal.length();
            if length <= 1e-6 || normal.y.abs() / length < MIN_WALKABLE_NORMAL_Y {
                continue;
            }
            let mut indices = corners.map(&mut weld);
            if indices[0] == indices[1] || indices[1] == indices[2] || indices[0] == indices[2] {
                continue;
            }
            if signed_area(xz(corners[0]), xz(corners[1]), xz(corners[2])) < 0.0 {
                indices.swap(1, 2);
            }
            triangles.push(indices);
        }
        if triangles.is_empty() {
            return None;
        }

        // Pair triangles that share an edge. Edges used by more than two
        // triangles are non-manifold and treated as boundaries.
        let mut edges: HashMap<(u32, u32), Vec<(usize, usize)>> = HashMap::new();
        for (triangle, indices) in triangles.iter().enumerate() {
            for edge in 0..3 {
                let (a, b) = (indices[edge], indices[(edge + 1) % 3]);
                edges
                    .entry((a.min(b), a.max(b)))
                    .or_default()
                    .push((triangle, edge));
            }
        }

        let mut nav_triangles: Vec<NavTriangle> = triangles
            .iter()
            .map(|indices| NavTriangle {
                vertices: *indices,
                neighbors: [None; 3],
                center: indices
                    .iter()
                    .map(|index| vertices[*index as usize])
                    .sum::<Vec3>()
                    / 3.0,
            })
            .collect();
        // Rim edges (used once) may still be stitched to another piece below;
        // non-manifold edges always stay boundaries.
        let mut open_edges = Vec::new();
        let mut non_manifold = Vec::new();
        for users in edges.values() {
            match users[..] {
                [(first, first_edge), (second, second_edge)] => {
                    nav_triangles[first].neighbors[first_edge] = Some(second as u32);
                    nav_triangles[second].neighbors[second_edge] = Some(first as u32);
                }
                [rim] => open_edges.push(rim),
                _ => non_manifold.extend(users.iter().copied()),
            }
        }
        let edge_ends = |(triangle, edge): (usize, usize)| {
            let indices: [u32; 3] = triangles[triangle];
            (
                vertices[indices[edge] as usize],
                vertices[indices[(edge + 1) % 3] as usize],
            )
        };
        for ((first, first_edge), (second, second_edge)) in
            stitch_pairs(&open_edges, edge_ends, max_step)
        {
            nav_triangles[first].neighbors[first_edge] = Some(second as u32);
            nav_triangles[second].neighbors[second_edge] = Some(first as u32);
        }
        let boundary: Vec<BoundaryEdge> = open_edges
            .iter()
            .filter(|(triangle, edge)| nav_triangles[*triangle].neighbors[*edge].is_none())
            .chain(&non_manifold)
            .map(|&open| {
                let (a, b) = edge_ends(open);
                BoundaryEdge { a, b }
            })
            .collect();

        let (min, max) = vertices.iter().fold(
            (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
            |(min, max), vertex| (min.min(xz(*vertex)), max.max(xz(*vertex))),
        );
        let grid_origin = min - Vec2::splat(CELL_SIZE);
        let grid_size = ((max - grid_origin) / CELL_SIZE).ceil().as_uvec2() + UVec2::ONE;
        let cell_count = (grid_size.x * grid_size.y) as usize;

        let mut mesh = Self {
            vertices,
            triangles: nav_triangles,
            boundary,
            grid_origin,
            grid_size,
            triangle_cells: vec![Vec::new(); cell_count],
            boundary_cells: vec![Vec::new(); cell_count],
            max_step,
        };
        for index in 0..mesh.triangles.len() {
            let corners = mesh.corners(index as u32).map(xz);
            let low = corners[0].min(corners[1]).min(corners[2]);
            let high = corners[0].max(corners[1]).max(corners[2]);
            for cell in mesh.cells_in(low, high) {
                mesh.triangle_cells[cell].push(index as u32);
            }
        }
        for index in 0..mesh.boundary.len() {
            let edge = mesh.boundary[index];
            let (low, high) = (xz(edge.a).min(xz(edge.b)), xz(edge.a).max(xz(edge.b)));
            for cell in mesh.cells_in(low, high) {
                mesh.boundary_cells[cell].push(index as u32);
            }
        }
        Some(mesh)
    }

    /// Largest height change an agent may step up or down.
    pub(super) fn max_step(&self) -> f32 {
        self.max_step
    }

    pub(super) fn corners(&self, triangle: u32) -> [Vec3; 3] {
        self.triangles[triangle as usize]
            .vertices
            .map(|index| self.vertices[index as usize])
    }

    fn cells_in(&self, low: Vec2, high: Vec2) -> impl Iterator<Item = usize> + use<> {
        let max_cell = self.grid_size.as_ivec2() - IVec2::ONE;
        let to_cell = |point: Vec2| {
            ((point - self.grid_origin) / CELL_SIZE)
                .floor()
                .as_ivec2()
                .clamp(IVec2::ZERO, max_cell)
        };
        let (from, to) = (to_cell(low), to_cell(high));
        let width = self.grid_size.x as usize;
        (from.y..=to.y).flat_map(move |row| {
            (from.x..=to.x).map(move |column| row as usize * width + column as usize)
        })
    }

    /// Candidate triangles near a point, possibly with duplicates.
    fn triangles_near(&self, point: Vec2, radius: f32) -> impl Iterator<Item = u32> + '_ {
        self.cells_in(point - Vec2::splat(radius), point + Vec2::splat(radius))
            .flat_map(|cell| self.triangle_cells[cell].iter().copied())
    }

    /// Height of `triangle` at `point` when the point lies inside it in X/Z.
    fn height_in(&self, triangle: u32, point: Vec2) -> Option<f32> {
        let [a, b, c] = self.corners(triangle);
        let area = signed_area(xz(a), xz(b), xz(c));
        if area <= f32::EPSILON {
            return None;
        }
        let wa = signed_area(point, xz(b), xz(c)) / area;
        let wb = signed_area(xz(a), point, xz(c)) / area;
        let wc = 1.0 - wa - wb;
        const TOLERANCE: f32 = -1e-4;
        (wa >= TOLERANCE && wb >= TOLERANCE && wc >= TOLERANCE)
            .then(|| a.y * wa + b.y * wb + c.y * wc)
    }

    /// The triangle under `point` whose surface is nearest its height, if it is
    /// within one step.
    pub fn locate(&self, point: Vec3) -> Option<(u32, f32)> {
        let point_xz = xz(point);
        self.triangles_near(point_xz, 0.0)
            .filter_map(|triangle| {
                self.height_in(triangle, point_xz)
                    .map(|height| (triangle, height))
            })
            .filter(|(_, height)| (height - point.y).abs() <= self.max_step)
            .min_by(|a, b| (a.1 - point.y).abs().total_cmp(&(b.1 - point.y).abs()))
    }

    /// The closest point on the navmesh surface within `radius`, measured in
    /// 3D so stacked floors resolve to the nearest one.
    pub fn closest_point(&self, point: Vec3, radius: f32) -> Option<(u32, Vec3)> {
        let point_xz = xz(point);
        self.triangles_near(point_xz, radius)
            .map(|triangle| (triangle, self.closest_on_triangle(triangle, point_xz)))
            .map(|(triangle, closest)| (triangle, closest, closest.distance_squared(point)))
            .filter(|(_, _, distance)| *distance <= radius * radius)
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(triangle, closest, _)| (triangle, closest))
    }

    fn closest_on_triangle(&self, triangle: u32, point: Vec2) -> Vec3 {
        if let Some(height) = self.height_in(triangle, point) {
            return Vec3::new(point.x, height, point.y);
        }
        let [a, b, c] = self.corners(triangle);
        [(a, b), (b, c), (c, a)]
            .into_iter()
            .map(|(start, end)| closest_on_segment(point, start, end))
            .min_by(|p, q| {
                xz(*p)
                    .distance_squared(point)
                    .total_cmp(&xz(*q).distance_squared(point))
            })
            .unwrap_or(a)
    }

    /// Height of the floor under `point`, if it stands on the navmesh.
    pub fn height_at(&self, point: Vec3) -> Option<f32> {
        self.locate(point).map(|(_, height)| height)
    }

    /// Contact keeping a circular agent of `radius` on walkable floor. Off the
    /// mesh it points back to the nearest floor; on it, it pushes the agent's
    /// footprint off the deepest boundary edge it overlaps.
    pub(super) fn contact(&self, point: Vec3, radius: f32) -> Option<NavContact> {
        let point_xz = xz(point);
        if self.locate(point).is_none() {
            let (_, closest) = self.closest_point(point, radius + self.max_step * 4.0)?;
            let offset = xz(closest) - point_xz;
            let distance = offset.length();
            return (distance > 1e-6).then(|| NavContact {
                normal: Vec3::new(offset.x, 0.0, offset.y) / distance,
                penetration: distance + 1e-3,
                off_mesh: true,
            });
        }

        let mut deepest: Option<NavContact> = None;
        let cells = self.cells_in(
            point_xz - Vec2::splat(radius),
            point_xz + Vec2::splat(radius),
        );
        for cell in cells {
            for &edge in &self.boundary_cells[cell] {
                let edge = self.boundary[edge as usize];
                let closest = closest_on_segment(point_xz, edge.a, edge.b);
                if (closest.y - point.y).abs() > self.max_step + BOUNDARY_VERTICAL_MARGIN {
                    continue;
                }
                let offset = point_xz - xz(closest);
                let distance = offset.length();
                if distance >= radius || distance <= 1e-6 {
                    continue;
                }
                let penetration = radius - distance;
                if deepest.is_none_or(|contact| penetration > contact.penetration) {
                    deepest = Some(NavContact {
                        normal: Vec3::new(offset.x, 0.0, offset.y) / distance,
                        penetration,
                        off_mesh: false,
                    });
                }
            }
        }
        deepest
    }

    /// Nearest intersection of a ray with the navmesh surface.
    pub fn raycast(&self, ray: Ray3d) -> Option<Vec3> {
        let origin = ray.origin;
        let direction = *ray.direction;
        (0..self.triangles.len() as u32)
            .filter_map(|triangle| {
                let [a, b, c] = self.corners(triangle);
                // Möller–Trumbore, accepting hits from either side.
                let (edge1, edge2) = (b - a, c - a);
                let p = direction.cross(edge2);
                let determinant = edge1.dot(p);
                if determinant.abs() <= 1e-8 {
                    return None;
                }
                let inverse = determinant.recip();
                let s = origin - a;
                let u = s.dot(p) * inverse;
                if !(0.0..=1.0).contains(&u) {
                    return None;
                }
                let q = s.cross(edge1);
                let v = direction.dot(q) * inverse;
                if v < 0.0 || u + v > 1.0 {
                    return None;
                }
                let t = edge2.dot(q) * inverse;
                (t > 0.0).then_some(t)
            })
            .min_by(f32::total_cmp)
            .map(|t| origin + direction * t)
    }
}

/// Pairs of open edges (`(triangle, edge)`) from separate triangles that
/// share both ends in X/Z and differ in height by at most `max_step` at each
/// end. Each edge joins at most one other.
fn stitch_pairs(
    open_edges: &[(usize, usize)],
    edge_ends: impl Fn((usize, usize)) -> (Vec3, Vec3),
    max_step: f32,
) -> Vec<((usize, usize), (usize, usize))> {
    // Bucket edges by their X/Z midpoint; a match lies in a neighboring cell.
    let cell = |point: Vec2| (point / (STITCH_DISTANCE * 2.0)).floor().as_ivec2();
    let mut buckets: HashMap<IVec2, Vec<usize>> = HashMap::new();
    for (index, open) in open_edges.iter().enumerate() {
        let (a, b) = edge_ends(*open);
        buckets
            .entry(cell((xz(a) + xz(b)) * 0.5))
            .or_default()
            .push(index);
    }

    let ends_match = |p: Vec3, q: Vec3| {
        xz(p).distance_squared(xz(q)) <= STITCH_DISTANCE * STITCH_DISTANCE
            && (p.y - q.y).abs() <= max_step + 1e-3
    };
    let mut joined = vec![false; open_edges.len()];
    let mut pairs = Vec::new();
    for (index, open) in open_edges.iter().enumerate() {
        if joined[index] {
            continue;
        }
        let (a, b) = edge_ends(*open);
        if xz(a).distance_squared(xz(b)) <= STITCH_DISTANCE * STITCH_DISTANCE {
            continue;
        }
        let home = cell((xz(a) + xz(b)) * 0.5);
        let candidate = (-1..=1)
            .flat_map(|dx| (-1..=1).map(move |dy| home + IVec2::new(dx, dy)))
            .filter_map(|key| buckets.get(&key))
            .flatten()
            .copied()
            .find(|&other| {
                if other == index || joined[other] || open_edges[other].0 == open.0 {
                    return false;
                }
                let (c, d) = edge_ends(open_edges[other]);
                (ends_match(a, d) && ends_match(b, c)) || (ends_match(a, c) && ends_match(b, d))
            });
        if let Some(other) = candidate {
            joined[index] = true;
            joined[other] = true;
            pairs.push((*open, open_edges[other]));
        }
    }
    pairs
}
