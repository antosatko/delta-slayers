mod components;
mod inventory;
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
            .init_resource::<components::PopupConfirmRequested>()
            .init_resource::<components::ExplorationDebugPanelState>()
            .init_resource::<components::DeveloperSettingsPanelState>()
            .init_resource::<components::ExplorationSetupViewModel>()
            .configure_sets(Update, (UiSet::Input, UiSet::Projection).chain())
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
                systems::handle_ui_input
                    .in_set(UiSet::Input)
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
                    inventory::sync_inventory_view_model,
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
