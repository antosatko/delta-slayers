//! Item cards: the reference card shown when an item is hovered or focused,
//! anywhere it appears (the bag, gear slots, the drop grid, the shop).
//!
//! A card shows the item's name in its rarity colour, "<Rarity> item", a
//! description and its effects (strings under `item.<kind>`), and a facts
//! table with rarity, capacity, and stats from `ItemKind` game data.

use bevy::prelude::*;
use delta_slayers_ui::{
    CarbonHighlight, CarbonIcon, CarbonInline, CarbonReference, CarbonReferenceTrigger,
    CarbonRichText, Markup, MarkupContext, ReferenceDetails, ReferenceText,
};

use crate::{
    gameplay::inventory::{ItemKind, Rarity, format_capacity},
    ui::inventory::{InventoryViewModel, ItemSource},
};

/// The card of every item kind, in `ItemKind::ALL` order.
static ITEM_CARDS: [CarbonReference; 4] = [
    item_card(ItemKind::ALL[0], item_details::<0>),
    item_card(ItemKind::ALL[1], item_details::<1>),
    item_card(ItemKind::ALL[2], item_details::<2>),
    item_card(ItemKind::ALL[3], item_details::<3>),
];

/// The card of `kind`.
pub(super) fn item_reference(kind: ItemKind) -> CarbonReference {
    let index = ItemKind::ALL
        .iter()
        .position(|candidate| *candidate == kind)
        .unwrap_or_default();
    ITEM_CARDS[index]
}

/// Strings key under which an item's text lives.
const fn strings_key(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Bolas => "item.bolaso",
        ItemKind::Cleaver => "item.sekacek",
        ItemKind::Flask => "item.lahvicka",
        ItemKind::GoldenFork => "item.vidlicka",
    }
}

pub(super) const fn rarity_highlight(rarity: Rarity) -> CarbonHighlight {
    match rarity {
        Rarity::Common => CarbonHighlight::Common,
        Rarity::Uncommon => CarbonHighlight::Uncommon,
        Rarity::Rare => CarbonHighlight::Rare,
        Rarity::Epic => CarbonHighlight::Epic,
    }
}

const fn item_card(
    kind: ItemKind,
    details: fn(&ReferenceText<'_>) -> ReferenceDetails,
) -> CarbonReference {
    CarbonReference {
        details: Some(details),
        ..CarbonReference::localized(
            strings_key(kind),
            CarbonIcon::Inventory,
            rarity_highlight(kind.rarity()),
        )
    }
}

/// The game-data part of item `ItemKind::ALL[INDEX]`'s card.
fn item_details<const INDEX: usize>(text: &ReferenceText<'_>) -> ReferenceDetails {
    details_of(ItemKind::ALL[INDEX], text)
}

fn details_of(kind: ItemKind, text: &ReferenceText<'_>) -> ReferenceDetails {
    let strings = text.strings;
    let rarity = strings.text(&format!("item.rarity.{}", kind.rarity().key()));
    let markup = MarkupContext {
        index: text.index,
        reveal: text.reveal,
        args: &[],
        shared: strings.shared_arguments(),
    };
    let paragraphs = strings
        .list(&format!("{}.effects", strings_key(kind)))
        .iter()
        .map(|effect| {
            let effect: CarbonRichText = Markup::parse(effect).render(&markup);
            strings.rich(
                "item.effect",
                text.index,
                text.reveal,
                &[("effect", CarbonInline::text(effect.plain_text()))],
            )
        })
        .collect();
    let mut facts = vec![
        (strings.text("item.rarity_label"), rarity.clone()),
        (
            strings.text("item.capacity"),
            format_capacity(kind.capacity_subunits()),
        ),
    ];
    facts.extend(kind.stats().iter().map(|(stat, amount)| {
        let sign = if *amount >= 0 { "+" } else { "\u{2212}" };
        (
            strings.text(&format!("item.stat.{}", stat.key())),
            format!("{sign}{}", amount.unsigned_abs()),
        )
    }));
    ReferenceDetails {
        category: Some(strings.plain("item.category", &[("rarity", CarbonInline::text(rarity))])),
        paragraphs,
        facts_title: Some(strings.text("item.facts_title")),
        facts,
    }
}

/// Shows the card of the item at `ItemSource` when this node is hovered or
/// focused. Put it on a tile whose item changes; `sync_item_cards` keeps
/// the node's `CarbonReferenceTrigger` on the current item.
#[derive(Component, Clone, Copy, Debug, Default)]
#[require(CarbonReferenceTrigger)]
pub(super) struct ItemCard(pub(super) ItemSource);

/// Points every `ItemCard` at its current item's card, or none while empty.
pub(super) fn sync_item_cards(
    view_model: Res<InventoryViewModel>,
    mut cards: Query<(&ItemCard, &mut CarbonReferenceTrigger)>,
    added: Query<(), Added<ItemCard>>,
) {
    if !view_model.is_changed() && added.is_empty() {
        return;
    }
    for (card, mut trigger) in &mut cards {
        let wanted = CarbonReferenceTrigger(view_model.placed(card.0).map(item_reference));
        trigger.set_if_neq(wanted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::strings::TestText;

    #[test]
    fn every_item_has_a_card_in_its_rarity_colour() {
        for (index, kind) in ItemKind::ALL.into_iter().enumerate() {
            let card = item_reference(kind);
            assert_eq!(card.strings_key(), Some(strings_key(kind)));
            assert_eq!(card.highlight, rarity_highlight(kind.rarity()));
            assert_eq!(ITEM_CARDS[index].strings_key(), Some(strings_key(kind)));
        }
    }

    #[test]
    fn a_card_shows_name_rarity_effects_capacity_and_stats() {
        let text = TestText::english();
        let resolved = item_reference(ItemKind::GoldenFork).resolve(&text.text());

        assert_eq!(resolved.title, "Golden fork");
        assert_eq!(resolved.category, "Epic item");
        let paragraphs: Vec<_> = resolved
            .paragraphs
            .iter()
            .map(CarbonRichText::plain_text)
            .collect();
        assert_eq!(
            paragraphs,
            [
                "A three-pronged fork of solid gold, far too fine for supper.",
                "Effect: Strikes three times as often as it misses.",
                "Effect: Its shine draws every eye, friend or foe.",
            ]
        );
        assert_eq!(resolved.facts_title, "Item record");
        assert_eq!(
            resolved.facts,
            [
                ("Rarity".to_owned(), "Epic".to_owned()),
                ("Capacity".to_owned(), "4.50".to_owned()),
                ("Attack".to_owned(), "+5".to_owned()),
                ("Luck".to_owned(), "+3".to_owned()),
                ("Defense".to_owned(), "\u{2212}1".to_owned()),
            ]
        );
    }

    #[test]
    fn every_card_fits_the_facts_table() {
        let text = TestText::english();
        for kind in ItemKind::ALL {
            let resolved = item_reference(kind).resolve(&text.text());
            // The card shows up to six fact rows.
            assert!(resolved.facts.len() <= 6, "{kind:?}");
            assert!(!resolved.paragraphs.is_empty(), "{kind:?}");
        }
    }
}
