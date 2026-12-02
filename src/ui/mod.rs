//! UI plugin composition and system ordering.

mod bundle;
mod components;
mod confirm;
mod fast_travel;
mod glossary;
mod glossary_view;
mod interaction;
mod inventory;
mod items;
mod keybinds;
mod notifications;
mod paper_doll;
mod screens;
mod shop;
mod strings;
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
            .init_resource::<inventory::DropMode>()
            .init_resource::<bundle::BundleViewModel>()
            .init_resource::<interaction::InteractionViewModel>()
            .init_resource::<shop::ShopViewModel>()
            .init_resource::<notifications::NotificationViewModel>()
            .init_resource::<keybinds::KeybindCapture>()
            .init_resource::<keybinds::SlotPressButton>()
            .init_resource::<keybinds::KeybindStatus>()
            .init_resource::<keybinds::KeybindsViewModel>()
            .init_resource::<glossary_view::GlossaryViewModel>()
            .init_resource::<fast_travel::FastTravelViewModel>()
            .add_observer(glossary_view::open_glossary_from_card)
            .init_resource::<components::PopupConfirmRequested>()
            .init_resource::<components::ExplorationDebugPanelState>()
            .init_resource::<components::DeveloperSettingsPanelState>()
            .init_resource::<components::ExplorationSetupViewModel>()
            .configure_sets(Update, (UiSet::Input, UiSet::Projection).chain())
            // Reveal state gates reference text on every screen, so it is
            // kept in step in every state.
            .add_systems(
                Update,
                (
                    glossary_view::sync_reveal.before(glossary_view::glossary_projection),
                    strings::language_dropdown_projection,
                    confirm::confirm_button_projection,
                    systems::apply_ui_scale,
                )
                    .in_set(UiSet::Projection),
            )
            // Key names in strings follow the bindings on every screen;
            // projections that render strings run after.
            .add_systems(Update, keybinds::sync_key_arguments.in_set(UiSet::Input))
            .add_systems(
                Startup,
                (screens::reference::scene.spawn(), strings::load_strings),
            )
            .add_systems(Last, strings::save_language)
            .add_systems(OnEnter(AppState::MainMenu), screens::menu::spawn)
            .init_resource::<screens::character_creation::CharacterCreationViewModel>()
            .add_systems(
                OnEnter(AppState::CharacterCreation),
                screens::character_creation::scene.spawn(),
            )
            .add_systems(
                Update,
                screens::character_creation::creation_projection
                    .in_set(UiSet::Projection)
                    .run_if(in_state(AppState::CharacterCreation)),
            )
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
                    glossary_view::enable_card_glossary,
                ),
            )
            .add_systems(
                OnExit(AppState::InGame),
                glossary_view::disable_card_glossary,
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
                                | AppState::CharacterCreation
                                | AppState::Keybinds
                                | AppState::Load
                                | AppState::Credits
                        )
                    }),
            )
            .add_systems(
                Update,
                (
                    systems::handle_ui_input,
                    glossary_view::handle_glossary_input,
                )
                    .chain()
                    .in_set(UiSet::Input)
                    .after(keybinds::capture_mouse_binding)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                Update,
                (
                    systems::player_settings_projection,
                    systems::developer_settings_projection,
                )
                    .in_set(UiSet::Projection)
                    .run_if(in_state(AppState::Settings)),
            )
            .add_systems(
                Update,
                (
                    systems::overlay_visibility_projection,
                    (
                        systems::popup_visibility_system,
                        interaction::sync_interaction_prompt,
                    ),
                    (
                        fast_travel::sync_fast_travel_view_model,
                        fast_travel::fast_travel_projection,
                    )
                        .chain(),
                    systems::developer_settings_projection,
                    systems::player_settings_projection,
                    systems::update_minimap,
                    systems::exploration_debug_panel_projection,
                    systems::exploration_setup_projection,
                    keybinds::sync_action_key_texts,
                    inventory::sync_inventory_view_model,
                    (inventory::close_drop_mode, inventory::sync_item_grids).chain(),
                    inventory::sync_owned_items,
                    inventory::sync_placed_items,
                    (
                        inventory::sync_drop_controls,
                        inventory::sync_drop_details,
                        bundle::sync_bundle_view,
                    ),
                    paper_doll::sync_character_doll,
                    items::sync_item_cards,
                    shop::sync_shop_view_model,
                    glossary_view::glossary_projection,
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
        assert_parameters_are_valid(inventory::close_drop_mode);
        assert_parameters_are_valid(inventory::sync_item_grids);
        assert_parameters_are_valid(inventory::sync_owned_items);
        assert_parameters_are_valid(inventory::sync_placed_items);
        assert_parameters_are_valid(inventory::sync_drop_controls);
        assert_parameters_are_valid(inventory::sync_drop_details);
        assert_parameters_are_valid(bundle::sync_bundle_view);
        assert_parameters_are_valid(interaction::sync_interaction_prompt);
        assert_parameters_are_valid(paper_doll::sync_character_doll);
        assert_parameters_are_valid(items::sync_item_cards);
        assert_parameters_are_valid(screens::character_creation::creation_projection);
        assert_parameters_are_valid(shop::sync_shop_view_model);
        assert_parameters_are_valid(notifications::collect_notifications);
        assert_parameters_are_valid(notifications::notification_projection);
        assert_parameters_are_valid(systems::go_back_from_app_screen);
        assert_parameters_are_valid(glossary_view::handle_glossary_input);
        assert_parameters_are_valid(glossary_view::glossary_projection);
        assert_parameters_are_valid(glossary_view::sync_reveal);
        assert_parameters_are_valid(strings::language_dropdown_projection);
        assert_parameters_are_valid(fast_travel::sync_fast_travel_view_model);
        assert_parameters_are_valid(fast_travel::fast_travel_projection);
        assert_parameters_are_valid(confirm::confirm_button_projection);
        assert_parameters_are_valid(keybinds::sync_key_arguments);
        assert_parameters_are_valid(keybinds::sync_keybinds_view_model);
        assert_parameters_are_valid(systems::developer_settings_projection);
        assert_parameters_are_valid(systems::player_settings_projection);
        assert_parameters_are_valid(systems::apply_ui_scale);
    }
}
