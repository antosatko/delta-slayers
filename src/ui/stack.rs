//! UI overlay navigation stack.

use bevy::prelude::*;

use crate::gameplay::zones::ZoneKind;

/// Overlay navigation is the single source of truth for in-game UI state.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum UiLayer {
    #[default]
    Pause,
    Panel(ZoneKind),
    Inventory,
    ExplorationSetup,
    GameMenu,
    Settings,
    Keybinds,
    /// The glossary window; it can open over any other layer.
    Glossary,
    /// The window of the bundle on the ground next to the player.
    Bundle,
    /// The fast travel window.
    FastTravel,
}

impl UiLayer {
    /// Layers that take over the game: menus and dialogs. While one is open,
    /// the Inventory and Fast travel keys do not open their windows.
    const fn is_system(self) -> bool {
        matches!(
            self,
            Self::Pause | Self::GameMenu | Self::Settings | Self::Keybinds | Self::ExplorationSetup
        )
    }
}

#[derive(Resource, Debug, Default)]
pub struct UiStack {
    layers: Vec<UiLayer>,
}

impl UiStack {
    pub fn contains(&self, layer: UiLayer) -> bool {
        self.layers.contains(&layer)
    }

    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }

    pub fn inventory_open(&self) -> bool {
        self.contains(UiLayer::Inventory)
    }

    pub fn exploration_setup_open(&self) -> bool {
        self.contains(UiLayer::ExplorationSetup)
    }

    pub fn game_menu_open(&self) -> bool {
        self.contains(UiLayer::GameMenu)
    }

    pub fn glossary_open(&self) -> bool {
        self.contains(UiLayer::Glossary)
    }

    pub fn bundle_open(&self) -> bool {
        self.contains(UiLayer::Bundle)
    }

    pub fn fast_travel_open(&self) -> bool {
        self.contains(UiLayer::FastTravel)
    }

    /// Whether game windows (inventory, fast travel) may open: no menu or
    /// dialog is open (`UiLayer::is_system`). They may open over other game
    /// windows, such as the inventory over the shop.
    pub fn allows_game_windows(&self) -> bool {
        !self.layers.iter().any(|layer| layer.is_system())
    }

    /// Opens `layer` if it is closed and closes it if it is open, wherever it
    /// is in the stack.
    pub fn toggle(&mut self, layer: UiLayer) {
        if !self.remove(layer) {
            self.push(layer);
        }
    }

    pub fn paused(&self) -> bool {
        self.contains(UiLayer::Pause)
    }

    pub fn active_panel(&self) -> Option<ZoneKind> {
        self.layers.iter().rev().find_map(|layer| match layer {
            UiLayer::Panel(kind) => Some(*kind),
            _ => None,
        })
    }

    pub fn push(&mut self, layer: UiLayer) {
        if !self.contains(layer) {
            self.layers.push(layer);
        }
    }

    pub fn pop_top(&mut self) -> Option<UiLayer> {
        self.layers.pop()
    }

    pub fn remove(&mut self, layer: UiLayer) -> bool {
        let Some(index) = self.layers.iter().rposition(|current| *current == layer) else {
            return false;
        };
        self.layers.remove(index);
        true
    }

    pub fn reset(&mut self) {
        self.layers.clear();
    }

    pub fn toggle_pause(&mut self) {
        self.toggle(UiLayer::Pause);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_windows_open_over_each_other_but_not_over_menus() {
        let mut ui = UiStack::default();
        ui.push(UiLayer::Panel(ZoneKind::Shop));
        assert!(ui.allows_game_windows());

        ui.toggle(UiLayer::Inventory);
        assert!(ui.inventory_open());
        assert!(ui.active_panel().is_some());

        ui.push(UiLayer::GameMenu);
        assert!(!ui.allows_game_windows());
    }

    #[test]
    fn toggling_closes_a_layer_below_the_top() {
        let mut ui = UiStack::default();
        ui.push(UiLayer::Inventory);
        ui.push(UiLayer::Glossary);

        ui.toggle(UiLayer::Inventory);

        assert!(!ui.inventory_open());
        assert!(ui.glossary_open());
    }
}
