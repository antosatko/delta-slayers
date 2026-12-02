use super::*;

fn index_of_buy(good: ShopGood) -> usize {
    BUY_OFFERS
        .iter()
        .position(|offer| offer.good == good)
        .unwrap()
}

fn index_of_sell(good: ShopGood) -> usize {
    SELL_OFFERS
        .iter()
        .position(|offer| offer.good == good)
        .unwrap()
}

#[test]
fn buying_spends_gold_reduces_stock_and_adds_the_good() {
    let mut shop = ShopModel::default();
    let mut inventory = InventoryModel::default();
    inventory.add_resource_manually(ResourceKind::Gold, 100);
    let bolas = ShopGood::Item(ItemKind::Bolas);
    let index = index_of_buy(bolas);
    let before = owned_amount(&inventory, bolas);

    let result = shop.apply(ShopAction::Buy(index), &mut inventory);

    assert_eq!(
        result,
        ShopResult::Bought {
            good: bolas,
            price: 35,
            count: 1,
        }
    );
    assert_eq!(inventory.resource_amount(ResourceKind::Gold), 65);
    assert_eq!(owned_amount(&inventory, bolas), before + 1);
    assert_eq!(shop.stock(index), Some(0));
}

#[test]
fn bulk_trades_repeat_until_one_fails() {
    let mut shop = ShopModel::default();
    let mut inventory = InventoryModel::default();
    let flask = ShopGood::Item(ItemKind::Flask);
    let index = index_of_buy(flask);

    let bought = shop.apply_many(ShopAction::Buy(index), 10, &mut inventory);
    assert_eq!(
        bought,
        ShopResult::Bought {
            good: flask,
            price: 0,
            count: 10
        }
    );
    assert_eq!(owned_amount(&inventory, flask), 11);

    // Only 11 flasks to sell: a hundred sells all of them.
    let sold = shop.apply_many(ShopAction::Sell(index_of_sell(flask)), 100, &mut inventory);
    assert_eq!(
        sold,
        ShopResult::Sold {
            good: flask,
            price: 88,
            count: 11
        }
    );
    assert_eq!(owned_amount(&inventory, flask), 0);

    // Nothing left: the failure is reported.
    let none = shop.apply_many(ShopAction::Sell(index_of_sell(flask)), 10, &mut inventory);
    assert_eq!(none, ShopResult::NothingToSell(flask));
}

#[test]
fn buying_without_enough_gold_changes_nothing() {
    let mut shop = ShopModel::default();
    let mut inventory = InventoryModel::default();
    inventory.add_resource_manually(ResourceKind::Gold, 1);
    let before = inventory.clone();
    let wood = ShopGood::Resource(ResourceKind::Wood);

    let result = shop.apply(ShopAction::Buy(index_of_buy(wood)), &mut inventory);

    assert_eq!(
        result,
        ShopResult::NotEnoughGold {
            good: wood,
            price: 2
        }
    );
    assert_eq!(inventory, before);
    assert_eq!(shop.stock(index_of_buy(wood)), Some(20));
}

#[test]
fn sold_out_offers_cannot_be_bought() {
    let mut shop = ShopModel::default();
    let mut inventory = InventoryModel::default();
    inventory.add_resource_manually(ResourceKind::Gold, 1000);
    let cleaver = ShopGood::Item(ItemKind::Cleaver);
    let index = index_of_buy(cleaver);

    assert!(matches!(
        shop.apply(ShopAction::Buy(index), &mut inventory),
        ShopResult::Bought { .. }
    ));
    assert_eq!(
        shop.apply(ShopAction::Buy(index), &mut inventory),
        ShopResult::OutOfStock(cleaver)
    );
    assert_eq!(inventory.resource_amount(ResourceKind::Gold), 960);
}

#[test]
fn selling_from_a_stack_sells_one_item() {
    let mut shop = ShopModel::default();
    let mut inventory = InventoryModel::default();
    let flasks = inventory.items()[2].id;
    assert_eq!(inventory.add_item_manually(ItemKind::Flask), flasks);

    let result = shop.apply(ShopAction::SellItem(flasks), &mut inventory);

    assert_eq!(
        result,
        ShopResult::Sold {
            good: ShopGood::Item(ItemKind::Flask),
            price: 8,
            count: 1,
        }
    );
    assert_eq!(inventory.carried_count(ItemKind::Flask), 1);
    assert!(inventory.items().iter().any(|item| item.id == flasks));
    assert_eq!(inventory.resource_amount(ResourceKind::Gold), 8);

    shop.apply(ShopAction::SellItem(flasks), &mut inventory);

    assert!(inventory.items().iter().all(|item| item.id != flasks));
}

#[test]
fn selling_an_item_that_is_no_longer_carried_changes_nothing() {
    let mut shop = ShopModel::default();
    let mut inventory = InventoryModel::default();
    let before = inventory.clone();

    assert_eq!(
        shop.apply(ShopAction::SellItem(999), &mut inventory),
        ShopResult::UnknownOffer
    );
    assert_eq!(inventory, before);
}

#[test]
fn selling_removes_one_unit_and_pays_gold() {
    let mut shop = ShopModel::default();
    let mut inventory = InventoryModel::default();
    let fork = ShopGood::Item(ItemKind::GoldenFork);

    let result = shop.apply(ShopAction::Sell(index_of_sell(fork)), &mut inventory);

    assert_eq!(
        result,
        ShopResult::Sold {
            good: fork,
            price: 30,
            count: 1,
        }
    );
    assert_eq!(owned_amount(&inventory, fork), 0);
    assert_eq!(inventory.resource_amount(ResourceKind::Gold), 30);
}

#[test]
fn selling_something_not_carried_is_rejected() {
    let mut shop = ShopModel::default();
    let mut inventory = InventoryModel::default();
    let stone = ShopGood::Resource(ResourceKind::Stone);

    let result = shop.apply(ShopAction::Sell(index_of_sell(stone)), &mut inventory);

    assert_eq!(result, ShopResult::NothingToSell(stone));
    assert_eq!(inventory.resource_amount(ResourceKind::Gold), 0);
}

#[test]
fn out_of_range_offers_are_rejected() {
    let mut shop = ShopModel::default();
    let mut inventory = InventoryModel::default();

    assert_eq!(
        shop.apply(ShopAction::Buy(BUY_OFFERS.len()), &mut inventory),
        ShopResult::UnknownOffer
    );
    assert_eq!(
        shop.apply(ShopAction::Sell(SELL_OFFERS.len()), &mut inventory),
        ShopResult::UnknownOffer
    );
}

#[test]
fn requests_outside_the_shop_zone_are_rejected() {
    let mut app = App::new();
    app.add_message::<GameNotice>()
        .init_resource::<ShopModel>()
        .init_resource::<InventoryModel>()
        .init_resource::<NearbyZone>()
        .insert_resource(ShopRequest(Some((ShopAction::Sell(0), 1))))
        .add_systems(Update, apply_shop_request);

    app.update();

    let notices: Vec<_> = app
        .world_mut()
        .resource_mut::<bevy::ecs::message::Messages<GameNotice>>()
        .drain()
        .collect();
    assert_eq!(notices, vec![GameNotice::Shop(ShopResult::NotAtShop)]);
    assert!(app.world().resource::<ShopRequest>().0.is_none());
}
