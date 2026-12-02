//! The fast travel window (`UiLayer::FastTravel`, opened with the Fast travel
//! key): one button per town destination the player has visited. While
//! travel is not possible the buttons are disabled and the window says why,
//! rather than the window or its buttons disappearing.

use bevy::{prelude::*, ui::InteractionDisabled};
use delta_slayers_ui::CarbonStrings;

use crate::gameplay::{
    exploration::ActiveExplorationMap,
    fast_travel_block,
    inventory::InventoryModel,
    notifications::FastTravelBlock,
    zones::{VisitedZones, ZoneKind},
};

use super::components::FastTravelButton;

/// Every fast travel destination, in the order the window lists them.
pub(super) const DESTINATIONS: [ZoneKind; 2] = [ZoneKind::Shop, ZoneKind::Guild];

/// Display-only state of the fast travel window.
#[derive(Resource, Debug, Default, PartialEq, Eq)]
pub(super) struct FastTravelViewModel {
    /// Why travel is not possible now; empty when it is.
    pub(super) blocked: String,
    /// Visited destinations, which get a button.
    pub(super) visited: Vec<ZoneKind>,
}

impl FastTravelViewModel {
    fn update(
        &mut self,
        block: Option<FastTravelBlock>,
        visited: &VisitedZones,
        strings: &CarbonStrings,
    ) {
        let blocked = match block {
            Some(FastTravelBlock::InExplorationMap) => {
                strings.plain("travel.blocked_wilderness", &[])
            }
            Some(FastTravelBlock::OverCapacity) => strings.plain("travel.blocked_heavy", &[]),
            Some(FastTravelBlock::UnknownDestination) | None => String::new(),
        };
        let visited: Vec<ZoneKind> = DESTINATIONS
            .into_iter()
            .filter(|kind| visited.0.contains(kind))
            .collect();
        if self.blocked != blocked {
            self.blocked = blocked;
        }
        if self.visited != visited {
            self.visited = visited;
        }
    }
}

/// The line saying why travel is blocked.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(super) struct FastTravelBlockedText;

/// The line shown while no destination has been visited.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(super) struct FastTravelEmptyText;

pub(super) fn sync_fast_travel_view_model(
    active_map: Res<ActiveExplorationMap>,
    inventory: Res<InventoryModel>,
    visited: Res<VisitedZones>,
    strings: Res<CarbonStrings>,
    mut view_model: ResMut<FastTravelViewModel>,
) {
    if !active_map.is_changed()
        && !inventory.is_changed()
        && !visited.is_changed()
        && !strings.is_changed()
    {
        return;
    }
    let block = fast_travel_block(&active_map, &inventory);
    view_model.update(block, &visited, &strings);
}

fn set_display(node: &mut Node, shown: bool) {
    let display = if shown { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
}

type ButtonParts = (
    Entity,
    &'static FastTravelButton,
    &'static mut Node,
    Has<InteractionDisabled>,
);
type BlockedFilter = (With<FastTravelBlockedText>, Without<FastTravelButton>);
type EmptyFilter = (
    With<FastTravelEmptyText>,
    Without<FastTravelButton>,
    Without<FastTravelBlockedText>,
);

/// Shows a button per visited destination, disables them while travel is
/// blocked, and shows the reason or the empty line.
pub(super) fn fast_travel_projection(
    view_model: Res<FastTravelViewModel>,
    mut buttons: Query<ButtonParts>,
    mut blocked_lines: Query<(&mut Text, &mut Node), BlockedFilter>,
    mut empty_lines: Query<&mut Node, EmptyFilter>,
    added: Query<(), Added<FastTravelButton>>,
    mut commands: Commands,
) {
    if !view_model.is_changed() && added.is_empty() {
        return;
    }
    let blocked = !view_model.blocked.is_empty();
    for (entity, button, mut node, disabled) in &mut buttons {
        set_display(&mut node, view_model.visited.contains(&button.0));
        if blocked && !disabled {
            commands.entity(entity).insert(InteractionDisabled);
        } else if !blocked && disabled {
            commands.entity(entity).remove::<InteractionDisabled>();
        }
    }
    for (mut text, mut node) in &mut blocked_lines {
        if text.0 != view_model.blocked {
            text.0.clone_from(&view_model.blocked);
        }
        set_display(&mut node, blocked);
    }
    for mut node in &mut empty_lines {
        set_display(&mut node, view_model.visited.is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_visited_destinations_and_says_why_travel_is_blocked() {
        let strings = crate::ui::strings::english_strings();
        let mut visited = VisitedZones::default();
        visited.0.insert(ZoneKind::Guild);
        let mut view_model = FastTravelViewModel::default();

        view_model.update(None, &visited, &strings);
        assert_eq!(view_model.visited, [ZoneKind::Guild]);
        assert!(view_model.blocked.is_empty());

        view_model.update(Some(FastTravelBlock::OverCapacity), &visited, &strings);
        assert!(
            view_model.blocked.contains("capacity"),
            "{}",
            view_model.blocked
        );

        view_model.update(Some(FastTravelBlock::InExplorationMap), &visited, &strings);
        assert!(
            view_model.blocked.contains("town"),
            "{}",
            view_model.blocked
        );
    }
}
