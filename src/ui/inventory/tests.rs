use super::*;
use crate::gameplay::inventory::{InventoryAction, InventoryRequest, ItemPlace};
use delta_slayers_ui::CarbonItemDropped;

#[test]
fn resource_amounts_follow_the_model() {
    let mut model = InventoryModel::default();
    model.add_resource_manually(ResourceKind::Stone, 7);
    let mut view_model = InventoryViewModel::default();

    view_model.update(&model, &crate::ui::strings::english_strings());

    assert_eq!(view_model.resource_amount(ResourceKind::Stone), "7");
    assert_eq!(view_model.resource_amount(ResourceKind::Gold), "0");
}

#[test]
fn every_item_stack_gets_its_own_entry() {
    let mut model = InventoryModel::default();
    model.add_item_manually(ItemKind::Flask);
    let mut view_model = InventoryViewModel::default();

    view_model.update(&model, &crate::ui::strings::english_strings());

    let flasks: Vec<_> = view_model
        .items
        .iter()
        .filter(|stack| stack.kind == ItemKind::Flask)
        .collect();
    // The second flask joins the first one's stack.
    assert_eq!(flasks.len(), 1);
    assert_eq!(flasks[0].count, 2);
    assert_eq!(view_model.items.len(), model.items().len());
}

#[test]
fn gear_and_marked_items_are_projected_and_the_drop_grid_grows() {
    let mut model = InventoryModel::default();
    let first = model.items()[0].clone();
    let second = model.items()[1].clone();
    model.move_item(first.id, ItemPlace::Gear(GearSlot::Legs));
    let mut view_model = InventoryViewModel::default();
    let strings = crate::ui::strings::english_strings();

    view_model.update(&model, &strings);
    assert_eq!(
        view_model.placed(ItemSource::Gear(GearSlot::Legs)),
        Some(first.kind)
    );
    assert_eq!(view_model.drop_cells(), 0);

    model.move_item(second.id, ItemPlace::ToDrop);
    view_model.update(&model, &strings);
    assert_eq!(view_model.placed(ItemSource::ToDrop(0)), Some(second.kind));
    assert_eq!(view_model.drop_cells(), 1);
}

#[test]
fn a_dropped_tile_requests_moving_its_item() {
    let mut model = InventoryModel::default();
    let worn = model.items()[3].id;
    model.move_item(worn, ItemPlace::Gear(GearSlot::Neck));
    let mut world = World::new();
    let tile = world
        .spawn(PlacedItem(ItemSource::Gear(GearSlot::Neck)))
        .id();
    let mut state = bevy::ecs::system::SystemState::<Query<&PlacedItem>>::new(&mut world);
    let tiles = state.get(&world).unwrap();
    let mut request = InventoryRequest::default();
    let dropped = CarbonItemDropped {
        target: Entity::PLACEHOLDER,
        item: tile,
    };

    request_item_move(ItemPlace::ToDrop, &dropped, &tiles, &model, &mut request);

    assert_eq!(
        request.0,
        vec![InventoryAction::Move(worn, ItemPlace::ToDrop)]
    );
}

#[test]
fn the_bag_fits_its_items_with_an_empty_row_when_full() {
    // Just enough rows for the items...
    assert_eq!(bag_cells(1, 6), 6);
    assert_eq!(bag_cells(5, 6), 6);
    assert_eq!(bag_cells(7, 6), 12);
    // ...plus an empty row when those rows are full, or the bag is empty.
    assert_eq!(bag_cells(0, 6), 6);
    assert_eq!(bag_cells(6, 6), 12);
    assert_eq!(bag_cells(12, 6), 18);
    assert_eq!(bag_cells(3, 0), 4);
}
