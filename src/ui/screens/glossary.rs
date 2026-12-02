//! The glossary window: every game term in a list, and the selected term's
//! description, facts, and related terms. Highlighted words open the shared
//! reference card, whose "Open in glossary" selects that term here.

use bevy::{
    feathers::{
        controls::{ButtonVariant, FeathersButton},
        display::caption,
    },
    prelude::*,
    ui_widgets::Activate,
};
use delta_slayers_ui::{
    CarbonRichText, CarbonTab, CarbonText, CarbonTextTone, CarbonTheme, WindowSize, WindowSpec,
    panel, rich_text, section_header, text_field, window_columns,
};

use crate::ui::{
    glossary::GlossaryId,
    glossary_view::{
        GLOSSARY_FACT_ROWS, GLOSSARY_PARAGRAPHS, GlossaryDetailPart, GlossaryTermButton,
        GlossaryTermLabel, GlossaryViewModel, search_glossary,
    },
    stack::UiLayer,
};

use super::window::game_window;

/// Longest search the glossary's search field accepts.
const SEARCH_CHARACTERS: usize = 40;

/// Word slots per description paragraph, as in the reference card.
const PARAGRAPH_SLOTS: usize = 64;
const RELATED_SLOTS: usize = 16;

/// Above every other in-game window, since it can open over any of them.
pub(in crate::ui) fn glossary_panel() -> impl Scene {
    let spec = WindowSpec::new("glossary.window.title", WindowSize::Large)
        .with_help("glossary.window.title", "glossary.window.help")
        .closable();
    let terms: Vec<_> = GlossaryId::ALL.into_iter().map(term_button).collect();
    bsn! {
        @game_window(36, UiLayer::Glossary, spec, bsn_list! {
            @window_columns(
                bsn_list! {
                    @panel(percent(100))
                    Children [
                        @section_header("glossary.window.terms")
                        --
                        Text("")
                        GlossaryDetailPart::Discovered
                        TextFont { font_size: px(12) }
                        template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                        --
                        @text_field("glossary.window.search", SEARCH_CHARACTERS)
                        on(search_glossary)
                        --
                        Text("")
                        CarbonText("glossary.window.no_matches")
                        GlossaryDetailPart::NoMatches
                        TextFont { font_size: px(13) }
                        template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                        --
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Stretch,
                            row_gap: px(4),
                        }
                        Children [
                            {terms}
                        ]
                    ]
                },
                bsn_list! { @term_detail() }
            )
        })
    }
}

/// A tab-style button whose caption `glossary_projection` fills with the
/// term's title in the selected language.
fn term_button(id: GlossaryId) -> impl Scene {
    bsn! {
        @FeathersButton {
            @variant: ButtonVariant::Normal,
            @caption: bsn! { @caption("") GlossaryTermLabel(id) }
        }
        CarbonTab { selected: false }
        GlossaryTermButton(id)
        // The stable key names the button for inspection and debugging.
        template(move |_ctx| Ok(Name::new(format!("glossary-term:{}", id.key()))))
        on(move |_activate: On<Activate>, mut view_model: ResMut<GlossaryViewModel>| {
            view_model.select(id);
        })
    }
}

fn term_detail() -> impl Scene {
    let paragraphs: Vec<_> = (0..GLOSSARY_PARAGRAPHS)
        .map(|index| {
            bsn! {
                @rich_text(PARAGRAPH_SLOTS, 15.0, CarbonTextTone::Ink, CarbonRichText::default())
                GlossaryDetailPart::Paragraph(index)
            }
        })
        .collect();
    let fact_rows: Vec<_> = (0..GLOSSARY_FACT_ROWS).map(fact_row).collect();
    bsn! {
        @panel(percent(100))
        Children [
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
            }
            Children [
                Text("")
                GlossaryDetailPart::Category
                TextFont { font_size: px(12) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                --
                Text("")
                GlossaryDetailPart::Title
                TextFont { font_size: px(22) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
            ]
            --
            {paragraphs}
            --
            Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::top(px(11)),
                border: UiRect::top(px(1)),
            }
            GlossaryDetailPart::Facts
            template(|ctx| Ok(BorderColor::all(ctx.resource::<CarbonTheme>().line)))
            Children [
                Text("")
                Node { margin: UiRect::bottom(px(7)) }
                GlossaryDetailPart::FactsTitle
                TextFont { font_size: px(13) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                --
                {fact_rows}
            ]
            --
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(7),
                padding: UiRect::top(px(11)),
                border: UiRect::top(px(1)),
            }
            GlossaryDetailPart::Related
            template(|ctx| Ok(BorderColor::all(ctx.resource::<CarbonTheme>().line)))
            Children [
                Text("")
                CarbonText("carbon.related")
                TextFont { font_size: px(13) }
                template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                --
                @rich_text(RELATED_SLOTS, 14.0, CarbonTextTone::Ink, CarbonRichText::default())
                GlossaryDetailPart::RelatedLine
            ]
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
        GlossaryDetailPart::FactRow(index)
        template(|ctx| Ok(BorderColor::all(ctx.resource::<CarbonTheme>().line)))
        Children [
            Text("")
            GlossaryDetailPart::FactLabel(index)
            TextFont { font_size: px(13) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
            --
            Text("")
            GlossaryDetailPart::FactValue(index)
            TextLayout { justify: Justify::Right }
            TextFont { font_size: px(13) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
        ]
    }
}
