use bevy::prelude::*;

use crate::gameplay::{
    inventory::{InventoryModel, ItemKind, ResourceKind},
    zones::{NearbyZone, ZoneKind},
};

/// Something the shop can buy from or sell to the player. Gold is the
/// currency and is never traded as a good.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShopGood {
    Resource(ResourceKind),
    Item(ItemKind),
}

impl ShopGood {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Resource(kind) => kind.name(),
            Self::Item(kind) => kind.name(),
        }
    }
}

/// A good the merchant sells, priced in Gold, with a finite starting stock.
#[derive(Clone, Copy, Debug)]
pub struct BuyOffer {
    pub good: ShopGood,
    pub price: u32,
    pub initial_stock: u32,
}

/// A good the merchant accepts from the player, paid in Gold.
#[derive(Clone, Copy, Debug)]
pub struct SellOffer {
    pub good: ShopGood,
    pub price: u32,
}

/// Prototype catalog. Prices are placeholder values, not balanced economy data.
pub const BUY_OFFERS: [BuyOffer; 5] = [
    BuyOffer {
        good: ShopGood::Resource(ResourceKind::Wood),
        price: 2,
        initial_stock: 20,
    },
    BuyOffer {
        good: ShopGood::Resource(ResourceKind::Stone),
        price: 3,
        initial_stock: 20,
    },
    BuyOffer {
        good: ShopGood::Item(ItemKind::Salad),
        price: 15,
        initial_stock: 3,
    },
    BuyOffer {
        good: ShopGood::Item(ItemKind::Maurice),
        price: 35,
        initial_stock: 1,
    },
    BuyOffer {
        good: ShopGood::Item(ItemKind::Theo),
        price: 40,
        initial_stock: 1,
    },
];

pub const SELL_OFFERS: [SellOffer; 7] = [
    SellOffer {
        good: ShopGood::Resource(ResourceKind::Wood),
        price: 1,
    },
    SellOffer {
        good: ShopGood::Resource(ResourceKind::Stone),
        price: 2,
    },
    SellOffer {
        good: ShopGood::Item(ItemKind::Salad),
        price: 8,
    },
    SellOffer {
        good: ShopGood::Item(ItemKind::Maurice),
        price: 20,
    },
    SellOffer {
        good: ShopGood::Item(ItemKind::Theo),
        price: 22,
    },
    SellOffer {
        good: ShopGood::Item(ItemKind::Scooby),
        price: 25,
    },
    SellOffer {
        good: ShopGood::Item(ItemKind::EvilPup),
        price: 30,
    },
];

/// Outcome of the most recent shop request, kept for player feedback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShopResult {
    Bought { good: ShopGood, price: u32 },
    Sold { good: ShopGood, price: u32 },
    NotEnoughGold { good: ShopGood, price: u32 },
    OutOfStock(ShopGood),
    NothingToSell(ShopGood),
    UnknownOffer,
    NotAtShop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShopAction {
    /// Buy one unit of `BUY_OFFERS[index]`.
    Buy(usize),
    /// Sell one unit of `SELL_OFFERS[index]`.
    Sell(usize),
}

/// UI enqueues shop actions here; `apply_shop_request` carries them out.
#[derive(Resource, Default)]
pub struct ShopRequest(pub Option<ShopAction>);

/// Authoritative merchant state. Stock lasts for the current game session and
/// is not saved.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct ShopModel {
    stock: [u32; BUY_OFFERS.len()],
    last_result: Option<ShopResult>,
}

impl Default for ShopModel {
    fn default() -> Self {
        Self {
            stock: BUY_OFFERS.map(|offer| offer.initial_stock),
            last_result: None,
        }
    }
}

impl ShopModel {
    pub fn stock(&self, index: usize) -> Option<u32> {
        self.stock.get(index).copied()
    }

    pub fn last_result(&self) -> Option<ShopResult> {
        self.last_result
    }

    pub fn apply(&mut self, action: ShopAction, inventory: &mut InventoryModel) -> ShopResult {
        let result = match action {
            ShopAction::Buy(index) => self.buy(index, inventory),
            ShopAction::Sell(index) => sell(index, inventory),
        };
        self.last_result = Some(result);
        result
    }

    fn buy(&mut self, index: usize, inventory: &mut InventoryModel) -> ShopResult {
        let (Some(offer), Some(stock)) = (BUY_OFFERS.get(index), self.stock.get_mut(index)) else {
            return ShopResult::UnknownOffer;
        };
        if *stock == 0 {
            return ShopResult::OutOfStock(offer.good);
        }
        if inventory.resource_amount(ResourceKind::Gold) < offer.price {
            return ShopResult::NotEnoughGold {
                good: offer.good,
                price: offer.price,
            };
        }

        inventory.leave_resource(ResourceKind::Gold, offer.price);
        *stock -= 1;
        // Purchases are manual inventory actions, so they may cause overflow
        // that the player resolves through ordinary inventory actions.
        match offer.good {
            ShopGood::Resource(kind) => inventory.add_resource_manually(kind, 1),
            ShopGood::Item(kind) => {
                inventory.add_item_manually(kind);
            }
        }
        ShopResult::Bought {
            good: offer.good,
            price: offer.price,
        }
    }
}

fn sell(index: usize, inventory: &mut InventoryModel) -> ShopResult {
    let Some(offer) = SELL_OFFERS.get(index) else {
        return ShopResult::UnknownOffer;
    };
    let removed = match offer.good {
        ShopGood::Resource(kind) => inventory.leave_resource(kind, 1) == 1,
        ShopGood::Item(kind) => inventory.leave_item_of_kind(kind).is_some(),
    };
    if !removed {
        return ShopResult::NothingToSell(offer.good);
    }
    inventory.add_resource_manually(ResourceKind::Gold, offer.price);
    ShopResult::Sold {
        good: offer.good,
        price: offer.price,
    }
}

/// Number of units of `good` the player currently carries.
pub fn owned_amount(inventory: &InventoryModel, good: ShopGood) -> u32 {
    match good {
        ShopGood::Resource(kind) => inventory.resource_amount(kind),
        ShopGood::Item(kind) => inventory
            .items()
            .iter()
            .filter(|item| item.kind == kind)
            .count() as u32,
    }
}

/// Carries out queued shop actions. Trades require the player to be standing
/// in the shop's trigger box.
pub(crate) fn apply_shop_request(
    mut request: ResMut<ShopRequest>,
    nearby: Res<NearbyZone>,
    mut shop: ResMut<ShopModel>,
    mut inventory: ResMut<InventoryModel>,
) {
    let Some(action) = request.0.take() else {
        return;
    };
    if nearby.0 != Some(ZoneKind::Shop) {
        shop.last_result = Some(ShopResult::NotAtShop);
        return;
    }
    shop.apply(action, &mut inventory);
}

/// Restocks the merchant and clears pending requests for each new session.
pub(crate) fn reset_shop(mut shop: ResMut<ShopModel>, mut request: ResMut<ShopRequest>) {
    *shop = ShopModel::default();
    request.0 = None;
}

#[cfg(test)]
mod tests {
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
        let salad = ShopGood::Item(ItemKind::Salad);
        let index = index_of_buy(salad);
        let before = owned_amount(&inventory, salad);

        let result = shop.apply(ShopAction::Buy(index), &mut inventory);

        assert_eq!(
            result,
            ShopResult::Bought {
                good: salad,
                price: 15
            }
        );
        assert_eq!(inventory.resource_amount(ResourceKind::Gold), 85);
        assert_eq!(owned_amount(&inventory, salad), before + 1);
        assert_eq!(shop.stock(index), Some(2));
        assert_eq!(shop.last_result(), Some(result));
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
        let theo = ShopGood::Item(ItemKind::Theo);
        let index = index_of_buy(theo);

        assert!(matches!(
            shop.apply(ShopAction::Buy(index), &mut inventory),
            ShopResult::Bought { .. }
        ));
        assert_eq!(
            shop.apply(ShopAction::Buy(index), &mut inventory),
            ShopResult::OutOfStock(theo)
        );
        assert_eq!(inventory.resource_amount(ResourceKind::Gold), 960);
    }

    #[test]
    fn selling_removes_one_unit_and_pays_gold() {
        let mut shop = ShopModel::default();
        let mut inventory = InventoryModel::default();
        let pup = ShopGood::Item(ItemKind::EvilPup);

        let result = shop.apply(ShopAction::Sell(index_of_sell(pup)), &mut inventory);

        assert_eq!(
            result,
            ShopResult::Sold {
                good: pup,
                price: 30
            }
        );
        assert_eq!(owned_amount(&inventory, pup), 0);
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
        app.init_resource::<ShopModel>()
            .init_resource::<InventoryModel>()
            .init_resource::<NearbyZone>()
            .insert_resource(ShopRequest(Some(ShopAction::Sell(0))))
            .add_systems(Update, apply_shop_request);

        app.update();

        assert_eq!(
            app.world().resource::<ShopModel>().last_result(),
            Some(ShopResult::NotAtShop)
        );
        assert!(app.world().resource::<ShopRequest>().0.is_none());
    }
}
