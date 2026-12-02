//! Notice wording, the toast queue ViewModel, and toast-slot projection.

use std::collections::VecDeque;

use bevy::{picking::hover::Hovered, prelude::*};
use delta_slayers_ui::{
    CarbonInline, CarbonReferenceIndex, CarbonReveal, CarbonRichText, CarbonStatus, CarbonStrings,
    CarbonToast, ReferenceText,
};

use crate::{
    gameplay::{
        inventory::ResourceKind,
        notifications::{FastTravelBlock, GameNotice, WeightBlock},
        shop::ShopResult,
    },
    ui::{inventory::resource_inline, shop::good_inline, strings::number},
};

/// Number of toast slots authored in the gameplay scene.
pub(super) const NOTIFICATION_SLOTS: usize = 3;
const NOTIFICATION_SECONDS: f32 = 3.5;
/// Word slots per toast; sized for the longest notice plus a repeat count.
pub(super) const NOTIFICATION_WORD_SLOTS: usize = 18;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Toast {
    pub(super) status: CarbonStatus,
    pub(super) text: CarbonRichText,
    /// `text` with the repeat count, as shown.
    pub(super) label: CarbonRichText,
    pub(super) repeats: u32,
    pub(super) remaining_seconds: f32,
}

/// `text` followed by the repeat count when the notice repeated.
fn with_repeats(text: &CarbonRichText, repeats: u32, context: &ReferenceText) -> CarbonRichText {
    let mut label = text.clone();
    if repeats > 1 {
        label
            .0
            .extend(notice_line(context, "repeats", &[("count", number(repeats))]).0);
    }
    label
}

/// Toasts currently on screen, newest first. Display-only state derived from
/// `GameNotice` messages.
#[derive(Resource, Debug, Default)]
pub(super) struct NotificationViewModel {
    pub(super) toasts: VecDeque<Toast>,
}

impl NotificationViewModel {
    fn push(&mut self, notice: GameNotice, context: &ReferenceText) {
        let (status, text) = describe(notice, context);
        // Repeating the newest notice refreshes it instead of stacking copies.
        if let Some(newest) = self.toasts.front_mut()
            && newest.text == text
        {
            newest.repeats += 1;
            newest.label = with_repeats(&newest.text, newest.repeats, context);
            newest.remaining_seconds = NOTIFICATION_SECONDS;
            return;
        }
        self.toasts.push_front(Toast {
            status,
            label: text.clone(),
            text,
            repeats: 1,
            remaining_seconds: NOTIFICATION_SECONDS,
        });
        self.toasts.truncate(NOTIFICATION_SLOTS);
    }

    /// Counts down every toast except those in `held` slots (hovered toasts
    /// stay open), then drops expired ones.
    fn tick(&mut self, seconds: f32, held: &[usize]) {
        for (slot, toast) in self.toasts.iter_mut().enumerate() {
            if !held.contains(&slot) {
                toast.remaining_seconds -= seconds;
            }
        }
        self.toasts.retain(|toast| toast.remaining_seconds > 0.0);
    }

    /// Closes the toast shown in `slot` immediately.
    pub(super) fn dismiss(&mut self, slot: usize) {
        self.toasts.remove(slot);
    }
}

/// The notice string `notice.<key>` with its arguments, as rich text.
fn notice_line(
    context: &ReferenceText,
    key: &str,
    args: &[(&str, CarbonInline)],
) -> CarbonRichText {
    context.strings.rich(
        &format!("notice.{key}"),
        context.index,
        context.reveal,
        args,
    )
}

/// Player-facing wording and status for each gameplay notice, from the
/// strings database (`notice.*`). Arguments: `{good}` and `{resource}` are
/// highlighted terms, `{gold}` is the coin icon, `{price}` is a number.
/// Gold amounts are always the number and the coin, never the word "gold".
fn describe(notice: GameNotice, context: &ReferenceText) -> (CarbonStatus, CarbonRichText) {
    use CarbonStatus::{Danger, Neutral, Positive, Warning};
    let strings = context.strings;
    let gold = || ("gold", resource_inline(ResourceKind::Gold, strings));
    let line = |key: &str, args: &[(&str, CarbonInline)]| notice_line(context, key, args);
    let trade = |key: &str, good, price: u32, count: u32| {
        line(
            key,
            &[
                ("good", good_inline(good, strings)),
                ("price", number(price)),
                ("count", number(count)),
                gold(),
            ],
        )
    };
    match notice {
        GameNotice::Shop(result) => match result {
            ShopResult::Bought { good, price, count } => {
                (Positive, trade("bought", good, price, count))
            }
            ShopResult::Sold { good, price, count } => {
                (Positive, trade("sold", good, price, count))
            }
            ShopResult::NotEnoughGold { good, price } => {
                (Warning, trade("not_enough_gold", good, price, 1))
            }
            ShopResult::OutOfStock(good) => (
                Warning,
                line("out_of_stock", &[("good", good_inline(good, strings))]),
            ),
            ShopResult::NothingToSell(good) => (
                Warning,
                line("nothing_to_sell", &[("good", good_inline(good, strings))]),
            ),
            ShopResult::UnknownOffer => (Warning, line("unknown_offer", &[])),
            ShopResult::NotAtShop => (Warning, line("not_at_shop", &[])),
        },
        GameNotice::PickedUp(kind) => (
            Positive,
            line("picked_up", &[("resource", resource_inline(kind, strings))]),
        ),
        GameNotice::PickupInventoryFull(kind) => (
            Warning,
            line(
                "pickup_too_heavy",
                &[("resource", resource_inline(kind, strings))],
            ),
        ),
        GameNotice::PickupOnCooldown => (Neutral, line("pickup_cooldown", &[])),
        GameNotice::OverCapacity => (Danger, line("over_capacity", &[])),
        GameNotice::CapacityRestored => (Positive, line("capacity_restored", &[])),
        GameNotice::BundlePickedUp => (Positive, line("bundle_picked_up", &[])),
        GameNotice::TooHeavy(blocked) => (
            Warning,
            line(
                match blocked {
                    WeightBlock::Move => "too_heavy_to_move",
                    WeightBlock::Portal => "too_heavy_for_portal",
                },
                &[],
            ),
        ),
        GameNotice::FastTravelBlocked(reason) => (
            Warning,
            line(
                match reason {
                    FastTravelBlock::OverCapacity => "fast_travel_too_heavy",
                    FastTravelBlock::InExplorationMap => "fast_travel_in_wilderness",
                    FastTravelBlock::UnknownDestination => "fast_travel_unknown_destination",
                },
                &[],
            ),
        ),
    }
}

/// Toast slot root; slot 0 shows the newest notice.
#[derive(Component, Clone, Copy, Default)]
pub(super) struct NotificationSlot(pub(super) usize);

#[derive(Component, Clone, Copy, Default)]
pub(super) struct NotificationText(pub(super) usize);

/// Turns new gameplay notices into toasts and expires old ones. Hovered
/// toasts do not count down.
pub(super) fn collect_notifications(
    time: Res<Time<Real>>,
    mut notices: MessageReader<GameNotice>,
    mut view_model: ResMut<NotificationViewModel>,
    slots: Query<(&NotificationSlot, &Hovered)>,
    strings: Res<CarbonStrings>,
    index: Res<CarbonReferenceIndex>,
    reveal: Res<CarbonReveal>,
) {
    let held: Vec<usize> = slots
        .iter()
        .filter(|(_, hovered)| hovered.get())
        .map(|(slot, _)| slot.0)
        .collect();
    // Counting down must not mark the ViewModel changed every frame; only an
    // expiry or a new notice changes what is shown.
    let before = view_model.toasts.len();
    view_model
        .bypass_change_detection()
        .tick(time.delta_secs(), &held);
    if view_model.toasts.len() != before {
        view_model.set_changed();
    }
    let context = ReferenceText {
        strings: &strings,
        index: &index,
        reveal: &reveal,
    };
    for notice in notices.read() {
        view_model.push(*notice, &context);
    }
}

/// Projects the toast queue onto the fixed toast slots.
pub(super) fn notification_projection(
    view_model: Res<NotificationViewModel>,
    mut slots: Query<(&NotificationSlot, &mut Visibility, &mut CarbonToast)>,
    mut texts: Query<(&NotificationText, &mut CarbonRichText)>,
) {
    if !view_model.is_changed() {
        return;
    }
    for (slot, mut visibility, mut toast) in &mut slots {
        let next = if view_model.toasts.get(slot.0).is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != next {
            *visibility = next;
        }
        if let Some(entry) = view_model.toasts.get(slot.0)
            && toast.status != entry.status
        {
            toast.status = entry.status;
        }
    }
    for (slot, mut text) in &mut texts {
        if let Some(entry) = view_model.toasts.get(slot.0) {
            if *text != entry.label {
                *text = entry.label.clone();
            }
        }
    }
}

/// Clears toasts left over from a previous session.
pub(super) fn reset_notifications(mut view_model: ResMut<NotificationViewModel>) {
    view_model.toasts.clear();
}

#[cfg(test)]
mod tests;
