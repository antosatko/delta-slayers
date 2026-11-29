//! Carbon UI components for Delta Slayers.
//!
//! All UI hierarchy is authored with Bevy Scene Notation. The crate provides
//! presentation primitives and small presentation-only behaviours; it does not
//! own game state or game navigation.

#![allow(unused)]

mod drag;
mod layout;
mod notifications;
mod theme;
mod widgets;

pub use drag::{CarbonDragHandle, CarbonDraggable};
pub use layout::{
    CarbonWindow, WindowCloseRequested, WindowSize, WindowSpec, overlay_backdrop, window,
    window_actions, window_columns, window_section, window_single_column, window_split,
    window_summary,
};
pub use notifications::{CarbonToast, notification_stack, notification_toast};
pub use theme::{
    CarbonButtonTone, CarbonPlugin, CarbonSelection, CarbonStatus, CarbonTab, CarbonTheme,
};
pub use widgets::{
    CARBON_ICON_ATLAS_PATH, CarbonIcon, action_button, badge, equipment_slot, eyebrow_text,
    gear_slot, help_affordance, item_art_card, item_art_tile, item_icon_card, item_tile,
    item_tile_optional, key_hint, muted_text, page_header, page_title, panel, reference_term, root,
    screen_tab, screen_tabs, section_header, stat_bar, tile_grid, tile_with_actions,
};
