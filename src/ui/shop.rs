//! Shop ViewModel, label markers, and shop projection.

use bevy::prelude::*;
use delta_slayers_ui::{
    CarbonInline, CarbonReferenceIndex, CarbonReveal, CarbonRichText, CarbonStatus, CarbonStrings,
    CarbonTerm,
};

use crate::{
    gameplay::{
        inventory::{InventoryModel, ResourceKind, format_capacity},
        shop::{BUY_OFFERS, SELL_OFFERS, ShopGood, ShopModel, owned_amount, sell_price},
    },
    ui::{
        inventory::{resource_inline, resource_term},
        strings::{item_key, number},
    },
};

/// Word slots in a shop caption ("20 left, +0.98 capacity").
pub(super) const SHOP_DETAIL_SLOTS: usize = 6;
/// Word slots in a trade button ("−12 ⦿", or "Not wanted").
pub(super) const SHOP_BUTTON_SLOTS: usize = 3;

/// A shop label that projection fills.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ShopLabel {
    /// The player's gold, in the summary strip.
    #[default]
    Balance,
    /// Button of `BUY_OFFERS[index]`: what buying costs.
    BuyButton(usize),
    /// Caption of `BUY_OFFERS[index]`: stock and capacity change.
    BuyDetail(usize),
    /// Button of `SELL_OFFERS[index]`: what selling earns.
    SellButton(usize),
    /// Caption of `SELL_OFFERS[index]`: amount owned and capacity change.
    SellDetail(usize),
    /// Button of carried item `index`.
    SellItemButton(usize),
}

/// The button and caption of one offer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct OfferLabels {
    pub(super) button: CarbonRichText,
    pub(super) detail: CarbonRichText,
}

/// Presentation-only labels derived from `ShopModel` and `InventoryModel`.
///
/// Trade buttons show the gold that changes hands as a signed amount and
/// the coin icon: buying in the danger colour ("−12"), selling in the
/// positive colour ("+5"). Resource captions show the change in carried
/// capacity the same way: more weight in the danger colour ("+0.98"), less
/// in the positive colour ("−0.99"); the change is net of the coins paid or
/// received, since gold has weight too. Item tiles keep their caption strip
/// to one row over the artwork: merchant items show only their stock beside
/// the name, and carried items no caption.
#[derive(Resource, Clone, Debug, Default)]
pub(super) struct ShopViewModel {
    pub(super) balance_label: CarbonRichText,
    pub(super) buy: Vec<OfferLabels>,
    pub(super) sell: Vec<OfferLabels>,
    /// Sell button per carried item instance, in `InventoryModel::items` order.
    pub(super) sell_items: Vec<CarbonRichText>,
}

/// Capacity a shop good takes, in capacity subunits.
fn good_weight(good: ShopGood) -> i64 {
    i64::from(match good {
        ShopGood::Resource(kind) => kind.capacity_subunits_per_unit(),
        ShopGood::Item(kind) => kind.capacity_subunits(),
    })
}

/// Capacity change of receiving `good` and paying `price` gold; negative for
/// the reverse trade.
fn trade_weight(good: ShopGood, price: u32) -> i64 {
    good_weight(good) - i64::from(price) * good_weight(ShopGood::Resource(ResourceKind::Gold))
}

/// A signed amount coloured by whether it is good for the player.
fn signed(amount: i64, text: String, good_when_positive: bool) -> CarbonInline {
    let sign = if amount >= 0 { '+' } else { '\u{2212}' };
    let status = if (amount >= 0) == good_when_positive {
        CarbonStatus::Positive
    } else {
        CarbonStatus::Danger
    };
    CarbonInline::Status(format!("{sign}{text}"), status)
}

/// A capacity change: more weight is bad for the player.
fn capacity_change(subunits: i64) -> CarbonInline {
    signed(
        subunits,
        format_capacity(subunits.unsigned_abs().min(u64::from(u32::MAX)) as u32),
        false,
    )
}

impl ShopViewModel {
    fn update(&mut self, shop: &ShopModel, inventory: &InventoryModel, strings: &CarbonStrings) {
        let rich = |key: &str, args: &[(&str, CarbonInline)]| {
            strings.rich(
                key,
                &CarbonReferenceIndex::default(),
                &CarbonReveal::default(),
                args,
            )
        };
        let plain = |key: &str| CarbonRichText(vec![CarbonInline::text(strings.text(key))]);
        // The coin on buttons explains nothing on hover, so clicks reach the
        // button.
        let coin = CarbonInline::Term(CarbonTerm {
            reference: None,
            ..resource_term(ResourceKind::Gold, strings)
        });
        let gold = |amount: i64| {
            rich(
                "shop.price",
                &[
                    ("price", signed(amount, amount.abs().to_string(), true)),
                    ("gold", coin.clone()),
                ],
            )
        };

        self.balance_label = rich(
            "shop.price",
            &[
                (
                    "price",
                    number(inventory.resource_amount(ResourceKind::Gold)),
                ),
                ("gold", resource_inline(ResourceKind::Gold, strings)),
            ],
        );
        self.buy = BUY_OFFERS
            .iter()
            .enumerate()
            .map(|(index, offer)| OfferLabels {
                button: gold(-i64::from(offer.price)),
                detail: match (shop.stock(index).unwrap_or(0), offer.good) {
                    (0, _) => plain("shop.sold_out"),
                    // Items show their amount as every item tile does.
                    (stock, ShopGood::Item(_)) => CarbonRichText(vec![number(stock)]),
                    (stock, ShopGood::Resource(_)) => rich(
                        "shop.stock_left",
                        &[
                            ("stock", number(stock)),
                            (
                                "capacity",
                                capacity_change(trade_weight(offer.good, offer.price)),
                            ),
                        ],
                    ),
                },
            })
            .collect();
        self.sell = SELL_OFFERS
            .iter()
            .map(|offer| OfferLabels {
                button: gold(i64::from(offer.price)),
                detail: rich(
                    "shop.owned",
                    &[
                        ("owned", number(owned_amount(inventory, offer.good))),
                        (
                            "capacity",
                            capacity_change(-trade_weight(offer.good, offer.price)),
                        ),
                    ],
                ),
            })
            .collect();
        self.sell_items = inventory
            .items()
            .iter()
            .map(|item| match sell_price(ShopGood::Item(item.kind)) {
                Some(price) => gold(i64::from(price)),
                None => plain("shop.not_wanted"),
            })
            .collect();
    }

    fn label(&self, label: ShopLabel) -> Option<&CarbonRichText> {
        match label {
            ShopLabel::Balance => Some(&self.balance_label),
            ShopLabel::BuyButton(index) => self.buy.get(index).map(|labels| &labels.button),
            ShopLabel::BuyDetail(index) => self.buy.get(index).map(|labels| &labels.detail),
            ShopLabel::SellButton(index) => self.sell.get(index).map(|labels| &labels.button),
            ShopLabel::SellDetail(index) => self.sell.get(index).map(|labels| &labels.detail),
            ShopLabel::SellItemButton(index) => self.sell_items.get(index),
        }
    }
}

/// A shop good in running text: resources are highlighted terms, items plain names.
pub(super) fn good_inline(good: ShopGood, strings: &CarbonStrings) -> CarbonInline {
    match good {
        ShopGood::Resource(kind) => resource_inline(kind, strings),
        ShopGood::Item(kind) => CarbonInline::text(strings.text(item_key(kind))),
    }
}

/// Projects shop and inventory state into the shop panel's labels.
pub(super) fn sync_shop_view_model(
    shop: Res<ShopModel>,
    inventory: Res<InventoryModel>,
    strings: Res<CarbonStrings>,
    mut view_model: ResMut<ShopViewModel>,
    mut labels: Query<(&ShopLabel, &mut CarbonRichText)>,
    added: Query<(), Added<ShopLabel>>,
) {
    if !shop.is_changed() && !inventory.is_changed() && !strings.is_changed() && added.is_empty() {
        return;
    }
    view_model.update(&shop, &inventory, &strings);
    for (label, mut text) in &mut labels {
        if let Some(value) = view_model.label(*label)
            && *text != *value
        {
            *text = value.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::shop::ShopAction;

    fn status_of(text: &CarbonRichText) -> Vec<CarbonStatus> {
        text.0
            .iter()
            .filter_map(|inline| match inline {
                CarbonInline::Status(_, status) => Some(*status),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn view_model_reflects_balance_and_stock() {
        let mut shop = ShopModel::default();
        let mut inventory = InventoryModel::default();
        inventory.add_resource_manually(ResourceKind::Gold, 10);
        shop.apply(ShopAction::Buy(0), &mut inventory);

        let mut view_model = ShopViewModel::default();
        view_model.update(&shop, &inventory, &crate::ui::strings::english_strings());

        assert_eq!(view_model.balance_label.plain_text(), "8 Gold");
        // Wood costs 2 gold: one wood weighs 1.00, two coins 0.02.
        assert_eq!(view_model.buy[0].button.plain_text(), "\u{2212}2 Gold");
        assert_eq!(
            view_model.buy[0].detail.plain_text(),
            "19 left, +0.98 capacity"
        );
        assert_eq!(view_model.sell[0].button.plain_text(), "+1 Gold");
        assert_eq!(
            view_model.sell[0].detail.plain_text(),
            "1 owned, \u{2212}0.99 capacity"
        );
        assert_eq!(view_model.buy.len(), BUY_OFFERS.len());
        assert_eq!(view_model.sell.len(), SELL_OFFERS.len());
        assert_eq!(view_model.sell_items.len(), inventory.items().len());
        // The starter loadout's first item is the golden fork, which sells for 30.
        assert_eq!(view_model.sell_items[0].plain_text(), "+30 Gold");
        // Merchant items show only their stock, beside the name.
        assert_eq!(view_model.buy[2].detail.plain_text(), "200");
    }

    #[test]
    fn costs_and_added_weight_are_danger_and_gains_are_positive() {
        let mut view_model = ShopViewModel::default();
        view_model.update(
            &ShopModel::default(),
            &InventoryModel::default(),
            &crate::ui::strings::english_strings(),
        );

        assert_eq!(status_of(&view_model.buy[0].button), [CarbonStatus::Danger]);
        assert_eq!(status_of(&view_model.buy[0].detail), [CarbonStatus::Danger]);
        assert_eq!(
            status_of(&view_model.sell[0].button),
            [CarbonStatus::Positive]
        );
        assert_eq!(
            status_of(&view_model.sell[0].detail),
            [CarbonStatus::Positive]
        );
    }

    #[test]
    fn sold_out_offers_say_so() {
        let mut shop = ShopModel::default();
        let mut inventory = InventoryModel::default();
        inventory.add_resource_manually(ResourceKind::Gold, 1_000);
        // Bolas have a stock of one.
        shop.apply(ShopAction::Buy(3), &mut inventory);

        let mut view_model = ShopViewModel::default();
        view_model.update(&shop, &inventory, &crate::ui::strings::english_strings());

        assert_eq!(view_model.buy[3].detail.plain_text(), "Sold out");
    }
}
