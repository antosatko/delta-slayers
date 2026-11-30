use bevy::{feathers::controls::ButtonVariant, prelude::*, ui::Pressed};

/// Carbon design tokens shared by every Carbon UI scene.
///
/// Use neutral surface steps for ordinary hierarchy. Azure is reserved for
/// selected controls, links, focus, and primary actions; status colours are
/// reserved for actual status information.
#[derive(Resource, Clone, Debug)]
pub struct CarbonTheme {
    pub page: Color,
    pub panel: Color,
    pub panel_alt: Color,
    pub panel_raised: Color,
    pub surface_deep: Color,
    pub ink: Color,
    pub muted: Color,
    pub quiet: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub line: Color,
    pub line_strong: Color,
    pub positive: Color,
    pub positive_background: Color,
    pub warning: Color,
    pub warning_background: Color,
    pub danger: Color,
    pub danger_background: Color,
    pub overlay: Color,
    /// Highlight colours for game terms in running text; see `CarbonHighlight`.
    pub gold: Color,
    pub wood: Color,
    pub stone: Color,
}

impl Default for CarbonTheme {
    fn default() -> Self {
        Self {
            page: Color::srgb(0.086, 0.098, 0.118),         // #16191e
            panel: Color::srgb(0.133, 0.157, 0.192),        // #222831
            panel_alt: Color::srgb(0.169, 0.204, 0.251),    // #2b3440
            panel_raised: Color::srgb(0.224, 0.271, 0.329), // #394554
            surface_deep: Color::srgb(0.114, 0.145, 0.180), // #1d252e
            ink: Color::srgb(0.945, 0.957, 0.969),          // #f1f4f7
            muted: Color::srgb(0.780, 0.820, 0.863),        // #c7d1dc
            quiet: Color::srgb(0.627, 0.686, 0.741),        // #a0afbd
            accent: Color::srgb(0.467, 0.718, 1.000),       // #77b7ff
            accent_hover: Color::srgb(0.639, 0.816, 1.000), // #a3d0ff
            line: Color::srgb(0.227, 0.275, 0.329),         // #3a4654
            line_strong: Color::srgb(0.333, 0.396, 0.459),  // #556575
            positive: Color::srgb(0.416, 0.851, 0.639),     // #6ad9a3
            positive_background: Color::srgba(0.416, 0.851, 0.639, 0.10),
            warning: Color::srgb(1.000, 0.820, 0.400), // #ffd166
            warning_background: Color::srgba(1.000, 0.820, 0.400, 0.10),
            danger: Color::srgb(1.000, 0.490, 0.533), // #ff7d88
            danger_background: Color::srgba(1.000, 0.490, 0.533, 0.10),
            overlay: Color::srgba(0.035, 0.045, 0.065, 0.72),
            gold: Color::srgb(0.949, 0.757, 0.306),  // #f2c14e
            wood: Color::srgb(0.831, 0.584, 0.353),  // #d4955a
            stone: Color::srgb(0.612, 0.765, 0.788), // #9cc3c9
        }
    }
}

impl CarbonTheme {
    pub fn highlight(&self, highlight: CarbonHighlight) -> Color {
        match highlight {
            CarbonHighlight::Accent => self.accent,
            CarbonHighlight::Gold => self.gold,
            CarbonHighlight::Wood => self.wood,
            CarbonHighlight::Stone => self.stone,
            CarbonHighlight::Quiet => self.quiet,
        }
    }

    pub fn text_tone(&self, tone: CarbonTextTone) -> Color {
        match tone {
            CarbonTextTone::Ink => self.ink,
            CarbonTextTone::Muted => self.muted,
            CarbonTextTone::Quiet => self.quiet,
        }
    }

    pub(crate) fn button_background(
        &self,
        tone: CarbonButtonTone,
        hovered: bool,
        pressed: bool,
    ) -> Color {
        match tone {
            CarbonButtonTone::Primary if hovered || pressed => self.accent_hover,
            CarbonButtonTone::Primary => self.accent,
            CarbonButtonTone::Secondary if hovered || pressed => self.panel_raised,
            CarbonButtonTone::Secondary => self.panel_alt,
            CarbonButtonTone::Ghost if hovered || pressed => self.panel_alt,
            CarbonButtonTone::Ghost => Color::NONE,
            CarbonButtonTone::Danger if hovered || pressed => self.danger_background,
            CarbonButtonTone::Danger => Color::NONE,
        }
    }

    pub(crate) fn button_foreground(&self, tone: CarbonButtonTone) -> Color {
        match tone {
            CarbonButtonTone::Primary => Color::srgb(0.086, 0.098, 0.118),
            CarbonButtonTone::Secondary => self.ink,
            CarbonButtonTone::Ghost => self.muted,
            CarbonButtonTone::Danger => self.danger,
        }
    }

    pub(crate) fn status_color(&self, status: CarbonStatus) -> Color {
        match status {
            CarbonStatus::Neutral => self.muted,
            CarbonStatus::Positive => self.positive,
            CarbonStatus::Warning => self.warning,
            CarbonStatus::Danger => self.danger,
        }
    }

    pub(crate) fn status_background(&self, status: CarbonStatus) -> Color {
        match status {
            CarbonStatus::Neutral => self.panel_alt,
            CarbonStatus::Positive => self.positive_background,
            CarbonStatus::Warning => self.warning_background,
            CarbonStatus::Danger => self.danger_background,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarbonButtonTone {
    Primary,
    #[default]
    Secondary,
    Ghost,
    Danger,
}

/// Colour of a highlighted term. Resource highlights are reserved for the
/// matching game resource so the colour itself identifies it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarbonHighlight {
    #[default]
    Accent,
    Gold,
    Wood,
    Stone,
    /// Subdued, for entries that are not available yet.
    Quiet,
}

/// Base colour of ordinary running text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarbonTextTone {
    Ink,
    #[default]
    Muted,
    Quiet,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarbonStatus {
    #[default]
    Neutral,
    Positive,
    Warning,
    Danger,
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub(crate) struct CarbonButtonStyle {
    pub tone: CarbonButtonTone,
    pub selected: bool,
}

/// Mutable selection state for a tab created by screen_tab().
///
/// Screen code owns this value and updates it when the active sub-page changes.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CarbonTab {
    pub selected: bool,
}

/** Mutable visual selection state for an artwork-first item tile. */
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CarbonSelection {
    pub selected: bool,
}

pub struct CarbonPlugin;

impl Plugin for CarbonPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CarbonTheme>()
            .init_resource::<bevy::picking::cursor::OverrideCursor>()
            .add_observer(crate::drag::drag_windows)
            .add_observer(crate::drag::start_drag_cursor)
            .add_observer(crate::drag::end_drag_cursor)
            .add_systems(
                Update,
                (
                    update_button_styles,
                    update_tab_labels,
                    crate::reference::track_reference_hover,
                    (
                        crate::drag::keep_draggables_in_view,
                        crate::drag::apply_drag_offsets,
                    )
                        .chain(),
                    crate::notifications::update_toasts,
                ),
            )
            .init_resource::<crate::reference::CarbonReferenceCard>()
            .init_resource::<crate::navigation::CarbonNavigation>()
            .add_systems(Startup, crate::navigation::setup_arrow_navigation)
            // Card input runs after the game's Update input, which leaves Escape
            // to an open card. Card and rich-text content are filled before
            // layout, so a change is laid out the same frame; the card is then
            // placed from this frame's layout.
            .add_systems(
                PostUpdate,
                (
                    (
                        crate::reference::handle_reference_input,
                        crate::reference::project_reference_card,
                        crate::rich_text::project_rich_text,
                    )
                        .chain()
                        .before(bevy::ui::UiSystems::Layout),
                    crate::reference::position_reference_card.after(bevy::ui::UiSystems::Layout),
                    // Uses this frame's visibility, so a window that just
                    // opened or closed moves focus at once.
                    crate::navigation::keep_focus_in_open_window
                        .after(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
                ),
            );
    }
}

fn update_button_styles(
    theme: Res<CarbonTheme>,
    mut buttons: Query<(
        &bevy::picking::hover::Hovered,
        Option<&Pressed>,
        &CarbonButtonStyle,
        Option<&CarbonTab>,
        Option<&CarbonSelection>,
        &mut BackgroundColor,
    )>,
) {
    for (hovered, pressed, style, tab, selection, mut background) in &mut buttons {
        let selected = selection.map_or_else(
            || tab.map_or(style.selected, |tab| tab.selected),
            |selection| selection.selected,
        );
        *background = BackgroundColor(if selected {
            theme.panel_raised
        } else {
            theme.button_background(style.tone, hovered.get(), pressed.is_some())
        });
    }
}

fn update_tab_labels(mut tabs: Query<(&CarbonTab, &mut ButtonVariant)>) {
    for (tab, mut variant) in &mut tabs {
        let next = ButtonVariant::selected(tab.selected);
        if *variant != next {
            *variant = next;
        }
    }
}
