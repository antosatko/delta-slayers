//! Spawns the one shared reference card at startup.

use bevy::prelude::*;
use delta_slayers_ui::reference_card;

/// The shared reference card that explains terms, tips, and screen help. It is
/// spawned once at startup, renders on whichever UI camera is current, and
/// serves every screen; it closes when its trigger disappears.
pub(in crate::ui) fn scene() -> impl SceneList {
    bsn_list! {
        @reference_card()
    }
}
