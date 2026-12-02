use super::*;

#[test]
fn resources_and_items_both_contribute_to_capacity() {
    let mut inventory = InventoryModel::default();
    inventory.add_resource_manually(ResourceKind::Gold, 100);
    inventory.add_resource_manually(ResourceKind::Wood, 2);
    inventory.add_resource_manually(ResourceKind::Stone, 2);

    // Starter items use 11.00; resources add 1.00 + 2.00 + 3.00.
    assert_eq!(inventory.used_capacity_subunits(), 1700);
    assert_eq!(format_capacity(inventory.used_capacity_subunits()), "17.00");
}

#[test]
fn exact_capacity_is_valid_but_any_overflow_blocks_restricted_actions() {
    let mut inventory = InventoryModel::default();
    inventory.max_capacity_subunits = inventory.used_capacity_subunits();

    assert!(!inventory.is_over_capacity());
    assert!(inventory.can_move());
    assert!(inventory.can_use_portal());

    inventory.add_resource_manually(ResourceKind::Gold, 1);

    assert!(inventory.is_over_capacity());
    assert!(!inventory.can_move());
    assert!(!inventory.can_use_portal());
}

#[test]
fn manual_additions_can_overfill_the_inventory() {
    let mut inventory = InventoryModel::default();
    inventory.add_resource_manually(ResourceKind::Stone, 100);

    assert!(inventory.is_over_capacity());
    assert_eq!(inventory.resource_amount(ResourceKind::Stone), 100);
    inventory.add_item_manually(ItemKind::Flask);
    assert_eq!(inventory.carried_count(ItemKind::Flask), 2);
}

#[test]
fn items_of_a_kind_share_one_unlimited_stack() {
    let mut inventory = InventoryModel::default();
    let first = inventory.items()[2].id;
    for _ in 0..500 {
        assert_eq!(inventory.add_item_manually(ItemKind::Flask), first);
    }

    assert_eq!(inventory.items().len(), 4);
    assert_eq!(inventory.carried_count(ItemKind::Flask), 501);
    assert_eq!(
        inventory.used_capacity_subunits(),
        InventoryModel::default().used_capacity_subunits()
            + 500 * ItemKind::Flask.capacity_subunits()
    );
}

#[test]
fn a_stack_moves_whole_and_rejoins_its_kind_in_the_bag() {
    let mut inventory = InventoryModel::default();
    let flasks = inventory.add_item_manually(ItemKind::Flask);
    inventory.move_item(flasks, ItemPlace::Gear(GearSlot::Neck));
    assert_eq!(
        inventory.equipped(GearSlot::Neck).map(|item| item.count),
        Some(2)
    );
    assert_eq!(inventory.carried_count(ItemKind::Flask), 0);

    let more = inventory.add_item_manually(ItemKind::Flask);
    inventory.move_item(flasks, ItemPlace::Carried);

    let stacks: Vec<_> = inventory
        .items()
        .iter()
        .filter(|item| item.kind == ItemKind::Flask)
        .collect();
    assert_eq!(stacks.len(), 1);
    assert_eq!(stacks[0].id, more);
    assert_eq!(stacks[0].count, 3);
}

#[test]
fn part_of_a_stack_moves_and_joins_its_kind() {
    let mut inventory = InventoryModel::default();
    let flasks = inventory.items()[2].id;
    for _ in 0..11 {
        inventory.add_item_manually(ItemKind::Flask);
    }

    assert!(inventory.move_some(flasks, 10, ItemPlace::ToDrop));
    assert!(inventory.move_some(flasks, 1, ItemPlace::ToDrop));

    assert_eq!(inventory.carried_count(ItemKind::Flask), 1);
    assert_eq!(inventory.to_drop().len(), 1);
    assert_eq!(inventory.to_drop()[0].count, 11);

    // Asking for more than a stack holds moves the whole stack.
    let marked = inventory.to_drop()[0].id;
    assert!(inventory.move_some(marked, 100, ItemPlace::Carried));
    assert!(inventory.to_drop().is_empty());
    assert_eq!(inventory.carried_count(ItemKind::Flask), 12);
}

#[test]
fn marked_resources_count_until_dropped_and_come_back_when_kept() {
    let mut inventory = InventoryModel::default();
    inventory.add_resource_manually(ResourceKind::Wood, 10);
    let used = inventory.used_capacity_subunits();

    assert_eq!(inventory.mark_resource(ResourceKind::Wood, 100), 10);
    assert_eq!(inventory.resource_amount(ResourceKind::Wood), 0);
    assert_eq!(inventory.used_capacity_subunits(), used);
    assert_eq!(
        inventory.marked_capacity_subunits(),
        10 * ResourceKind::Wood.capacity_subunits_per_unit()
    );

    inventory.unmark_resource(ResourceKind::Wood, 4);
    inventory.keep_marked();
    assert_eq!(inventory.resource_amount(ResourceKind::Wood), 10);

    inventory.mark_resource(ResourceKind::Wood, 3);
    let dropped = inventory.drop_marked();
    assert_eq!(dropped.resource(ResourceKind::Wood), 3);
    assert_eq!(inventory.resource_amount(ResourceKind::Wood), 7);
    assert!(!inventory.has_marked());
}

#[test]
fn goods_fit_only_within_capacity() {
    let mut inventory = InventoryModel::default();
    let mut goods = Goods::default();
    goods.add_resource(ResourceKind::Stone, 1);
    inventory.max_capacity_subunits =
        inventory.used_capacity_subunits() + goods.capacity_subunits();
    assert!(inventory.fits(&goods));
    goods.add_resource(ResourceKind::Stone, 1);
    assert!(!inventory.fits(&goods));
}

#[test]
fn stacks_kept_from_the_drop_grid_fill_existing_stacks() {
    let mut inventory = InventoryModel::default();
    let fork = inventory.items()[0].id;
    inventory.move_item(fork, ItemPlace::ToDrop);
    inventory.add_item_manually(ItemKind::GoldenFork);

    inventory.keep_marked();

    assert_eq!(inventory.carried_count(ItemKind::GoldenFork), 2);
    assert_eq!(
        inventory
            .items()
            .iter()
            .filter(|item| item.kind == ItemKind::GoldenFork)
            .count(),
        1
    );
}

#[test]
fn automatic_pickups_are_rejected_when_the_result_would_overfill() {
    let mut inventory = InventoryModel::default();
    inventory.max_capacity_subunits = inventory.used_capacity_subunits() + 100;

    assert!(!inventory.try_add_resource_automatically(ResourceKind::Wood, 2));
    assert_eq!(inventory.resource_amount(ResourceKind::Wood), 0);
}

#[test]
fn automatic_pickups_that_fit_are_accepted() {
    let mut inventory = InventoryModel::default();
    inventory.max_capacity_subunits += 1000;

    assert!(inventory.try_add_resource_automatically(ResourceKind::Wood, 2));
    assert_eq!(inventory.resource_amount(ResourceKind::Wood), 2);
}

#[test]
fn leaving_loot_reduces_capacity() {
    let mut inventory = InventoryModel::default();
    let initial_capacity = inventory.used_capacity_subunits();

    let removed = inventory.leave_one_at(0).unwrap();
    assert_eq!(removed.kind, ItemKind::GoldenFork);
    assert_eq!(
        inventory.used_capacity_subunits(),
        initial_capacity - ItemKind::GoldenFork.capacity_subunits()
    );

    assert_eq!(inventory.leave_resource(ResourceKind::Gold, 5), 0);
}

#[test]
fn leaving_an_item_by_kind_removes_only_one_matching_instance() {
    let mut inventory = InventoryModel::default();
    let added = inventory.add_item_manually(ItemKind::Flask);

    let removed = inventory.leave_item_of_kind(ItemKind::Flask).unwrap();

    assert_eq!(removed.id, added);
    assert_eq!(inventory.items().len(), 4);
    assert!(
        inventory
            .items()
            .iter()
            .any(|item| item.kind == ItemKind::Flask)
    );
    assert!(inventory.leave_item_of_kind(ItemKind::GoldenFork).is_some());
    assert!(inventory.leave_item_of_kind(ItemKind::GoldenFork).is_none());
}

#[test]
fn saved_inventory_preserves_resources_items_and_capacity() {
    let mut inventory = InventoryModel::default();
    inventory.add_resource_manually(ResourceKind::Gold, 123);
    inventory.add_item_manually(ItemKind::Flask);
    inventory.max_capacity_subunits = 12_345;

    let restored = InventoryModel::from_saved(
        inventory.max_capacity_subunits,
        inventory.resource_amount(ResourceKind::Gold),
        inventory.resource_amount(ResourceKind::Wood),
        inventory.resource_amount(ResourceKind::Stone),
        inventory.items().to_vec(),
        Vec::new(),
    );

    assert_eq!(restored, inventory);
}

#[test]
fn equipping_moves_an_item_out_of_the_bag_and_keeps_its_weight() {
    let mut inventory = InventoryModel::default();
    let used = inventory.used_capacity_subunits();
    let flask = inventory.items()[2].clone();

    assert!(inventory.move_item(flask.id, ItemPlace::Gear(GearSlot::Head)));

    assert_eq!(inventory.equipped(GearSlot::Head), Some(&flask));
    assert!(inventory.items().iter().all(|item| item.id != flask.id));
    assert_eq!(inventory.used_capacity_subunits(), used);
    assert_eq!(
        inventory.place_of(flask.id),
        Some(ItemPlace::Gear(GearSlot::Head))
    );
}

#[test]
fn equipping_onto_a_taken_slot_swaps_with_the_source() {
    let mut inventory = InventoryModel::default();
    let first = inventory.items()[0].id;
    let second = inventory.items()[1].id;
    inventory.move_item(first, ItemPlace::Gear(GearSlot::Torso));
    inventory.move_item(second, ItemPlace::Gear(GearSlot::Boots));

    inventory.move_item(second, ItemPlace::Gear(GearSlot::Torso));

    assert_eq!(
        inventory.equipped(GearSlot::Torso).map(|i| i.id),
        Some(second)
    );
    assert_eq!(
        inventory.equipped(GearSlot::Boots).map(|i| i.id),
        Some(first)
    );

    let third = inventory.items()[0].id;
    inventory.move_item(third, ItemPlace::Gear(GearSlot::Torso));
    assert_eq!(inventory.place_of(second), Some(ItemPlace::Carried));
}

#[test]
fn marked_items_weigh_until_dropped() {
    let mut inventory = InventoryModel::default();
    let used = inventory.used_capacity_subunits();
    let fork = inventory.items()[0].clone();

    assert!(inventory.move_item(fork.id, ItemPlace::ToDrop));
    assert_eq!(inventory.to_drop(), &[fork.clone()]);
    assert_eq!(inventory.used_capacity_subunits(), used);

    assert!(inventory.move_item(fork.id, ItemPlace::Carried));
    inventory.move_item(fork.id, ItemPlace::ToDrop);

    assert_eq!(inventory.drop_marked().items, vec![fork.clone()]);
    assert_eq!(
        inventory.used_capacity_subunits(),
        used - fork.kind.capacity_subunits()
    );
    assert_eq!(inventory.place_of(fork.id), None);
    assert!(!inventory.move_item(fork.id, ItemPlace::Carried));
}

#[test]
fn marked_items_go_back_to_the_bag_when_kept() {
    let mut inventory = InventoryModel::default();
    let before = inventory.items().len();
    let worn = inventory.items()[1].id;
    inventory.move_item(worn, ItemPlace::Gear(GearSlot::Head));
    inventory.move_item(worn, ItemPlace::ToDrop);

    inventory.keep_marked();

    assert!(inventory.to_drop().is_empty());
    assert_eq!(inventory.place_of(worn), Some(ItemPlace::Carried));
    assert_eq!(inventory.items().len(), before);
}

#[test]
fn the_drop_button_drops_only_marked_items() {
    let mut app = App::new();
    app.init_resource::<InventoryModel>()
        .init_resource::<InventoryRequest>()
        .add_message::<GoodsDropped>()
        .add_systems(Update, apply_inventory_request);
    let first = app.world().resource::<InventoryModel>().items()[0].id;
    app.world_mut().resource_mut::<InventoryRequest>().0 = vec![
        InventoryAction::Move(first, ItemPlace::ToDrop),
        InventoryAction::DropMarked,
    ];

    app.update();

    // The dropped goods are announced for the bundles module.
    let dropped: Vec<_> = app
        .world_mut()
        .resource_mut::<bevy::ecs::message::Messages<GoodsDropped>>()
        .drain()
        .collect();
    assert_eq!(dropped.len(), 1);
    assert_eq!(dropped[0].0.items.len(), 1);
    let inventory = app.world().resource::<InventoryModel>();
    assert_eq!(inventory.place_of(first), None);
    assert_eq!(inventory.items().len(), 3);
}

#[test]
fn moving_to_the_same_place_changes_nothing() {
    let mut inventory = InventoryModel::default();
    let before = inventory.clone();
    let id = inventory.items()[0].id;
    assert!(!inventory.move_item(id, ItemPlace::Carried));
    assert_eq!(inventory, before);
}

#[test]
fn gear_slot_save_keys_round_trip() {
    for slot in GearSlot::ALL {
        assert_eq!(GearSlot::from_save_key(slot.save_key()), Some(slot));
    }
}
