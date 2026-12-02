//! Loads the strings database (`assets/strings/`) into Carbon's
//! `CarbonStrings`, remembers the selected language, and registers the
//! glossary so `[label](id)` links in strings can name its terms.
//!
//! English (`en.json`) is the base language. It is compiled into the game, so
//! every string exists even without the assets folder; edit the file and
//! rebuild to change it. Other `*.json` files in `assets/strings/` are
//! translations, read at startup. See `assets/strings/README.md`.

use std::{
    fs,
    path::{Path, PathBuf},
};

use bevy::prelude::*;
use delta_slayers_ui::{
    CarbonDropdown, CarbonInline, CarbonReferenceIndex, CarbonStrings, ReferenceText, StringTable,
};

use crate::{
    app::storage::{DataFile, Storage},
    gameplay::{
        controls::{Binding, InputAction},
        inventory::{ItemKind, ResourceKind},
    },
    ui::glossary::GlossaryId,
};

const ENGLISH_ID: &str = "en";
const ENGLISH_JSON: &str = include_str!("../../assets/strings/en.json");
/// Translations, inside Bevy's asset folder.
const STRINGS_DIR: &str = "assets/strings";

/// The English strings. The file is checked by tests, so a parse error here
/// means it was edited without running them; the game then shows keys.
pub(super) fn english() -> StringTable {
    StringTable::from_json(ENGLISH_ID, ENGLISH_JSON).unwrap_or_else(|error| {
        error!("Could not read the built-in English strings: {error}");
        StringTable {
            id: ENGLISH_ID.to_owned(),
            name: "English".to_owned(),
            ..default()
        }
    })
}

/// English with no translations, for tests.
#[cfg(test)]
pub(super) fn english_strings() -> CarbonStrings {
    CarbonStrings::new(english())
}

/// Every glossary term by its stable key, for `[label](id)` links.
pub(super) fn glossary_index() -> CarbonReferenceIndex {
    CarbonReferenceIndex {
        entries: GlossaryId::ALL
            .into_iter()
            .map(|id| (id.key(), id.entry()))
            .collect(),
    }
}

/// The translations folder, found the way Bevy finds its asset folder (next
/// to the executable, or the crate root under `cargo run`), not from the
/// working directory.
fn strings_dir() -> PathBuf {
    bevy::asset::io::file::FileAssetReader::get_base_path().join(STRINGS_DIR)
}

pub(super) fn load_strings(
    mut strings: ResMut<CarbonStrings>,
    mut index: ResMut<CarbonReferenceIndex>,
    storage: Res<Storage>,
) {
    let mut loaded = CarbonStrings::new(english());
    for table in read_translations(&strings_dir()) {
        let id = table.id.clone();
        let dropped = loaded.add_translation(table);
        if !dropped.is_empty() {
            info!(
                "{id}: {} string(s) fall back to English until translated ({}); see tools/strings_diff.py",
                dropped.len(),
                dropped.join(", ")
            );
        }
    }
    match storage.read(DataFile::Language) {
        Ok(Some(id)) => loaded.select(id.trim()),
        Ok(None) => {}
        Err(error) => warn!(
            "Could not read {}: {error}",
            storage.path(DataFile::Language).display()
        ),
    }
    *strings = loaded;
    *index = glossary_index();
}

/// Every `*.json` in `dir` except English and the schema. Unreadable files
/// are reported and skipped.
fn read_translations(dir: &Path) -> Vec<StringTable> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) => {
            warn!("Could not list translations in {}: {error}", dir.display());
            return Vec::new();
        }
    };
    let mut tables = Vec::new();
    for path in entries.filter_map(|entry| entry.ok().map(|entry| entry.path())) {
        let Some(id) = path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_suffix(".json"))
        else {
            continue;
        };
        if id == ENGLISH_ID || id.ends_with(".schema") {
            continue;
        }
        match fs::read_to_string(&path)
            .map_err(|error| error.to_string())
            .and_then(|source| StringTable::from_json(id, &source))
        {
            Ok(table) => tables.push(table),
            Err(error) => warn!("Skipping translation {}: {error}", path.display()),
        }
    }
    tables
}

/// Writes the selected language when the player changes it.
pub(super) fn save_language(strings: Res<CarbonStrings>, storage: Res<Storage>) {
    if !strings.is_changed() || strings.is_added() {
        return;
    }
    if let Err(error) = storage.write(DataFile::Language, strings.selected()) {
        warn!(
            "Could not write {}: {error}",
            storage.path(DataFile::Language).display()
        );
    }
}

/// Lists the languages, each in its own name, in the Language dropdown and
/// marks the selected one.
pub(super) fn language_dropdown_projection(
    strings: Res<CarbonStrings>,
    mut dropdowns: Query<&mut CarbonDropdown, With<crate::ui::components::LanguageDropdown>>,
    added: Query<(), Added<crate::ui::components::LanguageDropdown>>,
) {
    if !strings.is_changed() && added.is_empty() {
        return;
    }
    let languages = strings.languages();
    let next = CarbonDropdown {
        options: languages
            .iter()
            .map(|(_, name)| (*name).to_owned())
            .collect(),
        selected: languages
            .iter()
            .position(|(id, _)| *id == strings.selected()),
    };
    for mut dropdown in &mut dropdowns {
        dropdown.set_if_neq(next.clone());
    }
}

/// Strings key of an action's name in the keybinds menu and prompts.
pub(super) const fn action_key(action: InputAction) -> &'static str {
    match action {
        InputAction::MoveForward => "action.move-forward",
        InputAction::MoveBackward => "action.move-backward",
        InputAction::MoveLeft => "action.move-left",
        InputAction::MoveRight => "action.move-right",
        InputAction::Sprint => "action.sprint",
        InputAction::Interact => "action.interact",
        InputAction::Back => "action.back",
        InputAction::Inventory => "action.inventory",
        InputAction::FastTravel => "action.fast-travel",
        InputAction::Glossary => "action.glossary",
        InputAction::Pause => "action.pause",
        InputAction::SaveAndQuit => "action.save-and-quit",
        InputAction::CameraPan => "action.camera-pan",
        InputAction::BulkTen => "action.bulk-ten",
        InputAction::BulkHundred => "action.bulk-hundred",
    }
}

/// Strings key of a resource's name: its glossary title, so the name is
/// written once.
pub(super) const fn resource_key(kind: ResourceKind) -> &'static str {
    match kind {
        ResourceKind::Gold => "glossary.gold.title",
        ResourceKind::Wood => "glossary.wood.title",
        ResourceKind::Stone => "glossary.stone.title",
    }
}

/// Strings key of an item's name.
pub(super) const fn item_key(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Bolas => "item.bolaso.title",
        ItemKind::Cleaver => "item.sekacek.title",
        ItemKind::Flask => "item.lahvicka.title",
        ItemKind::GoldenFork => "item.vidlicka.title",
    }
}

/// An input's name: `binding.<kind>.<id>` from the strings database, or the
/// built-in label (letters, digits, and symbols need no translation).
pub(super) fn binding_label(strings: &CarbonStrings, binding: Binding) -> String {
    binding
        .id()
        .and_then(|(kind, id)| strings.get(&format!("binding.{kind}.{id}")))
        .unwrap_or_else(|| binding.label().to_owned())
}

/// Selects the language at `index` in `CarbonStrings::languages` order, the
/// Language dropdown's order. An index past the end changes nothing.
pub(super) fn select_language_at(strings: &mut CarbonStrings, index: usize) {
    let Some(id) = strings
        .languages()
        .get(index)
        .map(|(id, _)| (*id).to_owned())
    else {
        return;
    };
    if strings.selected() != id {
        strings.select(&id);
    }
}

/// The selected language's display name.
#[cfg(test)]
pub(super) fn language_name(strings: &CarbonStrings) -> String {
    strings
        .languages()
        .into_iter()
        .find(|(id, _)| *id == strings.selected())
        .map_or_else(
            || strings.selected().to_owned(),
            |(_, name)| name.to_owned(),
        )
}

/// Markup at `key` as plain text, for labels that are not rich text.
pub(super) fn plain(text: &ReferenceText, key: &str, args: &[(&str, CarbonInline)]) -> String {
    text.strings
        .rich(key, text.index, text.reveal, args)
        .plain_text()
}

/// A number argument.
pub(super) fn number(value: impl std::fmt::Display) -> CarbonInline {
    CarbonInline::text(value.to_string())
}

/// What `ReferenceText` borrows, owned, for tests.
#[cfg(test)]
pub(super) struct TestText {
    pub(super) strings: CarbonStrings,
    pub(super) index: CarbonReferenceIndex,
    pub(super) reveal: delta_slayers_ui::CarbonReveal,
}

#[cfg(test)]
impl TestText {
    pub(super) fn english() -> Self {
        Self {
            strings: english_strings(),
            index: glossary_index(),
            reveal: delta_slayers_ui::CarbonReveal::default(),
        }
    }

    pub(super) fn text(&self) -> ReferenceText<'_> {
        ReferenceText {
            strings: &self.strings,
            index: &self.index,
            reveal: &self.reveal,
        }
    }
}

#[cfg(test)]
mod tests {
    use delta_slayers_ui::{Markup, StringValue};

    use super::*;
    use crate::gameplay::facts::WorldFact;

    /// Every string in a table as `(key, markup source)`.
    fn sources(table: &StringTable) -> Vec<(String, String)> {
        table
            .values
            .iter()
            .flat_map(|(key, value)| match value {
                StringValue::Text(text) => vec![(key.clone(), text.clone())],
                StringValue::List(list) => list
                    .iter()
                    .enumerate()
                    .map(|(index, text)| (format!("{key}[{index}]"), text.clone()))
                    .collect(),
            })
            .collect()
    }

    /// Markup problems, unknown link targets, and unknown gate keys.
    fn problems(table: &StringTable) -> Vec<String> {
        let index = glossary_index();
        let mut problems = Vec::new();
        for (key, source) in sources(table) {
            let markup = Markup::parse(&source);
            problems.extend(
                markup
                    .problems
                    .iter()
                    .map(|problem| format!("{key}: {problem}")),
            );
            let references = markup.references();
            for link in references.links {
                if index.get(&link).is_none() {
                    problems.push(format!("{key}: no glossary term {link:?}"));
                }
            }
            for gate in references.gates {
                if WorldFact::from_key(&gate).is_none() {
                    problems.push(format!("{key}: no world fact {gate:?}"));
                }
            }
        }
        problems
    }

    #[test]
    fn english_strings_are_valid() {
        let table = StringTable::from_json(ENGLISH_ID, ENGLISH_JSON).unwrap();
        assert_eq!(problems(&table), Vec::<String>::new());
    }

    /// Every quoted literal in the UI sources that looks like a strings key
    /// (`menu.new_game`) in one of English's top-level groups.
    fn keys_in_sources(english: &StringTable) -> Vec<(String, String)> {
        let groups: Vec<&str> = english
            .values
            .keys()
            .filter_map(|key| key.split('.').next())
            .collect();
        let mut found = Vec::new();
        let mut dirs = vec![std::path::PathBuf::from("src/ui")];
        while let Some(dir) = dirs.pop() {
            for entry in fs::read_dir(&dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    dirs.push(path);
                    continue;
                }
                let source = fs::read_to_string(&path).unwrap();
                for literal in source.split('"').skip(1).step_by(2) {
                    let looks_like_key = literal.contains('.')
                        && literal.chars().all(|character| {
                            character.is_ascii_lowercase()
                                || character.is_ascii_digit()
                                || matches!(character, '.' | '_' | '-')
                        });
                    let group = literal.split('.').next().unwrap_or_default();
                    if looks_like_key && groups.contains(&group) {
                        found.push((path.display().to_string(), literal.to_owned()));
                    }
                }
            }
        }
        found
    }

    #[test]
    fn every_key_used_in_the_ui_has_english_text() {
        let english = english();
        let missing: Vec<_> = keys_in_sources(&english)
            .into_iter()
            .filter(|(_, key)| {
                // A localized entry's key is the prefix of its parts.
                let prefix = format!("{key}.");
                !english.values.contains_key(key)
                    && !english
                        .values
                        .keys()
                        .any(|known| known.starts_with(&prefix))
            })
            .collect();
        assert_eq!(missing, Vec::<(String, String)>::new());
    }

    /// German may lag behind English: English is edited on its own and
    /// translations are brought up to date with `tools/strings_diff.py`, and
    /// missing keys fall back to English. It must still load and translate
    /// the bulk of the game.
    #[test]
    fn the_german_translation_loads() {
        let german = read_translations(Path::new(STRINGS_DIR))
            .into_iter()
            .find(|table| table.id == "de")
            .expect("de.json should load");
        assert!(german.values.len() > english().values.len() / 2);
    }

    /// Translations lag behind English: keys English dropped and strings
    /// whose arguments changed are skipped when loading (they fall back to
    /// English) and reported by `tools/strings_diff.py status`. What a
    /// translation has must still be valid markup with known link ids and
    /// fact keys.
    #[test]
    fn translations_are_valid_markup() {
        let translations = read_translations(Path::new(STRINGS_DIR));
        assert!(
            !translations.is_empty(),
            "the sample translation should load"
        );
        for table in translations {
            assert_eq!(problems(&table), Vec::<String>::new(), "{}", table.id);
        }
    }

    #[test]
    fn stale_german_strings_fall_back_to_english() {
        let english = english();
        let german = read_translations(Path::new(STRINGS_DIR))
            .into_iter()
            .find(|table| table.id == "de")
            .expect("de.json should load");
        let mut strings = CarbonStrings::new(english.clone());
        strings.add_translation(german);
        strings.select("de");
        // Every string shown takes the arguments English passes to it.
        for key in english.values.keys() {
            let shown = Markup::parse(&strings.text(key)).references().args;
            let base = english.values.get(key).and_then(|value| match value {
                StringValue::Text(text) => Some(Markup::parse(text).references().args),
                StringValue::List(_) => None,
            });
            if let Some(mut base) = base {
                let mut shown = shown;
                base.sort();
                shown.sort();
                assert_eq!(shown, base, "{key}");
            }
        }
    }

    #[test]
    fn every_name_key_has_english_text() {
        let english = english();
        let keys = InputAction::ALL
            .map(action_key)
            .into_iter()
            .chain(ResourceKind::ALL.map(resource_key))
            .chain(ItemKind::ALL.map(item_key));
        for key in keys {
            assert!(english.values.contains_key(key), "en.json lacks {key}");
        }
    }

    #[test]
    fn named_inputs_are_translated_and_others_keep_their_label() {
        let mut strings = english_strings();
        strings.add_translation(
            StringTable::from_json("de", r#"{"binding": {"key": {"space": "Leertaste"}}}"#)
                .unwrap(),
        );
        strings.select("de");
        assert_eq!(
            binding_label(&strings, Binding::Key(KeyCode::Space)),
            "Leertaste"
        );
        assert_eq!(binding_label(&strings, Binding::Key(KeyCode::KeyW)), "W");
        assert_eq!(
            binding_label(&strings, Binding::Mouse(MouseButton::Right)),
            "Right mouse"
        );
    }

    #[test]
    fn languages_are_selected_by_dropdown_index() {
        let mut strings = english_strings();
        strings
            .add_translation(StringTable::from_json("de", r#"{"$language": "Deutsch"}"#).unwrap());
        assert_eq!(language_name(&strings), "English");
        select_language_at(&mut strings, 1);
        assert_eq!(language_name(&strings), "Deutsch");
        select_language_at(&mut strings, 5);
        assert_eq!(strings.selected(), "de");
        select_language_at(&mut strings, 0);
        assert_eq!(strings.selected(), "en");
    }
}

#[cfg(test)]
mod sample_translation {
    use super::*;

    #[test]
    fn german_sample_reaches_glossary_and_notices() {
        let mut strings = english_strings();
        for table in read_translations(Path::new(STRINGS_DIR)) {
            strings.add_translation(table);
        }
        select_language_at(&mut strings, 1);
        assert_eq!(strings.selected(), "de");
        let index = glossary_index();
        let reveal = delta_slayers_ui::CarbonReveal::default();
        let text = ReferenceText {
            strings: &strings,
            index: &index,
            reveal: &reveal,
        };
        assert_eq!(
            GlossaryId::Capacity.entry().resolve(&text).title,
            "Tragkraft"
        );
        assert!(plain(&text, "notice.capacity_restored", &[]).starts_with("Wieder"));
    }
}
