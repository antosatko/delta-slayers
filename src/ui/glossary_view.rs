//! Glossary window state: which term is shown, how the window is opened (the
//! Glossary key, the game menu, or "Open in glossary" on a reference card),
//! and the projection that fills the window from the selected entry.

use bevy::prelude::*;
use delta_slayers_ui::{
    CarbonGlossary, CarbonReferenceCard, CarbonReferenceIndex, CarbonReveal, CarbonRichText,
    CarbonStrings, CarbonTab, CarbonTheme, GlossaryRequested, ReferenceText,
};

use crate::{
    gameplay::{
        controls::{ActionInput, InputAction},
        facts::{CheatSettings, WorldFacts},
    },
    ui::{
        glossary::GlossaryId,
        stack::{UiLayer, UiStack},
        strings::{number, plain},
    },
};

/// Description paragraphs the window can show.
pub(super) const GLOSSARY_PARAGRAPHS: usize = 4;
/// Facts table rows the window can show.
pub(super) const GLOSSARY_FACT_ROWS: usize = 6;

/// The term shown in the glossary window and the search text that narrows
/// the term list. Whether the window is open belongs to the UiStack
/// (`UiLayer::Glossary`).
#[derive(Resource, Debug, Default)]
pub(super) struct GlossaryViewModel {
    pub(super) selected: GlossaryId,
    pub(super) search: String,
}

impl GlossaryViewModel {
    pub(super) fn select(&mut self, id: GlossaryId) {
        if self.selected != id {
            self.selected = id;
        }
    }

    pub(super) fn set_search(&mut self, search: &str) {
        if self.search != search {
            search.clone_into(&mut self.search);
        }
    }
}

/// Whether a term titled `title` matches the search text: every word of the
/// search appears in the title, ignoring case. Empty search matches all.
fn matches_search(title: &str, search: &str) -> bool {
    let title = title.to_lowercase();
    search
        .to_lowercase()
        .split_whitespace()
        .all(|word| title.contains(word))
}

/// The glossary search field's observer: stores the typed text.
pub(super) fn search_glossary(
    change: On<delta_slayers_ui::CarbonTextChanged>,
    mut view_model: ResMut<GlossaryViewModel>,
) {
    view_model.set_search(&change.value);
}

/// A term in the glossary window's list; activating it selects the term.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(super) struct GlossaryTermButton(pub(super) GlossaryId);

/// The caption of a term's list button, filled with the term's title.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(super) struct GlossaryTermLabel(pub(super) GlossaryId);

/// Parts of the glossary window's detail column that projection fills.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum GlossaryDetailPart {
    #[default]
    Category,
    /// "N of M terms discovered" above the list.
    Discovered,
    /// Shown instead of the list when no discovered term matches the search.
    NoMatches,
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

/// Mirrors world facts and the reveal cheat into Carbon's `CarbonReveal`,
/// which gates reference-card and glossary text. Runs in every state, so the
/// cheat applies on the main menu's screens too.
pub(super) fn sync_reveal(
    facts: Res<WorldFacts>,
    cheats: Res<CheatSettings>,
    mut reveal: ResMut<CarbonReveal>,
) {
    if !facts.is_changed() && !cheats.is_changed() {
        return;
    }
    let next = CarbonReveal {
        known: facts.iter().map(|fact| fact.key()).collect(),
        reveal_all: cheats.reveal_all,
    };
    if *reveal != next {
        *reveal = next;
    }
}

/// Terms the player knows, in list order.
fn known_terms(reveal: &CarbonReveal) -> impl Iterator<Item = GlossaryId> + '_ {
    GlossaryId::ALL
        .into_iter()
        .filter(|id| reveal.knows_entry(id.entry()))
}

/// Lists the glossary terms with the reference card so it offers "Open in
/// glossary". Only in game, where the glossary window exists.
pub(super) fn enable_card_glossary(mut glossary: ResMut<CarbonGlossary>) {
    glossary.entries = GlossaryId::ALL.map(|id| *id.entry()).to_vec();
}

pub(super) fn disable_card_glossary(mut glossary: ResMut<CarbonGlossary>) {
    glossary.entries.clear();
}

/// Opens the glossary at `id`, over whatever is open.
fn open_at(id: GlossaryId, view_model: &mut GlossaryViewModel, ui: &mut UiStack) {
    view_model.select(id);
    ui.push(UiLayer::Glossary);
}

/// "Open in glossary" on the reference card.
pub(super) fn open_glossary_from_card(
    request: On<GlossaryRequested>,
    mut view_model: ResMut<GlossaryViewModel>,
    mut ui: ResMut<UiStack>,
) {
    if let Some(id) = GlossaryId::of(&request.entry) {
        open_at(id, &mut view_model, &mut ui);
    }
}

/// The Glossary key opens the glossary at the term of an open reference card,
/// so a card opened from the keyboard (by focusing a "?") leads there too.
/// Without a glossary card open, the key opens or closes the window.
pub(super) fn handle_glossary_input(
    input: ActionInput,
    reveal: Res<CarbonReveal>,
    mut card: ResMut<CarbonReferenceCard>,
    mut view_model: ResMut<GlossaryViewModel>,
    mut ui: ResMut<UiStack>,
) {
    if !input.just_pressed(InputAction::Glossary) {
        return;
    }
    // A term the player has not discovered is not in the glossary yet.
    let card_term = card
        .current()
        .filter(|entry| reveal.knows_entry(entry))
        .and_then(|entry| GlossaryId::of(&entry));
    if card.is_open() {
        card.close();
    }
    match card_term {
        Some(id) => open_at(id, &mut view_model, &mut ui),
        None if ui.glossary_open() => {
            ui.remove(UiLayer::Glossary);
        }
        None => ui.push(UiLayer::Glossary),
    }
}

type PartData = (
    &'static GlossaryDetailPart,
    Option<&'static mut Node>,
    Option<&'static mut Text>,
    Option<&'static mut TextColor>,
    Option<&'static mut CarbonRichText>,
);

/// Fills the glossary window from the selected term and marks its list entry.
pub(super) fn glossary_projection(
    view_model: Res<GlossaryViewModel>,
    reveal: Res<CarbonReveal>,
    strings: Res<CarbonStrings>,
    index: Res<CarbonReferenceIndex>,
    theme: Res<CarbonTheme>,
    mut labels: Query<(&GlossaryTermLabel, &mut Text), Without<GlossaryDetailPart>>,
    mut buttons: Query<
        (
            &GlossaryTermButton,
            &mut CarbonTab,
            &mut Node,
            &mut Visibility,
        ),
        Without<GlossaryDetailPart>,
    >,
    mut parts: Query<PartData>,
    added: Query<
        (),
        Or<(
            Added<GlossaryTermButton>,
            Added<GlossaryTermLabel>,
            Added<GlossaryDetailPart>,
        )>,
    >,
) {
    if !view_model.is_changed() && !reveal.is_changed() && !strings.is_changed() && added.is_empty()
    {
        return;
    }
    let text = ReferenceText {
        strings: &strings,
        index: &index,
        reveal: &reveal,
    };
    let selected = view_model.selected;
    let entry = selected.entry();
    let resolved = entry.resolve(&text);

    for (label, mut caption) in &mut labels {
        let title = label.0.entry().resolved_title(&text);
        if caption.0 != title {
            caption.0 = title;
        }
    }

    // Undiscovered terms and terms the search rules out are left out of the
    // list, and out of tab order.
    let mut any_listed = false;
    for (button, mut tab, mut node, mut visibility) in &mut buttons {
        let is_selected = button.0 == selected;
        if tab.selected != is_selected {
            tab.selected = is_selected;
        }
        let listed = reveal.knows_entry(button.0.entry())
            && matches_search(&button.0.entry().resolved_title(&text), &view_model.search);
        any_listed |= listed;
        let display = if listed { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        visibility.set_if_neq(if listed {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let discovered = plain(
        &text,
        "glossary.discovered",
        &[
            ("count", number(known_terms(&reveal).count())),
            ("total", number(GlossaryId::ALL.len())),
        ],
    );

    let paragraphs = &resolved.paragraphs;
    for (part, node, part_text, color, rich) in &mut parts {
        let shown = match *part {
            GlossaryDetailPart::Paragraph(index) => Some(index < paragraphs.len()),
            GlossaryDetailPart::Facts => Some(!resolved.facts.is_empty()),
            GlossaryDetailPart::FactRow(index) => Some(index < resolved.facts.len()),
            GlossaryDetailPart::Related => Some(!resolved.related.0.is_empty()),
            GlossaryDetailPart::NoMatches => Some(!any_listed),
            _ => None,
        };
        if let (Some(shown), Some(mut node)) = (shown, node) {
            let display = if shown { Display::Flex } else { Display::None };
            if node.display != display {
                node.display = display;
            }
        }

        let value = match *part {
            GlossaryDetailPart::Discovered => Some(discovered.as_str()),
            GlossaryDetailPart::Category => Some(resolved.category.as_str()),
            GlossaryDetailPart::Title => Some(resolved.title.as_str()),
            GlossaryDetailPart::FactsTitle => Some(resolved.facts_title.as_str()),
            GlossaryDetailPart::FactLabel(index) => {
                resolved.facts.get(index).map(|fact| fact.0.as_str())
            }
            GlossaryDetailPart::FactValue(index) => {
                resolved.facts.get(index).map(|fact| fact.1.as_str())
            }
            _ => None,
        };
        if let (Some(value), Some(mut part_text)) = (value, part_text)
            && part_text.0 != value
        {
            part_text.0 = value.to_owned();
        }

        if *part == GlossaryDetailPart::Title
            && let Some(mut color) = color
        {
            color.0 = theme.highlight(entry.highlight);
        }

        let line = match *part {
            GlossaryDetailPart::Paragraph(index) => paragraphs.get(index).cloned(),
            GlossaryDetailPart::RelatedLine => Some(resolved.related.clone()),
            _ => None,
        };
        if let (Some(line), Some(mut rich)) = (line, rich)
            && *rich != line
        {
            *rich = line;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::strings::TestText;

    #[test]
    fn every_entry_fits_the_window() {
        let mut text = TestText::english();
        text.reveal.reveal_all = true;
        for id in GlossaryId::ALL {
            let resolved = id.entry().resolve(&text.text());
            assert!(
                resolved.paragraphs.len() <= GLOSSARY_PARAGRAPHS,
                "{}",
                id.key()
            );
            assert!(resolved.facts.len() <= GLOSSARY_FACT_ROWS, "{}", id.key());
        }
    }

    #[test]
    fn search_matches_every_word_ignoring_case() {
        assert!(matches_search("Fast travel", ""));
        assert!(matches_search("Fast travel", "  "));
        assert!(matches_search("Fast travel", "TRAV"));
        assert!(matches_search("Fast travel", "travel fast"));
        assert!(!matches_search("Fast travel", "fast portal"));
        assert!(matches_search("Tragkraft", "trag"));
        assert!(matches_search("Größe", "GRÖ"));
    }

    #[test]
    fn opening_at_a_term_selects_it_and_pushes_the_layer_once() {
        let mut view_model = GlossaryViewModel::default();
        let mut ui = UiStack::default();
        ui.push(UiLayer::Inventory);

        open_at(GlossaryId::Capacity, &mut view_model, &mut ui);
        open_at(GlossaryId::Shop, &mut view_model, &mut ui);

        assert_eq!(view_model.selected, GlossaryId::Shop);
        assert!(ui.glossary_open());
        assert_eq!(ui.pop_top(), Some(UiLayer::Glossary));
        assert_eq!(ui.pop_top(), Some(UiLayer::Inventory));
    }
}
