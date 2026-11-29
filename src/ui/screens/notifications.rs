use bevy::{picking::events::PointerClick, prelude::*};
use delta_slayers_ui::{notification_stack, notification_toast};

use crate::{
    app::state::AppState,
    ui::notifications::{
        NOTIFICATION_SLOTS, NotificationSlot, NotificationText, NotificationViewModel,
    },
};

/// Fixed toast slots in the bottom-right corner, above the minimap and every
/// other overlay. Clicking a toast dismisses it.
pub(in crate::ui) fn notifications() -> impl Scene {
    let slots: Vec<_> = (0..NOTIFICATION_SLOTS)
        .map(|slot| {
            bsn! {
                @notification_toast(bsn! { Text("") NotificationText(slot) })
                NotificationSlot(slot)
                on(move |_click: On<PointerClick>, mut view_model: ResMut<NotificationViewModel>| {
                    view_model.dismiss(slot);
                })
            }
        })
        .collect();
    bsn! {
        // Clears the 144 px minimap and its 16 px inset.
        @notification_stack(50, px(176), slots)
        DespawnOnExit::<AppState>(AppState::InGame)
    }
}
