# UI overlays, windows, layout, and widget library

Part of [DESIGN.md](../../DESIGN.md).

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
