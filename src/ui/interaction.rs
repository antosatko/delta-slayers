//! What the player can interact with where they stand. Several things can be
//! in reach at once (a portal, a pickup, a bundle, a zone); the interaction
//! prompt lists each on its own row, in priority order. The first row is
//! what the Interact key does: it shows the key and is outlined. Any row's
//! Use button does that row's action.

use bevy::prelude::*;
use delta_slayers_ui::{CarbonInline, CarbonStrings, CarbonTheme};

use crate::{
    gameplay::{
        bundles::NearbyBundle,
        exploration::{NearbyExplorationPortal, PortalAction},
        inventory::ResourceKind,
        pickups::{NearbyPickup, Pickup},
        zones::{NearbyZone, ZoneKind},
    },
    ui::strings::resource_key,
};

/// Rows the interaction prompt has: at most one target of each kind.
pub(super) const INTERACTION_ROWS: usize = 4;

/// Something in reach the player can interact with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum InteractionTarget {
    Portal(PortalAction),
    Pickup(Entity),
    Bundle,
    Zone(ZoneKind),
}

/// The targets in reach, in priority order: the first is what the Interact
/// key acts on.
pub(super) fn interaction_targets(
    portal: &NearbyExplorationPortal,
    pickup: &NearbyPickup,
    bundle: &NearbyBundle,
    zone: &NearbyZone,
) -> Vec<InteractionTarget> {
    portal
        .0
        .map(InteractionTarget::Portal)
        .into_iter()
        .chain(pickup.0.map(InteractionTarget::Pickup))
        .chain(bundle.0.map(|_| InteractionTarget::Bundle))
        .chain(zone.0.map(InteractionTarget::Zone))
        .collect()
}

/// Row `n` of the interaction prompt; shown while there is an `n`th target.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct InteractionRow(pub(super) usize);

/// The Interact key badge of row `n`; shown on the first row only.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct InteractionKey(pub(super) usize);

/// What row `n` does, such as "Open bundle".
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct InteractionLabel(pub(super) usize);

/// Wording of each target in reach, in priority order.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct InteractionViewModel {
    pub(super) labels: Vec<String>,
}

fn label(target: InteractionTarget, pickups: &Query<&Pickup>, strings: &CarbonStrings) -> String {
    match target {
        InteractionTarget::Portal(PortalAction::Enter(_)) => strings.text("prompt.portal_enter"),
        InteractionTarget::Portal(PortalAction::Return) => strings.text("prompt.portal_return"),
        InteractionTarget::Pickup(entity) => match pickups.get(entity) {
            Ok(pickup) => strings.plain(
                "prompt.gather",
                &[(
                    "resource",
                    CarbonInline::text(strings.text(resource_key(ResourceKind::from(pickup.item)))),
                )],
            ),
            Err(_) => strings.text("prompt.interact"),
        },
        InteractionTarget::Bundle => strings.text("prompt.bundle"),
        InteractionTarget::Zone(kind) => strings.plain(
            "prompt.visit",
            &[(
                "zone",
                CarbonInline::text(strings.text(match kind {
                    ZoneKind::Shop => "travel.shop",
                    ZoneKind::Guild => "travel.guild",
                })),
            )],
        ),
    }
}

type RowFilter = Without<InteractionKey>;
type KeyFilter = Without<InteractionRow>;

/// Fills the interaction prompt: one row per target in reach, the first
/// outlined and showing the Interact key.
#[allow(clippy::too_many_arguments)]
pub(super) fn sync_interaction_prompt(
    portal: Res<NearbyExplorationPortal>,
    pickup: Res<NearbyPickup>,
    bundle: Res<NearbyBundle>,
    zone: Res<NearbyZone>,
    pickups: Query<&Pickup>,
    strings: Res<CarbonStrings>,
    theme: Res<CarbonTheme>,
    mut view_model: ResMut<InteractionViewModel>,
    mut rows: Query<
        (
            &InteractionRow,
            &mut Node,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        RowFilter,
    >,
    mut keys: Query<(&InteractionKey, &mut Visibility), KeyFilter>,
    mut labels: Query<(&InteractionLabel, &mut Text)>,
    added: Query<(), Added<InteractionRow>>,
) {
    let next = InteractionViewModel {
        labels: interaction_targets(&portal, &pickup, &bundle, &zone)
            .into_iter()
            .map(|target| label(target, &pickups, &strings))
            .collect(),
    };
    if next == *view_model && added.is_empty() {
        return;
    }
    *view_model = next;
    let count = view_model.labels.len();
    for (row, mut node, mut background, mut border) in &mut rows {
        let display = if row.0 < count {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        let primary = row.0 == 0;
        background.set_if_neq(BackgroundColor(if primary {
            theme.panel_alt
        } else {
            Color::NONE
        }));
        border.set_if_neq(BorderColor::all(if primary {
            theme.accent
        } else {
            theme.line
        }));
    }
    for (key, mut visibility) in &mut keys {
        visibility.set_if_neq(if key.0 == 0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (label, mut text) in &mut labels {
        if let Some(value) = view_model.labels.get(label.0)
            && text.0 != *value
        {
            text.0.clone_from(value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_are_listed_in_priority_order() {
        let mut world = World::new();
        let bundle = world.spawn_empty().id();
        let targets = interaction_targets(
            &NearbyExplorationPortal(Some(PortalAction::Return)),
            &NearbyPickup(None),
            &NearbyBundle(Some(bundle)),
            &NearbyZone(Some(ZoneKind::Shop)),
        );

        assert_eq!(
            targets,
            [
                InteractionTarget::Portal(PortalAction::Return),
                InteractionTarget::Bundle,
                InteractionTarget::Zone(ZoneKind::Shop),
            ]
        );
        assert!(targets.len() <= INTERACTION_ROWS);
    }
}
