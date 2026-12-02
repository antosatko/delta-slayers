use super::*;
use crate::{CarbonHighlight, CarbonIcon};

static CAPACITY: CarbonReference = CarbonReference {
    requires: None,
    details: None,
    ..CarbonReference::tip("Capacity", "How much you can carry.")
};
static SECRET: CarbonReference = CarbonReference {
    requires: Some("met-secret"),
    ..CarbonReference::tip("Secret", "Hush.")
};

fn index() -> CarbonReferenceIndex {
    CarbonReferenceIndex {
        entries: [("capacity", &CAPACITY), ("secret", &SECRET)].into(),
    }
}

fn render(source: &str, reveal: &CarbonReveal, args: &[(&str, CarbonInline)]) -> CarbonRichText {
    let index = index();
    let markup = Markup::parse(source);
    assert!(markup.problems.is_empty(), "{:?}", markup.problems);
    markup.render(&MarkupContext {
        index: &index,
        reveal,
        args,
        shared: &[],
    })
}

fn term_target(inline: &CarbonInline) -> Option<&'static CarbonReference> {
    match inline {
        CarbonInline::Term(term) => term.reference,
        _ => None,
    }
}

#[test]
fn links_name_their_entry_or_derive_it_from_the_label() {
    let line = render(
        "Over [capacity] or [the limit](capacity).",
        &CarbonReveal::default(),
        &[],
    );
    assert_eq!(line.plain_text(), "Over capacity or the limit.");
    assert_eq!(term_target(&line.0[1]), Some(&CAPACITY));
    assert_eq!(term_target(&line.0[3]), Some(&CAPACITY));
    assert_eq!(link_id("Fast  Travel"), "fast-travel");
}

#[test]
fn arguments_are_replaced_by_their_values() {
    let coin = CarbonInline::Term(CarbonTerm {
        label: "Gold",
        icon: Some(CarbonIcon::Coin),
        highlight: CarbonHighlight::Gold,
        reference: None,
    });
    let line = render(
        "Costs {price} {gold}{missing}.",
        &CarbonReveal::default(),
        &[("price", CarbonInline::text("12")), ("gold", coin.clone())],
    );
    assert_eq!(line.0[0], CarbonInline::text("Costs 12 "));
    assert_eq!(line.0[1], coin);
    assert_eq!(line.0[2], CarbonInline::text("{missing}."));
}

#[test]
fn gates_censor_or_hide_until_their_key_is_known() {
    let source = "Ask [secret]{censor found-key: about [capacity]}.{hide found-key: Done.}";
    let mut reveal = CarbonReveal::default();
    let line = render(source, &reveal, &[]);
    assert_eq!(line.0[0], CarbonInline::text("Ask secret"));
    assert_eq!(line.0[1], CarbonInline::Redacted("about capacity".into()));
    assert_eq!(line.0[2], CarbonInline::text("."));
    assert_eq!(line.0.len(), 3);

    reveal.known.extend(["found-key", "met-secret"]);
    let line = render(source, &reveal, &[]);
    assert_eq!(line.plain_text(), "Ask secretabout capacity.Done.");
    assert_eq!(term_target(&line.0[1]), Some(&SECRET));
}

#[test]
fn doubled_brackets_are_literal() {
    let line = render("{{x}} and [[y]]", &CarbonReveal::default(), &[]);
    assert_eq!(line.plain_text(), "{x} and [y]");
}

#[test]
fn malformed_markup_is_kept_as_text_and_reported() {
    for source in [
        "Open {gold",
        "A [link",
        "{shout key: x}",
        "[a](bad id)",
        "{censor: x}",
    ] {
        let markup = Markup::parse(source);
        assert!(!markup.problems.is_empty(), "{source} should be reported");
        let line = markup.render(&MarkupContext {
            index: &index(),
            reveal: &CarbonReveal::default(),
            args: &[],
            shared: &[],
        });
        assert!(!line.plain_text().is_empty());
    }
}

#[test]
fn references_lists_links_arguments_and_gates() {
    let references = Markup::parse("{a} [b] {hide c: [d](e) {f}}").references();
    assert_eq!(references.links, ["b", "e"]);
    assert_eq!(references.args, ["a", "f"]);
    assert_eq!(references.gates, ["c"]);
}
