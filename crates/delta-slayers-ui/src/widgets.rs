//! Reusable Carbon BSN widgets. Submodules hold the widgets; this module
//! holds their shared imports and re-exports them.

use crate::strings::{CarbonText, CarbonUppercase};
use bevy::{
    app::Propagate,
    feathers::focus::FocusIndicator,
    feathers::{
        controls::{ButtonVariant, FeathersButton},
        display::caption,
        theme::{SurfaceLevel, ThemeBackgroundColor, ThemeContext},
        tokens,
    },
    input_focus::tab_navigation::TabIndex,
    picking::cursor::EntityCursor,
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::Button,
    window::SystemCursorIcon,
};

use crate::{
    CarbonButtonTone, CarbonDragItem, CarbonHighlight, CarbonReference, CarbonReferenceTrigger,
    CarbonSelection, CarbonStatus, CarbonTheme,
    reference::{ReferenceLink, reference_click},
    theme::{CarbonButtonStyle, CarbonTab},
};

mod chrome;
mod icon;
mod item_grid;
mod paper_doll;
mod tiles;

pub use chrome::*;
pub use icon::*;
pub use item_grid::*;
pub use paper_doll::*;
pub use tiles::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_grids_drop_columns_rather_than_shrink_cells_below_the_minimum() {
        let gap = ITEM_GRID_GAP;
        let cell = ITEM_GRID_MIN_CELL;
        let width_for = |columns: f32| columns * cell + (columns - 1.0) * gap;

        assert_eq!(fitting_columns(width_for(8.0) + 200.0, cell, gap, 8), 8);
        assert_eq!(fitting_columns(width_for(8.0), cell, gap, 8), 8);
        assert_eq!(fitting_columns(width_for(8.0) - 1.0, cell, gap, 8), 7);
        assert_eq!(fitting_columns(width_for(5.0) + 10.0, cell, gap, 8), 5);
        assert_eq!(fitting_columns(10.0, cell, gap, 8), 1);
        assert_eq!(fitting_columns(f32::NAN, cell, gap, 8), 8);
    }
}
