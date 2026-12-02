//! The bundle window's view model: what the bundle next to the player holds
//! and what it weighs. `sync_bundle_view` projects it into the window
//! (`ui/screens/bundle.rs`).

use bevy::prelude::*;
use delta_slayers_ui::CarbonStrings;

use crate::{
    gameplay::{
        bundles::{ItemBundle, NearbyBundle},
        inventory::{InventoryModel, ItemKind, ResourceKind, format_capacity},
        shop::ShopGood,
    },
    ui::strings::number,
};

/// A good's place in the bundle window: shown with its amount while the
/// bundle holds some.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct BundleEntry(pub(super) ShopGood);

impl Default for BundleEntry {
    fn default() -> Self {
        Self(ShopGood::Resource(ResourceKind::Gold))
    }
}

/// The amount caption of a `BundleEntry`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct BundleAmount(pub(super) ShopGood);

impl Default for BundleAmount {
    fn default() -> Self {
        Self(ShopGood::Resource(ResourceKind::Gold))
    }
}

/// Lines of the bundle window's summary.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum BundleText {
    /// What the whole bundle weighs.
    #[default]
    Weight,
    /// Whether all of it fits in the inventory.
    Fit,
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct BundleViewModel {
    /// Amount per good, items in `ItemKind::ALL` order then resources.
    amounts: Vec<(ShopGood, u32)>,
    weight_label: String,
    fit_label: String,
}

impl BundleViewModel {
    fn update(
        &mut self,
        bundle: Option<&ItemBundle>,
        inventory: &InventoryModel,
        strings: &CarbonStrings,
    ) {
        let Some(bundle) = bundle else {
            *self = Self::default();
            return;
        };
        let goods = &bundle.goods;
        self.amounts = ItemKind::ALL
            .into_iter()
            .map(|kind| (ShopGood::Item(kind), goods.item_count(kind)))
            .chain(
                ResourceKind::ALL
                    .into_iter()
                    .map(|kind| (ShopGood::Resource(kind), goods.resource(kind))),
            )
            .collect();
        let weight = goods.capacity_subunits();
        self.weight_label = strings.plain(
            "bundle.weight",
            &[("capacity", number(format_capacity(weight)))],
        );
        self.fit_label = if inventory.fits(goods) {
            strings.text("bundle.fits")
        } else {
            let over = u64::from(inventory.used_capacity_subunits()) + u64::from(weight)
                - u64::from(inventory.max_capacity_subunits);
            strings.plain(
                "bundle.too_heavy",
                &[(
                    "amount",
                    number(format_capacity(over.min(u64::from(u32::MAX)) as u32)),
                )],
            )
        };
    }

    pub(super) fn amount(&self, good: ShopGood) -> u32 {
        self.amounts
            .iter()
            .find(|(candidate, _)| *candidate == good)
            .map_or(0, |(_, amount)| *amount)
    }
}

type EntryFilter = Without<BundleText>;
type AmountFilter = (Without<BundleText>, Without<BundleEntry>);

/// Fills the bundle window from the bundle next to the player: shows the
/// goods it holds with their amounts, its weight, and whether it fits.
pub(super) fn sync_bundle_view(
    nearby: Res<NearbyBundle>,
    bundles: Query<&ItemBundle>,
    inventory: Res<InventoryModel>,
    strings: Res<CarbonStrings>,
    mut view_model: ResMut<BundleViewModel>,
    mut entries: Query<(&BundleEntry, &mut Node, &mut Visibility), EntryFilter>,
    mut amounts: Query<(&BundleAmount, &mut Text), AmountFilter>,
    mut lines: Query<(&BundleText, &mut Text), Without<BundleAmount>>,
    added: Query<(), Or<(Added<BundleEntry>, Added<BundleText>)>>,
) {
    let mut next = view_model.clone();
    next.update(
        nearby.0.and_then(|entity| bundles.get(entity).ok()),
        &inventory,
        &strings,
    );
    if next == *view_model && added.is_empty() {
        return;
    }
    *view_model = next;
    for (entry, mut node, mut visibility) in &mut entries {
        let shown = view_model.amount(entry.0) > 0;
        let display = if shown { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (amount, mut text) in &mut amounts {
        let value = view_model.amount(amount.0).to_string();
        if text.0 != value {
            text.0 = value;
        }
    }
    for (line, mut text) in &mut lines {
        let value = match line {
            BundleText::Weight => &view_model.weight_label,
            BundleText::Fit => &view_model.fit_label,
        };
        if text.0 != *value {
            text.0.clone_from(value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::inventory::Goods;

    #[test]
    fn the_view_lists_amounts_weight_and_fit() {
        let mut goods = Goods::default();
        goods.add_resource(ResourceKind::Wood, 3);
        let mut inventory = InventoryModel::default();
        let flask = inventory.items()[2].id;
        inventory.move_item(flask, crate::gameplay::inventory::ItemPlace::ToDrop);
        goods.merge(inventory.drop_marked());
        let bundle = ItemBundle::for_test(goods);
        let mut view_model = BundleViewModel::default();

        view_model.update(
            Some(&bundle),
            &InventoryModel::default(),
            &crate::ui::strings::english_strings(),
        );

        assert_eq!(view_model.amount(ShopGood::Resource(ResourceKind::Wood)), 3);
        assert_eq!(view_model.amount(ShopGood::Item(ItemKind::Flask)), 1);
        assert_eq!(view_model.amount(ShopGood::Item(ItemKind::Bolas)), 0);
        assert_eq!(
            view_model.weight_label,
            format!(
                "Weighs {}",
                format_capacity(bundle.goods.capacity_subunits())
            )
        );
        assert_eq!(view_model.fit_label, "All of it fits in your inventory.");
    }
}
