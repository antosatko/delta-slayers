use bevy::prelude::*;
use delta_slayers_ui::{CarbonReferenceCard, CarbonWindow, WindowCloseRequested};

use crate::{
    gameplay::{
        controls::{ActionInput, InputAction},
        exploration::{ExplorationTravelRequest, NearbyExplorationPortal, PortalAction},
        pickups::{NearbyPickup, PickupRequest},
        zones::NearbyZone,
    },
    ui::{
        components::{ExplorationSetupViewModel, PopupConfirmRequested},
        stack::{UiLayer, UiStack},
    },
};

pub fn handle_ui_input(
    keys: Res<ButtonInput<KeyCode>>,
    input: ActionInput,
    nearby: Res<NearbyZone>,
    nearby_portal: Res<NearbyExplorationPortal>,
    nearby_pickup: Res<NearbyPickup>,
    mut pickup_request: ResMut<PickupRequest>,
    mut travel_request: ResMut<ExplorationTravelRequest>,
    mut setup: ResMut<ExplorationSetupViewModel>,
    mut ui: ResMut<UiStack>,
    mut confirm_request: ResMut<PopupConfirmRequested>,
    reference_card: Res<CarbonReferenceCard>,
) {
    let confirm = input.just_pressed(InputAction::Interact) || confirm_request.0;
    confirm_request.0 = false;

    if confirm
        && !ui.game_menu_open()
        && !ui.paused()
        && ui.active_panel().is_none()
        && !ui.inventory_open()
        && !ui.exploration_setup_open()
    {
        if let Some(action) = nearby_portal.0 {
            match action {
                PortalAction::Enter(config) => {
                    setup.open(config);
                    ui.push(UiLayer::ExplorationSetup);
                }
                PortalAction::Return => {
                    travel_request.0 = Some(PortalAction::Return);
                }
            }
        } else if let Some(entity) = nearby_pickup.0 {
            pickup_request.0 = Some(entity);
        } else if let Some(kind) = nearby.0 {
            ui.push(UiLayer::Panel(kind));
        }
    }

    // Escape is fixed (not rebindable). An open reference card takes Escape
    // (back or close) and the inventory input (close) first; it handles them
    // after this system.
    let card_open = reference_card.is_open();

    if keys.just_pressed(KeyCode::Escape) && !card_open {
        if ui.is_empty() {
            ui.push(UiLayer::GameMenu);
        } else {
            ui.pop_top();
        }
    }

    if input.just_pressed(InputAction::Inventory) && !card_open {
        if ui.is_empty() {
            ui.push(UiLayer::Inventory);
        } else {
            ui.pop_top();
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
}

/// On screens outside gameplay (Settings, Keybinds, Load, Credits), Escape or
/// right-click goes back: it requests the window's Close, so each screen's
/// own close handler decides where back leads. These inputs are fixed, like
/// Escape in game. An open reference card or a keybind capture takes them
/// first.
pub fn go_back_from_app_screen(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    reference_card: Res<CarbonReferenceCard>,
    capture: Res<crate::ui::keybinds::KeybindCapture>,
    windows: Query<(Entity, &InheritedVisibility), With<CarbonWindow>>,
) {
    let back = keys.just_pressed(KeyCode::Escape) || mouse.just_pressed(MouseButton::Right);
    if !back || reference_card.is_open() || capture.0.is_some() {
        return;
    }
    for (entity, visibility) in &windows {
        if visibility.get() {
            commands.trigger(WindowCloseRequested { entity });
        }
    }
}
