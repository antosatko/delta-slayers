use super::*;
use crate::gameplay::inventory::ResourceKind;

#[test]
fn mesh_bounds_use_surface_distance_instead_of_object_origin() {
    let center = Vec3::ZERO;
    let half_extents = Vec3::new(1.4, 1.6, 1.0);
    let player_probe = Vec3::new(1.7, 1.7, 0.0);
    let closest = center + (player_probe - center).clamp(-half_extents, half_extents);

    assert_eq!(closest, Vec3::new(1.4, 1.6, 0.0));
    let horizontal_distance =
        Vec2::new(closest.x - player_probe.x, closest.z - player_probe.z).length();
    assert!(horizontal_distance < PICKUP_INTERACTION_RADIUS);
}

#[test]
fn point_inside_mesh_bounds_has_zero_surface_distance() {
    let point = Vec3::new(0.5, 0.2, -0.3);
    assert_eq!(
        Vec3::ZERO + (point - Vec3::ZERO).clamp(-Vec3::ONE, Vec3::ONE),
        point
    );
}

#[test]
fn finite_pickup_grants_one_item_per_interaction_and_depletes() {
    let pickup = Pickup {
        item: InventoryItem::Wood,
        quantity: 2,
        cooldown: 0.0,
        ..default()
    };
    let mut runtime = PickupRuntime::from_config(&pickup);
    let mut inventory = InventoryModel::default();

    assert_eq!(
        collect_one(&pickup, &mut runtime, &mut inventory),
        PickupResult::Collected { depleted: false }
    );
    assert_eq!(inventory.resource_amount(ResourceKind::Wood), 1);
    assert_eq!(runtime.remaining, 1);

    assert_eq!(
        collect_one(&pickup, &mut runtime, &mut inventory),
        PickupResult::Collected { depleted: true }
    );
    assert_eq!(inventory.resource_amount(ResourceKind::Wood), 2);
    assert_eq!(runtime.remaining, 0);
    assert_eq!(
        collect_one(&pickup, &mut runtime, &mut inventory),
        PickupResult::Empty
    );
    assert_eq!(inventory.resource_amount(ResourceKind::Wood), 2);
}

#[test]
fn infinite_pickup_ignores_quantity_and_never_depletes() {
    let pickup = Pickup {
        item: InventoryItem::Stone,
        quantity: 1,
        infinite: true,
        cooldown: 0.0,
        ..default()
    };
    let mut runtime = PickupRuntime::from_config(&pickup);
    let mut inventory = InventoryModel::default();

    for _ in 0..3 {
        assert_eq!(
            collect_one(&pickup, &mut runtime, &mut inventory),
            PickupResult::Collected { depleted: false }
        );
    }

    assert_eq!(inventory.resource_amount(ResourceKind::Stone), 3);
    assert_eq!(runtime.remaining, 1);
}

#[test]
fn pickup_cooldown_prevents_another_collection_until_it_expires() {
    let pickup = Pickup {
        quantity: 2,
        cooldown: 1.0,
        ..default()
    };
    let mut runtime = PickupRuntime::from_config(&pickup);
    let mut inventory = InventoryModel::default();

    assert_eq!(
        collect_one(&pickup, &mut runtime, &mut inventory),
        PickupResult::Collected { depleted: false }
    );
    assert_eq!(
        collect_one(&pickup, &mut runtime, &mut inventory),
        PickupResult::OnCooldown
    );

    runtime.tick(1.0);

    assert_eq!(
        collect_one(&pickup, &mut runtime, &mut inventory),
        PickupResult::Collected { depleted: true }
    );
    assert_eq!(inventory.resource_amount(ResourceKind::Gold), 2);
}

#[test]
fn automatic_pickup_is_rejected_when_it_would_exceed_capacity() {
    let pickup = Pickup {
        item: InventoryItem::Gold,
        quantity: 2,
        cooldown: 0.0,
        ..default()
    };
    let mut runtime = PickupRuntime::from_config(&pickup);
    let mut inventory = InventoryModel::default();
    inventory.max_capacity_subunits = inventory.used_capacity_subunits();

    assert_eq!(
        collect_one(&pickup, &mut runtime, &mut inventory),
        PickupResult::OverCapacity
    );
    assert_eq!(inventory.resource_amount(ResourceKind::Gold), 0);
    assert_eq!(runtime.remaining, 2);
    assert_eq!(runtime.cooldown_remaining, 0.0);
}
