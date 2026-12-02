//! Gameplay outcomes the player should hear about. Gameplay systems write a
//! `GameNotice` message; the UI decides how to word and present it. Notices
//! are typed rather than text so gameplay stays independent of presentation.

use bevy::prelude::*;

use crate::gameplay::{
    inventory::{InventoryModel, ResourceKind},
    shop::ShopResult,
};

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameNotice {
    /// Outcome of a buy or sell request, successful or not.
    Shop(ShopResult),
    PickedUp(ResourceKind),
    /// An automatic pickup was refused because it would exceed capacity.
    PickupInventoryFull(ResourceKind),
    PickupOnCooldown,
    /// The inventory went over capacity; movement and travel are blocked.
    OverCapacity,
    /// The inventory is back within capacity.
    CapacityRestored,
    FastTravelBlocked(FastTravelBlock),
    /// The player tried something that being over capacity prevents.
    TooHeavy(WeightBlock),
    /// A bundle on the ground was picked up automatically.
    BundlePickedUp,
}

/// What being over capacity stopped the player from doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeightBlock {
    /// Walking: a movement key or a click to move.
    Move,
    /// Entering or leaving an exploration map through a portal.
    Portal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FastTravelBlock {
    OverCapacity,
    InExplorationMap,
    UnknownDestination,
}

/// Announces when the inventory crosses its capacity limit in either
/// direction.
pub(crate) fn notify_capacity_changes(
    inventory: Res<InventoryModel>,
    mut was_over_capacity: Local<bool>,
    mut notices: MessageWriter<GameNotice>,
) {
    if !inventory.is_changed() {
        return;
    }
    let over_capacity = inventory.is_over_capacity();
    if over_capacity == *was_over_capacity {
        return;
    }
    *was_over_capacity = over_capacity;
    notices.write(if over_capacity {
        GameNotice::OverCapacity
    } else {
        GameNotice::CapacityRestored
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::message::Messages;

    fn notices(app: &mut App) -> Vec<GameNotice> {
        app.world_mut()
            .resource_mut::<Messages<GameNotice>>()
            .drain()
            .collect()
    }

    #[test]
    fn capacity_notices_fire_once_per_crossing() {
        let mut app = App::new();
        app.add_message::<GameNotice>()
            .init_resource::<InventoryModel>()
            .add_systems(Update, notify_capacity_changes);

        app.update();
        assert!(notices(&mut app).is_empty());

        app.world_mut()
            .resource_mut::<InventoryModel>()
            .add_resource_manually(ResourceKind::Stone, 1000);
        app.update();
        assert_eq!(notices(&mut app), vec![GameNotice::OverCapacity]);

        app.world_mut()
            .resource_mut::<InventoryModel>()
            .add_resource_manually(ResourceKind::Stone, 1);
        app.update();
        assert!(notices(&mut app).is_empty());

        app.world_mut()
            .resource_mut::<InventoryModel>()
            .leave_resource(ResourceKind::Stone, 1001);
        app.update();
        assert_eq!(notices(&mut app), vec![GameNotice::CapacityRestored]);
    }
}
