# World facts and progress gating

Part of [DESIGN.md](../../DESIGN.md).

`WorldFacts` (in `gameplay/facts.rs`) records what has happened in this
playthrough: visiting the shop or guild, trading at the shop, gathering gold,
wood, or stone, going over capacity, and entering the wilderness.
`record_world_facts` derives them from `GameNotice` messages, `VisitedZones`,
and `ActiveExplorationMap`, writing the resource only when a fact is new.
Facts are kept for the playthrough, saved as a `facts` line of stable keys
(`WorldFact::key`; never rename one), loaded with the save, and reset for a new
game. Saves without the line load with no facts; unknown keys are skipped.

Reference text can wait for a fact. Carbon knows nothing of game facts: it
gates on string keys in its `CarbonReveal` resource, and
`glossary_view::sync_reveal` copies the fact keys there in every state. In
strings markup:

- `{censor key: text}` draws the text as redaction bars (one bar per word,
  holding placeholder letters, so the hidden words are never in the UI) until
  `key` is known. Wrap a whole paragraph to censor it.
- `{hide key: text}` leaves the text out; a paragraph left empty is not
  shown.
- Static entries written in code use the equivalent
  `ReferenceSpan::Censored` and `ReferenceSpan::Hidden`.
- `CarbonReference::requires` hides the whole term: it is left out of the
  glossary list and Related lines, links to it are plain text, and a card that
  still shows it reads "Unknown" with its text redacted and no "Open in
  glossary".

Gate keys are `WorldFact` keys; a test checks every gate in every strings
file.
Current gates: Shop is unknown until the shop is visited; the over-capacity
paragraph of Capacity is censored until the player has been over capacity;
the return-portal paragraph of Portals is censored until the wilderness is
entered; and "the merchant also buys it" is hidden in Wood and Stone until
the first trade. The glossary window shows how many terms are discovered.

`CheatSettings::reveal_all` (Developer section of Settings, in game and from
the main menu) sets `CarbonReveal::reveal_all`, which shows all gated content.
It is global and lasts for the application session; it does not change facts
or the save.

Highlighted terms inside the window open the reference card as anywhere else,
so following a term and choosing "Open in glossary" moves the window to it.
Outside the game `CarbonGlossary` is empty and the card shows no glossary
action.

An entry (`CarbonReference`) has a title, category, icon, highlight colour,
description paragraphs with links, a facts table, and related entries.
Linked entries are `&'static`, so game terms are `static` items in
`ui/glossary.rs` that link to each other (Gold, Wood, Stone, Capacity, Shop,
Pickups, Resources, Fast travel, Portals). Simple explanations use
`CarbonReference::tip`, and window help (`WindowSpec::with_help`) becomes a
`guide` entry. The Resources and Fast travel headings show their glossary
entries. Former captions are now tips: setting and exploration-parameter
descriptions (`tipped_label`), the Developer heading, and window intros for
Settings, Exploration setup, Game menu, and Paused. Status text such as
empty-list and overflow lines stays on screen.

The mouse cursor shows what a press would do: pointer over buttons, toasts,
and clickable terms; help over "?" markers; grab over window title bars
(grabbing while dragging); a left-right resize cursor over number fields,
which change by dragging, and a text cursor while one is edited (from Feathers);
and the default arrow over plain text, tiles (including draggable item tiles,
whose hover shows their item card instead), and the world. Widgets
declare this with Bevy's `EntityCursor`; see the UI crate's README.

Game terms in running text are highlighted terms: `rich_text` fills a
wrapping line of word slots from its `CarbonRichText` component (plain text
mixed with `CarbonTerm`s), so projection systems write `CarbonRichText`
instead of `Text` for lines that mention terms. A term is a coloured word, or
just its tinted icon when it has one, and points at its glossary entry.
`ui/inventory.rs::resource_term` makes Gold the coin icon in gold and Wood and
Stone their coloured names, and `[label](id)` markup in strings writes any
glossary term. Shop prices and balance ("12 ⦿"), resource cells, and every toast that
names a term (shop and pickup results, capacity changes, blocked fast travel)
use these terms; `CarbonInline::Redacted` draws censored words. Gold amounts are always written as
the number and the coin, never the word "gold".

Resources and items look different everywhere: resources are stackable, so
they are compact cells in a fixed-column `resource_grid` (tinted icon,
coloured name, amount or price); items are individual pieces of loot shown as
square artwork tiles. The inventory grid has four columns and the shop's
half-width panels two; more resources add rows. Until more resources exist,
the inventory also shows dimmed `PLACEHOLDER_RESOURCES` (Iron, Herbs, Crystal,
Bone, Leather) from `ui/inventory.rs`. They are UI-only and never reach
gameplay or saves; remove each when its real `ResourceKind` is added.

Carried items are listed per instance in both the inventory and the shop, not
grouped by kind. Because BSN authors the UI up front, each list has
`OWNED_ITEM_SLOTS` (32) tile slots that `sync_owned_items` fills from
`InventoryModel::items` (artwork, name, visibility); an empty line shows when
nothing is carried and an overflow line counts items beyond the slots.
