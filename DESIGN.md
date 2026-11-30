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

Within those areas:

| Module | Responsibility |
| --- | --- |
| `app/mod.rs` | Application startup and plugin composition |
| `app/state.rs` | Top-level application states, including the Loading transition |
| `gameplay/player.rs` | Player model and tuning settings; stable façade for the player module API |
| `gameplay/player/camera.rs` | Follow camera, pan/zoom input, pitch, and camera settings behavior |
| `gameplay/player/movement.rs` | Cursor targeting, keyboard movement, and destination state |
| `gameplay/player/collision.rs` | Shared player/NPC sub-stepped collision resolution and the internal `MovementBlocker` box used by generated maps |
| `gameplay/navmesh.rs` | Blender `NavMesh` component, navmesh building, agent movement on the navmesh, and height settling |
| `gameplay/navmesh/mesh.rs` | Navmesh geometry: welding, adjacency, boundary edges, spatial grid, point location, contacts, raycasts |
| `gameplay/navmesh/path.rs` | A* over navmesh triangles and funnel string-pulling into corner waypoints |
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
| `gameplay/inventory.rs` | Resource stacks, item instances, capacity accounting, inventory actions, and automatic-acquisition rules |
| `gameplay/shop.rs` | Merchant catalog, session stock, buy/sell rules, and shop requests |
| `gameplay/controls.rs` | Rebindable actions (`InputAction`), the `Keybinds` resource and its `keybinds.txt` file, and the `ActionInput` system parameter |
| `gameplay/notifications.rs` | Typed `GameNotice` messages for outcomes the player should hear about, and capacity-change notices |
| `gameplay/pickups.rs` | Blender-authored pickup configuration, proximity detection, cooldowns, and inventory actions |
| `gameplay/world.rs` | In-game world setup and the world-ready transition |
| `gameplay/npc.rs` | NPC movement that reuses the player collision resolver |
| `gameplay/systems.rs` | Gameplay actions such as fast travel and returning to the menu |
| `gameplay/persistence.rs` | Save-file serialization and loading |
| `gameplay/billboard.rs` | Camera-facing billboard transform |
| `gameplay/occlusion.rs` | Blender-authored player occluders and per-object material fading |
| `ui/stack.rs` | UI overlay navigation stack |
| `ui/components.rs` | UI marker components and UI-only requests |
| `ui/inventory.rs` | Inventory ViewModel, UI labels, and model-to-view projection |
| `ui/shop.rs` | Shop ViewModel, label markers, and shop projection |
| `ui/notifications.rs` | Notice wording, the toast queue ViewModel, and toast-slot projection |
| `crates/delta-slayers-ui/src/rich_text.rs` | Rich text lines with highlighted terms |
| `crates/delta-slayers-ui/src/reference.rs` | The shared reference card (hover tips with nested entries), triggers, and tip markers |
| `ui/keybinds.rs` | Keybinds menu state: binding capture, slot labels, status line, and key names shown in prompts |
| `ui/screens/keybinds.rs` | The keybinds window (in game) and screen (from the main menu's Settings) |
| `crates/delta-slayers-ui/src/navigation.rs` | Keyboard navigation: arrow keys between controls and focus that follows the topmost window |
| `ui/glossary.rs` | Reference-card entries for game terms (resources, capacity, shop, pickups) |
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
- `PlayerOccluder`: opt-in transparency for Blender-authored objects that cross the camera-to-player line of sight. The component applies to descendant meshes, each of which receives a private material copy while its opacity fades down and back up.
- `SquashOnMove`: opt-in movement animation for visual entities. It detects
  transform displacement and applies a subtle horizontal stretch / vertical
  squash to the sprite scale. It does not move the entity or alter gameplay
  position; large one-frame displacements are treated as teleports and ignored.

The player entity stores its position on the ground. Zone detection uses a
separate 1.7-unit interaction probe so existing Blender trigger volumes retain
their previous behavior. A separate perspective camera follows above and
behind the player from a fixed heading, initially offset from the player's
facing direction so the camera reveals the sides of world models. Holding the
middle mouse button and dragging pans the camera and its focus together across
the horizontal ground plane without changing camera height, rotating the view,
or changing the player's heading; dragging over UI does not pan the camera. The mouse wheel also does not zoom or tilt the camera while over UI.
By default, keyboard or click-to-move input clears the pan offset and recenters
the camera on the player. The auto-lock setting can be disabled to preserve an
independent free-camera view: player movement does not translate the camera.
The wheel still adjusts follow distance within fixed limits and vertical viewing
angle; tilt stays within the previous -0.97 to -0.67 radian range, and its scroll
speed is configurable. The mouse cursor remains visible
and ungrabbed during gameplay.
Left-clicking the ground sets a movement destination; the player walks toward
it continuously, and animated 3D arrows slowly travel along the remaining
trajectory; its dedicated gizmo depth bias keeps it visible through other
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
Visual entities tagged with `SquashOnMove` pulse with a small, smoothed
horizontal stretch and vertical compression while their transform is moving.
The animation restores the authored scale when idle and does not change the
entity's position or its gameplay state. The player image is
rendered on a vertical, camera-facing 3D quad. Godo is spawned from
`assets/npc/godo.png` as a billboard and continuously chases the player at a
slower speed, stopping at a small personal-space distance. NPC movement uses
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
to a fixed 6 m rendered radius. A
smoothstep-weighted triangular height field keeps player and NPC elevation
continuous between neighboring hex centers.
Neighboring tiles can be crossed only when their height difference is within
the configured maximum jump height; steeper edges receive movement blockers.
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
dropped, triangles linked across shared edges, unshared edges kept as
boundary walls, and everything bucketed in a 2 m grid for queries.

- **Collision.** `move_agent` drives the shared sub-stepped resolver with
  navmesh contacts: an agent off the mesh is pushed back to the nearest floor,
  and on it, boundary edges push its 0.32 m footprint away (only when moving
  into them, so agents can always move away from a wall). Internal
  `MovementBlocker` boxes, which only exploration generation spawns, are
  checked as well.
- **Height.** `settle_agents_on_navmesh` sets the player's and NPCs' height
  from the surface each frame and pulls agents that start just off the mesh
  (spawns, loads, fast travel) onto it. Stacked floors resolve to the surface
  nearest the agent's height, within 1 m.
- **Routing.** Clicks raycast onto the navmesh; `find_path` runs A* over
  triangle centres and string-pulls the corridor (portals shrunk by the
  agent radius) into corner waypoints. `MovementTarget.path` holds the
  waypoints and the trajectory arrows follow them. Godo refreshes a route to
  the player every 0.5 s.
- **Scope.** Agents more than 4 m from every navmesh (such as on generated
  exploration maps, placed far from the town) are not governed by it and use
  exploration's own height and walls.

`MovementBlocker` is no longer reflected or registered with Skein. Existing
Blender files that use it must be migrated to a navmesh; see
`assets/worlds/README.md`.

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
for regular hex spacing. The player and NPC use a smoothstep-weighted
interpolation over the triangular grid between tile centers. Tile-to-tile
height differences up to the configured maximum jump height are traversable;
steeper edges are blocked. A flood fill from the spawn tile marks the other
tiles as unreachable with an `UnreachableTile` component, which is available
to future gameplay systems and highlighted on the minimap. The imported tile
models retain their vertical sides. No procedural vegetation is spawned.
While the dialog is open, UiStack owns its visibility and world simulation is
suspended. Debug builds also show a dismissible panel on map entry with the
resolved seed and effective generation parameters. The town scene stays loaded
while the generated map is placed in a distant world area. Its return beacon
restores the town-side transform. The current save format stores town state
only; using Save and quit (unbound by default; set it in Keybinds) while exploring saves the return anchor so a subsequent
Quick Load starts back in town rather than at the generated map's world offset.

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
Merchant stock lists every buy offer. "Your goods" lists the resources the
merchant buys and only the items the player actually carries, one tile per
item instance: items never stack. Each tile's Sell button writes
`ShopAction::SellItem(id)` for that exact instance. Gold is the currency. The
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
either direction, and refused fast travel.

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

## Equipment paper doll

The inventory's Character panel shows the full-body portrait at its own
aspect ratio (`PORTRAIT_SIZE`) with the equipment slots on top of it
(`paper_doll`, `paper_doll_slot`), each centred on the body part it equips:
Head, Neck, Shoulders (on the character's right shoulder), Torso, both arms,
Legs, and Boots. The character faces the viewer, so its right arm is on the
left of the screen. Slots are square and slightly transparent, with the same
surface and corners as item tiles, so equipped item art will sit in them the
way it does in the inventory grid. Slot centres live in `GEAR_SLOTS` in
`ui/screens/gameplay.rs` and must be moved if the portrait art changes. Each
slot has its own equipment icon (helmet, amulet, pauldrons, cuirass, left and
right gauntlets, greaves, boots). Slots are still visual placeholders until
equipment rules exist.

## Controls and keybinds

Input the player can rebind is read through `ActionInput` (in
`gameplay/controls.rs`) by `InputAction`, never by naming a `KeyCode` or
`MouseButton`. Each action has a primary and a secondary binding, a key or a
mouse button: movement (WASD and arrows), sprint (Shift), interact (E),
inventory (right mouse, I), pause (P), save and quit (unbound until the player binds it), and camera
pan (middle mouse). Escape (game menu, close windows, cancel) and the left
mouse button (interface and click-to-move) are fixed. An input drives one
action only; binding it elsewhere moves it. `Keybinds` loads from
`keybinds.txt` at startup and is written back whenever it changes; missing or
unknown entries keep their defaults, so new actions arrive bound.

On screens outside gameplay (Settings, Keybinds, Load, Credits), Escape or
right-click goes back by requesting the window's Close, so each screen's own
close handler decides where back leads (Keybinds returns to Settings, the
others to the main menu). These inputs are fixed; an open reference card or a
keybind capture takes them first.

The keybinds menu is a window from the in-game Settings panel
(`UiLayer::Keybinds`) and a screen from the main menu's Settings
(`AppState::Keybinds`). Activating a slot captures the next key or mouse
button: Delete clears the slot, Escape cancels, and a key taken from another
action is reported in the status line. The capture listens only once every
key and mouse button has been released after it started, ignores the left
button (clicking another slot moves the capture), and only a left click or the
keyboard starts one, so neither the starting click nor a bound mouse button
can restart or end it. The capture consumes the input it takes so it does not
also act in the game. Prompts that name a key, such as the
interaction prompt, show the current binding (`ActionKeyText`).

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

An entry (`CarbonReference`) has a title, category, icon, highlight colour,
description paragraphs with links, a facts table, and related entries.
Linked entries are `&'static`, so game terms are `static` items in
`ui/glossary.rs` that link to each other (Gold, Wood, Stone, Capacity, Shop,
Pickups, Resources). Simple explanations use `CarbonReference::tip`, and window
help (`WindowSpec::with_help`) becomes a `guide` entry. Former captions are now
tips: setting and exploration-parameter descriptions (`tipped_label`), the
Resources, Fast travel, and Developer headings, and window intros for
Settings, Exploration setup, Game menu, and Paused. Status text such as
empty-list and overflow lines stays on screen.

The mouse cursor shows what a press would do: pointer over buttons, toasts,
and clickable terms; help over "?" markers; grab over window title bars
(grabbing while dragging); a left-right resize cursor over number fields,
which change by dragging, and a text cursor while one is edited (from Feathers);
and the default arrow over plain text, passive tiles, and the world. Widgets
declare this with Bevy's `EntityCursor`; see the UI crate's README.

Game terms in running text are highlighted terms: `rich_text` fills a
wrapping line of word slots from its `CarbonRichText` component (plain text
mixed with `CarbonTerm`s), so projection systems write `CarbonRichText`
instead of `Text` for lines that mention terms. A term is a coloured word, or
just its tinted icon when it has one, and points at its glossary entry.
`ui/inventory.rs::resource_term` makes Gold the coin icon in gold and Wood and
Stone their coloured names. Shop prices and balance ("12 ⦿"), shop and pickup
toasts, and resource cells use these terms. Gold amounts are always written as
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

The quick-save is stored in `save.txt` in the working directory. Version 3
stores the player's full world position, yaw, camera pitch, visited zone kinds,
inventory capacity, resource quantities, and individual item instances.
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
is therefore the first one closed by Escape or right click.

Current layers:

- Pause
- Panel(ZoneKind)
- Inventory
- ExplorationSetup (player-facing portal configuration dialog; suspends gameplay)
- GameMenu (independent overlay, also accessible while inventory is open)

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
hierarchy. Its Settings action opens live camera and movement tuning controls:
pan, zoom, and tilt scroll sensitivity; camera auto-lock while moving; walk
speed; and sprint speed. Camera distance limits are fixed rather than exposed
as settings. The same basic settings screen is available
from the main menu. Changes apply immediately and can be restored to
defaults. A collapsed Developer settings section exposes a toggle for the
exploration-generation diagnostics and a control to reset the free-camera pan
offset. These settings currently last for the application session. Escape opens it directly when no other overlay is active; Escape or
right click closes the topmost layer. The inventory no longer duplicates that
navigation with a separate Menu button. Its open state is represented by
UiLayer::GameMenu, and a projection system controls Visibility.

The main menu exposes Quick Load, New game, Settings, Load Save, Credits, and
Exit to Desktop. Its Settings screen shares the live camera and movement
controls with the in-game menu. Quick Load restores a valid save file when one exists; otherwise it
starts at the authored spawn point. New game always starts at the authored
spawn point. Load Save remains a placeholder until a save-selection interface
is implemented. All five main-menu actions use
the same neutral secondary-button style. Both start actions share the same
Loading transition and communicate their intent through GameStartMode.

## Windows

Every menu, dialog, and application screen is a Carbon `window`
(`crates/delta-slayers-ui/src/layout.rs`); new windows should be too, rather
than hand-rolling a backdrop and frame. `window(z, spec, contents)` gives:

- a dimmed full-screen backdrop with a pointer hit region (`overlay_backdrop`);
- a frame sized by `WindowSize` (`Large` for inventory-style screens, `Medium`
  for forms, `Compact` for short menus);
- a title bar described by `WindowSpec`: the title, then at the top right the
  optional "?" help and optional Close button (no shortcut labels);
- dragging by the title bar (`CarbonDraggable` / `CarbonDragHandle`). The
  position lasts while the entity exists, but every frame it is clamped so the
  title bar stays fully on screen and at least 160 px of the window stays
  visible sideways; a window moved off screen therefore snaps back into view
  when it is reopened or the game window is resized;
- a scrolling content column for `contents`.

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
that are not windows (minimap, interaction prompt, fast-travel list,
exploration debug panel, toasts) keep their own positioned scenes.

Icons follow the Carbon icon policy (see `crates/delta-slayers-ui/README.md`):
buttons and section titles are text only, and icons appear only where they
carry the information, as watermarks behind the text on resource tiles, icon
item tiles, and gear slots. Items with artwork use `item_art_tile` or
`item_art_card`; resources use `item_icon_card` with their `CarbonIcon`.

## Visual hierarchy and Feathers-based controls

The interface should have a small number of deliberate attention anchors. Avoid giving every panel, control, label, and status the same visual weight. Use spacing and grouping before adding separators; reserve the strongest contrast and filled treatment for the current primary action or selected state. Keep secondary actions quieter, use semantic colours only where they communicate meaning, and avoid decorative borders around ordinary surfaces. Distinguish layered surfaces with restrained elevation and soft shadows rather than outlining every container. Use consistent styling for equivalent controls and keep related information close together. Hover references should be discoverable but should not compete with the main task until the user deliberately pauses over them. Use a hoverable help affordance only when the screen contains contextual information that is not already obvious from its visible content; otherwise use a plain page title. Explanatory copy and secondary status belong in the help card or page content. Put tabs for distinct views of the same screen directly beneath the title, and omit that row when no such views exist.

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
- InventoryModel owns the capacity limit, resource stacks, and individual item instances. Equipment positions remain visual placeholders; item and resource capacity costs are provisional balancing values.
- InventoryViewModel owns the formatted currency labels projected into the
  inventory view.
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
