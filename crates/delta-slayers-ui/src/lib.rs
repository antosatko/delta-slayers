//! Carbon UI components for Delta Slayers.
//!
//! All UI hierarchy is authored with Bevy Scene Notation. The crate provides
//! presentation primitives and small presentation-only behaviours; it does not
//! own game state or game navigation.

#![allow(unused)]

mod drag;
mod layout;
mod navigation;
mod notifications;
mod reference;
mod rich_text;
mod theme;
mod widgets;

pub use drag::{CarbonDragHandle, CarbonDraggable};
pub use layout::{
    CarbonWindow, WindowCloseRequested, WindowSize, WindowSpec, overlay_backdrop, window,
    window_actions, window_columns, window_section, window_single_column, window_split,
    window_summary,
};
pub use navigation::CarbonNavigation;
pub use notifications::{CarbonToast, notification_stack, notification_toast};
pub use reference::{
    CarbonReference, CarbonReferenceCard, CarbonReferenceTrigger, ReferenceBody, ReferenceSpan,
    reference_card, section_header_with_tip, tip_marker,
};
pub use rich_text::{CarbonInline, CarbonRichText, CarbonTerm, rich_text};
pub use theme::{
    CarbonButtonTone, CarbonHighlight, CarbonPlugin, CarbonSelection, CarbonStatus, CarbonTab,
    CarbonTextTone, CarbonTheme,
};
pub use widgets::{
    CARBON_ICON_ATLAS_PATH, CarbonIcon, PAPER_DOLL_SLOT_SIZE, action_button, badge, equipment_slot,
    eyebrow_text, gear_slot, help_affordance, item_art_card, item_art_slot, item_art_tile,
    item_icon_card, item_tile, item_tile_optional, key_hint, key_hint_with, muted_text,
    page_header, page_title, panel, paper_doll, paper_doll_slot, reference_term, resource_cell,
    resource_grid, resource_trade_cell, root, screen_tab, screen_tabs, section_header, stat_bar,
    tile_grid, tile_with_actions,
};
