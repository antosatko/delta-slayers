use bevy::prelude::*;
use delta_slayers_ui::{CarbonInline, CarbonRichText};

use crate::{
    gameplay::{
        inventory::{InventoryModel, ResourceKind},
        shop::{BUY_OFFERS, SELL_OFFERS, ShopGood, ShopModel, owned_amount, sell_price},
    },
    ui::inventory::resource_inline,
};

/// Word slots in a shop price caption ("12 ⦿, 20 left").
pub(super) const SHOP_DETAIL_SLOTS: usize = 6;

/// Presentation-only labels derived from `ShopModel` and `InventoryModel`.
/// Gold amounts are written as the number followed by the coin icon.
#[derive(Resource, Clone, Debug, Default)]
pub(super) struct ShopViewModel {
    pub(super) balance_label: CarbonRichText,
    pub(super) buy_details: Vec<CarbonRichText>,
    pub(super) sell_details: Vec<CarbonRichText>,
    /// Sale price per carried item instance, in `InventoryModel::items` order.
    pub(super) sell_item_prices: Vec<CarbonRichText>,
}

impl ShopViewModel {
    fn update(&mut self, shop: &ShopModel, inventory: &InventoryModel) {
        self.balance_label = gold_amount(inventory.resource_amount(ResourceKind::Gold), "");
        self.buy_details = BUY_OFFERS
            .iter()
            .enumerate()
            .map(|(index, offer)| match shop.stock(index).unwrap_or(0) {
                0 => CarbonRichText(vec![CarbonInline::text("Sold out")]),
                stock => gold_amount(offer.price, &format!(", {stock} left")),
            })
            .collect();
        self.sell_details = SELL_OFFERS
            .iter()
            .map(|offer| {
                let owned = owned_amount(inventory, offer.good);
                gold_amount(offer.price, &format!(", {owned} owned"))
            })
            .collect();
        self.sell_item_prices = inventory
            .items()
            .iter()
            .map(|item| match sell_price(ShopGood::Item(item.kind)) {
                Some(price) => gold_amount(price, ""),
                None => CarbonRichText(vec![CarbonInline::text("Not wanted")]),
            })
            .collect();
    }
}

/// "`amount` ⦿`suffix`", with the coin as a hoverable Gold term.
fn gold_amount(amount: u32, suffix: &str) -> CarbonRichText {
    let mut line = vec![
        CarbonInline::text(format!("{amount} ")),
        resource_inline(ResourceKind::Gold),
    ];
    if !suffix.is_empty() {
        line.push(CarbonInline::text(suffix));
    }
    CarbonRichText(line)
}

/// A shop good in running text: resources are highlighted terms, items plain names.
pub(super) fn good_inline(good: ShopGood) -> CarbonInline {
    match good {
        ShopGood::Resource(kind) => resource_inline(kind),
        ShopGood::Item(kind) => CarbonInline::text(kind.name()),
    }
}

#[derive(Component, Clone, Copy, Default)]
pub(super) struct ShopBalanceText;

/// Detail label for `BUY_OFFERS[index]`.
#[derive(Component, Clone, Copy, Default)]
pub(super) struct ShopBuyDetailText(pub(super) usize);

/// Detail label for `SELL_OFFERS[index]`.
#[derive(Component, Clone, Copy, Default)]
pub(super) struct ShopSellDetailText(pub(super) usize);

/// Sale price caption on the tile of carried item `index`.
#[derive(Component, Clone, Copy, Default)]
pub(super) struct ShopSellItemText(pub(super) usize);

type BuyFilter = (
    Without<ShopBalanceText>,
    Without<ShopSellDetailText>,
    Without<ShopSellItemText>,
);
type SellFilter = (
    Without<ShopBalanceText>,
    Without<ShopBuyDetailText>,
    Without<ShopSellItemText>,
);
type ItemFilter = (
    Without<ShopBalanceText>,
    Without<ShopBuyDetailText>,
    Without<ShopSellDetailText>,
);

/// Projects shop and inventory state into the shop panel's labels.
pub(super) fn sync_shop_view_model(
    shop: Res<ShopModel>,
    inventory: Res<InventoryModel>,
    mut view_model: ResMut<ShopViewModel>,
    mut balance_labels: Query<&mut CarbonRichText, With<ShopBalanceText>>,
    mut buy_labels: Query<(&ShopBuyDetailText, &mut CarbonRichText), BuyFilter>,
    mut sell_labels: Query<(&ShopSellDetailText, &mut CarbonRichText), SellFilter>,
    mut item_labels: Query<(&ShopSellItemText, &mut CarbonRichText), ItemFilter>,
    added: Query<
        (),
        Or<(
            Added<ShopBalanceText>,
            Added<ShopBuyDetailText>,
            Added<ShopSellDetailText>,
            Added<ShopSellItemText>,
        )>,
    >,
) {
    if !shop.is_changed() && !inventory.is_changed() && added.is_empty() {
        return;
    }
    view_model.update(&shop, &inventory);

    for mut text in &mut balance_labels {
        set_rich_text(&mut text, &view_model.balance_label);
    }
    for (detail, mut text) in &mut buy_labels {
        if let Some(label) = view_model.buy_details.get(detail.0) {
            set_rich_text(&mut text, label);
        }
    }
    for (detail, mut text) in &mut sell_labels {
        if let Some(label) = view_model.sell_details.get(detail.0) {
            set_rich_text(&mut text, label);
        }
    }
    for (slot, mut text) in &mut item_labels {
        if let Some(label) = view_model.sell_item_prices.get(slot.0) {
            set_rich_text(&mut text, label);
        }
    }
}

fn set_rich_text(text: &mut Mut<CarbonRichText>, value: &CarbonRichText) {
    if **text != *value {
        **text = value.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::shop::ShopAction;

    #[test]
    fn view_model_reflects_balance_and_stock() {
        let mut shop = ShopModel::default();
        let mut inventory = InventoryModel::default();
        inventory.add_resource_manually(ResourceKind::Gold, 10);
        shop.apply(ShopAction::Buy(0), &mut inventory);

        let mut view_model = ShopViewModel::default();
        view_model.update(&shop, &inventory);

        assert_eq!(view_model.balance_label.plain_text(), "8 Gold");
        assert_eq!(view_model.buy_details[0].plain_text(), "2 Gold, 19 left");
        assert_eq!(view_model.sell_details[0].plain_text(), "1 Gold, 1 owned");
        assert_eq!(view_model.buy_details.len(), BUY_OFFERS.len());
        assert_eq!(view_model.sell_details.len(), SELL_OFFERS.len());
        assert_eq!(view_model.sell_item_prices.len(), inventory.items().len());
        // The starter loadout's first item is the evil pup, which sells for 30.
        assert_eq!(view_model.sell_item_prices[0].plain_text(), "30 Gold");
    }
}
