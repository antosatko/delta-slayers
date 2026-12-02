//! UI input and navigation actions.

use bevy::prelude::*;
use delta_slayers_ui::{CarbonReferenceCard, CarbonWindow, WindowCloseRequested};

use crate::{
    gameplay::{
        bundles::NearbyBundle,
        controls::{ActionInput, InputAction},
        exploration::{ExplorationTravelRequest, NearbyExplorationPortal, PortalAction},
        pickups::{NearbyPickup, PickupRequest},
        zones::NearbyZone,
    },
    ui::{
        components::{ExplorationSetupViewModel, PopupConfirmRequested},
        interaction::{InteractionTarget, interaction_targets},
        stack::{UiLayer, UiStack},
    },
};

pub fn handle_ui_input(
    keys: Res<ButtonInput<KeyCode>>,
    input: ActionInput,
    nearby: Res<NearbyZone>,
    nearby_portal: Res<NearbyExplorationPortal>,
    nearby_pickup: Res<NearbyPickup>,
    nearby_bundle: Res<NearbyBundle>,
    mut pickup_request: ResMut<PickupRequest>,
    mut travel_request: ResMut<ExplorationTravelRequest>,
    mut setup: ResMut<ExplorationSetupViewModel>,
    mut ui: ResMut<UiStack>,
    mut confirm_request: ResMut<PopupConfirmRequested>,
    reference_card: Res<CarbonReferenceCard>,
) {
    // The Interact key does the first target's action; a Use button in the
    // interaction prompt does its own row's.
    let chosen = if input.just_pressed(InputAction::Interact) {
        Some(0)
    } else {
        confirm_request.0
    };
    confirm_request.0 = None;
    let target = chosen.and_then(|row| {
        interaction_targets(&nearby_portal, &nearby_pickup, &nearby_bundle, &nearby)
            .get(row)
            .copied()
    });

    // Interacting with the world needs every window closed.
    if let Some(target) = target
        && ui.is_empty()
    {
        match target {
            InteractionTarget::Portal(PortalAction::Enter(config)) => {
                setup.open(config);
                ui.push(UiLayer::ExplorationSetup);
            }
            InteractionTarget::Portal(PortalAction::Return) => {
                travel_request.0 = Some(PortalAction::Return);
            }
            InteractionTarget::Pickup(entity) => pickup_request.0 = Some(entity),
            InteractionTarget::Bundle => ui.push(UiLayer::Bundle),
            InteractionTarget::Zone(kind) => ui.push(UiLayer::Panel(kind)),
        }
    }

    // Escape is fixed (not rebindable). An open reference card takes Escape
    // (back or close) and a press outside it (as right-click Back is) first;
    // it handles them after this system.
    let card_open = reference_card.is_open();

    if keys.just_pressed(KeyCode::Escape) && !card_open {
        if ui.is_empty() {
            ui.push(UiLayer::GameMenu);
        } else {
            ui.pop_top();
        }
    }

    // Back closes the topmost window, or opens the inventory when none is
    // open, so one button (right mouse by default) does both.
    if input.just_pressed(InputAction::Back) && !card_open {
        if ui.is_empty() {
            ui.push(UiLayer::Inventory);
        } else {
            ui.pop_top();
        }
    }

    // The Inventory and Fast travel keys toggle their windows, also over
    // other game windows such as the shop.
    for (action, layer) in [
        (InputAction::Inventory, UiLayer::Inventory),
        (InputAction::FastTravel, UiLayer::FastTravel),
    ] {
        if input.just_pressed(action)
            && !card_open
            && (ui.contains(layer) || ui.allows_game_windows())
        {
            ui.toggle(layer);
        }
    }

    if input.just_pressed(InputAction::Pause)
        && !ui.game_menu_open()
        && !ui.exploration_setup_open()
    {
        ui.toggle_pause();
    }

    if let Some(active) = ui.active_panel()
        && nearby.0 != Some(active)
    {
        ui.remove(UiLayer::Panel(active));
    }

    // The bundle window closes once its bundle is gone or out of reach.
    if ui.bundle_open() && nearby_bundle.0.is_none() {
        ui.remove(UiLayer::Bundle);
    }
}

/// On screens outside gameplay (Settings, Keybinds, Load, Credits), Escape or
/// the Back key (right mouse by default) goes back: it requests the window's
/// Close, so each screen's own close handler decides where back leads. An
/// open reference card or a keybind capture takes them first.
pub fn go_back_from_app_screen(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    input: ActionInput,
    reference_card: Res<CarbonReferenceCard>,
    capture: Res<crate::ui::keybinds::KeybindCapture>,
    windows: Query<(Entity, &InheritedVisibility), With<CarbonWindow>>,
) {
    let back = keys.just_pressed(KeyCode::Escape) || input.just_pressed(InputAction::Back);

    if !back || reference_card.is_open() || capture.0.is_some() {
        return;
    }
    for (entity, visibility) in &windows {
        if visibility.get() {
            commands.trigger(WindowCloseRequested { entity });
        }
    }
}
