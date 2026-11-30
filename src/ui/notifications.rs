use std::collections::VecDeque;

use bevy::{picking::hover::Hovered, prelude::*};
use delta_slayers_ui::{CarbonInline, CarbonRichText, CarbonStatus, CarbonToast};

use crate::{
    gameplay::{
        inventory::ResourceKind,
        notifications::{FastTravelBlock, GameNotice},
        shop::ShopResult,
    },
    ui::{inventory::resource_inline, shop::good_inline},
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
    pub(super) repeats: u32,
    pub(super) remaining_seconds: f32,
}

impl Toast {
    fn label(&self) -> CarbonRichText {
        let mut label = self.text.clone();
        if self.repeats > 1 {
            label
                .0
                .push(CarbonInline::text(format!(" (×{})", self.repeats)));
        }
        label
    }
}

/// Toasts currently on screen, newest first. Display-only state derived from
/// `GameNotice` messages.
#[derive(Resource, Debug, Default)]
pub(super) struct NotificationViewModel {
    pub(super) toasts: VecDeque<Toast>,
}

impl NotificationViewModel {
    fn push(&mut self, notice: GameNotice) {
        let (status, text) = describe(notice);
        // Repeating the newest notice refreshes it instead of stacking copies.
        if let Some(newest) = self.toasts.front_mut()
            && newest.text == text
        {
            newest.repeats += 1;
            newest.remaining_seconds = NOTIFICATION_SECONDS;
            return;
        }
        self.toasts.push_front(Toast {
            status,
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

/// Plain text segment.
fn text(value: impl Into<String>) -> CarbonInline {
    CarbonInline::text(value)
}

/// Player-facing wording and status for each gameplay notice. Resources are
/// highlighted terms, and gold amounts use the coin icon.
fn describe(notice: GameNotice) -> (CarbonStatus, CarbonRichText) {
    use CarbonStatus::{Neutral, Positive, Warning};
    let gold = || resource_inline(ResourceKind::Gold);
    let (status, line) = match notice {
        GameNotice::Shop(result) => match result {
            ShopResult::Bought { good, price } => (
                Positive,
                vec![
                    text("Bought 1 "),
                    good_inline(good),
                    text(format!(" for {price} ")),
                    gold(),
                    text("."),
                ],
            ),
            ShopResult::Sold { good, price } => (
                Positive,
                vec![
                    text("Sold 1 "),
                    good_inline(good),
                    text(format!(" for {price} ")),
                    gold(),
                    text("."),
                ],
            ),
            ShopResult::NotEnoughGold { good, price } => (
                Warning,
                vec![
                    text("Not enough "),
                    gold(),
                    text(": "),
                    good_inline(good),
                    text(format!(" costs {price} ")),
                    gold(),
                    text("."),
                ],
            ),
            ShopResult::OutOfStock(good) => {
                (Warning, vec![good_inline(good), text(" is sold out.")])
            }
            ShopResult::NothingToSell(good) => (
                Warning,
                vec![text("You have no "), good_inline(good), text(" to sell.")],
            ),
            ShopResult::UnknownOffer => (Warning, vec![text("That offer is no longer available.")]),
            ShopResult::NotAtShop => (Warning, vec![text("Step inside the shop to trade.")]),
        },
        GameNotice::PickedUp(kind) => (
            Positive,
            vec![text("Picked up 1 "), resource_inline(kind), text(".")],
        ),
        GameNotice::PickupInventoryFull(kind) => (
            Warning,
            vec![
                text("Too heavy to pick up "),
                resource_inline(kind),
                text(". Make room first."),
            ],
        ),
        GameNotice::PickupOnCooldown => (Neutral, vec![text("Nothing to gather yet.")]),
        GameNotice::OverCapacity => (
            CarbonStatus::Danger,
            vec![text(
                "Over capacity: you cannot move or travel until you drop or sell something.",
            )],
        ),
        GameNotice::CapacityRestored => (Positive, vec![text("Within capacity again.")]),
        GameNotice::FastTravelBlocked(reason) => (
            Warning,
            vec![text(match reason {
                FastTravelBlock::OverCapacity => "Too heavy to fast travel.",
                FastTravelBlock::InExplorationMap => "Return to town before fast travelling.",
                FastTravelBlock::UnknownDestination => "That destination is not available.",
            })],
        ),
    };
    (status, CarbonRichText(line))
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
    for notice in notices.read() {
        view_model.push(*notice);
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
            let label = entry.label();
            if *text != label {
                *text = label;
            }
        }
    }
}

/// Clears toasts left over from a previous session.
pub(super) fn reset_notifications(mut view_model: ResMut<NotificationViewModel>) {
    view_model.toasts.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_notice_is_first_and_queue_is_bounded() {
        let mut view_model = NotificationViewModel::default();
        for kind in [
            crate::gameplay::inventory::ResourceKind::Gold,
            crate::gameplay::inventory::ResourceKind::Wood,
            crate::gameplay::inventory::ResourceKind::Stone,
        ] {
            view_model.push(GameNotice::PickedUp(kind));
        }
        view_model.push(GameNotice::OverCapacity);
        view_model.push(GameNotice::CapacityRestored);

        assert_eq!(view_model.toasts.len(), NOTIFICATION_SLOTS);
        assert_eq!(
            view_model.toasts[0].text.plain_text(),
            "Within capacity again."
        );
    }

    #[test]
    fn repeated_notice_refreshes_instead_of_stacking() {
        let mut view_model = NotificationViewModel::default();
        view_model.push(GameNotice::PickupOnCooldown);
        view_model.tick(3.0, &[]);
        view_model.push(GameNotice::PickupOnCooldown);

        assert_eq!(view_model.toasts.len(), 1);
        assert_eq!(view_model.toasts[0].repeats, 2);
        assert_eq!(
            view_model.toasts[0].label().plain_text(),
            "Nothing to gather yet. (×2)"
        );
        assert_eq!(view_model.toasts[0].remaining_seconds, NOTIFICATION_SECONDS);
    }

    #[test]
    fn toasts_expire() {
        let mut view_model = NotificationViewModel::default();
        view_model.push(GameNotice::CapacityRestored);
        view_model.tick(NOTIFICATION_SECONDS + 0.1, &[]);

        assert!(view_model.toasts.is_empty());
    }

    #[test]
    fn hovered_toasts_stay_open_and_clicks_dismiss() {
        let mut view_model = NotificationViewModel::default();
        view_model.push(GameNotice::CapacityRestored);
        view_model.push(GameNotice::OverCapacity);

        // Slot 0 (the newest) is hovered; slot 1 expires.
        view_model.tick(NOTIFICATION_SECONDS + 0.1, &[0]);
        assert_eq!(view_model.toasts.len(), 1);
        assert!(
            view_model.toasts[0]
                .text
                .plain_text()
                .starts_with("Over capacity")
        );

        view_model.dismiss(0);
        assert!(view_model.toasts.is_empty());
    }

    #[test]
    fn gold_amounts_use_the_coin_term() {
        let (_, line) = describe(GameNotice::Shop(ShopResult::Sold {
            good: crate::gameplay::shop::ShopGood::Resource(ResourceKind::Wood),
            price: 3,
        }));

        assert_eq!(line.plain_text(), "Sold 1 Wood for 3 Gold.");
        assert_eq!(line.0[1], resource_inline(ResourceKind::Wood));
        assert_eq!(line.0[3], resource_inline(ResourceKind::Gold));
    }
}
