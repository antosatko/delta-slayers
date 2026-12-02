use bevy::ecs::system::System;

use super::*;
use crate::strings::StringTable;

fn resolve(entry: &CarbonReference, reveal: &CarbonReveal) -> ResolvedReference {
    entry.resolve(&ReferenceText {
        strings: &CarbonStrings::default(),
        index: &CarbonReferenceIndex::default(),
        reveal,
    })
}

static LOCALIZED: CarbonReference = CarbonReference {
    related: &[&FIRST],
    ..CarbonReference::localized("glossary.ore", CarbonIcon::Stone, CarbonHighlight::Stone)
};

#[test]
fn localized_entries_read_their_text_from_the_strings_database() {
    let table = StringTable::from_json(
        "en",
        r#"{"glossary": {"ore": {
            "title": "Ore",
            "category": "Resource",
            "body": ["Dug from [the first](first).", "{hide dug: Smelt it.}"],
            "facts_title": "Record",
            "facts": ["Weight | 2 units"]
        }}}"#,
    )
    .unwrap();
    let strings = CarbonStrings::new(table);
    let index = CarbonReferenceIndex {
        entries: [("first", &FIRST)].into(),
    };
    let reveal = CarbonReveal::default();
    let resolved = LOCALIZED.resolve(&ReferenceText {
        strings: &strings,
        index: &index,
        reveal: &reveal,
    });

    assert_eq!(resolved.title, "Ore");
    assert_eq!(resolved.category, "Resource");
    assert_eq!(
        resolved.paragraphs.len(),
        1,
        "the hidden paragraph is dropped"
    );
    assert_eq!(resolved.paragraphs[0].plain_text(), "Dug from the first.");
    assert_eq!(
        resolved.facts,
        [("Weight".to_owned(), "2 units".to_owned())]
    );
    assert_eq!(resolved.related.plain_text(), "First");
    assert_ne!(LOCALIZED, FIRST);
}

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
    let paragraphs = resolve(&SECOND, &CarbonReveal::default()).paragraphs;

    assert_eq!(paragraphs[0].plain_text(), "Back to the first.");
    let CarbonInline::Term(term) = paragraphs[0].0[1] else {
        panic!("the link should be a term");
    };
    assert_eq!(term.reference, Some(&FIRST));
    assert_eq!(
        resolve(&FIRST, &CarbonReveal::default())
            .related
            .plain_text(),
        "Second"
    );
}

static SECRET: CarbonReference = CarbonReference {
    requires: Some("met-secret"),
    ..CarbonReference::tip("Secret", "Hush.")
};
static GATED: CarbonReference = CarbonReference {
    body: ReferenceBody::Paragraphs(&[
        &[
            ReferenceSpan::Text("Ask "),
            ReferenceSpan::Link("the secret", &SECRET),
            ReferenceSpan::Censored("found-key", &[ReferenceSpan::Text(" about the key")]),
            ReferenceSpan::Text("."),
        ],
        &[ReferenceSpan::Hidden(
            "found-key",
            &[ReferenceSpan::Text("The key opens the gate.")],
        )],
    ]),
    related: &[&SECRET, &FIRST],
    ..CarbonReference::tip("Gated", "")
};

#[test]
fn gated_spans_follow_what_the_player_knows() {
    let mut reveal = CarbonReveal::default();
    let lines = resolve(&GATED, &reveal).paragraphs;
    assert_eq!(lines.len(), 1, "the hidden paragraph is dropped");
    assert_eq!(
        lines[0].0[1],
        CarbonInline::text("the secret"),
        "a link to an unknown entry is plain text"
    );
    assert_eq!(
        lines[0].0[2],
        CarbonInline::Redacted(" about the key".into())
    );
    assert_eq!(resolve(&GATED, &reveal).related.plain_text(), "First");
    assert_eq!(resolve(&SECRET, &reveal).title, "Unknown");
    assert!(matches!(
        resolve(&SECRET, &reveal).paragraphs[0].0[0],
        CarbonInline::Redacted(_)
    ));

    reveal.known.insert("found-key");
    reveal.known.insert("met-secret");
    let lines = resolve(&GATED, &reveal).paragraphs;
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].plain_text(), "Ask the secret about the key.");
    assert_eq!(resolve(&SECRET, &reveal).title, "Secret");
}

#[test]
fn reveal_all_shows_everything() {
    let reveal = CarbonReveal {
        reveal_all: true,
        ..default()
    };
    assert_eq!(resolve(&GATED, &reveal).paragraphs.len(), 2);
    assert!(reveal.knows_entry(&SECRET));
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
