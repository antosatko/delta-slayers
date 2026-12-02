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
