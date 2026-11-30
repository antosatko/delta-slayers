use bevy::state::state::States;

#[derive(States, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    MainMenu,
    Load,
    Settings,
    /// Keybinds menu reached from the main menu's Settings.
    Keybinds,
    Credits,
    Loading,
    InGame,
}
