use bevy::{
    app::Propagate,
    feathers::{
        controls::{ButtonVariant, FeathersButton},
        display::caption,
        theme::{SurfaceLevel, ThemeBackgroundColor, ThemeContext},
        tokens,
    },
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::Button,
};

use crate::{
    CarbonButtonTone, CarbonSelection, CarbonStatus, CarbonTheme,
    theme::{CarbonButtonStyle, CarbonHoverCard, CarbonHoverDelay, CarbonTab},
};

pub const CARBON_ICON_ATLAS_PATH: &str = "ui/icons/hud-icons.png";
/// Must match `CELL_SIZE` in tools/build_icon_atlas.py.
const CARBON_ICON_ATLAS_CELL_SIZE: f32 = 64.0;
const CARBON_ICON_ATLAS_COLUMNS: u32 = 6;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarbonIcon {
    #[default]
    Contracts,
    Inventory,
    Character,
    Journal,
    Map,
    Trade,
    Workshop,
    Settings,
    Search,
    Add,
    Close,
    Back,
    Confirm,
    Coin,
    Health,
    Shield,
    Stamina,
    Sword,
    Compass,
    Book,
    Flask,
    Anvil,
    Mana,
    Skull,
    Key,
    Lock,
    Forward,
    Menu,
    Quest,
    Wood,
    Stone,
}

impl CarbonIcon {
    /// Returns the crop rectangle for this icon in the shared HUD atlas.
    pub fn atlas_rect(self) -> Rect {
        let cell = match self {
            Self::Health => 0,
            Self::Shield => 1,
            Self::Sword => 2,
            Self::Mana => 3,
            Self::Stamina => 4,
            Self::Skull => 5,
            Self::Flask => 6,
            Self::Coin => 7,
            Self::Inventory => 8,
            Self::Key => 9,
            Self::Quest => 10,
            Self::Lock => 11,
            Self::Back => 12,
            Self::Forward => 13,
            Self::Confirm => 14,
            Self::Close => 15,
            Self::Menu => 16,
            Self::Settings => 17,
            Self::Contracts => 18,
            Self::Character => 19,
            Self::Journal | Self::Book => 20,
            Self::Map => 21,
            Self::Trade => 22,
            Self::Workshop | Self::Anvil => 23,
            Self::Search => 24,
            Self::Add => 25,
            Self::Compass => 26,
            Self::Wood => 27,
            Self::Stone => 28,
        };

        let column = cell % CARBON_ICON_ATLAS_COLUMNS;
        let row = cell / CARBON_ICON_ATLAS_COLUMNS;
        let size = CARBON_ICON_ATLAS_CELL_SIZE;

        Rect::new(
            column as f32 * size,
            row as f32 * size,
            (column + 1) as f32 * size,
            (row + 1) as f32 * size,
        )
    }
}

#[derive(Clone, Copy)]
enum GlyphTone {
    /// Large, low-contrast glyph drawn behind a tile's text. The flag marks a
    /// selected tile, which uses the accent colour.
    Watermark(bool),
}

/// Full-window layout root with the Carbon page surface.
pub fn root() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            min_width: px(0),
            min_height: px(0),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Stretch,
            align_content: AlignContent::Start,
            column_gap: px(16),
            row_gap: px(16),
        }
        template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().page)))
    }
}

/// Raised content surface. Group content with spacing instead of outlining it.
pub fn panel(width: Val) -> impl Scene {
    bsn! {
        Node {
            width,
            min_width: px(0),
            flex_shrink: 1.0,
            padding: UiRect::all(px(15)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            row_gap: px(12),
            border_radius: BorderRadius::all(px(8)),
        }
        ThemeBackgroundColor(tokens::PANE_BODY_BG)
        Propagate::<ThemeContext>(ThemeContext(SurfaceLevel::Higher))
    }
}

/// A plain page title for screens where contextual help would be redundant.
pub fn page_title(title: &'static str) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            min_height: px(34),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
        }
        Children [
            Text(title)
            Node {
                min_width: px(0),
                flex_shrink: 1.0,
            }
            TextFont { font_size: px(28) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
        ]
    }
}

/// One-line screen title with a delayed help card. The optional second row is
/// composed by placing screen_tabs() and screen_tab() directly below it.
pub fn page_header(
    title: &'static str,
    help_title: &'static str,
    help_description: &'static str,
) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
            padding: UiRect::bottom(px(8)),
        }
        Children [
            Node {
                width: percent(100),
                min_height: px(34),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(12),
            }
            Children [
                Text(title)
                Node {
                    min_width: px(0),
                    flex_shrink: 1.0,
                }
                TextFont { font_size: px(28) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
                --
                Node {
                    flex_grow: 1.0,
                    min_width: px(0),
                }
                --
                @help_affordance(help_title, help_description)
            ]
        ]
    }
}

/// Round "?" control that shows a help card after a short hover dwell.
pub fn help_affordance(help_title: &'static str, help_description: &'static str) -> impl Scene {
    bsn! {
        Button
        Hovered(false)
        CarbonButtonStyle { tone: CarbonButtonTone::Secondary, selected: false }
        CarbonHoverDelay { delay_seconds: 0.6, elapsed_seconds: 0.0 }
        Node {
            width: px(28),
            height: px(28),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(14)),
        }
        template(|ctx| {
            let theme = ctx.resource::<CarbonTheme>();
            Ok(BackgroundColor(theme.button_background(
                CarbonButtonTone::Secondary,
                false,
                false,
            )))
        })
        Children [
            Text("?")
            TextFont { font_size: px(14) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
            --
            Node {
                position_type: PositionType::Absolute,
                top: px(34),
                right: px(0),
                width: px(300),
                max_width: Val::Vw(85.0),
                max_height: Val::Vh(70.0),
                overflow: Overflow::scroll(),
                padding: UiRect::all(px(14)),
                flex_direction: FlexDirection::Column,
                row_gap: px(7),
                border_radius: BorderRadius::all(px(8)),
            }
            Hovered(false)
            CarbonHoverCard
            bevy::ui::GlobalZIndex(100)
            Visibility::Hidden
            template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel_raised)))
            Children [
                Text(help_title)
                TextFont { font_size: px(15) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
                --
                Text(help_description)
                TextFont { font_size: px(12) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
            ]
        ]
    }
}

/// Container for a screen's optional secondary navigation row.
pub fn screen_tabs() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            min_height: px(32),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            column_gap: px(4),
            row_gap: px(4),
        }
    }
}

/// A tab label for the second row below a page title. Attach the screen's
/// navigation observer to this scene at the call site.
pub fn screen_tab(label: &'static str, selected: bool) -> impl Scene {
    let variant = ButtonVariant::selected(selected);
    bsn! {
        @FeathersButton {
            @variant: variant,
            @caption: bsn! { @caption(label) }
        }
        CarbonTab { selected }
    }
}

/// Compact section title. Section titles are text only.
pub fn section_header(title: &'static str) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            min_height: px(24),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
        }
        Children [
            Text(title)
            TextFont { font_size: px(15) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
        ]
    }
}

/// Primary, secondary, quiet, and destructive actions share one control shape.
/// Buttons are labelled with text only: the label already says what happens.
pub fn action_button(label: &'static str, tone: CarbonButtonTone) -> impl Scene {
    let variant = match tone {
        CarbonButtonTone::Primary => ButtonVariant::Primary,
        CarbonButtonTone::Ghost => ButtonVariant::Plain,
        CarbonButtonTone::Secondary | CarbonButtonTone::Danger => ButtonVariant::Normal,
    };
    bsn! {
        @FeathersButton {
            @variant: variant,
            @caption: bsn! { @caption(label) }
        }
    }
}

/// Compact secondary copy for descriptions and helper notes.
pub fn muted_text(value: &'static str, size: f32) -> impl Scene {
    bsn! {
        Text(value)
        TextFont { font_size: px(size) }
        template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
    }
}

/// Small category/eyebrow label used above primary content.
pub fn eyebrow_text(value: &'static str) -> impl Scene {
    bsn! {
        Text(value)
        TextFont { font_size: px(10) }
        template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().quiet)))
    }
}

/// Keyboard hint with the key separated from its explanation.
pub fn key_hint(key: &'static str, label: &'static str) -> impl Scene {
    bsn! {
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(8),
        }
        Children [
            @badge(key, CarbonStatus::Neutral)
            --
            @muted_text(label, 12.0)
        ]
    }
}

/// A square image-first inventory tile. No popup is opened by selecting it.
pub fn item_art_tile(
    asset_path: &'static str,
    label: &'static str,
    quantity: Option<&'static str>,
) -> impl Scene {
    let quantity = quantity.unwrap_or("");
    item_art_card(asset_path, label, bsn! { Text(quantity) })
}

/// The tile used by `item_art_tile`, with a caller-supplied caption line.
/// `caption` must provide the `Text`; it may add marker components so a
/// projection system can keep the caption current. Font and colour are set here.
pub fn item_art_card(
    asset_path: &'static str,
    label: &'static str,
    caption: impl Scene,
) -> impl Scene {
    bsn! {
        @tile_frame(false)
        Children [
            Node {
                width: percent(100),
                height: percent(100),
                min_width: px(0),
                min_height: px(0),
            }
            template(move |ctx| {
                Ok(ImageNode::new(ctx.resource::<AssetServer>().load(asset_path)))
            })
            --
            @tile_caption_strip(label, caption, false)
        ]
    }
}

/// Empty equipment slot identified only by its icon.
pub fn equipment_slot(icon: CarbonIcon) -> impl Scene {
    bsn! {
        Node {
            width: px(58),
            height: px(58),
            flex_shrink: 0.0,
            position_type: PositionType::Relative,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(7)),
        }
        template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel_alt)))
        Children [
            @watermark(icon, 34.0, false)
        ]
    }
}

/// A labelled square gear slot. The icon is drawn as a watermark behind the
/// label so the slot reads as its body part at a glance.
pub fn gear_slot(label: &'static str, icon: CarbonIcon) -> impl Scene {
    bsn! {
        Node {
            width: px(62),
            height: px(62),
            min_width: px(62),
            min_height: px(62),
            flex_shrink: 0.0,
            position_type: PositionType::Relative,
            overflow: Overflow::clip(),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(7)),
        }
        template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel_alt)))
        Children [
            @watermark(icon, 46.0, false)
            --
            Text(label)
            TextFont { font_size: px(10) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
        ]
    }
}

/// Small semantic label with a restrained tinted surface and no outline.
pub fn badge(label: &'static str, status: CarbonStatus) -> impl Scene {
    bsn! {
        Node {
            min_height: px(22),
            padding: UiRect::axes(px(8), px(3)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(5)),
        }
        template(move |ctx| {
            Ok(BackgroundColor(
                ctx.resource::<CarbonTheme>().status_background(status),
            ))
        })
        Children [
            Text(label)
            TextFont { font_size: px(10) }
            template(move |ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().status_color(status))))
        ]
    }
}

/// Label, current value, and semantic progress fill.
pub fn stat_bar(
    label: &'static str,
    value: &'static str,
    fraction: f32,
    status: CarbonStatus,
) -> impl Scene {
    let fraction = fraction.clamp(0.0, 1.0);
    bsn! {
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
        }
        Children [
            Node {
                width: percent(100),
                min_width: px(0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(7),
            }
            Children [
                Text(label)
                Node { min_width: px(0), flex_shrink: 1.0 }
                TextFont { font_size: px(12) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                --
                Node {
                    flex_grow: 1.0,
                    min_width: px(0),
                }
                --
                Text(value)
                TextFont { font_size: px(12) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
            ]
            --
            Node {
                width: percent(100),
                height: px(6),
                overflow: Overflow::clip(),
                border_radius: BorderRadius::all(px(3)),
            }
            template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().surface_deep)))
            Children [
                Node {
                    width: percent(fraction * 100.0),
                    height: percent(100),
                    border_radius: BorderRadius::all(px(3)),
                }
                template(move |ctx| {
                    Ok(BackgroundColor(
                        ctx.resource::<CarbonTheme>().status_color(status),
                    ))
                })
            ]
        ]
    }
}

/// Square, selectable item control for goods without artwork: the icon is a
/// watermark behind the name and quantity. Pass "" when the item is not stacked.
pub fn item_tile(
    icon: CarbonIcon,
    label: &'static str,
    quantity: &'static str,
    selected: bool,
) -> impl Scene {
    item_tile_scene(icon, label, quantity, selected)
}

/// Optional-quantity variant for items that may not be stackable.
pub fn item_tile_optional(
    icon: CarbonIcon,
    label: &'static str,
    quantity: Option<&'static str>,
    selected: bool,
) -> impl Scene {
    item_tile_scene(icon, label, quantity.unwrap_or(""), selected)
}

fn item_tile_scene(
    icon: CarbonIcon,
    label: &'static str,
    quantity: &'static str,
    selected: bool,
) -> impl Scene {
    bsn! {
        @icon_tile(icon, label, bsn! { Text(quantity) }, selected)
        Button
        Hovered(false)
        CarbonButtonStyle { tone: CarbonButtonTone::Secondary, selected }
        CarbonSelection { selected }
    }
}

/// Non-interactive icon tile with a caller-supplied caption line; the icon
/// counterpart of `item_art_card`. `caption` must provide the `Text` and may add
/// marker components for projection.
pub fn item_icon_card(icon: CarbonIcon, label: &'static str, caption: impl Scene) -> impl Scene {
    icon_tile(icon, label, caption, false)
}

fn icon_tile(
    icon: CarbonIcon,
    label: &'static str,
    caption: impl Scene,
    selected: bool,
) -> impl Scene {
    bsn! {
        @tile_frame(selected)
        Children [
            @watermark(icon, 84.0, selected)
            --
            @tile_caption_strip(label, caption, true)
        ]
    }
}

/// Square 112 px tile surface shared by art and icon tiles.
fn tile_frame(selected: bool) -> impl Scene {
    bsn! {
        Node {
            width: px(112),
            height: px(112),
            min_width: px(112),
            min_height: px(112),
            flex_basis: px(112),
            flex_shrink: 0.0,
            position_type: PositionType::Relative,
            overflow: Overflow::clip(),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(7)),
        }
        template(move |ctx| {
            let theme = ctx.resource::<CarbonTheme>();
            Ok(BackgroundColor(if selected { theme.panel_raised } else { theme.panel_alt }))
        })
    }
}

/// Name and caption overlaid at the bottom of a tile. Icon tiles use a
/// translucent strip so the watermark shows through behind the text.
fn tile_caption_strip(label: &'static str, caption: impl Scene, translucent: bool) -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            bottom: px(0),
            width: percent(100),
            min_width: px(0),
            padding: UiRect::axes(px(7), px(6)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Start,
            row_gap: px(2),
        }
        template(move |ctx| {
            let surface = ctx.resource::<CarbonTheme>().surface_deep;
            Ok(BackgroundColor(if translucent { surface.with_alpha(0.72) } else { surface }))
        })
        Children [
            Text(label)
            TextFont { font_size: px(11) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
            --
            @{caption}
            TextFont { font_size: px(10) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().quiet)))
        ]
    }
}

/// A tile with its actions stacked underneath, e.g. Buy or Sell buttons.
pub fn tile_with_actions(tile: impl Scene, actions: impl SceneList) -> impl Scene {
    bsn! {
        Node {
            width: px(112),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            row_gap: px(6),
        }
        Children [
            @{tile}
            --
            {actions}
        ]
    }
}

/// Wrapping grid for item tiles.
pub fn tile_grid(tiles: impl SceneList) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            min_width: px(0),
            min_height: px(112),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            align_content: AlignContent::Start,
            align_items: AlignItems::Start,
            column_gap: px(8),
            row_gap: px(8),
        }
        Children [
            {tiles}
        ]
    }
}

/// Inline linked term with a delayed information card. Moving onto the card
/// keeps it visible; leaving the trigger resets its dwell timer.
pub fn reference_term(
    label: &'static str,
    title: &'static str,
    category: &'static str,
    description: &'static str,
) -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Relative,
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
        }
        Hovered(false)
        CarbonHoverDelay { delay_seconds: 0.6, elapsed_seconds: 0.0 }
        Children [
            Text(label)
            TextFont { font_size: px(13) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().accent)))
            --
            Node {
                position_type: PositionType::Absolute,
                top: percent(100),
                left: px(0),
                width: px(320),
                padding: UiRect::all(px(14)),
                flex_direction: FlexDirection::Column,
                row_gap: px(7),
                border_radius: BorderRadius::all(px(8)),
            }
            Hovered(false)
            CarbonHoverCard
            bevy::ui::GlobalZIndex(100)
            Visibility::Hidden
            template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel_raised)))
            Children [
                Text(category)
                TextFont { font_size: px(10) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().quiet)))
                --
                Text(title)
                TextFont { font_size: px(16) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
                --
                Text(description)
                TextFont { font_size: px(12) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
            ]
        ]
    }
}

fn carbon_icon(icon: CarbonIcon, size: f32, tone: GlyphTone) -> impl Scene {
    let rect = icon.atlas_rect();

    bsn! {
        Node {
            width: px(size),
            height: px(size),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        Children [
            Node {
                width: percent(100),
                height: percent(100),
            }
            template(move |ctx| {
                let theme = ctx.resource::<CarbonTheme>();
                let color = match tone {
                    GlyphTone::Watermark(selected) => {
                        let base = if selected { theme.accent } else { theme.muted };
                        base.with_alpha(0.45)
                    }
                };
                let atlas = ctx.resource::<AssetServer>().load(CARBON_ICON_ATLAS_PATH);
                Ok(ImageNode::new(atlas)
                    .with_rect(rect)
                    .with_mode(NodeImageMode::Stretch)
                    .with_color(color))
            })
        ]
    }
}

/// Icon centred over its parent and absolutely positioned, so following
/// siblings (labels) draw on top of it.
fn watermark(icon: CarbonIcon, size: f32, selected: bool) -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            top: px(0),
            left: px(0),
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        Children [
            @carbon_icon(icon, size, GlyphTone::Watermark(selected))
        ]
    }
}
