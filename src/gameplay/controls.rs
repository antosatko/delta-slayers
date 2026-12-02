//! Rebindable controls. Gameplay and UI read input through `ActionInput`
//! instead of naming keys, so the keybinds menu can change them.
//!
//! Each `InputAction` has a primary and a secondary binding, either a key or
//! a mouse button. Two inputs stay fixed and are not listed here: Escape (open
//! the game menu, close windows, cancel a rebind) and the left mouse button
//! (UI and click-to-move). Bindings are saved to `keybinds.txt` whenever they
//! change and loaded at startup.
//!
//! While a text field has keyboard focus, key bindings are ignored so typing
//! does not trigger actions; mouse bindings still work.

use crate::app::storage::{DataFile, Storage};
use bevy::{ecs::system::SystemParam, input_focus::InputFocus, prelude::*, text::EditableText};

/// A player action that can be bound to keys or mouse buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputAction {
    MoveForward,
    MoveBackward,
    MoveLeft,
    MoveRight,
    Sprint,
    Interact,
    /// Closes the topmost window; with none open, opens the inventory.
    Back,
    /// Opens or closes the inventory, also over other windows.
    Inventory,
    /// Opens or closes the fast travel window.
    FastTravel,
    Glossary,
    Pause,
    SaveAndQuit,
    CameraPan,
    /// Held to move or trade ten items at once.
    BulkTen,
    /// Held to move or trade a hundred items at once.
    BulkHundred,
}

/// Where an action is used. An input drives at most one action in each
/// context, so an interface modifier can share a key with a world action:
/// Shift sprints in the world and moves ten items in the inventory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionContext {
    World,
    Interface,
}

impl InputAction {
    /// Every action, in the order the keybinds menu lists them.
    pub const ALL: [Self; 15] = [
        Self::MoveForward,
        Self::MoveBackward,
        Self::MoveLeft,
        Self::MoveRight,
        Self::Sprint,
        Self::Interact,
        Self::Back,
        Self::Inventory,
        Self::FastTravel,
        Self::Glossary,
        Self::Pause,
        Self::SaveAndQuit,
        Self::CameraPan,
        Self::BulkTen,
        Self::BulkHundred,
    ];

    pub const fn context(self) -> ActionContext {
        match self {
            Self::BulkTen | Self::BulkHundred => ActionContext::Interface,
            _ => ActionContext::World,
        }
    }

    /// Stable id, used in `keybinds.txt` and for the `{key-<id>}` strings
    /// argument naming the action's key.
    pub const fn save_key(self) -> &'static str {
        match self {
            Self::MoveForward => "move-forward",
            Self::MoveBackward => "move-backward",
            Self::MoveLeft => "move-left",
            Self::MoveRight => "move-right",
            Self::Sprint => "sprint",
            Self::Interact => "interact",
            Self::Back => "back",
            Self::Inventory => "inventory",
            Self::FastTravel => "fast-travel",
            Self::Glossary => "glossary",
            Self::Pause => "pause",
            Self::SaveAndQuit => "save-and-quit",
            Self::CameraPan => "camera-pan",
            Self::BulkTen => "bulk-ten",
            Self::BulkHundred => "bulk-hundred",
        }
    }

    const fn index(self) -> usize {
        self as usize
    }

    /// Actions the game cannot be played without. The keybinds menu warns
    /// while one of them has no binding.
    pub const fn is_essential(self) -> bool {
        matches!(
            self,
            Self::MoveForward
                | Self::MoveBackward
                | Self::MoveLeft
                | Self::MoveRight
                | Self::Interact
                | Self::Back
                | Self::Inventory
        )
    }

    const fn defaults(self) -> [Option<Binding>; 2] {
        use Binding::{Key, Mouse};
        match self {
            Self::MoveForward => [Some(Key(KeyCode::KeyW)), Some(Key(KeyCode::ArrowUp))],
            Self::MoveBackward => [Some(Key(KeyCode::KeyS)), Some(Key(KeyCode::ArrowDown))],
            Self::MoveLeft => [Some(Key(KeyCode::KeyA)), Some(Key(KeyCode::ArrowLeft))],
            Self::MoveRight => [Some(Key(KeyCode::KeyD)), Some(Key(KeyCode::ArrowRight))],
            Self::Sprint => [
                Some(Key(KeyCode::ShiftLeft)),
                Some(Key(KeyCode::ShiftRight)),
            ],
            Self::Interact => [Some(Key(KeyCode::KeyE)), None],
            Self::Back => [Some(Mouse(MouseButton::Right)), None],
            Self::Inventory => [Some(Key(KeyCode::KeyI)), None],
            Self::FastTravel => [Some(Key(KeyCode::KeyT)), None],
            Self::Glossary => [Some(Key(KeyCode::KeyG)), None],
            Self::Pause => [Some(Key(KeyCode::KeyP)), None],
            // Unbound by default so it cannot be triggered by accident.
            Self::SaveAndQuit => [None, None],
            Self::CameraPan => [Some(Mouse(MouseButton::Middle)), None],
            Self::BulkTen => [
                Some(Key(KeyCode::ShiftLeft)),
                Some(Key(KeyCode::ShiftRight)),
            ],
            Self::BulkHundred => [
                Some(Key(KeyCode::ControlLeft)),
                Some(Key(KeyCode::ControlRight)),
            ],
        }
    }
}

/// One input that can trigger an action.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Binding {
    Key(KeyCode),
    Mouse(MouseButton),
}

impl Binding {
    /// Whether this input can be bound. Escape and the left mouse button are
    /// reserved, and only keys with a name in `KEY_NAMES` are offered.
    pub fn is_bindable(self) -> bool {
        match self {
            Self::Key(key) => key != KeyCode::Escape && key_name(key).is_some(),
            Self::Mouse(button) => button != MouseButton::Left && mouse_name(button).is_some(),
        }
    }

    /// Short player-facing name, such as "W", "Left Shift", or "Right mouse".
    pub fn label(self) -> &'static str {
        match self {
            Self::Key(key) => key_name(key).map_or("Unknown key", |(_, label)| label),
            Self::Mouse(button) => mouse_name(button).map_or("Mouse button", |(_, label)| label),
        }
    }

    /// The input's kind (`key` or `mouse`) and stable id (`space`, `right`),
    /// as in the keybinds file. The UI names inputs by it.
    pub fn id(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::Key(key) => key_name(key).map(|(id, _)| ("key", id)),
            Self::Mouse(button) => mouse_name(button).map(|(id, _)| ("mouse", id)),
        }
    }

    fn save_value(self) -> Option<String> {
        match self {
            Self::Key(key) => key_name(key).map(|(id, _)| format!("key:{id}")),
            Self::Mouse(button) => mouse_name(button).map(|(id, _)| format!("mouse:{id}")),
        }
    }

    fn parse(value: &str) -> Option<Self> {
        let (kind, id) = value.split_once(':')?;
        match kind {
            "key" => KEY_NAMES
                .iter()
                .find(|(_, name, _)| *name == id)
                .map(|(key, _, _)| Self::Key(*key)),
            "mouse" => MOUSE_NAMES
                .iter()
                .find(|(_, name, _)| *name == id)
                .map(|(button, _, _)| Self::Mouse(*button)),
            _ => None,
        }
        .filter(|binding| binding.is_bindable())
    }
}

/// Bindable keys: key, save-file name, and display label.
const KEY_NAMES: &[(KeyCode, &str, &str)] = &[
    (KeyCode::KeyA, "a", "A"),
    (KeyCode::KeyB, "b", "B"),
    (KeyCode::KeyC, "c", "C"),
    (KeyCode::KeyD, "d", "D"),
    (KeyCode::KeyE, "e", "E"),
    (KeyCode::KeyF, "f", "F"),
    (KeyCode::KeyG, "g", "G"),
    (KeyCode::KeyH, "h", "H"),
    (KeyCode::KeyI, "i", "I"),
    (KeyCode::KeyJ, "j", "J"),
    (KeyCode::KeyK, "k", "K"),
    (KeyCode::KeyL, "l", "L"),
    (KeyCode::KeyM, "m", "M"),
    (KeyCode::KeyN, "n", "N"),
    (KeyCode::KeyO, "o", "O"),
    (KeyCode::KeyP, "p", "P"),
    (KeyCode::KeyQ, "q", "Q"),
    (KeyCode::KeyR, "r", "R"),
    (KeyCode::KeyS, "s", "S"),
    (KeyCode::KeyT, "t", "T"),
    (KeyCode::KeyU, "u", "U"),
    (KeyCode::KeyV, "v", "V"),
    (KeyCode::KeyW, "w", "W"),
    (KeyCode::KeyX, "x", "X"),
    (KeyCode::KeyY, "y", "Y"),
    (KeyCode::KeyZ, "z", "Z"),
    (KeyCode::Digit0, "0", "0"),
    (KeyCode::Digit1, "1", "1"),
    (KeyCode::Digit2, "2", "2"),
    (KeyCode::Digit3, "3", "3"),
    (KeyCode::Digit4, "4", "4"),
    (KeyCode::Digit5, "5", "5"),
    (KeyCode::Digit6, "6", "6"),
    (KeyCode::Digit7, "7", "7"),
    (KeyCode::Digit8, "8", "8"),
    (KeyCode::Digit9, "9", "9"),
    (KeyCode::F1, "f1", "F1"),
    (KeyCode::F2, "f2", "F2"),
    (KeyCode::F3, "f3", "F3"),
    (KeyCode::F4, "f4", "F4"),
    (KeyCode::F5, "f5", "F5"),
    (KeyCode::F6, "f6", "F6"),
    (KeyCode::F7, "f7", "F7"),
    (KeyCode::F8, "f8", "F8"),
    (KeyCode::F9, "f9", "F9"),
    (KeyCode::F10, "f10", "F10"),
    (KeyCode::F11, "f11", "F11"),
    (KeyCode::F12, "f12", "F12"),
    (KeyCode::ArrowUp, "up", "Up"),
    (KeyCode::ArrowDown, "down", "Down"),
    (KeyCode::ArrowLeft, "left", "Left"),
    (KeyCode::ArrowRight, "right", "Right"),
    (KeyCode::Space, "space", "Space"),
    (KeyCode::Enter, "enter", "Enter"),
    (KeyCode::Tab, "tab", "Tab"),
    (KeyCode::Backspace, "backspace", "Backspace"),
    (KeyCode::Delete, "delete", "Delete"),
    (KeyCode::Insert, "insert", "Insert"),
    (KeyCode::Home, "home", "Home"),
    (KeyCode::End, "end", "End"),
    (KeyCode::PageUp, "page-up", "Page Up"),
    (KeyCode::PageDown, "page-down", "Page Down"),
    (KeyCode::ShiftLeft, "shift-left", "Left Shift"),
    (KeyCode::ShiftRight, "shift-right", "Right Shift"),
    (KeyCode::ControlLeft, "control-left", "Left Ctrl"),
    (KeyCode::ControlRight, "control-right", "Right Ctrl"),
    (KeyCode::AltLeft, "alt-left", "Left Alt"),
    (KeyCode::AltRight, "alt-right", "Right Alt"),
    (KeyCode::CapsLock, "caps-lock", "Caps Lock"),
    (KeyCode::Backquote, "backquote", "`"),
    (KeyCode::Minus, "minus", "-"),
    (KeyCode::Equal, "equal", "="),
    (KeyCode::BracketLeft, "bracket-left", "["),
    (KeyCode::BracketRight, "bracket-right", "]"),
    (KeyCode::Backslash, "backslash", "\\"),
    (KeyCode::Semicolon, "semicolon", ";"),
    (KeyCode::Quote, "quote", "'"),
    (KeyCode::Comma, "comma", ","),
    (KeyCode::Period, "period", "."),
    (KeyCode::Slash, "slash", "/"),
    (KeyCode::Numpad0, "numpad-0", "Numpad 0"),
    (KeyCode::Numpad1, "numpad-1", "Numpad 1"),
    (KeyCode::Numpad2, "numpad-2", "Numpad 2"),
    (KeyCode::Numpad3, "numpad-3", "Numpad 3"),
    (KeyCode::Numpad4, "numpad-4", "Numpad 4"),
    (KeyCode::Numpad5, "numpad-5", "Numpad 5"),
    (KeyCode::Numpad6, "numpad-6", "Numpad 6"),
    (KeyCode::Numpad7, "numpad-7", "Numpad 7"),
    (KeyCode::Numpad8, "numpad-8", "Numpad 8"),
    (KeyCode::Numpad9, "numpad-9", "Numpad 9"),
];

const MOUSE_NAMES: &[(MouseButton, &str, &str)] = &[
    (MouseButton::Right, "right", "Right mouse"),
    (MouseButton::Middle, "middle", "Middle mouse"),
    (MouseButton::Back, "back", "Mouse back"),
    (MouseButton::Forward, "forward", "Mouse forward"),
];

fn key_name(key: KeyCode) -> Option<(&'static str, &'static str)> {
    KEY_NAMES
        .iter()
        .find(|(candidate, _, _)| *candidate == key)
        .map(|(_, id, label)| (*id, *label))
}

fn mouse_name(button: MouseButton) -> Option<(&'static str, &'static str)> {
    MOUSE_NAMES
        .iter()
        .find(|(candidate, _, _)| *candidate == button)
        .map(|(_, id, label)| (*id, *label))
}

/// Where an assigned input was bound before, and what that place got in
/// exchange (`Keybinds::assign`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swap {
    pub action: InputAction,
    pub slot: usize,
    /// The input the assigned slot held before, now bound here; `None` leaves
    /// this slot empty.
    pub replacement: Option<Binding>,
}

/// Version written to `keybinds.txt`. Version 1 had one `inventory` action
/// on right mouse and I that both opened the inventory and closed windows;
/// version 2 split it into Back and Inventory.
const KEYBINDS_VERSION: u32 = 2;

/// Current bindings: a primary and secondary slot per action.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct Keybinds {
    slots: [[Option<Binding>; 2]; InputAction::ALL.len()],
}

impl Default for Keybinds {
    fn default() -> Self {
        Self {
            slots: InputAction::ALL.map(InputAction::defaults),
        }
    }
}

impl Keybinds {
    pub fn bindings(&self, action: InputAction) -> [Option<Binding>; 2] {
        self.slots[action.index()]
    }

    /// The action of `context` and the slot `binding` is assigned to, if any.
    pub fn owner(&self, binding: Binding, context: ActionContext) -> Option<(InputAction, usize)> {
        InputAction::ALL
            .into_iter()
            .filter(|action| action.context() == context)
            .find_map(|action| {
                self.bindings(action)
                    .iter()
                    .position(|slot| *slot == Some(binding))
                    .map(|slot| (action, slot))
            })
    }

    /// Assigns `binding` to `action`'s `slot`. An input drives one action per
    /// context (`ActionContext`), so where it was bound in that context gets
    /// the input `slot` held before in exchange (or nothing, if the slot was
    /// empty). The swap is returned so the UI can say what moved. Unbindable
    /// inputs are ignored.
    pub fn assign(&mut self, action: InputAction, slot: usize, binding: Binding) -> Option<Swap> {
        if slot > 1 || !binding.is_bindable() {
            return None;
        }
        let previous = self
            .owner(binding, action.context())
            .filter(|owner| *owner != (action, slot));
        let replaced = self.slots[action.index()][slot];
        if let Some((other, other_slot)) = previous {
            self.slots[other.index()][other_slot] = replaced;
        }
        self.slots[action.index()][slot] = Some(binding);
        previous.map(|(other, other_slot)| Swap {
            action: other,
            slot: other_slot,
            replacement: replaced,
        })
    }

    /// Essential actions (`InputAction::is_essential`) with no binding.
    pub fn unbound_essentials(&self) -> Vec<InputAction> {
        InputAction::ALL
            .into_iter()
            .filter(|action| action.is_essential())
            .filter(|action| self.bindings(*action).iter().all(Option::is_none))
            .collect()
    }

    /// Whether any binding of `action` is held in the given input state.
    #[cfg(test)]
    pub fn pressed_in(
        &self,
        action: InputAction,
        keys: &ButtonInput<KeyCode>,
        mouse: &ButtonInput<MouseButton>,
    ) -> bool {
        self.bindings(action)
            .into_iter()
            .flatten()
            .any(|binding| match binding {
                Binding::Key(key) => keys.pressed(key),
                Binding::Mouse(button) => mouse.pressed(button),
            })
    }

    pub fn clear(&mut self, action: InputAction, slot: usize) {
        if slot <= 1 {
            self.slots[action.index()][slot] = None;
        }
    }

    /// Text form saved to `keybinds.txt`: one `action=binding,binding` line
    /// per action, with an empty value for an unbound slot.
    fn to_text(&self) -> String {
        let mut text = format!("version={KEYBINDS_VERSION}\n");
        for action in InputAction::ALL {
            let values: Vec<String> = self
                .bindings(action)
                .iter()
                .map(|slot| slot.and_then(Binding::save_value).unwrap_or_default())
                .collect();
            text.push_str(&format!("{}={}\n", action.save_key(), values.join(",")));
        }
        text
    }

    /// Reads saved bindings. Actions missing from the file keep their
    /// defaults, so new actions appear bound after an update, except for
    /// default inputs the file already gives another action in the same
    /// context, which stay with that action.
    ///
    /// In version 1 files (a file without a version line is version 1) the
    /// `inventory` line is the old combined action. Left at its defaults it
    /// is ignored, so Back and Inventory get their new defaults; changed, it
    /// becomes Back, which behaves as the old action did.
    fn from_text(text: &str) -> Self {
        let mut keybinds = Self::default();
        let mut loaded = [false; InputAction::ALL.len()];
        let version = text
            .lines()
            .find_map(|line| line.trim().strip_prefix("version="))
            .and_then(|value| value.trim().parse::<u32>().ok())
            .unwrap_or(1);
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let Some(mut action) = InputAction::ALL
                .into_iter()
                .find(|action| action.save_key() == key.trim())
            else {
                continue;
            };
            let mut slots = [None, None];
            for (slot, part) in value.split(',').take(2).enumerate() {
                slots[slot] = Binding::parse(part.trim());
            }
            if version < 2 && action == InputAction::Inventory {
                const OLD_DEFAULT: [Option<Binding>; 2] = [
                    Some(Binding::Mouse(MouseButton::Right)),
                    Some(Binding::Key(KeyCode::KeyI)),
                ];
                if slots == OLD_DEFAULT {
                    continue;
                }
                action = InputAction::Back;
            }
            keybinds.slots[action.index()] = slots;
            loaded[action.index()] = true;
        }
        for action in InputAction::ALL {
            if loaded[action.index()] {
                continue;
            }
            for slot in 0..2 {
                let Some(binding) = keybinds.slots[action.index()][slot] else {
                    continue;
                };
                let taken = InputAction::ALL.into_iter().any(|other| {
                    loaded[other.index()]
                        && other.context() == action.context()
                        && keybinds.bindings(other).contains(&Some(binding))
                });
                if taken {
                    keybinds.slots[action.index()][slot] = None;
                }
            }
        }
        keybinds
    }
}

/// Reads input by action. Use this instead of `ButtonInput` for anything the
/// player can rebind. Key bindings read as released while a text field has
/// focus.
#[derive(SystemParam)]
pub struct ActionInput<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    keybinds: Res<'w, Keybinds>,
    focus: Option<Res<'w, InputFocus>>,
    text_fields: Query<'w, 's, (), With<EditableText>>,
}

impl ActionInput<'_, '_> {
    /// A text field has keyboard focus, so keys are being typed.
    pub fn typing(&self) -> bool {
        self.focus
            .as_ref()
            .and_then(|focus| focus.get())
            .is_some_and(|entity| self.text_fields.contains(entity))
    }

    pub fn pressed(&self, action: InputAction) -> bool {
        self.any(action, |keys, mouse, binding| match binding {
            Binding::Key(key) => keys.pressed(key),
            Binding::Mouse(button) => mouse.pressed(button),
        })
    }

    pub fn just_pressed(&self, action: InputAction) -> bool {
        self.any(action, |keys, mouse, binding| match binding {
            Binding::Key(key) => keys.just_pressed(key),
            Binding::Mouse(button) => mouse.just_pressed(button),
        })
    }

    pub fn just_released(&self, action: InputAction) -> bool {
        self.any(action, |keys, mouse, binding| match binding {
            Binding::Key(key) => keys.just_released(key),
            Binding::Mouse(button) => mouse.just_released(button),
        })
    }

    fn any(
        &self,
        action: InputAction,
        test: impl Fn(&ButtonInput<KeyCode>, &ButtonInput<MouseButton>, Binding) -> bool,
    ) -> bool {
        let typing = self.typing();
        self.keybinds
            .bindings(action)
            .into_iter()
            .flatten()
            .filter(|binding| !(typing && matches!(binding, Binding::Key(_))))
            .any(|binding| test(&self.keys, &self.mouse, binding))
    }
}

/// Loads saved bindings at startup; a missing or unreadable file keeps the
/// defaults.
pub(crate) fn load_keybinds(mut keybinds: ResMut<Keybinds>, storage: Res<Storage>) {
    match storage.read(DataFile::Keybinds) {
        Ok(Some(text)) => *keybinds = Keybinds::from_text(&text),
        Ok(None) => {}
        Err(error) => warn!(
            "Could not read {}: {error}",
            storage.path(DataFile::Keybinds).display()
        ),
    }
}

/// Saves bindings whenever they change after startup.
pub(crate) fn save_keybinds(keybinds: Res<Keybinds>, storage: Res<Storage>) {
    if !keybinds.is_changed() || keybinds.is_added() {
        return;
    }
    if let Err(error) = storage.write(DataFile::Keybinds, &keybinds.to_text()) {
        warn!(
            "Could not save {}: {error}",
            storage.path(DataFile::Keybinds).display()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interface_modifiers_share_keys_with_world_actions() {
        let mut keybinds = Keybinds::default();
        let shift = Binding::Key(KeyCode::ShiftLeft);
        assert_eq!(
            keybinds.owner(shift, ActionContext::World),
            Some((InputAction::Sprint, 0))
        );
        assert_eq!(
            keybinds.owner(shift, ActionContext::Interface),
            Some((InputAction::BulkTen, 0))
        );

        // Moving Shift to another world action leaves the modifier alone.
        keybinds.assign(InputAction::Interact, 1, shift);
        assert_eq!(keybinds.bindings(InputAction::Sprint)[0], None);
        assert_eq!(keybinds.bindings(InputAction::BulkTen)[0], Some(shift));
    }

    #[test]
    fn defaults_cover_every_action_without_duplicates() {
        let keybinds = Keybinds::default();
        let mut seen = Vec::new();
        for action in InputAction::ALL {
            let context = action.context();
            let bindings: Vec<Binding> = keybinds.bindings(action).into_iter().flatten().collect();
            // Save and quit is deliberately unbound until the player binds it.
            assert_eq!(
                bindings.is_empty(),
                action == InputAction::SaveAndQuit,
                "{action:?} default"
            );
            for binding in bindings {
                assert!(binding.is_bindable(), "{binding:?} is not bindable");
                assert!(
                    !seen.contains(&(context, binding)),
                    "{binding:?} is bound twice in {context:?}"
                );
                seen.push((context, binding));
            }
        }
    }

    #[test]
    fn assigning_a_used_input_to_an_empty_slot_moves_it() {
        let mut keybinds = Keybinds::default();

        let swap = keybinds.assign(InputAction::Pause, 1, Binding::Key(KeyCode::KeyE));

        assert_eq!(
            swap,
            Some(Swap {
                action: InputAction::Interact,
                slot: 0,
                replacement: None,
            })
        );
        assert_eq!(keybinds.bindings(InputAction::Interact)[0], None);
        assert_eq!(
            keybinds.bindings(InputAction::Pause),
            [
                Some(Binding::Key(KeyCode::KeyP)),
                Some(Binding::Key(KeyCode::KeyE))
            ]
        );
        assert_eq!(keybinds.unbound_essentials(), [InputAction::Interact]);
    }

    #[test]
    fn assigning_a_used_input_to_a_taken_slot_swaps_the_two() {
        let mut keybinds = Keybinds::default();
        let (e, p) = (Binding::Key(KeyCode::KeyE), Binding::Key(KeyCode::KeyP));

        let swap = keybinds.assign(InputAction::Pause, 0, e);

        assert_eq!(
            swap,
            Some(Swap {
                action: InputAction::Interact,
                slot: 0,
                replacement: Some(p),
            })
        );
        assert_eq!(keybinds.bindings(InputAction::Interact)[0], Some(p));
        assert_eq!(keybinds.bindings(InputAction::Pause)[0], Some(e));
        assert!(keybinds.unbound_essentials().is_empty());
    }

    #[test]
    fn unchanged_version_one_inventory_takes_the_new_defaults() {
        let old = "version=1\ninteract=key:e,\ninventory=mouse:right,key:i\n";

        assert_eq!(Keybinds::from_text(old), Keybinds::default());
    }

    #[test]
    fn changed_version_one_inventory_becomes_back() {
        let keybinds = Keybinds::from_text("inventory=mouse:right,key:tab\n");

        assert_eq!(
            keybinds.bindings(InputAction::Back),
            [
                Some(Binding::Mouse(MouseButton::Right)),
                Some(Binding::Key(KeyCode::Tab))
            ]
        );
        assert_eq!(
            keybinds.bindings(InputAction::Inventory),
            [Some(Binding::Key(KeyCode::KeyI)), None]
        );
    }

    #[test]
    fn new_defaults_yield_to_inputs_the_file_already_uses() {
        let keybinds = Keybinds::from_text("version=2\nglossary=key:t,\n");

        assert_eq!(
            keybinds.bindings(InputAction::Glossary)[0],
            Some(Binding::Key(KeyCode::KeyT))
        );
        assert_eq!(keybinds.bindings(InputAction::FastTravel), [None, None]);
    }

    #[test]
    fn reserved_inputs_cannot_be_bound() {
        let mut keybinds = Keybinds::default();
        let before = keybinds.clone();

        keybinds.assign(InputAction::Pause, 0, Binding::Key(KeyCode::Escape));
        keybinds.assign(InputAction::Pause, 0, Binding::Mouse(MouseButton::Left));

        assert_eq!(keybinds, before);
    }

    #[test]
    fn bindings_round_trip_through_the_save_text() {
        let mut keybinds = Keybinds::default();
        keybinds.assign(InputAction::Interact, 1, Binding::Mouse(MouseButton::Back));
        keybinds.clear(InputAction::Pause, 0);
        keybinds.assign(InputAction::Sprint, 0, Binding::Key(KeyCode::Numpad5));

        assert_eq!(Keybinds::from_text(&keybinds.to_text()), keybinds);
    }

    #[test]
    fn missing_or_unknown_entries_keep_defaults() {
        let keybinds = Keybinds::from_text("version=1\ninteract=key:nonsense,\nunknown=key:w\n");

        assert_eq!(keybinds.bindings(InputAction::Interact), [None, None]);
        assert_eq!(
            keybinds.bindings(InputAction::Pause),
            Keybinds::default().bindings(InputAction::Pause)
        );
    }
}
