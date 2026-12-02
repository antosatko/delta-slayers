# Agent instructions

Read DESIGN.md before making architectural changes. It holds the shared
rules and an index of feature designs in `docs/design/`; open only the topic
file your task touches.

## Token economy

This file and DESIGN.md load in most sessions, and some agents run on a
small local model. Keep reading and writing lean:

- Find before reading. List module roles with
  `grep -rn -m1 "^//!" src crates --include=*.rs`, search with grep, then
  read only the needed range. Do not read a whole file over ~400 lines
  unless you edit throughout it.
- Skip unless the task is about them: `Cargo.lock`, `target/`, binary
  assets, `designs/` (HTML/CSS mockups), translation files
  (`assets/strings/de.json`, `assets/strings/sources/`), and `tests.rs`
  files when changing non-test code.
- Keep output short: `cargo check --message-format short`, `cargo test -q`,
  and pipe long logs through `tail`.
- One fact, one place. A module's role lives in its `//!` header only.
  Blender authoring lives in `assets/worlds/README.md` and string authoring in
  `assets/strings/README.md`; other docs link there instead of repeating it.
- AGENTS.md and DESIGN.md hold rules, not feature walkthroughs. Put feature
  designs in `docs/design/<topic>.md`, keep each file under ~15 KB, and add
  new topics to the DESIGN.md index.
- Doc updates describe current behaviour in a few sentences. No changelogs or
  history (git keeps that) and no restating code.
- Keep source files under ~600 lines; split by responsibility into
  submodules the way `player/` and `navmesh/` are. Put test modules over
  ~100 lines in a sibling `tests.rs` (`#[cfg(test)] mod tests;`).
- Start every new `.rs` file with a one-line `//!` stating what it owns.

## Project constraints

- Rust 2024, Bevy 0.20.1.
- All game UI must be authored with Bevy Scene Notation (BSN).
- Use current BSN syntax: @scene() for scene composition and -- between
  sibling entities in Children [ ... ] and bsn_list! { ... }.
- Do not generate UI trees with Commands::spawn, with_children,
  ChildSpawnerCommands, children!, or manual entity construction.
- World/gameplay entities may still be spawned imperatively from gameplay setup.

## Source structure

- Keep `main.rs` limited to declaring root modules and starting the app.
- Put application setup and top-level states in `app/`.
- Put authoritative gameplay models, simulation, world setup, and persistence
  in `gameplay/`.
- Put UI navigation, BSN scenes, input, and projection in `ui/`.
- Keep screen definitions in `ui/screens/` and state-to-view systems in
  `ui/systems/`.
- Do not move gameplay data into UI modules to make it easier for a screen to
  access. UI should depend on gameplay models, not the reverse.

## Blender / Skein authoring

- Use reflected components as a stable authoring API for Skein.
- When changing reflected type names, field names, or enum variants, document
  migration implications for existing Blender files and exported glTF.
- Keep level-authored markers in gameplay modules, not UI modules.
- glTF world entities can be nested; systems that consume authored points or
  zones should query GlobalTransform when world-space position is required.
- TriggerBox is authored on a default Blender cube. Its local bounds are
  [-1, 1] on each axis; use the object's location, rotation, and unapplied
  scale to define the world-space volume.

## Strings and translations

- Put player-facing text in `assets/strings/en.json` (see
  `assets/strings/README.md`). Edit only the English file when changing text.
- Do not edit translations (`de.json`, …) unless asked to translate. Then use
  `tools/strings_diff.py` (`status`, `diff`, `apply`), which also keeps
  `assets/strings/sources/<id>.json` current. Missing translations fall back
  to English.

## Architecture

- Follow the MVVM separation described in DESIGN.md.
- Keep gameplay/domain state out of UI components.
- Keep display-only derived values in a ViewModel resource.
- UiStack is the single source of truth for in-game overlay navigation. Never
  add a second boolean for a state already represented by a UI layer.
- UI observers should mutate state or enqueue requests, not edit Visibility,
  CursorOptions, layout, or text components directly.
- Projection systems own synchronization from state/ViewModel to UI.
- UI requests gameplay actions through request resources such as
  FastTravelRequest; gameplay systems carry them out.
- Preserve explicit system ordering using UiSet::Input and UiSet::Projection when introducing UI-related systems.
- Read player input through `ActionInput` and `InputAction` (gameplay/controls.rs)
  so it can be rebound in the keybinds menu. Do not test a `KeyCode` or
  `MouseButton` directly for anything the player triggers, except Escape and
  the left mouse button, which are fixed. Add new actions to `InputAction`
  with defaults that do not clash with existing bindings in the same
  `ActionContext` (World or Interface).
- New interactive UI must be reachable by keyboard: give focusable widgets a
  `TabIndex` and a `FocusIndicator`, and put them inside a Carbon `window`.

## Code quality

- Prefer small, cohesive systems and scene functions over a monolithic module.
- Avoid hidden ordering assumptions and duplicated sources of truth.
- Do not swallow new errors with unwrap() unless the invariant is explicit
  and local.
- Do not add dependencies without a concrete requirement.
- Use workspace-wide libraries whenever possible: declare shared crates once
  under `[workspace.dependencies]` and reference them with
  `{ workspace = true }`, never a separate version or feature set. Builds then
  share compiled artifacts in `target/`. This includes throwaway demos for
  checking a feature (for example a temporary example under
  `crates/delta-slayers-ui/examples/` that renders a widget and saves a
  screenshot): build them inside this workspace against the workspace Bevy so
  they reuse the existing build instead of compiling a fresh dependency tree.
  Delete such demos when done.
- Keep comments factual and useful.
- Update DESIGN.md when architecture or conventions change, and the matching
  `docs/design/` file when a feature's design changes.

## Verification

Run:

    cargo fmt --check
    cargo check
    cargo test

Report commands that could not be run and distinguish verified results from
reasoned expectations.

After implementing a feature the user can see or play, start the game
(`cargo run`, in the background so the session stays responsive) once the
checks above pass, and tell the user it is running and what to try, so they
can test the feature themselves. Say how to reach it, for example which key
opens the screen or where in the town to walk. Do not report a feature as
working in-game based only on tests or screenshot demos.
