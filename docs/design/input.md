# Controls, keybinds, and UI input

Part of [DESIGN.md](../../DESIGN.md).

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
name keys with `{key-<action>}` arguments (see [strings.md](strings.md)).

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
