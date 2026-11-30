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
    CarbonButtonTone, CarbonHighlight, CarbonReference, CarbonReferenceTrigger, CarbonSelection,
    CarbonStatus, CarbonTheme,
    reference::{ReferenceLink, reference_click},
    theme::{CarbonButtonStyle, CarbonTab},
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
    Helmet,
    Amulet,
    Pauldrons,
    Cuirass,
    /// Gauntlet for the character's left hand (thumb pointing right on screen).
    GauntletLeft,
    /// Gauntlet for the character's right hand (thumb pointing left on screen).
    GauntletRight,
    Greaves,
    Boots,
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
            Self::Helmet => 29,
            Self::Amulet => 30,
            Self::Pauldrons => 31,
            Self::Cuirass => 32,
            Self::GauntletLeft => 33,
            Self::GauntletRight => 34,
            Self::Greaves => 35,
            Self::Boots => 36,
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
pub(crate) enum GlyphTone {
    /// Large, low-contrast glyph drawn behind a tile's text. The flag marks a
    /// selected tile, which uses the accent colour.
    Watermark(bool),
    /// Full-strength glyph in a highlight colour, such as a resource icon.
    Highlight(CarbonHighlight),
    /// Quiet control glyph, such as the reference card's Back and Close.
    Muted,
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
            // Titles are one line. A wrapping title is measured as one word per
            // line and reserves that height even when it fits.
            TextLayout { linebreak: LineBreak::NoWrap }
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
                // Titles are one line. A wrapping title is measured as one word per
                // line and reserves that height even when it fits.
                TextLayout { linebreak: LineBreak::NoWrap }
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
    // Screen help is hover-only, as in the design: clicks stay with the window.
    let guide = Some(CarbonReference::guide(help_title, help_description));
    bsn! {
        Button
        Hovered(false)
        CarbonButtonStyle { tone: CarbonButtonTone::Secondary, selected: false }
        CarbonReferenceTrigger(guide)
        // Title-bar controls come after the window's content in tab order.
        TabIndex(1)
        FocusIndicator
        EntityCursor::System(SystemCursorIcon::Help)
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
    key_hint_with(bsn! { Text(key) }, label)
}

/// `key_hint` whose key is a caller-supplied `Text` scene, so a projection
/// can show the current binding of a rebindable action.
pub fn key_hint_with(key: impl Scene, label: &'static str) -> impl Scene {
    bsn! {
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(8),
        }
        Children [
            Node {
                min_height: px(22),
                padding: UiRect::axes(px(8), px(3)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(5)),
            }
            template(|ctx| {
                let theme = ctx.resource::<CarbonTheme>();
                Ok(BackgroundColor(theme.status_background(CarbonStatus::Neutral)))
            })
            Children [
                @{key}
                TextFont { font_size: px(10) }
                template(|ctx| {
                    let theme = ctx.resource::<CarbonTheme>();
                    Ok(TextColor(theme.status_color(CarbonStatus::Neutral)))
                })
            ]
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

/// An artwork tile whose content is filled by a projection system, for lists
/// such as carried items whose entries change at runtime. `art` patches the
/// image node (add a marker; the projection sets its `ImageNode`), `label`
/// must provide the name `Text`, and `caption` the caption line.
pub fn item_art_slot(art: impl Scene, label: impl Scene, caption: impl Scene) -> impl Scene {
    bsn! {
        @tile_frame(false)
        Children [
            Node {
                width: percent(100),
                height: percent(100),
                min_width: px(0),
                min_height: px(0),
            }
            ImageNode
            @{art}
            --
            @tile_caption_strip_with(label, caption, false)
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

/// Side of a `paper_doll_slot`. Slots are square like item tiles, so an
/// equipped item's artwork fits them the same way.
pub const PAPER_DOLL_SLOT_SIZE: f32 = 50.0;

/// Equipment on a character: `image_path` (a full-body portrait) drawn at
/// `size`, with `slots` from `paper_doll_slot` placed over the body parts they
/// equip. Slot positions are in the same `size` coordinates. The doll is
/// centred in its parent.
pub fn paper_doll(image_path: &'static str, size: Vec2, slots: impl SceneList) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::Center,
        }
        Children [
            Node {
                width: px(size.x),
                height: px(size.y),
                flex_shrink: 0.0,
                position_type: PositionType::Relative,
            }
            template(move |ctx| {
                let image = ctx.resource::<AssetServer>().load(image_path);
                Ok(ImageNode::new(image).with_mode(NodeImageMode::Stretch))
            })
            Children [
                {slots}
            ]
        ]
    }
}

/// A square, slightly transparent equipment slot centred on `center` (in the
/// `paper_doll`'s coordinates), so the body part stays visible behind it. It
/// matches the item tiles' surface and corner radius, with the slot's icon
/// above a small label.
pub fn paper_doll_slot(label: &'static str, icon: CarbonIcon, center: Vec2) -> impl Scene {
    let corner = center - Vec2::splat(PAPER_DOLL_SLOT_SIZE * 0.5);
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            left: px(corner.x),
            top: px(corner.y),
            width: px(PAPER_DOLL_SLOT_SIZE),
            height: px(PAPER_DOLL_SLOT_SIZE),
            overflow: Overflow::clip(),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(1),
            border_radius: BorderRadius::all(px(7)),
        }
        template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel_alt.with_alpha(0.78))))
        Children [
            @carbon_icon(icon, 24.0, GlyphTone::Watermark(false))
            --
            Text(label)
            TextFont { font_size: px(9) }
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
        TabIndex(0)
        FocusIndicator
        EntityCursor::System(SystemCursorIcon::Pointer)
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
    tile_caption_strip_with(bsn! { Text(label) }, caption, translucent)
}

/// `tile_caption_strip` with a caller-supplied name scene that provides the `Text`.
fn tile_caption_strip_with(
    label: impl Scene,
    caption: impl Scene,
    translucent: bool,
) -> impl Scene {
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
            @{label}
            TextFont { font_size: px(11) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
            --
            @{caption}
            TextFont { font_size: px(10) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().quiet)))
        ]
    }
}

/// Icon and coloured name that head every resource cell.
fn resource_heading(
    icon: CarbonIcon,
    label: &'static str,
    highlight: CarbonHighlight,
) -> impl Scene {
    bsn! {
        Node {
            min_width: px(0),
            flex_shrink: 1.0,
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(8),
        }
        Children [
            @carbon_icon(icon, 22.0, GlyphTone::Highlight(highlight))
            --
            Text(label)
            Node { min_width: px(0) }
            TextFont { font_size: px(13) }
            template(move |ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().highlight(highlight))))
        ]
    }
}

/// Surface shared by resource cells.
fn resource_cell_frame() -> impl Scene {
    bsn! {
        Node {
            min_width: px(0),
            padding: UiRect::axes(px(10), px(8)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            row_gap: px(6),
            border_radius: BorderRadius::all(px(6)),
        }
        template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel_alt)))
    }
}

/// Compact cell for a stackable resource: tinted icon and coloured name, with
/// `value` (usually the amount) at the end of the line. Resources use these
/// cells in a `resource_grid` rather than tiles, so they read as counts and
/// stay visually distinct from individual items, which use artwork tiles.
/// `value` is a `Text` or `rich_text` line; a plain `Text` gets the cell's font.
pub fn resource_cell(
    icon: CarbonIcon,
    label: &'static str,
    highlight: CarbonHighlight,
    value: impl Scene,
) -> impl Scene {
    bsn! {
        @resource_cell_frame()
        Children [
            Node {
                width: percent(100),
                min_height: px(24),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(8),
            }
            Children [
                @resource_heading(icon, label, highlight)
                --
                @{value}
                TextFont { font_size: px(14) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
            ]
        ]
    }
}

/// Compact resource cell for trading, on one line: tinted icon, then the
/// coloured name above `caption` (a price line), then `actions` such as a Buy
/// button at the end.
pub fn resource_trade_cell(
    icon: CarbonIcon,
    label: &'static str,
    highlight: CarbonHighlight,
    caption: impl Scene,
    actions: impl SceneList,
) -> impl Scene {
    bsn! {
        Node {
            min_width: px(0),
            padding: UiRect::new(px(8), px(5), px(5), px(5)),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(7),
            border_radius: BorderRadius::all(px(6)),
        }
        template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel_alt)))
        Children [
            @carbon_icon(icon, 20.0, GlyphTone::Highlight(highlight))
            --
            Node {
                flex_grow: 1.0,
                min_width: px(0),
                flex_direction: FlexDirection::Column,
                row_gap: px(1),
            }
            Children [
                Text(label)
                TextFont { font_size: px(12) }
                template(move |ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().highlight(highlight))))
                --
                @{caption}
                TextFont { font_size: px(11) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
            ]
            --
            {actions}
        ]
    }
}

/// Grid of resource cells with `columns` equal columns. Rows are added as the
/// number of resources grows.
pub fn resource_grid(columns: u16, cells: impl SceneList) -> impl Scene {
    let template_columns: Vec<RepeatedGridTrack> = RepeatedGridTrack::flex(columns, 1.0);
    bsn! {
        Node {
            display: Display::Grid,
            width: percent(100),
            min_width: px(0),
            grid_template_columns: template_columns,
            column_gap: px(6),
            row_gap: px(6),
        }
        Children [
            {cells}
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

/// Inline linked term that opens the reference card: after a hover dwell, or
/// pinned on click.
pub fn reference_term(
    label: &'static str,
    title: &'static str,
    category: &'static str,
    description: &'static str,
) -> impl Scene {
    let entry = Some(CarbonReference {
        category,
        ..CarbonReference::tip(title, description)
    });
    bsn! {
        Text(label)
        TextFont { font_size: px(13) }
        template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().accent)))
        CarbonReferenceTrigger(entry)
        ReferenceLink
        EntityCursor::System(SystemCursorIcon::Pointer)
        on(reference_click)
    }
}

pub(crate) fn carbon_icon(icon: CarbonIcon, size: f32, tone: GlyphTone) -> impl Scene {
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
                    GlyphTone::Highlight(highlight) => theme.highlight(highlight),
                    GlyphTone::Muted => theme.muted,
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
