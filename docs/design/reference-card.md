# Hover tips, reference card, and glossary

Part of [DESIGN.md](../../DESIGN.md).

The game has no explanatory captions under labels. Explanations live in one
shared reference card ported from the UI design (`designs/ui`, "reference
card"), spawned once at startup and used by every screen:

- Any node with `CarbonReferenceTrigger` opens the card after a 600 ms hover
  dwell. The card stays open while the pointer is on the trigger or the card
  and closes 180 ms after it leaves both.
- Highlighted terms in `rich_text` and `tip_marker`s (the small "?" beside a
  label or section header) also pin the card when clicked. Tiles, resource
  cells, and the window "?" are hover-only, so clicks keep their own action.
- Entries nest. Links in the description and the Related list open the linked
  entry in the same card and pin it; Back or Escape returns one level, and
  Close, Escape at the first level, or a press outside closes the card. While
  the card is open, the game's Escape and right-click handling leave those
  inputs to it.
- The card sits below its trigger, or above when only that fits, keeps that
  side and its trigger-facing edge while navigating, and scrolls with the
  mouse wheel when an entry is long. It closes when its trigger disappears.

## Glossary

The glossary lists every game term. `ui/glossary.rs` defines the terms as
data: `GlossaryId` gives each a stable key (`gold`, `fast-travel`, …) that
does not change when the title is reworded, and maps it to its `static`
`CarbonReference`. The entry is localized (`CarbonReference::localized`): it
keeps the icon, colour, related terms, and required fact, and its title,
category, description, and facts are read from the strings database under
`glossary.<key>` (see [strings.md](strings.md)). The same entries serve the
reference card and the glossary window, so a term is written once. Tests
check that keys and titles are unique, that every term has English text, and
that every link and related entry of a glossary term is itself in the
glossary.

The glossary window (`UiLayer::Glossary`, a Large `game_window`) lists the
terms on the left as tab-style buttons and shows the selected term on the
right: category, title, description with highlighted terms, facts, and
related terms. `GlossaryViewModel::selected` is the selected term; whether the
window is open belongs to the UiStack. It opens:

- from the game menu's Glossary button;
- with the Glossary key (G by default), which also closes it;
- from a reference card. While in game the UI lists the glossary terms in
  Carbon's `CarbonGlossary` resource; a card showing one of them ends with an
  "Open in glossary" action that closes the card and triggers
  `GlossaryRequested`. The game observes it, selects the term, and pushes the
  layer. The card is not in the tab order, so the Glossary key does the same
  from the keyboard: with a card open on a glossary term (for example one
  opened by focusing a "?"), it opens the glossary at that term.

A search field above the term list narrows it: a term is listed when every
word of the search appears in its title in the selected language, ignoring
case. The field's `CarbonTextChanged` observer stores the text in
`GlossaryViewModel::search`, and `glossary_projection` hides the rest of the
list and shows "No terms match" when nothing is left. The selected term stays
shown on the right.
