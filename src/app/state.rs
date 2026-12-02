//! Top-level application states, including the Loading transition.

use bevy::state::state::States;

#[derive(States, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    MainMenu,
    /// Character choice before a new game.
    CharacterCreation,
    Load,
    Settings,
    /// Keybinds menu reached from the main menu's Settings.
    Keybinds,
    Credits,
    Loading,
    InGame,
}
