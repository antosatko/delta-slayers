//! Reference cards, ported from the UI design (`designs/ui`, "reference card").
//!
//! One shared card explains whatever the player points at. Any node becomes a
//! trigger by carrying `CarbonReferenceTrigger`; highlighted terms in
//! `rich_text` and `tip_marker`s are triggers too. Behaviour follows the
//! design:
//!
//! - The card opens after a 600 ms hover dwell; leaving before then cancels
//!   it. It stays open while the pointer is on the trigger or the card, and
//!   closes 180 ms after leaving both.
//! - Clicking a term or tip marker opens the card at once and pins it. Other
//!   triggers (tiles, cells, the window "?") are hover-only so their clicks
//!   keep their primary action.
//! - The card can nest: links in its text and its Related list open the
//!   linked entry in the same card, pin it, and remember the way back. Back
//!   (or Escape) returns one level; Close, Escape at the first level, or a
//!   press outside the card closes it.
//! - The card opens below its trigger, or above when only that fits, and keeps
//!   that side and its trigger-facing edge while navigating, so entries of
//!   different lengths do not make it jump.
//!
//! Entries are `CarbonReference` values. Linked entries are `&'static`, so a
//! game declares its glossary as `static` items that may link to each other
//! in cycles. Spawn `reference_card` once; it serves every screen.

use bevy::{
    feathers::focus::FocusIndicator,
    input::mouse::{MouseScrollUnit, MouseWheel},
    input_focus::{InputFocus, InputFocusVisible, tab_navigation::TabIndex},
    picking::{cursor::EntityCursor, events::PointerClick, hover::Hovered, pointer::PointerButton},
    prelude::*,
    ui::UiGlobalTransform,
    ui_widgets::{Activate, Button},
    window::{PrimaryWindow, SystemCursorIcon},
};

use crate::{
    CarbonButtonTone, CarbonHighlight, CarbonIcon, CarbonInline, CarbonRichText, CarbonTerm,
    CarbonTextTone, CarbonTheme,
    rich_text::rich_text_links,
    theme::CarbonButtonStyle,
    widgets::{CARBON_ICON_ATLAS_PATH, GlyphTone, carbon_icon},
};

/// Hover dwell before a card opens, in seconds.
const OPEN_DELAY_SECONDS: f32 = 0.6;
/// Grace period after the pointer leaves the trigger and card, in seconds.
const CLOSE_DELAY_SECONDS: f32 = 0.18;
const CARD_WIDTH: f32 = 360.0;
/// Distance kept from the window edges.
const CARD_MARGIN: f32 = 12.0;
/// Gap between the trigger and the card.
const CARD_GAP: f32 = 8.0;
const PARAGRAPHS: usize = 4;
const PARAGRAPH_SLOTS: usize = 64;
const FACT_ROWS: usize = 6;
const RELATED_SLOTS: usize = 16;
/// Pixels scrolled per mouse-wheel line.
const SCROLL_LINE_PIXELS: f32 = 24.0;

/// A run of description text: plain words, or a link to another entry shown
/// as `label`.
#[derive(Clone, Copy, Debug)]
pub enum ReferenceSpan {
    Text(&'static str),
    Link(&'static str, &'static CarbonReference),
}

/// The description of an entry.
#[derive(Clone, Copy, Debug)]
pub enum ReferenceBody {
    /// One plain paragraph, for simple tips.
    Plain(&'static str),
    /// Paragraphs of text and links.
    Paragraphs(&'static [&'static [ReferenceSpan]]),
}

/// One reference-card entry.
#[derive(Clone, Copy)]
pub struct CarbonReference {
    pub title: &'static str,
    /// Line above the title, such as "Resource / Material" or "Screen guide". The UI font has no middle dot, so separate parts with a slash.
    pub category: &'static str,
    pub icon: CarbonIcon,
    /// Colour of the icon and title.
    pub highlight: CarbonHighlight,
    pub body: ReferenceBody,
    /// Heading of the facts table; the table is omitted when `facts` is empty.
    pub facts_title: &'static str,
    /// Label and value rows. Up to six are shown.
    pub facts: &'static [(&'static str, &'static str)],
    /// Entries listed under "Related".
    pub related: &'static [&'static CarbonReference],
}

impl CarbonReference {
    /// A short tip: a title and one paragraph, replacing an on-screen caption.
    pub const fn tip(title: &'static str, text: &'static str) -> Self {
        Self {
            title,
            category: "Tip",
            icon: CarbonIcon::Book,
            highlight: CarbonHighlight::Accent,
            body: ReferenceBody::Plain(text),
            facts_title: "",
            facts: &[],
            related: &[],
        }
    }

    /// A window's help entry, shown by its "?" control.
    pub const fn guide(title: &'static str, text: &'static str) -> Self {
        Self {
            category: "Screen guide",
            icon: CarbonIcon::Quest,
            ..Self::tip(title, text)
        }
    }

    fn paragraphs(&self) -> Vec<CarbonRichText> {
        match self.body {
            ReferenceBody::Plain(text) => vec![CarbonRichText(vec![CarbonInline::text(text)])],
            ReferenceBody::Paragraphs(paragraphs) => paragraphs
                .iter()
                .map(|spans| CarbonRichText(spans.iter().map(span_inline).collect()))
                .collect(),
        }
    }

    fn related_line(&self) -> CarbonRichText {
        let mut line = Vec::new();
        for (index, entry) in self.related.iter().enumerate() {
            if index > 0 {
                line.push(CarbonInline::text("   "));
            }
            line.push(link_inline(entry.title, entry));
        }
        CarbonRichText(line)
    }
}

/// Entries are identified by title and category; their content is static.
impl PartialEq for CarbonReference {
    fn eq(&self, other: &Self) -> bool {
        self.title == other.title && self.category == other.category
    }
}

impl Eq for CarbonReference {}

/// Entries can link to each other in cycles, so only the identity is printed.
impl std::fmt::Debug for CarbonReference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CarbonReference")
            .field("title", &self.title)
            .field("category", &self.category)
            .finish_non_exhaustive()
    }
}

fn span_inline(span: &ReferenceSpan) -> CarbonInline {
    match *span {
        ReferenceSpan::Text(text) => CarbonInline::text(text),
        ReferenceSpan::Link(label, entry) => link_inline(label, entry),
    }
}

fn link_inline(label: &'static str, entry: &'static CarbonReference) -> CarbonInline {
    CarbonInline::Term(CarbonTerm {
        label,
        icon: None,
        highlight: entry.highlight,
        reference: Some(entry),
    })
}

/// Opens the reference card for this entry when the node (or a descendant)
/// is hovered. Hover-only unless the node also handles clicks (terms and
/// `tip_marker`s pin the card on click).
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[require(Hovered)]
pub struct CarbonReferenceTrigger(pub Option<CarbonReference>);

/// A link inside the card: clicking it navigates the card to the entry.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ReferenceLink(pub(crate) Option<&'static CarbonReference>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CardSide {
    Below,
    Above,
}

/// State of the shared reference card. Read `is_open` to let the card take
/// Escape and outside clicks before other UI does.
#[derive(Resource, Debug, Default)]
pub struct CarbonReferenceCard {
    /// The node the card is attached to.
    trigger: Option<Entity>,
    current: Option<CarbonReference>,
    /// Entries to return to with Back, most recent last.
    history: Vec<CarbonReference>,
    pinned: bool,
    side: Option<CardSide>,
    /// The most specific trigger under the pointer.
    hovered_trigger: Option<Entity>,
    /// Trigger being dwelt on and for how long.
    dwell: Option<(Entity, f32)>,
    close_elapsed: f32,
}

impl CarbonReferenceCard {
    pub fn is_open(&self) -> bool {
        self.current.is_some()
    }

    fn open(&mut self, trigger: Entity, entry: CarbonReference, pinned: bool) {
        *self = Self {
            trigger: Some(trigger),
            current: Some(entry),
            pinned,
            hovered_trigger: self.hovered_trigger,
            ..default()
        };
    }

    fn close(&mut self) {
        *self = Self {
            hovered_trigger: self.hovered_trigger,
            ..default()
        };
    }

    /// Shows `next` in the open card, remembering the current entry for Back.
    fn navigate(&mut self, next: CarbonReference) {
        if let Some(current) = self.current.replace(next) {
            self.history.push(current);
        }
        self.pinned = true;
    }

    /// Returns to the previous entry. Returns false at the first level.
    fn back(&mut self) -> bool {
        match self.history.pop() {
            Some(previous) => {
                self.current = Some(previous);
                true
            }
            None => false,
        }
    }

    /// A click on a term pins its card, or closes the card if it is already
    /// pinned to that term.
    fn toggle_pin(&mut self, trigger: Entity, entry: CarbonReference) {
        if self.trigger == Some(trigger) && self.is_open() {
            if self.pinned {
                self.close();
            } else {
                self.pinned = true;
            }
        } else {
            self.open(trigger, entry, true);
        }
    }
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub(crate) struct ReferenceCardRoot;

#[derive(Component, Clone, Copy, Debug, Default)]
pub(crate) struct ReferenceCardContent;

/// Parts of the card that projection fills.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ReferencePart {
    #[default]
    Back,
    Icon,
    Category,
    Title,
    Paragraph(usize),
    Facts,
    FactsTitle,
    FactRow(usize),
    FactLabel(usize),
    FactValue(usize),
    Related,
    RelatedLine,
}

/// The shared reference card. Spawn it once at startup; it is hidden until a
/// trigger opens it and serves every screen.
pub fn reference_card() -> impl Scene {
    let paragraphs: Vec<_> = (0..PARAGRAPHS)
        .map(|index| {
            bsn! {
                @rich_text_links(PARAGRAPH_SLOTS, 14.0, CarbonTextTone::Ink)
                ReferencePart::Paragraph(index)
            }
        })
        .collect();
    let fact_rows: Vec<_> = (0..FACT_ROWS).map(fact_row).collect();
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: px(CARD_WIDTH),
            max_width: Val::Vw(92.0),
            flex_direction: FlexDirection::Column,
            overflow: Overflow::clip(),
            border: UiRect::all(px(1)),
        }
        ReferenceCardRoot
        Hovered(false)
        GlobalZIndex(300)
        Visibility::Hidden
        BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.52), px(0), px(14), px(0), px(40))
        template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().surface_deep)))
        template(|ctx| Ok(BorderColor::all(ctx.resource::<CarbonTheme>().line_strong)))
        Children [
            // Header: Back, icon, category and title, Close.
            Node {
                min_height: px(60),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(10),
                padding: UiRect::axes(px(12), px(10)),
                border: UiRect::bottom(px(1)),
            }
            template(|ctx| Ok(BorderColor::all(ctx.resource::<CarbonTheme>().line)))
            Children [
                @card_button(CarbonIcon::Back)
                ReferencePart::Back
                on(|_activate: On<Activate>, mut card: ResMut<CarbonReferenceCard>| {
                    card.back();
                })
                --
                Node {
                    width: px(38),
                    height: px(38),
                    flex_shrink: 0.0,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1)),
                }
                template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel_alt)))
                template(|ctx| Ok(BorderColor::all(ctx.resource::<CarbonTheme>().line)))
                Children [
                    Node { width: px(24), height: px(24) }
                    ReferencePart::Icon
                    template(|ctx| {
                        let atlas = ctx.resource::<AssetServer>().load(CARBON_ICON_ATLAS_PATH);
                        Ok(ImageNode::new(atlas).with_mode(NodeImageMode::Stretch))
                    })
                ]
                --
                Node {
                    flex_grow: 1.0,
                    min_width: px(0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                }
                Children [
                    Text("")
                    ReferencePart::Category
                    TextFont { font_size: px(12) }
                    template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                    --
                    Text("")
                    ReferencePart::Title
                    TextFont { font_size: px(17) }
                    template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
                ]
                --
                @card_button(CarbonIcon::Close)
                on(|_activate: On<Activate>, mut card: ResMut<CarbonReferenceCard>| {
                    card.close();
                })
            ]
            --
            // Scrolling content: description, facts, related entries.
            Node {
                min_height: px(0),
                flex_shrink: 1.0,
                flex_direction: FlexDirection::Column,
                row_gap: px(11),
                padding: UiRect::new(px(15), px(15), px(13), px(15)),
                overflow: Overflow::scroll_y(),
            }
            ReferenceCardContent
            Children [
                {paragraphs}
                --
                Node {
                    flex_direction: FlexDirection::Column,
                    margin: UiRect::top(px(3)),
                    padding: UiRect::top(px(11)),
                    border: UiRect::top(px(1)),
                }
                ReferencePart::Facts
                template(|ctx| Ok(BorderColor::all(ctx.resource::<CarbonTheme>().line)))
                Children [
                    Text("")
                    Node { margin: UiRect::bottom(px(7)) }
                    ReferencePart::FactsTitle
                    TextFont { font_size: px(13) }
                    template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                    --
                    {fact_rows}
                ]
                --
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(7),
                    margin: UiRect::top(px(3)),
                    padding: UiRect::top(px(11)),
                    border: UiRect::top(px(1)),
                }
                ReferencePart::Related
                template(|ctx| Ok(BorderColor::all(ctx.resource::<CarbonTheme>().line)))
                Children [
                    Text("Related")
                    TextFont { font_size: px(13) }
                    template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                    --
                    @rich_text_links(RELATED_SLOTS, 13.0, CarbonTextTone::Ink)
                    ReferencePart::RelatedLine
                ]
            ]
        ]
    }
}

/// Square icon button in the card header.
fn card_button(icon: CarbonIcon) -> impl Scene {
    bsn! {
        Button
        Hovered(false)
        EntityCursor::System(SystemCursorIcon::Pointer)
        CarbonButtonStyle { tone: CarbonButtonTone::Ghost, selected: false }
        Node {
            width: px(29),
            height: px(29),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        Children [
            @carbon_icon(icon, 18.0, GlyphTone::Muted)
        ]
    }
}

/// One label/value row of the facts table.
fn fact_row(index: usize) -> impl Scene {
    bsn! {
        Node {
            display: Display::None,
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            column_gap: px(12),
            padding: UiRect::axes(px(0), px(6)),
            border: UiRect::bottom(px(1)),
        }
        ReferencePart::FactRow(index)
        template(|ctx| Ok(BorderColor::all(ctx.resource::<CarbonTheme>().line)))
        Children [
            Text("")
            ReferencePart::FactLabel(index)
            TextFont { font_size: px(13) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
            --
            Text("")
            ReferencePart::FactValue(index)
            TextLayout { justify: Justify::Right }
            TextFont { font_size: px(13) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
        ]
    }
}

/// Small round "?" next to a label or heading, replacing a caption: hovering
/// shows `entry`, clicking pins it.
pub fn tip_marker(entry: CarbonReference) -> impl Scene {
    let trigger = Some(entry);
    bsn! {
        Node {
            width: px(18),
            height: px(18),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(9)),
        }
        CarbonReferenceTrigger(trigger)
        ReferenceLink
        TabIndex(0)
        FocusIndicator
        EntityCursor::System(SystemCursorIcon::Help)
        on(reference_click)
        template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel_alt)))
        Children [
            Text("?")
            Pickable::IGNORE
            TextFont { font_size: px(11) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
        ]
    }
}

/// Section title followed by a `tip_marker` with what used to be its caption.
pub fn section_header_with_tip(title: &'static str, entry: CarbonReference) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            min_height: px(24),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(7),
        }
        Children [
            Text(title)
            TextFont { font_size: px(15) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
            --
            @tip_marker(entry)
        ]
    }
}

/// Click handler for terms, tip markers, and links inside the card: a link
/// navigates the card, a trigger pins (or unpins) its card.
pub(crate) fn reference_click(
    mut click: On<PointerClick>,
    targets: Query<(&CarbonReferenceTrigger, &ReferenceLink)>,
    mut card: ResMut<CarbonReferenceCard>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    let entity = click.entity;
    let Ok((trigger, link)) = targets.get(entity) else {
        return;
    };
    if let Some(next) = link.0 {
        card.navigate(*next);
        click.propagate(false);
    } else if let Some(entry) = trigger.0 {
        card.toggle_pin(entity, entry);
        click.propagate(false);
    }
}

/// Opens the card after a hover dwell and closes unpinned cards shortly after
/// the pointer leaves both the trigger and the card.
pub(crate) fn track_reference_hover(
    time: Res<Time<Real>>,
    mut card: ResMut<CarbonReferenceCard>,
    triggers: Query<(
        Entity,
        &CarbonReferenceTrigger,
        &Hovered,
        &ComputedNode,
        &InheritedVisibility,
    )>,
    roots: Query<&Hovered, With<ReferenceCardRoot>>,
    focus: Res<InputFocus>,
    focus_visible: Res<InputFocusVisible>,
) {
    // A trigger focused from the keyboard opens its card at once, as in the
    // design; it stays open while focused.
    let focused = focus.get().filter(|_| focus_visible.0).and_then(|entity| {
        triggers
            .get(entity)
            .ok()
            .and_then(|(entity, trigger, _, _, _)| trigger.0.map(|entry| (entity, entry)))
    });

    // Nested triggers (a price inside a resource cell) are all hovered; the
    // smallest one is what the pointer is actually on.
    let hovered = triggers
        .iter()
        .filter(|(_, _, hovered, _, visible)| hovered.get() && visible.get())
        .filter_map(|(entity, trigger, _, node, _)| trigger.0.map(|entry| (entity, entry, node)))
        .min_by(|a, b| area(a.2).total_cmp(&area(b.2)))
        .map(|(entity, entry, _)| (entity, entry));
    let on_card = roots.iter().any(Hovered::get);
    let delta = time.delta_secs();

    // Timers tick every frame; only opening and closing change what is shown.
    let state = card.bypass_change_detection();
    let mut changed = false;
    state.hovered_trigger = hovered.map(|(entity, _)| entity);

    // A trigger that disappears (its window closed) takes the card with it.
    if let Some(trigger) = state.trigger
        && !triggers
            .get(trigger)
            .is_ok_and(|(_, _, _, _, visible)| visible.get())
    {
        state.close();
        changed = true;
    }

    if let Some((entity, entry)) = focused
        && state.trigger != Some(entity)
        && hovered.is_none()
    {
        state.open(entity, entry, false);
        changed = true;
    }

    match hovered {
        Some((entity, entry)) if state.trigger != Some(entity) => {
            let elapsed = match state.dwell {
                Some((dwelt, elapsed)) if dwelt == entity => elapsed + delta,
                _ => delta,
            };
            if elapsed >= OPEN_DELAY_SECONDS {
                state.open(entity, entry, false);
                changed = true;
            } else {
                state.dwell = Some((entity, elapsed));
            }
        }
        _ => state.dwell = None,
    }

    let on_trigger = state.trigger.is_some()
        && (state.hovered_trigger == state.trigger
            || focused.map(|(entity, _)| entity) == state.trigger);
    if state.is_open() && !state.pinned && !on_card && !on_trigger {
        state.close_elapsed += delta;
        if state.close_elapsed >= CLOSE_DELAY_SECONDS {
            state.close();
            changed = true;
        }
    } else {
        state.close_elapsed = 0.0;
    }

    if changed {
        card.set_changed();
    }
}

fn area(node: &ComputedNode) -> f32 {
    node.size.x * node.size.y
}

/// Escape steps back or closes, a press outside the card closes it, and the
/// mouse wheel scrolls its content. Runs after the game's own input, which
/// should leave Escape and right-click alone while `is_open` is true.
pub(crate) fn handle_reference_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: MessageReader<MouseWheel>,
    mut card: ResMut<CarbonReferenceCard>,
    roots: Query<&Hovered, With<ReferenceCardRoot>>,
    mut content: Query<(&mut ScrollPosition, &ComputedNode), With<ReferenceCardContent>>,
) {
    if !card.is_open() {
        wheel.clear();
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        if !card.back() {
            card.close();
        }
        wheel.clear();
        return;
    }
    let on_card = roots.iter().any(Hovered::get);
    let pressed = mouse.any_just_pressed([MouseButton::Left, MouseButton::Right]);
    if pressed && !on_card && card.hovered_trigger != card.trigger {
        card.close();
    }

    let scroll: f32 = wheel
        .read()
        .map(|event| match event.unit {
            MouseScrollUnit::Line => event.y * SCROLL_LINE_PIXELS,
            MouseScrollUnit::Pixel => event.y,
        })
        .sum();
    if on_card && scroll != 0.0 {
        for (mut position, node) in &mut content {
            let overflow = (node.content_size.y - node.size.y).max(0.0) * node.inverse_scale_factor;
            position.0.y = (position.0.y - scroll).clamp(0.0, overflow);
        }
    }
}

type PartData = (
    &'static ReferencePart,
    Option<&'static mut Node>,
    Option<&'static mut Text>,
    Option<&'static mut TextColor>,
    Option<&'static mut ImageNode>,
    Option<&'static mut CarbonRichText>,
);

/// Fills the card's parts from the current entry whenever it changes.
pub(crate) fn project_reference_card(
    card: Res<CarbonReferenceCard>,
    theme: Res<CarbonTheme>,
    mut parts: Query<PartData>,
    mut content: Query<&mut ScrollPosition, With<ReferenceCardContent>>,
) {
    if !card.is_changed() {
        return;
    }
    let Some(entry) = card.current else {
        return;
    };
    let paragraphs = entry.paragraphs();
    let highlight = theme.highlight(entry.highlight);

    for (part, node, text, color, image, rich) in &mut parts {
        let shown = match *part {
            ReferencePart::Back => Some(!card.history.is_empty()),
            ReferencePart::Paragraph(index) => Some(index < paragraphs.len()),
            ReferencePart::Facts => Some(!entry.facts.is_empty()),
            ReferencePart::FactRow(index) => Some(index < entry.facts.len()),
            ReferencePart::Related => Some(!entry.related.is_empty()),
            _ => None,
        };
        if let (Some(shown), Some(mut node)) = (shown, node) {
            let display = if shown { Display::Flex } else { Display::None };
            if node.display != display {
                node.display = display;
            }
        }

        let value = match *part {
            ReferencePart::Category => Some(entry.category),
            ReferencePart::Title => Some(entry.title),
            ReferencePart::FactsTitle => Some(entry.facts_title),
            ReferencePart::FactLabel(index) => entry.facts.get(index).map(|fact| fact.0),
            ReferencePart::FactValue(index) => entry.facts.get(index).map(|fact| fact.1),
            _ => None,
        };
        if let (Some(value), Some(mut text)) = (value, text) {
            if text.0 != value {
                text.0 = value.to_owned();
            }
        }

        if *part == ReferencePart::Title
            && let Some(mut color) = color
        {
            color.0 = highlight;
        }
        if *part == ReferencePart::Icon
            && let Some(mut image) = image
        {
            image.rect = Some(entry.icon.atlas_rect());
            image.color = highlight;
        }

        let line = match *part {
            ReferencePart::Paragraph(index) => paragraphs.get(index).cloned(),
            ReferencePart::RelatedLine => Some(entry.related_line()),
            _ => None,
        };
        if let (Some(line), Some(mut rich)) = (line, rich) {
            if *rich != line {
                *rich = line;
            }
        }
    }
    // A newly shown entry starts at the top.
    for mut position in &mut content {
        position.0 = Vec2::ZERO;
    }
}

/// Places the open card beside its trigger and shows it once it is in place.
pub(crate) fn position_reference_card(
    mut card: ResMut<CarbonReferenceCard>,
    windows: Query<&Window, With<PrimaryWindow>>,
    triggers: Query<(&UiGlobalTransform, &ComputedNode), Without<ReferenceCardRoot>>,
    mut roots: Query<(&mut Node, &mut Visibility, &ComputedNode), With<ReferenceCardRoot>>,
) {
    let window = windows.single().map_or(Vec2::splat(f32::MAX), |window| {
        Vec2::new(window.width(), window.height())
    });
    let anchor = card
        .trigger
        .filter(|_| card.is_open())
        .and_then(|trigger| triggers.get(trigger).ok());

    for (mut node, mut visibility, computed) in &mut roots {
        let Some((transform, trigger_node)) = anchor else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        // Layout values are physical pixels; Node offsets are logical.
        let scale = trigger_node.inverse_scale_factor;
        let center = transform.translation * scale;
        let half = trigger_node.size * scale * 0.5;
        let (trigger_top, trigger_bottom) = (center.y - half.y, center.y + half.y);
        let size = computed.size * computed.inverse_scale_factor;

        let side = *card.bypass_change_detection().side.get_or_insert_with(|| {
            let below_fits = trigger_bottom + CARD_GAP + size.y <= window.y - CARD_MARGIN;
            let above_fits = trigger_top - CARD_GAP - size.y >= CARD_MARGIN;
            if below_fits || !above_fits {
                CardSide::Below
            } else {
                CardSide::Above
            }
        });

        let max_left = (window.x - size.x - CARD_MARGIN).max(CARD_MARGIN);
        let left = px((center.x - half.x).clamp(CARD_MARGIN, max_left));
        // Anchor the edge facing the trigger so changing entries grows the
        // card away from it.
        let (top, bottom, max_height) = match side {
            CardSide::Below => {
                let top = trigger_bottom + CARD_GAP;
                (px(top), Val::Auto, window.y - CARD_MARGIN - top)
            }
            CardSide::Above => {
                let bottom = trigger_top - CARD_GAP;
                (Val::Auto, px(window.y - bottom), bottom - CARD_MARGIN)
            }
        };
        let max_height = px(max_height.max(120.0));

        let moved = node.left != left || node.top != top || node.bottom != bottom;
        if moved || node.max_height != max_height {
            node.left = left;
            node.top = top;
            node.bottom = bottom;
            node.max_height = max_height;
        }
        // A card that just moved is laid out at its new place next frame.
        if !(moved && *visibility == Visibility::Hidden) {
            visibility.set_if_neq(Visibility::Visible);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::System;

    use super::*;

    static FIRST: CarbonReference = CarbonReference {
        related: &[&SECOND],
        ..CarbonReference::tip("First", "One.")
    };
    static SECOND: CarbonReference = CarbonReference {
        body: ReferenceBody::Paragraphs(&[&[
            ReferenceSpan::Text("Back to "),
            ReferenceSpan::Link("the first", &FIRST),
            ReferenceSpan::Text("."),
        ]]),
        ..CarbonReference::tip("Second", "")
    };

    #[test]
    fn navigation_nests_and_backs_out() {
        let mut card = CarbonReferenceCard::default();
        let trigger = Entity::from_raw_u32(7).unwrap();
        card.open(trigger, FIRST, false);

        card.navigate(SECOND);
        card.navigate(FIRST);

        assert!(card.pinned);
        assert_eq!(card.history, [FIRST, SECOND]);
        assert!(card.back());
        assert_eq!(card.current, Some(SECOND));
        assert!(card.back());
        assert_eq!(card.current, Some(FIRST));
        assert!(!card.back());
    }

    #[test]
    fn clicking_the_pinned_term_again_closes_its_card() {
        let mut card = CarbonReferenceCard::default();
        let trigger = Entity::from_raw_u32(3).unwrap();

        card.toggle_pin(trigger, FIRST);
        assert!(card.is_open() && card.pinned);
        card.toggle_pin(trigger, FIRST);
        assert!(!card.is_open());
    }

    #[test]
    fn links_become_highlighted_terms_that_point_at_their_entry() {
        let paragraphs = SECOND.paragraphs();

        assert_eq!(paragraphs[0].plain_text(), "Back to the first.");
        let CarbonInline::Term(term) = paragraphs[0].0[1] else {
            panic!("the link should be a term");
        };
        assert_eq!(term.reference, Some(&FIRST));
        assert_eq!(FIRST.related_line().plain_text(), "Second");
    }

    fn assert_parameters_are_valid<M>(system: impl IntoSystem<(), (), M>) {
        let mut world = World::new();
        let mut system = IntoSystem::into_system(system);
        system.initialize(&mut world);
    }

    #[test]
    fn reference_systems_have_no_conflicting_queries() {
        assert_parameters_are_valid(track_reference_hover);
        assert_parameters_are_valid(handle_reference_input);
        assert_parameters_are_valid(project_reference_card);
        assert_parameters_are_valid(position_reference_card);
    }
}
