# Blender-authored world data

Part of [DESIGN.md](../../DESIGN.md).

Bevy Skein is installed through `SkeinPlugin`. Gameplay components exposed to
Blender derive `Reflect`, reflect `Component` data, and are registered in the
app's type registry. During this prototype stage, reflected type paths follow
their Rust module paths. Moving or renaming a reflected type can invalidate
Skein assignments in `.blend` files and exported glTF; update the small set of
authoring assets directly rather than maintaining compatibility aliases.

The main world export is `assets/worlds/town-map.glb`. Gameplay loads scene 0
through `WorldAssetRoot` during `AppState::Loading`. The loading screen is a
BSN scene owned by `ui/screens/loading.rs`, with centered artwork and an indeterminate loading bar; the `WorldInstanceReady` observer
advances the app to `AppState::InGame`. World entities are tagged to survive
the Loading-to-InGame transition and are cleaned up when leaving InGame. The
GLB is required; there is no procedural world fallback.

Current authored components:

- `TriggerBox`: interaction category and oriented box volume. The component
  belongs on a default Blender cube; its full world transform defines the
  bounds, with the default cube's local extents of -1 to 1 on each axis.
- `NavMesh`: marks a mesh object as walkable floor. Every tagged mesh is
  merged into `ActiveNavMesh` once loaded (after transform propagation) and
  hidden. See [navigation.md](navigation.md) and `assets/worlds/README.md`.
- `Pickup`: interactable object configured with an action, inventory item,
  finite stock or infinite availability, and a cooldown. Press E or use the
  interaction prompt while near the object. Each successful interaction adds
  one Gold, Wood, or Stone to the inventory; finite stock decreases by one
  and the object is despawned when depleted. Cooldown limits successful
  interactions on infinite or multi-quantity pickups.
  Mesh pickups measure range from the closest point on their transformed local
  mesh bounds rather than their Blender object origin; marker-only pickups
  fall back to the object origin.
- `ExplorationPortal`: configured oriented interaction volume that generates
  a seeded, bounded hex wilderness. It exposes the map radius, rendered tile
  radius in meters, elevation scale, maximum jump height, terrain/biome
  frequency, and optional seed to Blender through Skein.
- `SpawnPoint`: spawn role and priority. The highest-priority Player point
  supplies the player's ground position and initial horizontal heading; saved
  player positions take precedence.
- `ObjectSpawner`: marks one procedural object spawn point on a tile
  prototype. It may be attached to the tile root or an Empty child; every
  marker is independent, its transform supplies placement, and its capacity
  is the largest object rank allowed at that point.
- `SpawnableObject`: marks a root object in a biome-specific or shared general
  objects collection as a spawnable prototype. Its size rank determines which
  authored spawn points may select it, and its rarity controls weighted
  selection; it has no interaction behavior.
- `Billboard`: camera-facing behavior for flat world objects. The player uses
  the existing full-body character image on an unlit, transparent 3D quad.
- `Wall` and `Brush`: line-of-sight volumes on a default Blender cube; the
  full world transform defines the footprint and `height` is measured from the
  cube's lowest corner. See [navigation.md](navigation.md) and `assets/worlds/README.md`.
- `PlayerOccluder`: opt-in transparency for Blender-authored objects that cross the camera-to-player line of sight. The component applies to descendant meshes, each of which receives a private material copy while its opacity fades down and back up.
- `SquashOnMove`: opt-in movement animation for visual entities. It detects
  transform displacement and applies a subtle horizontal stretch / vertical
  squash to the sprite scale. It does not move the entity or alter gameplay
  position; large one-frame displacements are treated as teleports and ignored.

The player entity stores its position on the ground. Zone detection uses a
separate 1.7-unit interaction probe so existing Blender trigger volumes retain
their previous behavior. A separate perspective camera follows above and
behind the player from a fixed heading, initially offset from the player's
facing direction so the camera reveals the sides of world models. The
camera's height eases toward the player's (exponential ease, rate 8/s), so
steps between navmesh tiles do not jolt the view; height jumps over 6 m, such
as fast travel, move it at once. Holding the
middle mouse button and dragging pans the camera and its focus together across
the horizontal ground plane without changing camera height, rotating the view,
or changing the player's heading; dragging over UI does not pan the camera. The mouse wheel also does not zoom or tilt the camera while over UI.
By default, keyboard or click-to-move input clears the pan offset and recenters
the camera on the player. The auto-lock setting can be disabled to preserve an
independent free-camera view: player movement does not translate the camera.
The wheel still adjusts follow distance within fixed limits and vertical viewing
angle together; tilt stays within the previous -0.97 to -0.67 radian range. A
single zoom speed setting scales both the distance and tilt change per scroll line. The mouse cursor remains visible
and ungrabbed during gameplay.
Left-clicking the ground sets a movement destination; the player walks toward
it continuously, and animated 3D arrows slowly travel along the remaining
trajectory; the trajectory gizmos use their own render layer, which only the
gameplay 3D camera includes, so the 2D UI camera does not redraw them. Their
dedicated gizmo depth bias keeps them visible through other
geometry. If collision-resolved click movement falls below 0.5 world units per
second after the left mouse button is released, the destination and its
trajectory are cancelled. While the button remains held, the destination
stays active and movement continues retrying. Keyboard movement
remains available independently. Holding the left button for 300 ms starts periodic destination
updates from the cursor until release. A highlighted ground ring and vertical
beacon mark the endpoint. A new click replaces the destination, and holding
Shift increases movement speed. WASD and arrow keys also move relative to the
camera's horizontal heading; direct keyboard movement takes priority and clears
the clicked destination. Both movement modes keep the player's circular
footprint on the navmesh (see "Navigation"). Movement advances in small steps
to prevent tunnelling, and collision correction keeps the player against the
navmesh edge while preserving tangential movement for wall sliding. Opening the inventory pauses player movement, NPC movement, portal detection, and automatic pickups while leaving inventory management and fast-travel requests available. Overcapacity also blocks movement and portal/fast-travel use; automatic pickups are rejected only when the resulting inventory would exceed capacity. Manual inventory actions are not capacity-gated and can be used to resolve overflow. Right-click opens
the inventory or dismisses the active overlay.
Saved positions preserve their full world-space coordinates. Fast travel uses
the selected trigger box's world-space X/Z position and offsets the exit along
Z only. It preserves the player's current Y elevation; the trigger box's own
height never moves the player vertically. Billboard sprites track the camera's horizontal
bearing and partially follow its elevation while retaining an upright bias.
Their materials use `BILLBOARD_ALPHA_MODE` (alpha mask, not blend), so they
write depth and overlapping sprites hide each other by distance rather than
drawing in spawn order.
Visual entities tagged with `SquashOnMove` pulse with a small, smoothed
horizontal stretch and vertical compression while their transform is moving.
The animation restores the authored scale when idle and does not change the
entity's position or its gameplay state. The player image is
rendered on a vertical, camera-facing 3D quad. Three NPCs (`NpcKind`:
Dobrak, Robot, Robotek, art in `assets/npc/`) are spawned as pixel-art
billboards (nearest-texel sampling) and continuously chase the player, each
with its own height, speed, and personal-space distance so they do not crowd
into one spot. Their numbers are placeholders. NPC movement uses
the same navmesh routing and collision as player movement. The town remains the existing
Blender-authored scene, while an `ExplorationPortal` can create a separate
procedural hex map at runtime. The generated tile heights position imported biome tile variants from
`assets/enviroment/biomes/{grassland,woodland,dryland,highlands}.glb`. Each
biome GLB contains named `tiles` and `objects` collections in the same scene.
The loader extracts tile roots only from `tiles` and biome-specific spawnable
object roots only from `objects`, keeping their hierarchies and Skein
components. Pickup configuration on an object root is copied explicitly
from the source world asset into the extracted prototype. Prototype extraction
preserves the collection root's ancestor chain and registers the render,
transform, and hierarchy components required by Bevy's reflected dynamic-world
extraction (`Mesh3d`, `MeshMaterial3d<StandardMaterial>`, `Transform`,
`ChildOf`, and `Name`). Each
prototype's root translation is reset to the origin so Blender's staging
positions do not offset generated instances; root rotation, scale, and child
transforms remain intact. Tile meshes use a 5 m source radius and are scaled
to a fixed 6 m rendered radius. Each tile model carries a `NavMesh`; the
player and NPCs walk on the merged tile navmeshes and take their height from
them, so a tile is flat and crossing to a neighbor is a step. Objects are
placed on the flat tile surface too. The smoothstep-weighted triangular height
field is only a fallback for agents no navmesh governs (tile models without a
`NavMesh`).
Neighboring tiles can be crossed only when their height difference is within
the configured maximum jump height: the navmesh stitches tile rims together
only within that height, and steeper edges also receive movement blockers.
Reachability is flood-filled from the spawn tile, and tiles outside that
connected area carry the gameplay-only `UnreachableTile` marker for future
systems. The markers are also highlighted on the exploration minimap. Tiles
are tinted by biome. Empty nodes used only for spawn metadata are removed,
while Empty transform hierarchies are retained. Authored `MovementBlocker`
components in biome files are no longer read since it stopped being a Skein
component.

The shared general object pool is loaded from
`assets/enviroment/general.glb`'s `objects` collection. Its root prototypes
are eligible in every biome, in addition to the current biome's object pool.
For example, woodland mushrooms belong in the woodland file's `objects`
collection, while a golden sword that can appear anywhere belongs in
`general.glb`. Each `ObjectSpawner` marker on a tile is an independent
placement point; its exact position and orientation are preserved. Its
capacity is a maximum object size (S, M, or L), not a shared tile budget.
Chance and weighted object selection are deterministic from the map seed,
tile coordinates, and marker position. Marker-only Empty entities are
removed from runtime prototypes, and collection/scene ancestors are detached
so they cannot appear at every tile. The object's lowest mesh point is used
only to align its visible geometry with the terrain. Generated objects do not
receive movement blockers automatically. Procedural vegetation is not
generated. A
collision-blocked perimeter and return beacon complete this exploration pass;
the beacon restores the town-side position captured on entry.

The TriggerZone-to-TriggerBox rename is a reflected authoring API break.
Existing Blender files must replace the old component using the refreshed
Skein type registry and re-export their GLB. The current `ZoneKind`, visited-zone
resource, and UI buttons assume one destination per kind. Add stable zone IDs
and data-driven destination UI before authoring multiple destinations of the
same kind. Enemy and NPC spawn point kinds are metadata only until their runtime
spawn systems are implemented.

The reflected `vegetation_density` field is retained as a legacy
compatibility field because existing Blender GLB exports may still contain it.
It is ignored by generation and has no setup control; procedural vegetation
remains disabled. The new `max_jump_height` field defaults when absent from
older exports, so existing exploration portals can continue to instantiate
without an immediate GLB re-export.

See `assets/worlds/README.md` for town-scene authoring and `assets/enviroment/README.md` for biome tile and object collections.
