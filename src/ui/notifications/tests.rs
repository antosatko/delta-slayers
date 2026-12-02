use super::*;
use crate::ui::strings::TestText;

#[test]
fn newest_notice_is_first_and_queue_is_bounded() {
    let english = TestText::english();
    let mut view_model = NotificationViewModel::default();
    for kind in [
        crate::gameplay::inventory::ResourceKind::Gold,
        crate::gameplay::inventory::ResourceKind::Wood,
        crate::gameplay::inventory::ResourceKind::Stone,
    ] {
        view_model.push(GameNotice::PickedUp(kind), &english.text());
    }
    view_model.push(GameNotice::OverCapacity, &english.text());
    view_model.push(GameNotice::CapacityRestored, &english.text());

    assert_eq!(view_model.toasts.len(), NOTIFICATION_SLOTS);
    assert_eq!(
        view_model.toasts[0].text.plain_text(),
        "Within capacity again."
    );
}

#[test]
fn repeated_notice_refreshes_instead_of_stacking() {
    let english = TestText::english();
    let mut view_model = NotificationViewModel::default();
    view_model.push(GameNotice::PickupOnCooldown, &english.text());
    view_model.tick(3.0, &[]);
    view_model.push(GameNotice::PickupOnCooldown, &english.text());

    assert_eq!(view_model.toasts.len(), 1);
    assert_eq!(view_model.toasts[0].repeats, 2);
    assert_eq!(
        view_model.toasts[0].label.plain_text(),
        "Nothing to gather yet. (×2)"
    );
    assert_eq!(view_model.toasts[0].remaining_seconds, NOTIFICATION_SECONDS);
}

#[test]
fn toasts_expire() {
    let english = TestText::english();
    let mut view_model = NotificationViewModel::default();
    view_model.push(GameNotice::CapacityRestored, &english.text());
    view_model.tick(NOTIFICATION_SECONDS + 0.1, &[]);

    assert!(view_model.toasts.is_empty());
}

#[test]
fn hovered_toasts_stay_open_and_clicks_dismiss() {
    let english = TestText::english();
    let mut view_model = NotificationViewModel::default();
    view_model.push(GameNotice::CapacityRestored, &english.text());
    view_model.push(GameNotice::OverCapacity, &english.text());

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
fn blocked_actions_say_the_player_is_too_heavy() {
    let english = TestText::english();
    let (status, line) = describe(GameNotice::TooHeavy(WeightBlock::Move), &english.text());

    assert_eq!(status, CarbonStatus::Warning);
    assert_eq!(
        line.plain_text(),
        "Too heavy to move: you are over capacity. Drop or sell something first."
    );
}

#[test]
fn gold_amounts_use_the_coin_term() {
    let english = TestText::english();
    let (_, line) = describe(
        GameNotice::Shop(ShopResult::Sold {
            good: crate::gameplay::shop::ShopGood::Resource(ResourceKind::Wood),
            price: 3,
            count: 1,
        }),
        &english.text(),
    );

    assert_eq!(line.plain_text(), "Sold 1 Wood for 3 Gold.");
    assert_eq!(
        line.0[1],
        resource_inline(ResourceKind::Wood, &english.strings)
    );
    assert_eq!(
        line.0[3],
        resource_inline(ResourceKind::Gold, &english.strings)
    );
}

#[test]
fn glossary_terms_in_notices_are_links() {
    let english = TestText::english();
    let (_, line) = describe(GameNotice::OverCapacity, &english.text());
    assert!(line.plain_text().starts_with("Over capacity:"));
    let CarbonInline::Term(term) = &line.0[1] else {
        panic!("capacity should be a term");
    };
    assert_eq!(term.reference, Some(&crate::ui::glossary::CAPACITY));
}
