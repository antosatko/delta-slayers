//! UI state-to-view systems: input handling and projection.

mod input;
mod projection;

pub(super) use input::{go_back_from_app_screen, handle_ui_input};
pub(super) use projection::{
    apply_ui_scale, developer_settings_projection, exploration_debug_panel_projection,
    exploration_setup_projection, overlay_visibility_projection, player_settings_projection,
    popup_visibility_system, sync_cursor, update_minimap,
};
