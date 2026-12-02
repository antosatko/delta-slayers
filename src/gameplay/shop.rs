//! Merchant catalog, session stock, buy/sell rules, and shop requests.

use bevy::prelude::*;

use crate::gameplay::{
    inventory::{InventoryModel, ItemKind, ResourceKind},
    notifications::GameNotice,
    zones::{NearbyZone, ZoneKind},
};

/// Something the shop can buy from or sell to the player. Gold is the
/// currency and is never traded as a good.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShopGood {
    Resource(ResourceKind),
    Item(ItemKind),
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
        // Free and plentiful for now, to test a growing inventory.
        good: ShopGood::Item(ItemKind::Flask),
        price: 0,
        initial_stock: 200,
    },
    BuyOffer {
        good: ShopGood::Item(ItemKind::Bolas),
        price: 35,
        initial_stock: 1,
    },
    BuyOffer {
        good: ShopGood::Item(ItemKind::Cleaver),
        price: 40,
        initial_stock: 1,
    },
];

pub const SELL_OFFERS: [SellOffer; 6] = [
    SellOffer {
        good: ShopGood::Resource(ResourceKind::Wood),
        price: 1,
    },
    SellOffer {
        good: ShopGood::Resource(ResourceKind::Stone),
        price: 2,
    },
    SellOffer {
        good: ShopGood::Item(ItemKind::Flask),
        price: 8,
    },
    SellOffer {
        good: ShopGood::Item(ItemKind::Bolas),
        price: 20,
    },
    SellOffer {
        good: ShopGood::Item(ItemKind::Cleaver),
        price: 22,
    },
    SellOffer {
        good: ShopGood::Item(ItemKind::GoldenFork),
        price: 30,
    },
];

/// Outcome of a shop request. Every outcome is announced as a `GameNotice`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShopResult {
    /// `count` units bought for `price` gold in all.
    Bought {
        good: ShopGood,
        price: u32,
        count: u32,
    },
    /// `count` units sold for `price` gold in all.
    Sold {
        good: ShopGood,
        price: u32,
        count: u32,
    },
    NotEnoughGold {
        good: ShopGood,
        price: u32,
    },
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
    /// Sell the carried item instance with this ID at its kind's sell price.
    SellItem(u64),
}

/// UI enqueues a shop action here with how many times to repeat it (one, or
/// ten or a hundred with a bulk modifier); `apply_shop_request` carries it
/// out.
#[derive(Resource, Default)]
pub struct ShopRequest(pub Option<(ShopAction, u32)>);

/// Authoritative merchant state. Stock lasts for the current game session and
/// is not saved.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct ShopModel {
    stock: [u32; BUY_OFFERS.len()],
}

impl Default for ShopModel {
    fn default() -> Self {
        Self {
            stock: BUY_OFFERS.map(|offer| offer.initial_stock),
        }
    }
}

impl ShopModel {
    pub fn stock(&self, index: usize) -> Option<u32> {
        self.stock.get(index).copied()
    }

    /// Repeats `action` up to `times`, stopping at the first trade that
    /// fails. Reports the trades made together (count and total price), or
    /// the failure if none was made.
    pub fn apply_many(
        &mut self,
        action: ShopAction,
        times: u32,
        inventory: &mut InventoryModel,
    ) -> ShopResult {
        let mut done: Option<ShopResult> = None;
        for _ in 0..times.max(1) {
            let result = self.apply(action, inventory);
            done = Some(match (done, result) {
                (
                    Some(ShopResult::Bought { good, price, count }),
                    ShopResult::Bought { price: more, .. },
                ) => ShopResult::Bought {
                    good,
                    price: price + more,
                    count: count + 1,
                },
                (
                    Some(ShopResult::Sold { good, price, count }),
                    ShopResult::Sold { price: more, .. },
                ) => ShopResult::Sold {
                    good,
                    price: price + more,
                    count: count + 1,
                },
                (Some(made), _) => return made,
                (None, result) => result,
            });
            if !matches!(
                done,
                Some(ShopResult::Bought { .. } | ShopResult::Sold { .. })
            ) {
                break;
            }
        }
        done.unwrap_or(ShopResult::UnknownOffer)
    }

    pub fn apply(&mut self, action: ShopAction, inventory: &mut InventoryModel) -> ShopResult {
        match action {
            ShopAction::Buy(index) => self.buy(index, inventory),
            ShopAction::Sell(index) => sell(index, inventory),
            ShopAction::SellItem(id) => sell_item(id, inventory),
        }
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
            count: 1,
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
        count: 1,
    }
}

fn sell_item(id: u64, inventory: &mut InventoryModel) -> ShopResult {
    let Some(kind) = inventory
        .items()
        .iter()
        .find(|item| item.id == id)
        .map(|item| item.kind)
    else {
        return ShopResult::UnknownOffer;
    };
    let good = ShopGood::Item(kind);
    let Some(price) = sell_price(good) else {
        return ShopResult::UnknownOffer;
    };
    inventory.leave_item(id);
    inventory.add_resource_manually(ResourceKind::Gold, price);
    ShopResult::Sold {
        good,
        price,
        count: 1,
    }
}

/// What the merchant pays for one unit of `good`, if it buys that good.
pub fn sell_price(good: ShopGood) -> Option<u32> {
    SELL_OFFERS
        .iter()
        .find(|offer| offer.good == good)
        .map(|offer| offer.price)
}

/// Number of units of `good` the player currently carries.
pub fn owned_amount(inventory: &InventoryModel, good: ShopGood) -> u32 {
    match good {
        ShopGood::Resource(kind) => inventory.resource_amount(kind),
        ShopGood::Item(kind) => inventory.carried_count(kind),
    }
}

/// Carries out queued shop actions. Trades require the player to be standing
/// in the shop's trigger box.
pub(crate) fn apply_shop_request(
    mut request: ResMut<ShopRequest>,
    nearby: Res<NearbyZone>,
    mut shop: ResMut<ShopModel>,
    mut inventory: ResMut<InventoryModel>,
    mut notices: MessageWriter<GameNotice>,
) {
    let Some((action, times)) = request.0.take() else {
        return;
    };
    let result = if nearby.0 == Some(ZoneKind::Shop) {
        shop.apply_many(action, times, &mut inventory)
    } else {
        ShopResult::NotAtShop
    };
    notices.write(GameNotice::Shop(result));
}

/// Restocks the merchant and clears pending requests for each new session.
pub(crate) fn reset_shop(mut shop: ResMut<ShopModel>, mut request: ResMut<ShopRequest>) {
    *shop = ShopModel::default();
    request.0 = None;
}

#[cfg(test)]
mod tests;
