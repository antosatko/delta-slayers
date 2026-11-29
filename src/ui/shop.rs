use bevy::prelude::*;

use crate::gameplay::{
    inventory::{InventoryModel, ResourceKind},
    shop::{BUY_OFFERS, SELL_OFFERS, ShopModel, ShopResult, owned_amount},
};

/// Presentation-only labels derived from `ShopModel` and `InventoryModel`.
#[derive(Resource, Clone, Debug, Default)]
pub(super) struct ShopViewModel {
    pub(super) balance_label: String,
    pub(super) status_label: String,
    pub(super) buy_details: Vec<String>,
    pub(super) sell_details: Vec<String>,
}

impl ShopViewModel {
    fn update(&mut self, shop: &ShopModel, inventory: &InventoryModel) {
        self.balance_label = format!("{} gold", inventory.resource_amount(ResourceKind::Gold));
        self.status_label = status_label(shop.last_result());
        self.buy_details = BUY_OFFERS
            .iter()
            .enumerate()
            .map(|(index, offer)| match shop.stock(index).unwrap_or(0) {
                0 => "Sold out".to_owned(),
                stock => format!("{} gold · {} left", offer.price, stock),
            })
            .collect();
        self.sell_details = SELL_OFFERS
            .iter()
            .map(|offer| {
                format!(
                    "{} gold · {} owned",
                    offer.price,
                    owned_amount(inventory, offer.good)
                )
            })
            .collect();
    }
}

fn status_label(result: Option<ShopResult>) -> String {
    match result {
        None => "Choose something to buy or sell.".to_owned(),
        Some(ShopResult::Bought { good, price }) => {
            format!("Bought 1 {} for {} gold.", good.name(), price)
        }
        Some(ShopResult::Sold { good, price }) => {
            format!("Sold 1 {} for {} gold.", good.name(), price)
        }
        Some(ShopResult::NotEnoughGold { good, price }) => {
            format!("Not enough gold: {} costs {}.", good.name(), price)
        }
        Some(ShopResult::OutOfStock(good)) => format!("{} is sold out.", good.name()),
        Some(ShopResult::NothingToSell(good)) => {
            format!("You are not carrying any {}.", good.name())
        }
        Some(ShopResult::UnknownOffer) => "That offer is no longer available.".to_owned(),
        Some(ShopResult::NotAtShop) => "Step inside the shop to trade.".to_owned(),
    }
}

#[derive(Component, Clone, Copy, Default)]
pub(super) struct ShopBalanceText;

#[derive(Component, Clone, Copy, Default)]
pub(super) struct ShopStatusText;

/// Detail label for `BUY_OFFERS[index]`.
#[derive(Component, Clone, Copy, Default)]
pub(super) struct ShopBuyDetailText(pub(super) usize);

/// Detail label for `SELL_OFFERS[index]`.
#[derive(Component, Clone, Copy, Default)]
pub(super) struct ShopSellDetailText(pub(super) usize);

type BalanceFilter = (With<ShopBalanceText>, Without<ShopStatusText>);
type StatusFilter = (With<ShopStatusText>, Without<ShopBalanceText>);

/// Projects shop and inventory state into the shop panel's labels.
pub(super) fn sync_shop_view_model(
    shop: Res<ShopModel>,
    inventory: Res<InventoryModel>,
    mut view_model: ResMut<ShopViewModel>,
    mut balance_labels: Query<&mut Text, BalanceFilter>,
    mut status_labels: Query<&mut Text, StatusFilter>,
    mut buy_labels: Query<
        (&ShopBuyDetailText, &mut Text),
        (
            Without<ShopBalanceText>,
            Without<ShopStatusText>,
            Without<ShopSellDetailText>,
        ),
    >,
    mut sell_labels: Query<
        (&ShopSellDetailText, &mut Text),
        (
            Without<ShopBalanceText>,
            Without<ShopStatusText>,
            Without<ShopBuyDetailText>,
        ),
    >,
) {
    view_model.update(&shop, &inventory);

    for mut text in &mut balance_labels {
        set_text(&mut text, &view_model.balance_label);
    }
    for mut text in &mut status_labels {
        set_text(&mut text, &view_model.status_label);
    }
    for (detail, mut text) in &mut buy_labels {
        if let Some(label) = view_model.buy_details.get(detail.0) {
            set_text(&mut text, label);
        }
    }
    for (detail, mut text) in &mut sell_labels {
        if let Some(label) = view_model.sell_details.get(detail.0) {
            set_text(&mut text, label);
        }
    }
}

fn set_text(text: &mut Text, value: &str) {
    if text.0 != value {
        text.0 = value.to_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::shop::ShopAction;

    #[test]
    fn view_model_reflects_balance_stock_and_last_result() {
        let mut shop = ShopModel::default();
        let mut inventory = InventoryModel::default();
        inventory.add_resource_manually(ResourceKind::Gold, 10);
        shop.apply(ShopAction::Buy(0), &mut inventory);

        let mut view_model = ShopViewModel::default();
        view_model.update(&shop, &inventory);

        assert_eq!(view_model.balance_label, "8 gold");
        assert_eq!(view_model.status_label, "Bought 1 Wood for 2 gold.");
        assert_eq!(view_model.buy_details[0], "2 gold · 19 left");
        assert_eq!(view_model.sell_details[0], "1 gold · 1 owned");
        assert_eq!(view_model.buy_details.len(), BUY_OFFERS.len());
        assert_eq!(view_model.sell_details.len(), SELL_OFFERS.len());
    }
}
