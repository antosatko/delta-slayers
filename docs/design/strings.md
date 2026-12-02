# Strings and translations

Part of [DESIGN.md](../../DESIGN.md).

Player-facing text is moving into a strings database, `assets/strings/`, one
JSON file per language; `assets/strings/README.md` is the authoring guide
(file format, markup, keys and their arguments, translating). Nested objects
give dotted keys, and values are strings or lists of strings. Strings are
rich-text markup, kept deliberately small:

| Markup | Meaning |
| --- | --- |
| `[label]`, `[label](id)` | Highlighted term linking the glossary term `id` (by default the label in lower case, spaces as `-`) |
| `{name}` | Argument filled by code: a number, or a term or icon |
| `{censor fact: text}`, `{hide fact: text}` | Text blacked out or left out until the world fact is known |
| `{{` `}}` `[[` `]]` | Literal brackets |

Carbon owns the generic parts: `markup.rs` parses markup into nodes and
renders them to `CarbonRichText` (links through `CarbonReferenceIndex`,
gates through `CarbonReveal`, arguments from the caller), and `strings.rs`
holds `CarbonStrings`. Parsing never fails; malformed markup shows as written
and is reported by `Markup::problems`. The game's `ui/strings.rs` loads the
files at startup, registers the glossary terms as link ids, and its tests
validate every file: markup problems, unknown link ids, unknown fact keys, and
translation keys that English lacks.

English (`en.json`) is the base language, compiled in with `include_str!`, so
every string exists even without the assets folder. Other files are
translations read at startup; each lookup falls back to English key by key,
so partial translations work. English is edited on its own; translations
catch up with `tools/strings_diff.py`, which lists the strings a translation
lacks, whose English changed since they were translated (it keeps a snapshot
of that English in `assets/strings/sources/<id>.json`), or that English no
longer has, and merges filled-in translations back. When a translation is
loaded, strings whose arguments differ from English and keys English no
longer has are skipped (`CarbonStrings::add_translation`), so a stale string
falls back to English instead of showing a wrong argument; the startup log
lists them. Settings
(in game and from the main menu) has a Language dropdown listing the loaded
languages, each in its own name (up to 8); the choice is saved in `language.txt`. Projections that
show strings re-run when `CarbonStrings` changes, so switching applies at
once; toasts already on screen keep their wording.

Localization libraries (Fluent, `rust-i18n`) were considered. Their value is
plural and gender selection, locale-aware number and date formatting, and
bidi isolation; none is needed by current strings, and the game-term markup
would still be needed on top. Revisit when a string needs plurals.

All on-screen text comes from the database. Carbon widgets take strings keys
wherever they take a label (buttons, headers, window titles and help, tips,
cells and tiles): they tag their `Text` with `CarbonText(key)`, and
`project_localized_text` fills it on spawn and whenever the language changes.
A key the database lacks shows as written, so the showcase example can pass
plain text. Strings never name a rebindable key in words: they use
`{key-<action>}` arguments (`{key-interact}`), which any string can use.
Carbon keeps such shared arguments in `CarbonStrings` (`set_shared`; every
render falls back to them after the caller's own arguments), and the game's
`sync_key_arguments` sets one per action to its first binding whenever the
bindings or the language change, so help cards, glossary entries (facts
table cells are markup too), and labels follow rebinding. Carbon's own labels (`carbon.*`: Close, Related, Open in glossary,

the unknown-term title, tip categories) have built-in English defaults.
Projection systems that format text (inventory capacity, shop prices,
keybinds status, toasts, exploration summaries) read `CarbonStrings` and also
re-run when it changes; keybind status messages are kept as data
(`StatusMessage`) and worded when shown. Gameplay keeps no display text:
action, resource, and item names come from `action.*`, the glossary titles,
and `item.*`, and input names from `binding.*` with the built-in label as
fallback. Tests check that every key literal in `src/ui` exists in English,
that translations are valid markup, and that stale German strings fall back
to English;
`strings_diff.py status --check` reports translations that lag behind. Term labels in rendered markup
are interned (`&'static str`), a small fixed set per language.
