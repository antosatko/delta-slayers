# Delta Slayers — Architecture and UI Design

## Goals

Delta Slayers is a small Bevy 0.20 prototype. Keep the architecture simple
enough for rapid iteration while making gameplay, presentation, and navigation
independently understandable.

All game UI is authored with Bevy Scene Notation (BSN). Rust systems may update
state and project it into components, but they must not construct UI trees
imperatively.

## Source layout and module boundaries

The source tree is organized around three ownership areas:

| Area | Modules | Responsibility |
| --- | --- | --- |
| Application | `app/` | Bevy app construction, startup configuration, and top-level `AppState` |
| Gameplay | `gameplay/` | Domain resources/components, world setup, simulation, and persistence |
| UI | `ui/` | Overlay navigation, BSN scenes, input, and presentation projection |
| UI library | `crates/delta-slayers-ui/` | Reusable Carbon theme, BSN widgets, and presentation-only behaviours |
| Vision model | `crates/delta-slayers-vision/` | Height-aware line-of-sight model shared by the game and the `vision_lab` example |

Within those areas:

| Module | Responsibility |
| --- | --- |
| `app/mod.rs` | Application startup and plugin composition |
| `app/state.rs` | Top-level application states, including the Loading transition |
| `app/storage.rs` | Where the game keeps the files it writes (`Storage`): folder choice, safe writes with a backup, and moving files earlier versions left in the working directory |
| `gameplay/player.rs` | Player model and tuning settings; stable façade for the player module API |
| `gameplay/player/camera.rs` | Follow camera, pan/zoom input, pitch, and camera settings behavior |
| `gameplay/player/movement.rs` | Cursor targeting, keyboard movement, and destination state |
| `gameplay/player/collision.rs` | Shared player/NPC sub-stepped collision resolution and the internal `MovementBlocker` box used by generated maps |
| `gameplay/navmesh.rs` | Blender `NavMesh` component, navmesh building, agent movement on the navmesh, and height settling |
| `gameplay/navmesh/mesh.rs` | Navmesh geometry: welding, adjacency, boundary edges, spatial grid, point location, contacts, raycasts |
| `gameplay/navmesh/path.rs` | A* over navmesh triangles and funnel string-pulling into corner waypoints |
| `gameplay/vision.rs` | Blender `Wall` and `Brush` components, `VisionBody` heights, the `VisionModel` resource, and hiding bodies the player cannot see |
| `gameplay/player/destination.rs` | Movement-path and destination indicators |
| `gameplay/player/visual.rs` | Player billboard transform synchronization |
| `gameplay/spawning.rs` | Reflected spawn-point authoring types and initial player spawn selection |
| `gameplay/environment.rs` | Reflected object-spawn authoring types, Blender collection loading, and prototype catalog |
| `gameplay/zones.rs` | Town interaction zones, proximity detection, visited-zone data, and fast-travel requests |
| `gameplay/exploration.rs` | Exploration domain data and stable module façade |
| `gameplay/exploration/travel.rs` | Portal detection, entering/returning from maps, and travel anchors |
| `gameplay/exploration/generation.rs` | Seeded tile generation, reachability, biome tile selection, authored object placement, and mesh-derived blockers |
| `gameplay/exploration/terrain.rs` | Biome/noise sampling and smooth terrain elevation synchronization |
| `gameplay/exploration/hex.rs` | Axial coordinates, hex layout, and neighbor geometry |
| `gameplay/character.rs` | Playable characters (`CharacterKind`), their artwork, and the player's choice (`PlayerCharacter`) |
| `gameplay/inventory.rs` | Resource stacks, item stacks, capacity accounting, inventory actions, and automatic-acquisition rules |
| `gameplay/shop.rs` | Merchant catalog, session stock, buy/sell rules, and shop requests |
| `gameplay/facts.rs` | World facts (`WorldFact`, `WorldFacts`): events that have happened in the playthrough, recorded from notices, visited zones, and travel, and saved; the global `CheatSettings` |
| `gameplay/controls.rs` | Rebindable actions (`InputAction`), the `Keybinds` resource and its `keybinds.txt` file (in the config folder; see Persistence), and the `ActionInput` system parameter |
| `gameplay/notifications.rs` | Typed `GameNotice` messages for outcomes the player should hear about, and capacity-change notices |
| `gameplay/pickups.rs` | Blender-authored pickup configuration, proximity detection, cooldowns, and inventory actions |
| `gameplay/bundles.rs` | Bundles of dropped goods on the ground: spawning, taking, nearby detection, and auto pickup |
| `gameplay/world.rs` | In-game world setup and the world-ready transition |
| `gameplay/npc.rs` | NPC movement that reuses the player collision resolver |
| `gameplay/systems.rs` | Gameplay actions such as fast travel, and leaving the game (`ExitRequest`: save, then go to the main menu or quit) |
| `gameplay/preferences.rs` | Saves and loads `PlayerSettings` (`settings.txt`) |
| `gameplay/persistence.rs` | Save-file serialization and loading |
| `gameplay/billboard.rs` | Camera-facing billboard transform |
| `gameplay/occlusion.rs` | Blender-authored player occluders and per-object material fading |
| `ui/stack.rs` | UI overlay navigation stack |
| `ui/components.rs` | UI marker components and UI-only requests |
| `ui/paper_doll.rs` | Each character's inventory portrait layout and gear-slot positions |
| `ui/inventory.rs` | Inventory ViewModel, UI labels, and model-to-view projection |
| `ui/shop.rs` | Shop ViewModel, label markers, and shop projection |
| `ui/bundle.rs` | Bundle window ViewModel and projection |
| `ui/notifications.rs` | Notice wording, the toast queue ViewModel, and toast-slot projection |
| `crates/delta-slayers-ui/src/rich_text.rs` | Rich text lines with highlighted terms and redacted words |
| `crates/delta-slayers-ui/src/markup.rs` | Rich-text markup (`[label](id)`, `{arg}`, `{censor …}`, `{hide …}`): parsing, rendering, validation, and `CarbonReferenceIndex` for link ids |
| `crates/delta-slayers-ui/src/strings.rs` | The strings database (`CarbonStrings`): JSON string tables, language selection, and per-key fallback to the base language |
| `ui/strings.rs` | Loads `assets/strings/`, saves the selected language (`language.txt` in the config folder), registers glossary link ids, and tests every strings file |
| `assets/strings/` | English (`en.json`, compiled in), translations, the JSON schema, and the authoring guide (`README.md`) |
| `crates/delta-slayers-ui/src/reference.rs` | The shared reference card (hover tips with nested entries), triggers, tip markers, and the card's "Open in glossary" link (`CarbonGlossary`, `GlossaryRequested`) |
| `ui/keybinds.rs` | Keybinds menu state: binding capture, slot labels, status line, and key names shown in prompts |
| `ui/screens/keybinds.rs` | The keybinds window (in game) and screen (from the main menu's Settings) |
| `crates/delta-slayers-ui/src/navigation.rs` | Keyboard navigation: arrow keys between controls and focus that follows the topmost window |
| `ui/glossary.rs` | The glossary: `GlossaryId` terms with stable keys and their localized reference-card entries (icon, colour, related terms, required fact); their text is in the strings database |
| `ui/glossary_view.rs` | Glossary window state (`GlossaryViewModel`), opening it from the key, the game menu, or a reference card, and its projection |
| `ui/screens/glossary.rs` | The glossary window: term list and the selected term's description, facts, and related terms |
| `ui/screens/reference.rs` | Spawns the one shared reference card at startup |
| `ui/screens/` | BSN scene definitions for loading, gameplay, main menu, player settings, shop, and placeholder screens |
| `ui/screens/window.rs` | In-game wrappers around the Carbon overlay shells (InGame lifetime and UiStack close) |
| `ui/systems/input.rs` | UI input and navigation actions |
| `ui/systems/projection.rs` | Visibility, cursor, and minimap projection |
| `ui/mod.rs` | UI plugin composition and system ordering |
| `crates/delta-slayers-ui/` | Reusable Carbon UI crate; consumed by the game and its standalone showcase example |
| `gameplay/mod.rs` | Gameplay plugin composition and system ordering |

Keep the root `main.rs` limited to module declarations and starting the app.
Do not add unrelated root-level modules as the project grows; extend the
responsibility-focused area that owns the feature.

Gameplay setup must not spawn UI. UI setup must not own gameplay-world entities.

## Blender-authored world data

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
  hidden. See "Navigation" below and `assets/worlds/README.md`.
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
  cube's lowest corner. See "Vision" below and `assets/worlds/README.md`.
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

## Exploration maps

An exploration portal is an interaction volume, not an automatic touch trigger:
the player enters its bounds and presses E to open a setup dialog. The dialog
starts with the portal's authored values and exposes the seed, hex radius,
rendered tile radius, height multiplier, maximum jump height, terrain
frequency, and biome scale. A seed of 0 generates a new map per visit; **Randomize
seed** chooses a visible, reproducible seed without changing the other
parameters. Number inputs enforce the generator's safe runtime ranges, and a
live tile count reflects the selected radius. Reset restores the portal's
authored values; Generate submits the selected configuration to gameplay.
Tile radius defaults to 6 m. The supplied meshes have a 5 m source radius and
are scaled to the selected radius. Tile centers use the full rendered radius
for regular hex spacing. The player and NPC walk on the tile models'
navmeshes, which are stitched across tile edges whose height difference is
within the configured maximum jump height; steeper edges are blocked. The
return beacon's interaction volume reaches 3 m from the spawn tile's center,
past the obstacle the tile models keep there. A flood fill from the spawn tile marks the other
tiles as unreachable with an `UnreachableTile` component, which is available
to future gameplay systems and highlighted on the minimap. The imported tile
models retain their vertical sides. No procedural vegetation is spawned.
While the dialog is open, UiStack owns its visibility and world simulation is
suspended. Debug builds also show a dismissible panel on map entry with the
resolved seed and effective generation parameters. The town scene stays loaded
while the generated map is placed in a distant world area. Its return beacon
restores the town-side transform. The current save format stores town state
only; leaving the game while exploring saves the return anchor, so Continue
starts back in town rather than at the generated map's world offset.

The generator is a first exploration pass, not the final ecosystem system. It
does not yet save map discovery, resource nodes, time progression, tribal
relations, or NPC populations.

## Shop

Standing in the Shop `TriggerBox` and pressing E pushes
`UiLayer::Panel(ZoneKind::Shop)`, which shows the shop window from
`ui/screens/shop.rs`. Like the inventory, it uses the shared window shell:
a summary strip (balance and capacity), then "Merchant stock" and "Your goods"
panels side by side. In each, resources are compact one-line
`resource_trade_cell`s (icon, name over price, button) in a two-column
`resource_grid`, and items are artwork tiles with the button underneath.
Trade buttons are labelled with the gold that changes hands, signed and in a
status colour: buying shows the cost in the danger colour ("−2 ⦿"), selling
the earnings in the positive colour ("+1 ⦿"). Resource captions give the stock or the
amount owned and the change to carried capacity the same way: added weight in
the danger colour ("+0.98"), shed weight in the positive colour ("−0.99").
The capacity change is net of the coins paid or received, since gold weighs
something too. Rich text draws the coloured amounts with
`CarbonInline::Status`; the coin on buttons has no reference card, so clicks
reach the button. An item the merchant does not want shows "Not wanted" on
its button.
Item tiles keep their caption to one row along the bottom of the artwork:
merchant items show their stock beside the name as a bare number, as every
item tile shows its amount, and carried stacks show their amount. Hovering a resource's icon or name explains it; hovering its
button does not (`resource_trade_cell` takes the reference for the heading only).
Merchant stock lists every buy offer. "Your goods" lists the resources the
merchant buys and only the items the player actually carries, one tile per
carried stack. Each tile's Sell button writes `ShopAction::SellItem(id)`,
which sells one item from that stack. Gold is the currency. The
fixed catalog in `gameplay/shop.rs` lists buy offers with finite stock and
sell offers for Wood, Stone, and every item kind. Each button trades one unit
by writing a `ShopAction` to `ShopRequest`; `apply_shop_request` performs it
only while `NearbyZone` is the shop and announces the resulting `ShopResult`
as a `GameNotice`, which appears as a toast. Purchases are manual inventory actions, so they may exceed
capacity; `SellItem` removes the chosen instance and `Sell(index)` (used for
resources) removes one unit, or the most recently acquired instance of an item. Stock is
restored at the start of each gameplay session and is not saved. Prices are
placeholder values. Zone windows (Shop and Guild) pause the simulation in the
same way as the inventory.

## Notifications

Gameplay reports outcomes the player should know about by writing a
`GameNotice` message (`gameplay/notifications.rs`). Notices are typed, not
text: gameplay does not know how they are shown. Current notices cover shop
results (including not enough gold, sold out, and nothing to sell), resource
pickups (collected, too heavy, on cooldown), crossing the capacity limit in
either direction, refused fast travel, and actions being over capacity
prevents (`GameNotice::TooHeavy`): pressing a movement key or clicking into
the world to walk (`WeightBlock::Move`), and using a portal
(`WeightBlock::Portal`; portals are still detected while over capacity so
using one can say why it does not work).

`ui/notifications.rs` words each notice, picks its `CarbonStatus`, and keeps
up to three toasts newest-first for 3.5 s of real time; repeating the newest
notice refreshes it with a repeat count instead of stacking a copy. The
gameplay scene authors three fixed toast slots with Carbon's
`notification_stack` and `notification_toast` in the bottom-right corner,
stacked upward above the minimap; `notification_projection` fills their text,
status, and Visibility. Hovering a toast holds it open (its countdown pauses)
and clicking it dismisses it at once; toasts carry `RelativeCursorPosition`, so
those clicks never reach gameplay. To report a new outcome, add a `GameNotice`
variant, write it from the gameplay system, and add its wording in `describe`.
Prefer a notice over adding a status label to a screen.

## Characters and the paper doll

The player picks a character on the character creation screen
(`AppState::CharacterCreation`, `ui/screens/character_creation.rs`), reached
from the main menu's New game: Dr. Korba or 4Dice (`gameplay/character.rs`,
`CharacterKind`). Each is a selectable card with its portrait, name, and
description; Begin starts a new game as `GameStartMode::NewGame(kind)`, and
Escape or Close returns to the main menu. World setup stores the choice in
`PlayerCharacter`; a quick load takes it from the save (`character <key>`;
older saves are Dr. Korba). The characters only differ in looks so far: the
world billboard shows the character's artwork at its aspect ratio
(`CharacterKind::billboard_size`), and so does the inventory.

The inventory's Character panel shows the character's full-body portrait
with the equipment slots around it (`paper_doll` draws the portrait inside a
larger canvas, `paper_doll_slot_with` places a slot in canvas coordinates).
Slots never cover the figure, but stay anatomically placed: each is level
with the body part it equips and on that part's side. Head sits above the
head and Boots below the feet; the character faces the viewer, so its right
side (Neck, Shoulders, Right arm) is the screen's left column and its left
side (Torso, Left arm, Legs) the right column. Slots are 44 px squares with
the same surface and corners as item tiles, each with its own equipment icon.
A slot shows no text, as its name would not fit without abbreviating; hovering
or focusing it opens a reference card with its full name ("Right arm") and
how to equip it (`carbon.gear_slot`).
The inventory uses a wider sidebar for this (`window_columns_with`,
`DOLL_SIDEBAR_WIDTH`). Every character has its own `DollLayout` in
`ui/paper_doll.rs`: the canvas, the portrait's rectangle (the artwork's aspect
ratio), and the slot centres, whose heights follow that character's body and
must be moved if the artwork changes. Tests check that every character has
each slot once, that slots stay on the canvas without overlapping each other
or the portrait, that each slot is on its body part's side and in head-to-
foot order, that the canvas fits the sidebar, and that portraits keep the
artwork's aspect ratio. The inventory builds a doll for every character and
`sync_character_doll` shows the player's.

## Item cards

Every item shows its card, the shared reference card, when its tile is
hovered or focused, wherever it appears: the bag, gear slots, the "to drop"
grid, and both sides of the shop. The card shows the name in its rarity
colour, "<Rarity> item" as the category, a description and the item's
effects ("Effect: …") from `item.<kind>.body` and `item.<kind>.effects`, and
an "Item record" table: Rarity, Capacity, and each stat (`+6`, `−2`).
Rarity and stats are game data on `ItemKind` (`rarity`, `stats`);
`CarbonReference::details` is the hook that adds them to a card when it is
shown, so the numbers live in one place. `ui/items.rs` builds one card per
item kind. Tiles whose item changes carry `ItemCard(ItemSource)`, and
`sync_item_cards` points their `CarbonReferenceTrigger` at the current
item's card; merchant stock tiles have a fixed trigger. Rarity, stats, and
effects are placeholders until items have real design: no game system
applies them yet. Rarity colours: Common in ink, Uncommon in the positive
green, Rare in the accent blue, Epic in purple (`CarbonHighlight`).

## Items: bag, gear, and drop

Items stack without limit: there is no drawback to a large stack, so the
bag and the drop grid each hold at most one stack per kind. An
`ItemInstance` is a stack: an id, a kind, and a count of at least 1. Gaining
an item (`add_item_manually`, as buying does) adds to the bag's stack of its
kind or starts it; selling or leaving an item takes one from a stack, which
goes when empty. A gear slot holds a stack of its own, separate from the
bag's. Capacity counts every
item in a stack. Every item tile (bag, gear, "to drop", both sides of the
shop) shows its amount at the right of the name strip, like the shop's
stock.

`InventoryModel` keeps every stack in exactly one place
(`ItemPlace`): carried in the bag, worn in a `GearSlot`, or marked to drop
(`ToDrop`). All three count toward capacity, since marked items are still
with the player. `move_item(id, to)` is the one way stacks change place, and
they move whole: dropping onto a taken gear slot swaps, sending the slot's
stack to where the moved one came from, and a stack put back in the bag
(dragged there, swapped out, or kept from the drop grid) joins the bag's
stack of its kind. Items have no equipment rules yet, so any item fits any
slot. `drop_marked` removes the marked items and returns them, so a later
change can place them on the ground to pick up again; for now they are gone.
Closing the inventory without dropping puts marked items back in the bag
(`keep_items_not_dropped`). Worn items are saved; marked ones are saved as
carried, since they have not been dropped yet.

The UI asks for changes through `InventoryRequest`, a list of
`InventoryAction`s (`Move(id, place)` and `DropMarked`) that
`apply_inventory_request` applies before projection runs.

The inventory window draws the bag as an `item_grid` of up to eight square
cells per row that share its width (empty ones visible); when the grid is too
narrow for cells of at least `ITEM_GRID_MIN_CELL` (52 px), rows hold fewer
(`CarbonItemGrid`, `fit_item_grid_columns`), and `bag_cells` fills whole rows
of the current count. The gear slots sit over

the portrait. The bag has no slot
limit, so the grid grows: `sync_bag_grid` gives it just enough rows for the
carried items, plus one empty row when every cell of those rows is taken so
the bag never looks full (`bag_cells`, eight per row: `ITEM_GRID_COLUMNS`).
It adds missing cells as BSN scenes (`bag_cell`, via
`queue_spawn_related_scenes`) and hides unneeded ones. Queued scenes spawn
later, so `BagGrid` counts the cells it has queued rather than the cells
that exist. For testing the growing bag, the merchant has 200 free Flasks. The
window uses Carbon `window_columns_scrolling`: the character column stays in
place and the right column (resources, drop zone, bag) scrolls as a whole,
with its own scrollbar. The shop's "Your goods" grows the same way
(`GridContents::ShopGoods`): one tile per carried stack, with no limit.
Every item is a draggable `item_grid_tile`.

Dropping works on items and resources, not whole stacks. "Drop items"
beside the "Carried items" header opens the drop zone (`DropMode`, a mode of the inventory window
rather than a UI layer): a danger-tinted, outlined box above the bag with its
own "To drop" title, Cancel, and Drop. While it is open, clicking an item in
the bag or a gear slot marks one item of its stack to drop, and clicking a
marked stack puts one back (`toggle_drop_mark`). Resources work the same:
clicking a resource in the Resources panel marks some
(`InventoryAction::MarkResource`), and clicking it among the marked goods
takes some back (`UnmarkResource`); marked resources leave the carried
amount but still count toward capacity and are saved as carried. The zone's
title row counts the capacity being dropped (`marked_capacity_subunits`).
Holding the bulk modifiers
moves ten (`InputAction::BulkTen`, Shift) or a hundred (`BulkHundred`, Ctrl),
which also covers any whole stack (`bulk_amount`, `InventoryAction::MoveSome`,
`InventoryModel::move_some`). Marked items gather in the zone's own growing
grid, merging into stacks like the bag. Drop leaves the marked goods behind
in a bundle on the ground (see Bundles); Cancel, or
closing the inventory, puts them back (`InventoryAction::KeepMarked`), and
both close the zone. Dragging still moves whole stacks: the zone also shows
while an item is dragged, its whole box is one drop target, and dropping
there opens it. `DropControl` names the parts `sync_drop_controls` shows.
Each drop target (the bag grid, each gear slot, the drop zone) observes
`CarbonItemDropped` and calls `request_item_move`, which maps
the dropped tile's `ItemSource` to an item id. From the keyboard, Enter on a
focused item picks it up and Enter on a focused slot, grid, or the Drop
button puts it there; on the button that marks the item rather than
dropping everything (`drop_on_activated_target` takes the activation, and the
button ignores presses while a drag is active).

## Interaction prompt

Several things can be in reach at once: a portal, a pickup, a bundle, and a
zone. The interaction prompt at the bottom of the screen lists each on its
own row, stacked in a column in priority order (portal, pickup, bundle,
zone; `interaction_targets` in `ui/interaction.rs`), named by what it does
("Gather Wood", "Open bundle", "Visit the Shop"). The first row is what the
Interact key does: it alone shows the key cap (Carbon `key_badge`, kept on
the current binding by `ActionKeyText`) and is outlined in the accent
colour. Every row has a Use button for its own action; `PopupConfirmRequested`
carries the row, and `handle_ui_input` acts on the same list.
`sync_interaction_prompt` fills and shows the rows.

## Bundles

Dropped goods lie on the ground in a bundle (`gameplay/bundles.rs`).
`InventoryModel::drop_marked` returns them as `Goods` (one stack per item
kind, and resource amounts), and `apply_inventory_request` announces them
with a `GoodsDropped` message; `spawn_dropped_goods` puts them in the bundle
at the player's feet, or a new `ItemBundle` there, drawn as the bag icon
(`CarbonIcon::Inventory` from the HUD icon atlas) on a camera-facing
billboard. Bundles last for the session; they are not saved.

Within reach of a bundle (`NearbyBundle`, 1.75 m), Interact opens the bundle
window (`UiLayer::Bundle`, which pauses gameplay like a zone panel). It lists
what the bundle holds with a Take button per good (one, or ten or a hundred
with the bulk modifiers) and Take all; `BundleRequest` carries the choice and
`apply_bundle_requests` moves it into the inventory. Taking is a manual
action, so it may go over capacity. An emptied bundle goes, and the window
closes; it also closes when the bundle is out of reach.

Auto pickup is a global setting, off by default
(`PlayerSettings::auto_pickup_bundles`, "Auto pick up bundles" in Settings).
With it on, walking within reach of a bundle that fits within capacity
(`InventoryModel::fits`) picks it up whole, with a toast. A bundle the player
dropped waits until they have walked `AUTO_PICKUP_REARM_DISTANCE` (4 m) away
(`arm_dropped_bundles`), so dropping does not pick it straight back up;
dropping more onto it disarms it again. Picked-up stacks get new ids.

## Controls and keybinds

Input the player can rebind is read through `ActionInput` (in
`gameplay/controls.rs`) by `InputAction`, never by naming a `KeyCode` or
`MouseButton`. Each action has a primary and a secondary binding, a key or a
mouse button: movement (WASD and arrows), sprint (Shift), interact (E), back
(right mouse), inventory (I), fast travel (T), glossary (G), pause (P), save
and quit (unbound until the player binds it), and camera pan (middle mouse).
Escape (game menu, close windows, cancel) and the left mouse button
(interface and click-to-move) are fixed.

Back and Inventory split what one Inventory action used to do. Back closes
the topmost window, and with no window open it opens the inventory, so the
right mouse button is both the quick way into the inventory and the main way
back out of anything. Inventory and Fast travel toggle their own windows,
also over other game windows (the inventory over the shop), but not over a
menu or dialog (`UiStack::allows_game_windows`). Two interface
modifiers are held while clicking: Shift (`BulkTen`) and Ctrl (`BulkHundred`)
move or trade ten or a hundred items at once, in the drop zone and on every
shop button (`ShopRequest` carries the count; `ShopModel::apply_many` repeats
the trade until one fails and reports them together). Each action has an
`ActionContext`, World or Interface, and an input drives one action per
context: binding it elsewhere moves it within that context. So Shift both
sprints in the world and moves ten items in the inventory. `Keybinds` loads from
`keybinds.txt` at startup and is written back whenever it changes; missing or
unknown entries keep their defaults, so new actions arrive bound, except
for default inputs the file already gives another action in the same
context. The file is version 2. In version 1 files the `inventory` line was
the combined action: left at its defaults (right mouse, I) it is ignored, so
Back and Inventory get their new defaults; changed, it becomes Back, which
behaves as the old action did.
While a text field has keyboard focus (`InputFocus` on an `EditableText`),
`ActionInput` reads every key binding as released, so typing into a search
field does not move the player or open windows. Mouse bindings, Escape, and
the left mouse button still work; Escape leaves the field and also acts as
usual (closing the window).

On screens outside gameplay (Settings, Keybinds, Load, Credits), Escape or
the Back key goes back by requesting the window's Close, so each screen's own
close handler decides where back leads (Keybinds returns to Settings, the
others to the main menu). An open reference card or a keybind capture takes
them first.

The keybinds menu is a window from the in-game Settings panel
(`UiLayer::Keybinds`) and a screen from the main menu's Settings
(`AppState::Keybinds`). Activating a slot captures the next key or mouse
button: Delete clears the slot, Escape cancels. Choosing an input another
action in the same context uses swaps the two: that action gets the input
the slot held before (or nothing, if the slot was empty), and the status line
says so (`Keybinds::assign` returns the `Swap`). While an essential action
(movement, Interact, Back, Inventory; `InputAction::is_essential`) has no
binding, a warning line names it. Reset to defaults asks for a second click
(`ConfirmButton`). The capture listens only once every
key and mouse button has been released after it started, ignores the left
button (clicking another slot moves the capture), and only a left click or the
keyboard starts one, so neither the starting click nor a bound mouse button
can restart or end it. The capture consumes the input it takes so it does not
also act in the game. Prompts that name a key, such as the
interaction prompt, show the current binding (`ActionKeyText`), and strings
name keys with `{key-<action>}` arguments (see Strings and translations).

## Keyboard navigation

Every Carbon window is a modal tab group. Tab and Shift+Tab cycle through its
controls (Bevy's tab navigation), the arrow keys move to the nearest control
in that direction, and Enter or Space activates the focused one, which shows a
focus outline. Focus follows the topmost open window: opening a window focuses
its first control (title-bar controls come last), and closing it moves focus
to the next window or clears it, so Enter and Space never reach hidden
buttons. Arrow keys only navigate while a button, checkbox, or "?" is focused,
and only while a window is open, so they still move the player otherwise.
Focusing a "?" opens its reference card at once. `CarbonNavigation::enabled`
turns arrow navigation and automatic focus off, as the keybinds capture does.

## Hover tips and the reference card

The game has no explanatory captions under labels. Explanations live in one
shared reference card ported from the UI design (`designs/ui`, "reference
card"), spawned once at startup and used by every screen:

- Any node with `CarbonReferenceTrigger` opens the card after a 600 ms hover
  dwell. The card stays open while the pointer is on the trigger or the card
  and closes 180 ms after it leaves both.
- Highlighted terms in `rich_text` and `tip_marker`s (the small "?" beside a
  label or section header) also pin the card when clicked. Tiles, resource
  cells, and the window "?" are hover-only, so clicks keep their own action.
- Entries nest. Links in the description and the Related list open the linked
  entry in the same card and pin it; Back or Escape returns one level, and
  Close, Escape at the first level, or a press outside closes the card. While
  the card is open, the game's Escape and right-click handling leave those
  inputs to it.
- The card sits below its trigger, or above when only that fits, keeps that
  side and its trigger-facing edge while navigating, and scrolls with the
  mouse wheel when an entry is long. It closes when its trigger disappears.

### Glossary

The glossary lists every game term. `ui/glossary.rs` defines the terms as
data: `GlossaryId` gives each a stable key (`gold`, `fast-travel`, …) that
does not change when the title is reworded, and maps it to its `static`
`CarbonReference`. The entry is localized (`CarbonReference::localized`): it
keeps the icon, colour, related terms, and required fact, and its title,
category, description, and facts are read from the strings database under
`glossary.<key>` (see Strings and translations). The same entries serve the
reference card and the glossary window, so a term is written once. Tests
check that keys and titles are unique, that every term has English text, and
that every link and related entry of a glossary term is itself in the
glossary.

The glossary window (`UiLayer::Glossary`, a Large `game_window`) lists the
terms on the left as tab-style buttons and shows the selected term on the
right: category, title, description with highlighted terms, facts, and
related terms. `GlossaryViewModel::selected` is the selected term; whether the
window is open belongs to the UiStack. It opens:

- from the game menu's Glossary button;
- with the Glossary key (G by default), which also closes it;
- from a reference card. While in game the UI lists the glossary terms in
  Carbon's `CarbonGlossary` resource; a card showing one of them ends with an
  "Open in glossary" action that closes the card and triggers
  `GlossaryRequested`. The game observes it, selects the term, and pushes the
  layer. The card is not in the tab order, so the Glossary key does the same
  from the keyboard: with a card open on a glossary term (for example one
  opened by focusing a "?"), it opens the glossary at that term.

A search field above the term list narrows it: a term is listed when every
word of the search appears in its title in the selected language, ignoring
case. The field's `CarbonTextChanged` observer stores the text in
`GlossaryViewModel::search`, and `glossary_projection` hides the rest of the
list and shows "No terms match" when nothing is left. The selected term stays
shown on the right.

### Strings and translations

Player-facing text is moving into a strings database, `assets/strings/`, one
JSON file per language; `assets/strings/README.md` is the authoring guide
(file format, markup, keys and their arguments, translating). Nested objects
give dotted keys, and values are strings or lists of strings. Strings are
rich-text markup, kept deliberately small:

| Markup | Meaning |
| --- | --- |
| `[label]`, `[label](id)` | Highlighted term linking the glossary term `id` (by default the label in lower case, spaces as `-`) |
| `{name}` | Argument filled by code: a number, or a term or icon |
| `{censor fact: text}`, `{hide fact: text}` | Text blacked out or left out until the world fact is known |
| `{{` `}}` `[[` `]]` | Literal brackets |

Carbon owns the generic parts: `markup.rs` parses markup into nodes and
renders them to `CarbonRichText` (links through `CarbonReferenceIndex`,
gates through `CarbonReveal`, arguments from the caller), and `strings.rs`
holds `CarbonStrings`. Parsing never fails; malformed markup shows as written
and is reported by `Markup::problems`. The game's `ui/strings.rs` loads the
files at startup, registers the glossary terms as link ids, and its tests
validate every file: markup problems, unknown link ids, unknown fact keys, and
translation keys that English lacks.

English (`en.json`) is the base language, compiled in with `include_str!`, so
every string exists even without the assets folder. Other files are
translations read at startup; each lookup falls back to English key by key,
so partial translations work. English is edited on its own; translations
catch up with `tools/strings_diff.py`, which lists the strings a translation
lacks, whose English changed since they were translated (it keeps a snapshot
of that English in `assets/strings/sources/<id>.json`), or that English no
longer has, and merges filled-in translations back. When a translation is
loaded, strings whose arguments differ from English and keys English no
longer has are skipped (`CarbonStrings::add_translation`), so a stale string
falls back to English instead of showing a wrong argument; the startup log
lists them. Settings
(in game and from the main menu) has a Language dropdown listing the loaded
languages, each in its own name (up to 8); the choice is saved in `language.txt`. Projections that
show strings re-run when `CarbonStrings` changes, so switching applies at
once; toasts already on screen keep their wording.

Localization libraries (Fluent, `rust-i18n`) were considered. Their value is
plural and gender selection, locale-aware number and date formatting, and
bidi isolation; none is needed by current strings, and the game-term markup
would still be needed on top. Revisit when a string needs plurals.

All on-screen text comes from the database. Carbon widgets take strings keys
wherever they take a label (buttons, headers, window titles and help, tips,
cells and tiles): they tag their `Text` with `CarbonText(key)`, and
`project_localized_text` fills it on spawn and whenever the language changes.
A key the database lacks shows as written, so the showcase example can pass
plain text. Strings never name a rebindable key in words: they use
`{key-<action>}` arguments (`{key-interact}`), which any string can use.
Carbon keeps such shared arguments in `CarbonStrings` (`set_shared`; every
render falls back to them after the caller's own arguments), and the game's
`sync_key_arguments` sets one per action to its first binding whenever the
bindings or the language change, so help cards, glossary entries (facts
table cells are markup too), and labels follow rebinding. Carbon's own labels (`carbon.*`: Close, Related, Open in glossary,

the unknown-term title, tip categories) have built-in English defaults.
Projection systems that format text (inventory capacity, shop prices,
keybinds status, toasts, exploration summaries) read `CarbonStrings` and also
re-run when it changes; keybind status messages are kept as data
(`StatusMessage`) and worded when shown. Gameplay keeps no display text:
action, resource, and item names come from `action.*`, the glossary titles,
and `item.*`, and input names from `binding.*` with the built-in label as
fallback. Tests check that every key literal in `src/ui` exists in English,
that translations are valid markup, and that stale German strings fall back
to English;
`strings_diff.py status --check` reports translations that lag behind. Term labels in rendered markup
are interned (`&'static str`), a small fixed set per language.

### World facts and progress gating

`WorldFacts` (in `gameplay/facts.rs`) records what has happened in this
playthrough: visiting the shop or guild, trading at the shop, gathering gold,
wood, or stone, going over capacity, and entering the wilderness.
`record_world_facts` derives them from `GameNotice` messages, `VisitedZones`,
and `ActiveExplorationMap`, writing the resource only when a fact is new.
Facts are kept for the playthrough, saved as a `facts` line of stable keys
(`WorldFact::key`; never rename one), loaded with the save, and reset for a new
game. Saves without the line load with no facts; unknown keys are skipped.

Reference text can wait for a fact. Carbon knows nothing of game facts: it
gates on string keys in its `CarbonReveal` resource, and
`glossary_view::sync_reveal` copies the fact keys there in every state. In
strings markup:

- `{censor key: text}` draws the text as redaction bars (one bar per word,
  holding placeholder letters, so the hidden words are never in the UI) until
  `key` is known. Wrap a whole paragraph to censor it.
- `{hide key: text}` leaves the text out; a paragraph left empty is not
  shown.
- Static entries written in code use the equivalent
  `ReferenceSpan::Censored` and `ReferenceSpan::Hidden`.
- `CarbonReference::requires` hides the whole term: it is left out of the
  glossary list and Related lines, links to it are plain text, and a card that
  still shows it reads "Unknown" with its text redacted and no "Open in
  glossary".

Gate keys are `WorldFact` keys; a test checks every gate in every strings
file.
Current gates: Shop is unknown until the shop is visited; the over-capacity
paragraph of Capacity is censored until the player has been over capacity;
the return-portal paragraph of Portals is censored until the wilderness is
entered; and "the merchant also buys it" is hidden in Wood and Stone until
the first trade. The glossary window shows how many terms are discovered.

`CheatSettings::reveal_all` (Developer section of Settings, in game and from
the main menu) sets `CarbonReveal::reveal_all`, which shows all gated content.
It is global and lasts for the application session; it does not change facts
or the save.

Highlighted terms inside the window open the reference card as anywhere else,
so following a term and choosing "Open in glossary" moves the window to it.
Outside the game `CarbonGlossary` is empty and the card shows no glossary
action.

An entry (`CarbonReference`) has a title, category, icon, highlight colour,
description paragraphs with links, a facts table, and related entries.
Linked entries are `&'static`, so game terms are `static` items in
`ui/glossary.rs` that link to each other (Gold, Wood, Stone, Capacity, Shop,
Pickups, Resources, Fast travel, Portals). Simple explanations use
`CarbonReference::tip`, and window help (`WindowSpec::with_help`) becomes a
`guide` entry. The Resources and Fast travel headings show their glossary
entries. Former captions are now tips: setting and exploration-parameter
descriptions (`tipped_label`), the Developer heading, and window intros for
Settings, Exploration setup, Game menu, and Paused. Status text such as
empty-list and overflow lines stays on screen.

The mouse cursor shows what a press would do: pointer over buttons, toasts,
and clickable terms; help over "?" markers; grab over window title bars
(grabbing while dragging); a left-right resize cursor over number fields,
which change by dragging, and a text cursor while one is edited (from Feathers);
and the default arrow over plain text, tiles (including draggable item tiles,
whose hover shows their item card instead), and the world. Widgets
declare this with Bevy's `EntityCursor`; see the UI crate's README.

Game terms in running text are highlighted terms: `rich_text` fills a
wrapping line of word slots from its `CarbonRichText` component (plain text
mixed with `CarbonTerm`s), so projection systems write `CarbonRichText`
instead of `Text` for lines that mention terms. A term is a coloured word, or
just its tinted icon when it has one, and points at its glossary entry.
`ui/inventory.rs::resource_term` makes Gold the coin icon in gold and Wood and
Stone their coloured names, and `[label](id)` markup in strings writes any
glossary term. Shop prices and balance ("12 ⦿"), resource cells, and every toast that
names a term (shop and pickup results, capacity changes, blocked fast travel)
use these terms; `CarbonInline::Redacted` draws censored words. Gold amounts are always written as
the number and the coin, never the word "gold".

Resources and items look different everywhere: resources are stackable, so
they are compact cells in a fixed-column `resource_grid` (tinted icon,
coloured name, amount or price); items are individual pieces of loot shown as
square artwork tiles. The inventory grid has four columns and the shop's
half-width panels two; more resources add rows. Until more resources exist,
the inventory also shows dimmed `PLACEHOLDER_RESOURCES` (Iron, Herbs, Crystal,
Bone, Leather) from `ui/inventory.rs`. They are UI-only and never reach
gameplay or saves; remove each when its real `ResourceKind` is added.

Carried items are listed per instance in both the inventory and the shop, not
grouped by kind. Because BSN authors the UI up front, each list has
`OWNED_ITEM_SLOTS` (32) tile slots that `sync_owned_items` fills from
`InventoryModel::items` (artwork, name, visibility); an empty line shows when
nothing is carried and an overflow line counts items beyond the slots.

## Persistence

The game never writes to the working directory. `app/storage.rs` chooses the
folders once at startup and inserts them as the `Storage` resource before any
plugin reads a file:

1. `DELTA_SLAYERS_DATA` (environment variable): one folder for everything, for
   development and tests.
2. Portable mode: a file named `portable` next to the executable keeps
   everything in `user-data/` beside it.
3. Otherwise the platform's per-user folders, from the `directories` crate:
   on Windows `%APPDATA%\Delta Slayers\config` and `…\data`, on Linux
   `~/.config/delta-slayers` and `~/.local/share/delta-slayers`, on macOS
   `~/Library/Application Support/Delta Slayers`. If none exists, the working
   directory is used with a warning.

Keybinds (`keybinds.txt`), settings (`settings.txt`), and the language
(`language.txt`) go in the config folder; the quick-save in
`saves/quicksave.txt` under the data folder. The game saves when the player
leaves it (see In-game menu overlay). Every

write goes to a temporary file that then replaces the old one, which is kept
as `.bak`; loading falls back to the backup save if the save is missing or
unreadable. Files that earlier versions wrote to the working directory
(`save.txt`, `keybinds.txt`, `language.txt`) are moved over on first start
unless the new file exists. The startup log names the folder in use.
Translations are read from Bevy's asset folder, not the working directory.

The quick-save format: version 3
stores the player's full world position, yaw, camera pitch, visited zone kinds,
inventory capacity, resource quantities, item stacks (`items id:kind:count,…`;
an entry without a count, from before items stacked, is one item), and the
worn gear (an optional `equipped slot:id:kind:count,…` line; saves without it
have nothing equipped), and the character (`character dr-korba` or
`character four-dice`; saves without it are Dr. Korba).
Versionless saves and versions 1–2 receive the starter inventory; versionless
and version 1 saves use legacy camera-pitch migration, while version 2 already
stores pitch. A valid save at world origin is still a
save; absence or invalid content is represented separately from its position.
Save read/write failures are logged rather than silently ignored.

## Per-frame cost conventions

Systems that run every frame must not mark unchanged data as changed, because
Bevy then re-propagates visibility and transforms, re-runs UI layout, or
re-uploads assets:

- Write `Visibility`, colours, and other components with `set_if_neq` (or
  compare first). Write `Node` fields and `Text` only when the value differs.
- Gate projection systems on change: skip work unless their model resource
  changed or new target entities were added (`Added<Marker>`). Timers that
  tick every frame use `bypass_change_detection` and mark the resource
  changed only when something visible changes.
- Mutate `Assets` (such as occlusion materials) only while a value is actually
  changing; `get_mut` alone marks the asset modified and re-uploads it.
- Cache derived lookups (occluder mesh lists, the minimap's tile index) and
  rebuild them only when their inputs are added, removed, or reparented.
- Transform-writing visual systems (billboards, squash animation) skip writes
  when the result is unchanged.

## MVVM in an ECS

MVVM is a separation of responsibilities, not a framework layered on top of
Bevy:

- Model: gameplay/domain resources and components. Examples include
  InventoryModel, ShopModel, VisitedZones, NearbyZone, and FastTravelRequest.
- ViewModel: presentation-ready state derived from the model. InventoryViewModel holds display labels for capacity, overload status, and resource quantities. Add item summaries, equipment
  labels, or sorting state here when a real feature needs them.
- View: BSN scene functions under ui/screens/. A view describes hierarchy,
  layout, styling, assets, and event bindings.

Data flow:

    User input / UI events
            |
            v
    UI actions mutate navigation or domain requests
            |
            v
    Model resources and components
            |
            v
    ViewModel projection systems
            |
            v
    BSN-created UI entities

Avoid storing the same fact in the model and view. Whether the inventory is
open belongs to UiStack; do not add a second InventoryOpen boolean.

## UI navigation and input

UiStack is the only authority for in-game overlay navigation. Layers are pushed
when opened and popped when closed. The newest layer is the topmost layer and
is therefore the first one closed by Escape or the Back key.

Current layers:

- Pause
- Panel(ZoneKind)
- Inventory
- ExplorationSetup (player-facing portal configuration dialog; suspends gameplay)
- GameMenu (independent overlay, also accessible while inventory is open)
- Settings and Keybinds (opened from the game menu)
- Glossary (opens over any other layer; pauses gameplay like the inventory)
- Bundle (the bundle on the ground in reach)
- FastTravel (the fast travel window; pauses gameplay like the inventory)

Pause, GameMenu, Settings, Keybinds, and ExplorationSetup are menus and
dialogs (`UiLayer::is_system`): while one is open, the Inventory and Fast
travel keys do not open their windows. The Interact key acts only with no
window open.

The gameplay cursor is always visible and ungrabbed. It is configured when
entering InGame rather than rewritten every frame. Opening an overlay does not
change cursor mode. Inventory and zone windows (Shop, Guild) are pausing overlays: player and NPC movement,
portal detection, pickup detection, and gameplay simulation pause while it is
open. Inventory actions and fast-travel requests remain available. Cursor-based
movement targeting and camera pan/zoom remain blocked over the UI. Every interactive
gameplay overlay root exposes a `RelativeCursorPosition` hit region; this lets
the gameplay input systems ignore raw mouse input while the pointer is over a
visible UI surface. Clicks over UI do not set a destination, and a click that
begins over UI remains blocked until release. This prevents click-through when
an overlay closes during a held click.

System ordering is explicit:

1. UiSet::Input processes input and changes state.
2. Gameplay input runs after the UI input set and checks whether gameplay is
   allowed.
3. UiSet::Projection derives visibility and other presentation state from the
   current model.
4. The gameplay cursor is configured once on entering InGame.

This prevents stale visibility and avoids rewriting an unchanged cursor mode
every frame.

## In-game menu overlay

The in-game menu is a root-level BSN scene, independent of the inventory
hierarchy. Escape opens it when no other window is open; Escape or the Back
key closes the topmost layer. Its open state is UiLayer::GameMenu.

Leaving the game always saves first. Exit to main menu and Exit to desktop
write an `ExitRequest`; `exit_game` saves (`GameSnapshot`) and then changes
state or quits, and a failed save is logged without keeping the player in the
game. The Save and quit key (unbound by default) does the same, and closing
the game window during play does too: the window plugin's
`close_when_requested` is off and `exit_on_window_close` asks for a save
before quitting (on other screens it quits at once). Since nothing is lost,
the exits ask for no confirmation.

Settings (`ui/screens/settings.rs`) is one set of controls, shown as a window
in game (from the game menu) and as a screen from the main menu: Language,
UI scale, Keybinds, camera zoom speed and auto-lock, navigation
(click-to-move routing), and auto pickup. Changes apply at once and are saved
to `settings.txt` (`gameplay/preferences.rs`; missing or invalid values keep
their defaults and numbers are clamped to their ranges). UI scale (75–150 %,
125 % by default, a slider) sets Bevy's `UiScale` (`apply_ui_scale`), but
only once the left mouse button is released, so dragging the slider does not
resize it under the pointer. Restore defaults, at the bottom, asks for a second click
(`ConfirmButton` in `ui/confirm.rs`). Debug builds add a collapsed Developer
section (the reveal-all cheat, the exploration debug panel, resetting the
free-camera pan) behind a button that says whether it shows or hides it;
release builds leave it out. Pan sensitivity, walk speed, sprint speed, and
camera distance limits are fixed rather than settings.

The main menu offers Continue only when a save (or its backup) can be loaded
(`has_saved_game`), so the scene is built when the menu opens
(`screens::menu::spawn`). The way into the game is the one primary button and
comes first, so it also gets keyboard focus: Continue when there is a save,
otherwise New game. New game opens the character creation screen. Load Save
and Credits are shown disabled, with a card saying they are not ready, until
their screens exist. Both start actions share the same Loading transition and
communicate their intent through GameStartMode.

## Fast travel

The Fast travel key (T by default) opens the fast travel window
(`UiLayer::FastTravel`, `ui/screens/fast_travel.rs`): one button per town
destination the player has visited, or a line saying none are yet. Travel is
not possible on an exploration map or over capacity
(`gameplay::fast_travel_block`, which the fast travel system also checks);
then the buttons are disabled and the window says why, rather than
disappearing. Travelling closes the window. `FastTravelViewModel`
(`ui/fast_travel.rs`) holds what the window shows.

## Windows

Every menu, dialog, and application screen is a Carbon `window`
(`crates/delta-slayers-ui/src/layout.rs`); new windows should be too, rather
than hand-rolling a backdrop and frame. `window(z, spec, contents)` gives:

- a full-screen backdrop with a pointer hit region (`overlay_backdrop`). Only
  the topmost open window's backdrop is dimmed (`dim_behind_topmost_window`,
  the visible window with the highest `GlobalZIndex`); the others are clear,
  so stacked windows dim the screen once instead of darker and darker;
- a frame sized by `WindowSize` (`Large` for inventory-style screens, `Medium`
  for forms, `Compact` for short menus);
- a title bar described by `WindowSpec`: the title, then at the top right the
  optional "?" help and optional Close button (no shortcut labels);
- dragging by the title bar (`CarbonDraggable` / `CarbonDragHandle`). The
  position lasts while the entity exists, but every frame it is clamped so the
  title bar stays fully on screen and at least 160 px of the window stays
  visible sideways; a window moved off screen therefore snaps back into view
  when it is reopened or the game window is resized. The offset is in UI
  units, so the pointer's movement is divided by `UiScale` and the window
  stays under the pointer at any UI scale;
- a scrolling content column for `contents`. It and the column layouts'
  bodies carry `ScrollArea`, so the mouse wheel and trackpad scroll them.

Close does not hide anything itself: it triggers `WindowCloseRequested` on the
window root and the owner decides what closing means. `ui/screens/window.rs`
provides the two owners used today:

- `game_window(z, layer, spec, contents)` for in-game windows: tags the root
  with `OverlayRoot(layer)` so `overlay_visibility_projection` shows it exactly
  while `layer` is on the UiStack, despawns with `AppState::InGame`, and
  removes `layer` from the UiStack on Close. Inventory, Shop, Guild, game menu,
  pause, settings, and exploration setup use it; a new in-game window needs
  no visibility system of its own.
- `app_window(state, spec, contents)` for screens outside gameplay (main menu,
  settings, Load Save, Credits): drawn on the page background, despawned with
  `state`, and returning to the main menu on Close.

Inside a window,
`window_summary`, `window_columns` (sidebar and main), `window_split` (two equal
columns), `window_single_column`, `window_section`, `window_actions`,
`tile_grid`, and `tile_with_actions` provide the shared layouts. HUD elements
that are not windows (minimap, interaction prompt, exploration debug panel,
toasts) keep their own positioned scenes.

Icons follow the Carbon icon policy (see `crates/delta-slayers-ui/README.md`):
buttons and section titles are text only, and icons appear only where they
carry the information, as watermarks behind the text on resource tiles, icon
item tiles, and gear slots. Items with artwork use `item_art_tile` or
`item_art_card`; resources use `item_icon_card` with their `CarbonIcon`.

## Visual hierarchy and Feathers-based controls

The interface should have a small number of deliberate attention anchors. Avoid giving every panel, control, label, and status the same visual weight. Use spacing and grouping before adding separators; reserve the strongest contrast and filled treatment for the current primary action or selected state. Keep secondary actions quieter, use semantic colours only where they communicate meaning, and avoid decorative borders around ordinary surfaces. Distinguish layered surfaces with restrained elevation and soft shadows rather than outlining every container. Use consistent styling for equivalent controls and keep related information close together. Hover references should be discoverable but should not compete with the main task until the user deliberately pauses over them. Use a hoverable help affordance only when the screen contains contextual information that is not already obvious from its visible content; otherwise use a plain page title. Explanatory copy and secondary status belong in the help card or page content. Put tabs for distinct views of the same screen directly beneath the title, and omit that row when no such views exist.

The UI font is Fira Sans Regular, the same family Feathers controls use. `CarbonPlugin` puts it in place of Bevy's default font (an ASCII-only FiraMono subset), so every `TextFont` without an explicit font gets it. It covers Latin with its extensions, Greek, and Cyrillic; scripts outside that, such as CJK, Arabic, or Devanagari, need an added font before a translation can use them. The file and its SIL Open Font License live in `crates/delta-slayers-ui/assets/fonts/` and are compiled in.

## Responsive layout rules

Game UI should adapt through Bevy UI flex layout rather than fixed screen assumptions:

- Full-window roots use zero minimum dimensions and allow wrapping where sibling
  panels may no longer fit side by side.
- Flexible columns use a small or zero minimum width and may shrink; avoid
  combining a large fixed basis with `flex_shrink: 0` unless the element is a
  deliberately fixed-size control.
- Inventory content may wrap into a vertical stack and its content region may
  scroll independently of the fixed header and actions.
- Modal and application panels use viewport-relative maximum dimensions,
  minimum-width guards, and scrolling when their content exceeds available
  height.
- Floating panels keep consistent viewport insets and must not assume a
  desktop-sized window.
- The minimap is player-oriented: the player's horizontal forward direction
  points toward its top edge, nearby markers rotate around the centered player
  marker, and a nearby compass needle indicates world north relative to that
  heading. Town POIs use their authored TriggerBox locations: markers appear as
  dots inside the minimap and as edge arrows outside it. Marker opacity stays
  full within 24 m, then fades linearly to 18% by 100 m and remains visible
  beyond that distance.
- Fixed-size artwork tiles and equipment slots remain fixed-size controls;
  their containing rows wrap instead of compressing the artwork.
- Everything scales with the player's UI scale setting (Bevy `UiScale`), so
  sizes are authored at 100 %. Text the player has to read to act (help
  lines, statuses, warnings) is at least 13 px; smaller sizes are for labels
  and secondary detail.
- Small group labels (`eyebrow_text`) are drawn in capitals by
  `CarbonUppercase`; their strings are written in sentence case.

## Reusable Feathers-based UI library

The workspace crate `delta-slayers-ui` contains game-specific BSN composition
helpers and presentation behaviour. The application enables Bevy 0.20.1's
`bevy_feathers` feature, installs `FeathersPlugins`, and initializes the
standard dark `UiTheme` once at startup.

- Shared action buttons are built with `FeathersButton`; the secondary screen
  tabs also use the Feathers button control and project their selected state
  through `ButtonVariant`.
- Shared panel surfaces use Feathers theme tokens and `ThemeContext`, while
  the Carbon palette remains available for game-specific art tiles, status
  treatments, minimap marks, and delayed hover cards.
- `CarbonIcon` renders from the shared HUD atlas at `assets/ui/icons/hud-icons.png` (64 px cells); `assets/ui/icons/hud-icons.svg` is its editable vector source and `tools/build_icon_atlas.py` regenerates the PNG (requires the `resvg` CLI).
- The exploration setup dialog uses `FeathersNumberInput` with hard limits,
  precision, and step sizes. Its values are synchronized with a UI ViewModel;
  only the Generate action sends a gameplay travel request.
- `CarbonPlugin` retains game-specific hover-card timing and selection
  projection. Its systems update existing BSN entities and do not spawn or
  rebuild UI trees.
- Form controls (`form.rs`) wrap Feathers controls and keep their keyboard
  handling and popups. `dropdown(slots)` is a `FeathersSelect` with a fixed
  number of option rows: the owning screen's projection writes
  `CarbonDropdown { options, selected }`, Carbon fills the rows, hides unused
  ones, and keeps the caption and selection in step, and a pick triggers
  `CarbonDropdownChanged { index }` on the dropdown (not when the selection
  only follows projection). `text_field(placeholder, max_characters)` is a
  `FeathersTextInput` in its frame with a localized placeholder while empty; it
  triggers `CarbonTextChanged { value }` on its root after each change to the
  text. Its cursor is drawn in the theme's `ink` and its selection in
  translucent `accent`. The Language setting and the glossary search use them.
- Item drag and drop (`item_drag.rs`): a `CarbonDragItem` can be dragged with
  the mouse, or picked up and dropped with Enter, onto a `CarbonDropTarget`,
  which then receives `CarbonItemDropped { item }`. The dragged item follows
  the pointer above every window (`GlobalZIndex`, `OverrideClip`) and ignores
  picking so the target beneath receives the drop. It stays under the
  pointer when the layout moves its slot during the drag (a panel opening
  above it, scrolling): the drag records where the slot's parent was laid out
  when it started and subtracts how far it has moved. The target under it gets
  an accent border (a border, not an outline, so it does not clash with the
  focus outline). `CarbonItemDrag` is the drag in progress. A button that is
  a drop target takes a keyboard-held item through its `Activate`. Carbon never moves
  items between containers; the owner requests the move and projection
  redraws. `item_grid`, `item_grid_cell`, and `item_grid_tile` draw slot
  grids of draggable items, and `paper_doll_slot_with` a gear slot that shows
  one.
- `page_header`, `section_header`, `badge`, `stat_bar`, `item_tile`,
  `item_art_tile`, `gear_slot`, `equipment_slot`, and the text helpers
  provide presentation patterns that Feathers does not attempt to define for
  this game's inventory and world screens.
- All hierarchies remain BSN scenes. UI observers mutate navigation or model
  request state; projection systems synchronize visibility and widget values.

Bevy documents Feathers as an experimental, editor-oriented collection rather
than a game UI framework. The project uses its ready-made controls and theme
system where they fit, with game-specific BSN composition retained around them.

The crate example is a standalone catalogue of the current visual language:

```sh
cargo run -p delta-slayers-ui --example carbon_showcase
```

The main menu, loading screen, application placeholders, inventory actions,
zone panels, interaction prompt, fast-travel panel, and modal actions use the
shared Feathers button control. Game-specific navigation and ViewModel
projection remain in `src/ui/`.

## BSN conventions

- Define every UI entity hierarchy with bsn! or bsn_list!.
- Use current Bevy 0.20 syntax: prefix scene inclusions with @ and separate
  sibling entities with --.
- Compose repeated elements using scene functions such as @gear_slot("Head").
- Keep event observers next to the control they act on using on(...).
- Observers should emit requests or mutate model/navigation resources. They
  should not mutate presentation components.
- Systems should not spawn, despawn, or rebuild UI trees as a substitute for
  state projection.
- Do not use deprecated children! or imperative child-spawning patterns for UI.

## State ownership

- `AppState` owns top-level application navigation, including Loading.
- UiStack owns overlay navigation.
- InventoryModel owns the capacity limit, resource stacks, and item stacks. Equipment positions remain visual placeholders; item and resource capacity costs are provisional balancing values.
- InventoryViewModel owns the formatted currency labels projected into the
  inventory view.
- GlossaryViewModel owns the term selected in the glossary window; glossary
  text is in the strings database, and term structure in `ui/glossary.rs`.
- CarbonStrings owns loaded text and the selected language.
- WorldFacts owns what has happened in the playthrough; CheatSettings owns
  global cheats. `CarbonReveal` is their presentation copy and is never
  written by UI observers.
- NearbyZone and VisitedZones are gameplay facts.
- FastTravelRequest is the command boundary from UI to gameplay. UI requests a
  destination; gameplay systems perform the teleport.
- BSN views own layout and styling, never business rules.

## Adding a feature

1. Identify the authoritative model/resource for the new fact.
2. Add an event, request, or state transition for user intent.
3. Add a ViewModel projection only when presentation needs derived values.
4. Add a BSN scene function for the visual structure.
5. Bind events with on(...); keep observers short and focused.
6. If it is an overlay, add a UiLayer and derive visibility from UiStack.
7. Add focused tests for state transitions and data projection.
8. Run cargo fmt --check, cargo check, and cargo test.

## Deliberately out of scope

Keep the shared UI crate intentionally small and game-specific. Do not add a
generic styling DSL, message bus abstraction, service locator, or a large
plugin hierarchy without concrete pressure for one. Use Bevy resources,
observers, system sets, and BSN scenes directly.


## Performance and ECS practices

- Keep simulation and presentation work in ECS systems; avoid entity-by-entity work outside systems except during setup, asset extraction, and map generation.
- Prefer change-driven work for expensive derived state. If a system must run every frame, avoid rebuilding temporary collections or allocating per entity; reuse system-local scratch storage where practical.
- Query filters and disjoint access (`Without<T>`) should be used to communicate non-overlapping access to Bevy and enable parallel scheduling when dependencies permit.
- Keep explicit system ordering only for real dependencies (input, simulation, state transitions, and projection). Avoid broad `.chain()` groupings that serialize independent systems without a correctness requirement.
- Use spatial broad-phase structures when blocker or object counts justify them; the current movement collision resolver tests blockers linearly and subdivides movement to prevent tunnelling. Do not introduce indexing complexity without profiling representative maps.
- Procedural terrain sampling currently evaluates its noise field on demand. Any caching must remain keyed by map configuration/seed and be invalidated when map identity changes.
- Occlusion traversal reuses system-local traversal collections rather than allocating fresh `HashSet` and `Vec` buffers each frame.

Performance changes should preserve the existing authored GLB/Skein reflected component paths and data contracts unless migration of authoring assets is explicitly part of the task. Profile on target hardware and representative generated map sizes before adopting more complex optimizations.
