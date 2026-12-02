use super::*;

const BASE: &str = r#"{
    "$schema": "strings.schema.json",
    "$language": "English",
    "notice": { "sold": "Sold {good}.", "full": "Too heavy." },
    "body": ["One.", "Two."]
}"#;

#[test]
fn shared_arguments_fill_every_string_unless_passed_explicitly() {
    let base = StringTable::from_json(
        "en",
        r#"{ "$language": "English", "hint": "Press {key-use} to use." }"#,
    )
    .unwrap();
    let mut strings = CarbonStrings::new(base);
    assert_eq!(strings.plain("hint", &[]), "Press {key-use} to use.");

    strings.set_shared("key-use", CarbonInline::text("E"));
    assert_eq!(strings.shared("key-use"), Some(&CarbonInline::text("E")));
    assert_eq!(strings.plain("hint", &[]), "Press E to use.");

    strings.set_shared("key-use", CarbonInline::text("F"));
    assert_eq!(strings.plain("hint", &[]), "Press F to use.");
    assert_eq!(
        strings.plain("hint", &[("key-use", CarbonInline::text("Q"))]),
        "Press Q to use."
    );
}

#[test]
fn nested_objects_become_dotted_keys() {
    let table = StringTable::from_json("en", BASE).unwrap();
    assert_eq!(table.name, "English");
    assert_eq!(
        table.values.get("notice.sold"),
        Some(&StringValue::Text("Sold {good}.".into()))
    );
    assert_eq!(
        table.values.get("body"),
        Some(&StringValue::List(vec!["One.".into(), "Two.".into()]))
    );
    assert!(!table.values.contains_key("$schema"));
}

#[test]
fn translations_fall_back_to_the_base_language_per_key() {
    let mut strings = CarbonStrings::new(StringTable::from_json("en", BASE).unwrap());
    strings.add_translation(
        StringTable::from_json(
            "de",
            r#"{"$language": "Deutsch", "notice": {"full": "Zu schwer."}}"#,
        )
        .unwrap(),
    );
    strings.select("de");
    assert_eq!(strings.text("notice.full"), "Zu schwer.");
    assert_eq!(strings.text("notice.sold"), "Sold {good}.");
    assert_eq!(strings.text("missing.key"), "missing.key");
    assert_eq!(strings.list("body"), ["One.", "Two."]);
    assert_eq!(strings.languages(), [("en", "English"), ("de", "Deutsch")]);

    strings.select("xx");
    assert_eq!(strings.selected(), "en");
}

#[test]
fn carbon_labels_have_defaults_that_translations_override() {
    let mut strings = CarbonStrings::new(StringTable::from_json("en", BASE).unwrap());
    assert_eq!(strings.text("carbon.related"), "Related");
    strings.add_translation(
        StringTable::from_json("de", r#"{"carbon": {"related": "Verwandt"}}"#).unwrap(),
    );
    strings.select("de");
    assert_eq!(strings.text("carbon.related"), "Verwandt");
    assert_eq!(strings.text("Plain text"), "Plain text");
}

#[test]
fn invalid_files_are_reported() {
    assert!(StringTable::from_json("en", "[1]").is_err());
    assert!(StringTable::from_json("en", r#"{"a": 1}"#).is_err());
    assert!(StringTable::from_json("en", r#"{"a": ["x", 2]}"#).is_err());
    assert!(StringTable::from_json("en", "{").is_err());
}

#[test]
fn stale_translated_strings_fall_back_to_the_base_language() {
    let base = StringTable::from_json(
        "en",
        r#"{"$language": "English", "a": "Price {price}", "b": "Kept {count}"}"#,
    )
    .unwrap();
    let mut strings = CarbonStrings::new(base);
    let dropped = strings.add_translation(
        StringTable::from_json(
            "de",
            r#"{"$language": "Deutsch", "a": "Preis {cost}", "b": "Behalten {count}", "gone": "Weg", "carbon.close": "Schließen"}"#,
        )
        .unwrap(),
    );
    strings.select("de");

    assert_eq!(dropped, vec!["a".to_owned(), "gone".to_owned()]);
    assert_eq!(strings.text("a"), "Price {price}");
    assert_eq!(strings.text("b"), "Behalten {count}");
    assert_eq!(strings.text("carbon.close"), "Schließen");
}
