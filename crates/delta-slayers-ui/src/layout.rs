//! The Carbon window: the one shell every menu, dialog, and screen uses, so
//! all windows share the backdrop, frame, title bar, help card, Close control,
//! and dragging by default.
//!
//! `window(z, spec, contents)` returns the window root. Closing is reported,
//! not performed: the Close button triggers `WindowCloseRequested` on the root,
//! and the owner observes it to update its own navigation. Callers attach
//! their root markers, lifetime components, and initial `Visibility` to the
//! returned scene.

use bevy::{prelude::*, ui::RelativeCursorPosition, ui_widgets::Activate};

use crate::{
    CarbonButtonTone, CarbonTheme, action_button,
    drag::{CarbonDragHandle, CarbonDraggable},
    help_affordance, key_hint,
};

/// Window footprint. Large windows fill most of the screen (inventory, shop);
/// Medium suits forms (settings); Compact suits short menus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowSize {
    #[default]
    Large,
    Medium,
    Compact,
}

/// Title-bar content for a `window`.
#[derive(Clone, Copy, Debug)]
pub struct WindowSpec {
    pub title: &'static str,
    pub size: WindowSize,
    /// Title and body of the "?" help card. Omit when the window's purpose is
    /// obvious from its content.
    pub help: Option<(&'static str, &'static str)>,
    /// Whether the title bar shows a Close button.
    pub closable: bool,
    /// Keyboard shortcut and label shown beside Close, such as ("ESC", "Close").
    pub close_hint: Option<(&'static str, &'static str)>,
}

impl WindowSpec {
    /// A window with only a title. Use the builder methods to add the rest.
    pub const fn new(title: &'static str, size: WindowSize) -> Self {
        Self {
            title,
            size,
            help: None,
            closable: false,
            close_hint: None,
        }
    }

    pub const fn with_help(mut self, title: &'static str, description: &'static str) -> Self {
        self.help = Some((title, description));
        self
    }

    /// Adds a Close button and, optionally, the shortcut hint beside it.
    pub const fn closable(mut self, hint: Option<(&'static str, &'static str)>) -> Self {
        self.closable = true;
        self.close_hint = hint;
        self
    }
}

/// Marks a window root created by `window`.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct CarbonWindow;

/// Triggered on a `CarbonWindow` root when its Close button is activated.
#[derive(EntityEvent, Clone, Copy, Debug)]
pub struct WindowCloseRequested {
    pub entity: Entity,
}

/// Full-screen dimmed backdrop that centres its content and exposes a cursor
/// hit region so gameplay can ignore pointer input over it.
pub fn overlay_backdrop(z_index: i32) -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            top: px(0),
            left: px(0),
            width: percent(100),
            height: percent(100),
            min_width: px(0),
            min_height: px(0),
            padding: UiRect::all(px(20)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().overlay)))
        GlobalZIndex(z_index)
        RelativeCursorPosition
    }
}

/// The Carbon window. Its title bar holds the title and, at the top right, the
/// close hint, help card, and Close button; dragging the title bar moves the
/// window. `contents` are stacked in a scrolling column below it.
pub fn window(z_index: i32, spec: WindowSpec, contents: impl SceneList) -> impl Scene {
    let (width, height, max_width, max_height) = match spec.size {
        WindowSize::Large => (percent(100), percent(100), px(1160), px(780)),
        WindowSize::Medium => (px(680), Val::Auto, percent(100), percent(100)),
        WindowSize::Compact => (px(380), Val::Auto, percent(100), percent(100)),
    };
    bsn! {
        @overlay_backdrop(z_index)
        CarbonWindow
        Children [
            Node {
                width,
                height,
                max_width,
                max_height,
                min_width: px(0),
                min_height: px(0),
                overflow: Overflow::clip(),
                padding: UiRect::all(px(14)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: px(14),
                border_radius: BorderRadius::all(px(9)),
            }
            template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel)))
            CarbonDraggable
            Children [
                @window_title_bar(spec)
                --
                Node {
                    width: percent(100),
                    flex_grow: 1.0,
                    min_width: px(0),
                    min_height: px(0),
                    overflow: Overflow::scroll_y(),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    row_gap: px(12),
                }
                Children [
                    {contents}
                ]
            ]
        ]
    }
}

/// Title row and drag handle of `window`.
fn window_title_bar(spec: WindowSpec) -> impl Scene {
    let title = spec.title;
    let hint = spec
        .close_hint
        .map(|(key, label)| vec![key_hint(key, label)]);
    let help = spec
        .help
        .map(|(title, description)| vec![help_affordance(title, description)]);
    let close = spec.closable.then(|| vec![close_button()]);
    bsn! {
        Node {
            width: percent(100),
            min_height: px(36),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            column_gap: px(10),
            row_gap: px(6),
        }
        CarbonDragHandle
        Children [
            Text(title)
            Node {
                min_width: px(0),
                flex_shrink: 1.0,
            }
            TextFont { font_size: px(24) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
            --
            Node {
                flex_grow: 1.0,
                min_width: px(0),
            }
            --
            {hint}
            --
            {help}
            --
            {close}
        ]
    }
}

fn close_button() -> impl Scene {
    bsn! {
        @action_button("Close", CarbonButtonTone::Secondary)
        on(|activate: On<Activate>,
            mut commands: Commands,
            parents: Query<&ChildOf>,
            windows: Query<(), With<CarbonWindow>>| {
            let mut current = activate.entity;
            while !windows.contains(current) {
                let Ok(parent) = parents.get(current) else {
                    return;
                };
                current = parent.parent();
            }
            commands.trigger(WindowCloseRequested { entity: current });
        })
    }
}

/// Simple vertical group of related controls inside a window, such as a
/// settings section or a list of menu actions.
pub fn window_section(contents: impl SceneList) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            row_gap: px(10),
        }
        Children [
            {contents}
        ]
    }
}

/// Row of actions aligned to the end of a window, such as Reset and Generate.
pub fn window_actions(actions: impl SceneList) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::FlexEnd,
            align_items: AlignItems::Center,
            column_gap: px(8),
            row_gap: px(8),
        }
        Children [
            {actions}
        ]
    }
}

/// Highlighted summary strip shown directly below a window's header.
pub fn window_summary(contents: impl SceneList) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            padding: UiRect::all(px(12)),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            border_radius: BorderRadius::all(px(7)),
        }
        template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel_alt)))
        Children [
            {contents}
        ]
    }
}

/// Scrollable window body with a narrow sidebar and a flexible main column.
/// The columns wrap into a single stack on narrow windows.
pub fn window_columns(sidebar: impl SceneList, main: impl SceneList) -> impl Scene {
    bsn! {
        @window_body()
        Children [
            Node {
                width: px(260),
                flex_basis: px(240),
                min_width: px(190),
                flex_shrink: 1.0,
                flex_direction: FlexDirection::Column,
                row_gap: px(12),
            }
            Children [
                {sidebar}
            ]
            --
            @main_column()
            Children [
                {main}
            ]
        ]
    }
}

/// Scrollable window body with two equal columns side by side, such as two
/// related grids. They wrap into a single stack on narrow windows.
pub fn window_split(left: impl SceneList, right: impl SceneList) -> impl Scene {
    bsn! {
        @window_body()
        Children [
            @main_column()
            Children [
                {left}
            ]
            --
            @main_column()
            Children [
                {right}
            ]
        ]
    }
}

/// Scrollable single-column window body.
pub fn window_single_column(main: impl SceneList) -> impl Scene {
    bsn! {
        @window_body()
        Children [
            @main_column()
            Children [
                {main}
            ]
        ]
    }
}

fn window_body() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            flex_grow: 1.0,
            min_width: px(0),
            min_height: px(0),
            overflow: Overflow::scroll(),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Start,
            column_gap: px(14),
            row_gap: px(14),
        }
    }
}

fn main_column() -> impl Scene {
    bsn! {
        Node {
            flex_grow: 1.0,
            flex_basis: px(360),
            min_width: px(240),
            flex_shrink: 1.0,
            flex_direction: FlexDirection::Column,
            row_gap: px(12),
        }
    }
}
