//! UI marker components and UI-only requests.

use bevy::prelude::*;

use crate::{
    gameplay::{
        exploration::{ExplorationPortal, generate_seed},
        zones::ZoneKind,
    },
    ui::stack::UiLayer,
};

/// Root of a window that is shown exactly while its `UiLayer` is on the
/// UiStack. `game_window` attaches it; `overlay_visibility_projection` reads it.
#[derive(Component, Default, Clone, Copy)]
pub(super) struct OverlayRoot(pub(super) UiLayer);

#[derive(Component, Default, Clone)]
pub(super) struct PopupRoot;
/// A destination button in the fast travel window.
#[derive(Component, Default, Clone)]
pub(super) struct FastTravelButton(pub(super) ZoneKind);
#[derive(Component, Default, Clone)]
pub(super) struct MinimapZoneDot(pub(super) ZoneKind);

#[derive(Component, Clone, Copy, Default)]
pub(super) struct MinimapExplorationDot(pub(super) i32, pub(super) i32);

/// The interaction prompt row whose Use button was pressed this frame.
#[derive(Resource, Default)]
pub(super) struct PopupConfirmRequested(pub(super) Option<usize>);

#[derive(Resource, Default)]
pub(super) struct ExplorationDebugPanelState {
    pub(super) visible: bool,
}

/// Whether the Developer section of Settings is expanded. It collapses when
/// Settings closes.
#[derive(Resource, Default)]
pub(super) struct DeveloperSettingsPanelState {
    pub(super) expanded: bool,
}

#[derive(Component, Default, Clone)]
pub(super) struct DeveloperSettingsContentRoot;

/// The button that shows or hides the Developer section.
#[derive(Component, Default, Clone)]
pub(super) struct DeveloperSettingsToggle;

/// The UI scale slider in Settings, in percent.
#[derive(Component, Default, Clone)]
pub(super) struct UiScaleSlider;

#[derive(Component, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PlayerSettingControl {
    #[default]
    ZoomSpeed,
}

#[derive(Component, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PlayerSettingToggle {
    #[default]
    CameraAutoLock,
    Navigation,
    AutoPickupBundles,
    /// The reveal-all cheat (`CheatSettings::reveal_all`), not a player setting.
    RevealAll,
}

#[derive(Component, Default, Clone)]
pub(super) struct ExplorationDebugPanelRoot;

#[derive(Component, Default, Clone)]
pub(super) struct ExplorationDebugInfoText;

#[derive(Resource, Clone, Copy, Debug)]
pub(super) struct ExplorationSetupViewModel {
    pub(super) authored: ExplorationPortal,
    pub(super) config: ExplorationPortal,
}

impl Default for ExplorationSetupViewModel {
    fn default() -> Self {
        let config = ExplorationPortal::default();
        Self {
            authored: config,
            config,
        }
    }
}

impl ExplorationSetupViewModel {
    pub(super) fn open(&mut self, authored: ExplorationPortal) {
        let mut authored = authored.sanitized();
        authored.seed = authored
            .seed
            .map(|seed| seed.min(i64::MAX as u64))
            .filter(|seed| *seed != 0);
        self.authored = authored;
        self.config = authored;
    }

    pub(super) fn reset(&mut self) {
        self.config = self.authored;
    }

    pub(super) fn randomize_seed(&mut self) {
        self.config.seed = Some(generate_seed().clamp(1, i64::MAX as u64));
    }
}

#[derive(Component, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ExplorationParameterControl {
    #[default]
    Seed,
    Radius,
    HeightMultiplier,
    TerrainFrequency,
    BiomeScale,
    MaxJumpHeight,
}

#[derive(Component, Default, Clone, Copy)]
pub(super) struct ExplorationSetupTileCountText;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exploration_settings_reset_to_the_authored_portal_values() {
        let mut view_model = ExplorationSetupViewModel::default();
        let mut authored = ExplorationPortal::default();
        authored.radius = 18;
        authored.seed = Some(42);
        view_model.open(authored);

        view_model.config.radius = 32;
        view_model.config.seed = Some(123);
        view_model.reset();

        assert_eq!(view_model.config.radius, 18);
        assert_eq!(view_model.config.seed, Some(42));
    }

    #[test]
    fn randomize_seed_selects_a_visible_reproducible_seed() {
        let mut view_model = ExplorationSetupViewModel::default();
        view_model.randomize_seed();

        assert!(
            view_model
                .config
                .seed
                .is_some_and(|seed| seed > 0 && seed <= i64::MAX as u64)
        );
    }

    #[test]
    fn zero_seed_is_treated_as_random() {
        let mut view_model = ExplorationSetupViewModel::default();
        let mut authored = ExplorationPortal::default();
        authored.seed = Some(0);
        view_model.open(authored);

        assert_eq!(view_model.config.seed, None);
    }
}

/// The Language setting's dropdown, filled with the languages by
/// `language_dropdown_projection`.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct LanguageDropdown;

/// Text showing the current primary binding of a rebindable action, such as
/// the key in the interaction prompt. Filled by `sync_action_key_texts`.
#[derive(Component, Clone, Copy, Debug)]
pub struct ActionKeyText(pub crate::gameplay::controls::InputAction);

impl Default for ActionKeyText {
    fn default() -> Self {
        Self(crate::gameplay::controls::InputAction::Interact)
    }
}
