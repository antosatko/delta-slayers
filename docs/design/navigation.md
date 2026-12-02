# Navigation and vision

Part of [DESIGN.md](../../DESIGN.md).

## Navigation

Walkable space is authored in Blender as a navmesh (`gameplay/navmesh`). When
the world loads, `build_navmeshes` (PostUpdate, after transform propagation)
extracts the world-space triangles of every `NavMesh` object, hides it, and
builds one `NavMeshData`: vertices welded at 1 cm, faces steeper than 60°
dropped, triangles linked across shared edges, and everything bucketed in a
2 m grid for queries. Rim edges of separate pieces whose ends match in X/Z
(within 5 cm) and differ in height by at most the step height are stitched
together as neighbors, so exploration tiles at different heights connect;
remaining rim edges are boundary walls. The step height is 1 m, or the
exploration map's `max_jump_height` while one is active (the navmesh is
rebuilt when a map is entered or left).

- **Collision.** `move_agent` drives the shared sub-stepped resolver with
  navmesh contacts: an agent off the mesh is pushed back to the nearest floor,
  and on it, boundary edges push its 0.32 m footprint away (only when moving
  into them, so agents can always move away from a wall). Internal
  `MovementBlocker` boxes, which only exploration generation spawns, are
  checked only for agents no navmesh governs: on a navmesh its edges are the
  only walls, matching the routes, and the generated cliff walls (which
  overlap tile corners) would otherwise snag agents rounding a corner.
- **Height.** `settle_agents_on_navmesh` sets the player's and NPCs' height
  from the surface each frame and pulls agents that start just off the mesh
  (spawns, loads, fast travel) onto it. Stacked floors resolve to the surface
  nearest the agent's height, within the step height.
- **Routing.** Clicks raycast onto the navmesh; `find_path` runs A* over
  triangles, costing each step between the points where the straight line to
  the goal crosses triangle edges (clamped to the edge) rather than between
  triangle centres, so thin triangles such as a narrow ramp do not cause
  detours. It then string-pulls the corridor (portals shrunk by the
  agent radius) into corner waypoints, then pushes every waypoint at least
  the agent radius off navmesh edges, since corners shrunk along thin
  triangles can otherwise sit where collision will not let the agent go. If
  the player still cannot close in on a waypoint already within its collider
  radius, movement skips to the next one. `MovementTarget.path` holds the
  waypoints and the trajectory arrows follow them. Each NPC refreshes a
  route to the player every 0.5 s.
- **Navigation setting.** `PlayerSettings::navigation_enabled` (the
  Navigation checkbox in Settings, on by default) controls click-to-move
  routing. When off, the click's floor point becomes the only waypoint and the
  player walks straight at it; navmesh collision still keeps it on the floor.
  A direct route is dropped once the player stalls (below 0.5 m/s, e.g. against
  a wall) after the mouse is released; a navigated route keeps going at any
  speed (`MovementTarget::navigated`).
  NPCs always route.
- **Scope.** Agents more than 4 m from every navmesh are not governed by it.
  On an exploration map they then fall back to the terrain height field and
  the generated walls.

`MovementBlocker` is no longer reflected or registered with Skein. Existing
Blender files that use it must be migrated to a navmesh; see
`assets/worlds/README.md`.

## Vision

Line of sight is height-aware (`crates/delta-slayers-vision`). Every
`VisionBody` has a height above its ground point; a viewer looks from its eye
(ground + height) to the target's top (ground + height), so the sight line's
height at any point depends on the distance along it between the two
heights. Volumes are upright prisms from a default Blender cube:

- `Wall { height }` blocks a sight line that crosses its footprint below its
  top. Tall bodies see over low walls.
- `Brush { height }` does not block sight through it. A body standing in it
  is lowered to its height (if taller) and is concealed from viewers that are
  not in the same brush.

`gameplay/vision.rs` rebuilds `VisionModel` only when a wall or brush is
added, removed, changed, or moved, and `hide_bodies_out_of_sight` sets each
non-player `VisionBody`'s `Visibility` (with `set_if_neq`) from the player's
point of view. The player's eye is 1.68 m; each NPC's body is as tall as its billboard
(`NpcKind::height`).

Develop the model in the lab, which uses the same crate:

    cargo run -p delta-slayers-vision --example vision_lab
