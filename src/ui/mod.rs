mod components;
mod glossary;
mod inventory;
mod keybinds;
mod notifications;
mod screens;
mod shop;
mod systems;

pub mod stack;

use bevy::prelude::*;

use crate::app::state::AppState;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiSet {
    Input,
    Projection,
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<stack::UiStack>()
            .init_resource::<inventory::InventoryViewModel>()
            .init_resource::<shop::ShopViewModel>()
            .init_resource::<notifications::NotificationViewModel>()
            .init_resource::<keybinds::KeybindCapture>()
            .init_resource::<keybinds::SlotPressButton>()
            .init_resource::<keybinds::KeybindStatus>()
            .init_resource::<keybinds::KeybindsViewModel>()
            .init_resource::<components::PopupConfirmRequested>()
            .init_resource::<components::ExplorationDebugPanelState>()
            .init_resource::<components::DeveloperSettingsPanelState>()
            .init_resource::<components::ExplorationSetupViewModel>()
            .configure_sets(Update, (UiSet::Input, UiSet::Projection).chain())
            .add_systems(Startup, screens::reference::scene.spawn())
            .add_systems(OnEnter(AppState::MainMenu), screens::menu::scene.spawn())
            .add_systems(
                OnEnter(AppState::Load),
                screens::placeholders::load_screen.spawn(),
            )
            .add_systems(
                OnEnter(AppState::Settings),
                screens::settings::scene.spawn(),
            )
            .add_systems(
                OnEnter(AppState::Credits),
                screens::placeholders::credits_screen.spawn(),
            )
            .add_systems(OnEnter(AppState::Loading), screens::loading::scene.spawn())
            .add_systems(
                OnEnter(AppState::Keybinds),
                screens::keybinds::scene.spawn(),
            )
            .add_systems(OnExit(AppState::Keybinds), keybinds::cancel_capture)
            // The keybinds menu exists in-game (a window) and from the main
            // menu (a screen). Mouse capture runs before game input so a
            // captured button does not also act.
            .add_systems(
                Update,
                (
                    keybinds::capture_mouse_binding.in_set(UiSet::Input),
                    keybinds::sync_keybinds_view_model.in_set(UiSet::Projection),
                )
                    .run_if(|state: Res<State<AppState>>| {
                        matches!(state.get(), AppState::InGame | AppState::Keybinds)
                    }),
            )
            .add_systems(
                Update,
                keybinds::cancel_capture
                    .in_set(UiSet::Input)
                    .run_if(in_state(AppState::InGame))
                    .run_if(|ui: Res<stack::UiStack>| !ui.contains(stack::UiLayer::Keybinds)),
            )
            .add_systems(
                Update,
                screens::loading::animate_loading_bar.run_if(in_state(AppState::Loading)),
            )
            .add_systems(
                OnEnter(AppState::InGame),
                (
                    screens::gameplay::scene.spawn(),
                    systems::sync_cursor,
                    notifications::reset_notifications,
                ),
            )
            .add_systems(
                Update,
                systems::go_back_from_app_screen
                    .in_set(UiSet::Input)
                    .after(keybinds::capture_mouse_binding)
                    .run_if(|state: Res<State<AppState>>| {
                        matches!(
                            state.get(),
                            AppState::Settings
                                | AppState::Keybinds
                                | AppState::Load
                                | AppState::Credits
                        )
                    }),
            )
            .add_systems(
                Update,
                systems::handle_ui_input
                    .in_set(UiSet::Input)
                    .after(keybinds::capture_mouse_binding)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                Update,
                systems::player_settings_projection
                    .in_set(UiSet::Projection)
                    .run_if(in_state(AppState::Settings)),
            )
            .add_systems(
                Update,
                (
                    systems::overlay_visibility_projection,
                    systems::popup_visibility_system,
                    systems::fast_travel_menu_visibility_system,
                    systems::developer_settings_projection,
                    systems::player_settings_projection,
                    systems::update_minimap,
                    systems::exploration_debug_panel_projection,
                    systems::exploration_setup_projection,
                    keybinds::sync_action_key_texts,
                    inventory::sync_inventory_view_model,
                    inventory::sync_owned_items,
                    shop::sync_shop_view_model,
                    notifications::collect_notifications,
                    notifications::notification_projection,
                )
                    .chain()
                    .in_set(UiSet::Projection)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::System;

    use super::*;

    /// Initialising a system validates its parameters, which is where Bevy
    /// reports conflicting queries (B0001). Unit tests that only exercise
    /// ViewModels never do that, so check the projection systems here.
    fn assert_parameters_are_valid<M>(system: impl IntoSystem<(), (), M>) {
        let mut world = World::new();
        let mut system = IntoSystem::into_system(system);
        system.initialize(&mut world);
    }

    #[test]
    fn projection_systems_have_no_conflicting_queries() {
        assert_parameters_are_valid(inventory::sync_inventory_view_model);
        assert_parameters_are_valid(inventory::sync_owned_items);
        assert_parameters_are_valid(shop::sync_shop_view_model);
        assert_parameters_are_valid(notifications::collect_notifications);
        assert_parameters_are_valid(notifications::notification_projection);
        assert_parameters_are_valid(systems::go_back_from_app_screen);
    }
}
