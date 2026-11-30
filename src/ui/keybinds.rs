//! Keybinds menu state: which binding slot is waiting for input, the labels
//! shown on each slot, and the capture of the next key or mouse button.
//!
//! Activating a slot starts a capture and focuses that slot's button. The
//! next key press reaches the button as focused input, which the capture
//! observer takes before anything else sees it: Escape cancels, Delete clears
//! the slot, any other bindable key is assigned. Mouse buttons (except left)
//! are captured by `capture_mouse_binding`. Left clicks are ignored, so the
//! click that started the capture can never end it; clicking another slot
//! moves the capture, and closing the menu cancels it. Keyboard navigation is
//! off during a capture so the key goes to the binding.

use bevy::{
    input::{ButtonState, keyboard::KeyboardInput},
    input_focus::{FocusCause, FocusedInput, InputFocus},
    picking::{events::PointerPress, pointer::PointerButton},
    prelude::*,
    ui_widgets::Activate,
};
use delta_slayers_ui::CarbonNavigation;

use crate::gameplay::controls::{Binding, InputAction, Keybinds};

const CAPTURE_LABEL: &str = "Press a key...";
const IDLE_STATUS: &str = "Select a binding to change it.";

/// A binding slot waiting for input. The capture is `armed` only once every
/// key and mouse button has been released after it started, so the click or
/// Enter that started it (including its release) can never be captured,
/// whichever frames the press, release, and activation land in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Capture {
    pub(super) action: InputAction,
    pub(super) slot: usize,
    armed: bool,
}

#[derive(Resource, Debug, Default)]
pub(super) struct KeybindCapture(pub(super) Option<Capture>);

/// The pointer button of the last press on a slot button. Bevy's buttons
/// activate on any mouse button, but only a left click (or the keyboard)
/// starts a capture; otherwise binding a right click would restart it.
#[derive(Resource, Debug, Default)]
pub(super) struct SlotPressButton(Option<PointerButton>);

/// Remembers which pointer button pressed a slot button.
pub(super) fn record_slot_press(press: On<PointerPress>, mut last: ResMut<SlotPressButton>) {
    last.0 = Some(press.button);
}

/// Display-only labels for the keybinds menu.
#[derive(Resource, Debug, Default)]
pub(super) struct KeybindsViewModel {
    labels: Vec<[String; 2]>,
    status: String,
}

impl KeybindsViewModel {
    fn update(&mut self, keybinds: &Keybinds, capture: Option<Capture>, status: &KeybindStatus) {
        self.labels = InputAction::ALL
            .iter()
            .map(|action| {
                let bindings = keybinds.bindings(*action);
                [0, 1].map(|slot| {
                    if capture
                        .is_some_and(|capture| (capture.action, capture.slot) == (*action, slot))
                    {
                        CAPTURE_LABEL.to_owned()
                    } else {
                        bindings[slot]
                            .map_or_else(|| "-".to_owned(), |binding| binding.label().to_owned())
                    }
                })
            })
            .collect();
        self.status = match (capture, &status.0) {
            (Some(capture), _) => format!(
                "Press a key or mouse button for {}. Delete clears it, Escape cancels.",
                capture.action.label()
            ),
            (None, Some(message)) => message.clone(),
            (None, None) => IDLE_STATUS.to_owned(),
        };
    }

    fn label(&self, action: InputAction, slot: usize) -> &str {
        InputAction::ALL
            .iter()
            .position(|candidate| *candidate == action)
            .and_then(|index| self.labels.get(index))
            .map_or("", |labels| labels[slot.min(1)].as_str())
    }
}

/// The outcome of the last change, such as which action lost a key.
#[derive(Resource, Debug, Default)]
pub(super) struct KeybindStatus(Option<String>);

/// A binding slot button; activating it starts a capture.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct KeybindSlot {
    pub(super) action: InputAction,
    pub(super) slot: usize,
}

impl Default for KeybindSlot {
    fn default() -> Self {
        Self {
            action: InputAction::MoveForward,
            slot: 0,
        }
    }
}

/// The text on a binding slot button.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(super) struct KeybindSlotLabel(pub(super) KeybindSlot);

#[derive(Component, Clone, Copy, Debug, Default)]
pub(super) struct KeybindsStatusText;

/// Starts capturing for the activated slot and keeps focus on it.
pub(super) fn start_capture(
    activate: On<Activate>,
    slots: Query<&KeybindSlot>,
    mut capture: ResMut<KeybindCapture>,
    mut status: ResMut<KeybindStatus>,
    mut focus: ResMut<InputFocus>,
    mut navigation: ResMut<CarbonNavigation>,
    mut last_press: ResMut<SlotPressButton>,
) {
    if last_press
        .0
        .take()
        .is_some_and(|button| button != PointerButton::Primary)
    {
        return;
    }
    let Ok(slot) = slots.get(activate.entity) else {
        return;
    };
    capture.0 = Some(Capture {
        action: slot.action,
        slot: slot.slot,
        armed: false,
    });
    status.0 = None;
    focus.set(activate.entity, FocusCause::Navigated);
    navigation.enabled = false;
}

/// Takes the next key pressed while this slot's button is capturing.
pub(super) fn capture_key_binding(
    mut event: On<FocusedInput<KeyboardInput>>,
    slots: Query<&KeybindSlot>,
    mut capture: ResMut<KeybindCapture>,
    mut keybinds: ResMut<Keybinds>,
    mut status: ResMut<KeybindStatus>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut navigation: ResMut<CarbonNavigation>,
    mut last_press: ResMut<SlotPressButton>,
) {
    // A key press may activate the slot next; it is not a pointer press.
    last_press.0 = None;
    let Some(active) = capture.0.filter(|capture| capture.armed) else {
        return;
    };
    let Ok(slot) = slots.get(event.focused_entity) else {
        return;
    };
    if (slot.action, slot.slot) != (active.action, active.slot) {
        return;
    }
    // The capture owns this key: no tab or arrow navigation, and gameplay and
    // window input do not see it this frame.
    event.propagate(false);
    let input = event.input.clone();
    if input.state != ButtonState::Pressed || input.repeat {
        return;
    }
    keys.clear_just_pressed(input.key_code);

    status.0 = match input.key_code {
        KeyCode::Escape => None,
        KeyCode::Delete => {
            keybinds.clear(active.action, active.slot);
            Some(format!("Cleared a binding for {}.", active.action.label()))
        }
        key => Some(assign(&mut keybinds, active, Binding::Key(key))),
    };
    capture.0 = None;
    navigation.enabled = true;
}

/// Arms the capture once all input is released, then captures a mouse button
/// (other than left) for the active slot.
pub(super) fn capture_mouse_binding(
    mut capture: ResMut<KeybindCapture>,
    keys: Res<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut keybinds: ResMut<Keybinds>,
    mut status: ResMut<KeybindStatus>,
    mut navigation: ResMut<CarbonNavigation>,
) {
    let Some(active) = capture.0 else {
        return;
    };
    if !active.armed {
        // Listen only once the input that started the capture is fully released.
        let all_released =
            mouse.get_pressed().next().is_none() && keys.get_pressed().next().is_none();
        if all_released && let Some(capture) = capture.0.as_mut() {
            capture.armed = true;
        }
        return;
    }
    // The left button drives the interface and cannot be bound, so it never
    // ends a capture: clicking another slot moves the capture there instead.
    let Some(button) = mouse
        .get_just_pressed()
        .copied()
        .find(|button| *button != MouseButton::Left)
    else {
        return;
    };
    mouse.clear_just_pressed(button);
    status.0 = Some(assign(&mut keybinds, active, Binding::Mouse(button)));
    capture.0 = None;
    navigation.enabled = true;
}

/// Cancels a capture when the keybinds menu closes.
pub(super) fn cancel_capture(
    mut capture: ResMut<KeybindCapture>,
    mut navigation: ResMut<CarbonNavigation>,
) {
    if capture.0.take().is_some() {
        navigation.enabled = true;
    }
}

fn assign(keybinds: &mut Keybinds, active: Capture, binding: Binding) -> String {
    if !binding.is_bindable() {
        return format!("{} cannot be bound.", binding.label());
    }
    match keybinds.assign(active.action, active.slot, binding) {
        Some((previous, _)) => format!(
            "{} now does {} (moved from {}).",
            binding.label(),
            active.action.label(),
            previous.label()
        ),
        None => format!("{} now does {}.", binding.label(), active.action.label()),
    }
}

/// Resets every binding to its default.
pub(super) fn reset_keybinds(
    _activate: On<Activate>,
    mut keybinds: ResMut<Keybinds>,
    mut status: ResMut<KeybindStatus>,
) {
    *keybinds = Keybinds::default();
    status.0 = Some("All bindings restored to their defaults.".to_owned());
}

/// Shows each action's first binding wherever the UI names its key.
pub(super) fn sync_action_key_texts(
    keybinds: Res<Keybinds>,
    mut texts: Query<(&super::components::ActionKeyText, &mut Text)>,
    added: Query<(), Added<super::components::ActionKeyText>>,
) {
    if !keybinds.is_changed() && added.is_empty() {
        return;
    }
    for (key, mut text) in &mut texts {
        let label = keybinds
            .bindings(key.0)
            .into_iter()
            .flatten()
            .next()
            .map_or("Unbound", Binding::label);
        if text.0 != label {
            text.0 = label.to_owned();
        }
    }
}

type SlotLabelFilter = Without<KeybindsStatusText>;

/// Projects bindings and capture state onto the slot buttons and status line.
pub(super) fn sync_keybinds_view_model(
    keybinds: Res<Keybinds>,
    capture: Res<KeybindCapture>,
    status: Res<KeybindStatus>,
    mut view_model: ResMut<KeybindsViewModel>,
    mut labels: Query<(&KeybindSlotLabel, &mut Text), SlotLabelFilter>,
    mut status_lines: Query<&mut Text, With<KeybindsStatusText>>,
    added: Query<(), Or<(Added<KeybindSlotLabel>, Added<KeybindsStatusText>)>>,
) {
    if !keybinds.is_changed() && !capture.is_changed() && !status.is_changed() && added.is_empty() {
        return;
    }
    view_model.update(&keybinds, capture.0, &status);
    for (label, mut text) in &mut labels {
        let value = view_model.label(label.0.action, label.0.slot);
        if text.0 != value {
            text.0 = value.to_owned();
        }
    }
    for mut text in &mut status_lines {
        if text.0 != view_model.status {
            text.0.clone_from(&view_model.status);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::System;

    use super::*;

    #[test]
    fn labels_show_bindings_and_the_slot_being_captured() {
        let keybinds = Keybinds::default();
        let mut view_model = KeybindsViewModel::default();
        let capture = Capture {
            action: InputAction::Interact,
            slot: 1,
            armed: true,
        };

        view_model.update(&keybinds, Some(capture), &KeybindStatus::default());

        assert_eq!(view_model.label(InputAction::MoveForward, 0), "W");
        assert_eq!(view_model.label(InputAction::MoveForward, 1), "Up");
        assert_eq!(view_model.label(InputAction::Interact, 1), CAPTURE_LABEL);
        assert_eq!(view_model.label(InputAction::Pause, 1), "-");
        assert!(view_model.status.contains("Interact"));
    }

    #[test]
    fn assigning_reports_where_a_key_moved_from() {
        let mut keybinds = Keybinds::default();
        let capture = Capture {
            action: InputAction::Pause,
            slot: 1,
            armed: true,
        };

        let message = assign(&mut keybinds, capture, Binding::Key(KeyCode::KeyE));

        assert_eq!(message, "E now does Pause (moved from Interact).");
    }

    fn assert_parameters_are_valid<M>(system: impl IntoSystem<(), (), M>) {
        let mut world = World::new();
        let mut system = IntoSystem::into_system(system);
        system.initialize(&mut world);
    }

    #[test]
    fn keybind_systems_have_no_conflicting_queries() {
        assert_parameters_are_valid(sync_keybinds_view_model);
        assert_parameters_are_valid(capture_mouse_binding);
        assert_parameters_are_valid(cancel_capture);
    }
}
