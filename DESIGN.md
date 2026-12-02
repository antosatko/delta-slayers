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

Each `.rs` file starts with a `//!` comment stating what it owns. List them
all instead of keeping a module table here:

    grep -rn -m1 "^//!" src crates --include=*.rs

Keep that first line accurate when a module's responsibility changes.

Keep the root `main.rs` limited to module declarations and starting the app.
Do not add unrelated root-level modules as the project grows; extend the
responsibility-focused area that owns the feature.

Gameplay setup must not spawn UI. UI setup must not own gameplay-world entities.

## Topic documents

This file holds the rules every change follows. Feature designs live in
`docs/design/`; open only the one the task touches.

| File | Read when changing |
| --- | --- |
| [world.md](docs/design/world.md) | Skein components, glTF loading, trigger boxes, pickups, spawn points, occluders |
| [navigation.md](docs/design/navigation.md) | Navmesh, pathing, NPC/player movement, line of sight |
| [exploration.md](docs/design/exploration.md) | Exploration portals and generated hex maps |
| [items.md](docs/design/items.md) | Characters, paper doll, item cards, inventory, bundles, interaction prompt, shop |
| [input.md](docs/design/input.md) | `InputAction`, keybinds, keyboard focus, UI input |
| [ui.md](docs/design/ui.md) | Game menu, fast travel, windows, toasts, layout, the Carbon widget library |
| [reference-card.md](docs/design/reference-card.md) | Hover tips, reference card, glossary |
| [strings.md](docs/design/strings.md) | Player-facing text and translations |
| [facts.md](docs/design/facts.md) | World facts, progress gating, cheats |
| [persistence.md](docs/design/persistence.md) | Save files, settings files, storage folders |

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
