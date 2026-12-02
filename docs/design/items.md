# Items, characters, shop, and bundles

Part of [DESIGN.md](../../DESIGN.md).

## Characters and the paper doll

The player picks a character on the character creation screen
(`AppState::CharacterCreation`, `ui/screens/character_creation.rs`), reached
from the main menu's New game: Dr. Korba or 4Dice (`gameplay/character.rs`,
`CharacterKind`). Each is a selectable card with its portrait, name, and
description; Begin starts a new game as `GameStartMode::NewGame(kind)`, and
Escape or Close returns to the main menu. World setup stores the choice in
`PlayerCharacter`; a quick load takes it from the save (`character <key>`;
older saves are Dr. Korba). The characters only differ in looks so far: the
world billboard shows the character's artwork at its aspect ratio
(`CharacterKind::billboard_size`), and so does the inventory.

The inventory's Character panel shows the character's full-body portrait
with the equipment slots around it (`paper_doll` draws the portrait inside a
larger canvas, `paper_doll_slot_with` places a slot in canvas coordinates).
Slots never cover the figure, but stay anatomically placed: each is level
with the body part it equips and on that part's side. Head sits above the
head and Boots below the feet; the character faces the viewer, so its right
side (Neck, Shoulders, Right arm) is the screen's left column and its left
side (Torso, Left arm, Legs) the right column. Slots are 44 px squares with
the same surface and corners as item tiles, each with its own equipment icon.
A slot shows no text, as its name would not fit without abbreviating; hovering
or focusing it opens a reference card with its full name ("Right arm") and
how to equip it (`carbon.gear_slot`).
The inventory uses a wider sidebar for this (`window_columns_with`,
`DOLL_SIDEBAR_WIDTH`). Every character has its own `DollLayout` in
`ui/paper_doll.rs`: the canvas, the portrait's rectangle (the artwork's aspect
ratio), and the slot centres, whose heights follow that character's body and
must be moved if the artwork changes. Tests check that every character has
each slot once, that slots stay on the canvas without overlapping each other
or the portrait, that each slot is on its body part's side and in head-to-
foot order, that the canvas fits the sidebar, and that portraits keep the
artwork's aspect ratio. The inventory builds a doll for every character and
`sync_character_doll` shows the player's.

## Item cards

Every item shows its card, the shared reference card, when its tile is
hovered or focused, wherever it appears: the bag, gear slots, the "to drop"
grid, and both sides of the shop. The card shows the name in its rarity
colour, "<Rarity> item" as the category, a description and the item's
effects ("Effect: …") from `item.<kind>.body` and `item.<kind>.effects`, and
an "Item record" table: Rarity, Capacity, and each stat (`+6`, `−2`).
Rarity and stats are game data on `ItemKind` (`rarity`, `stats`);
`CarbonReference::details` is the hook that adds them to a card when it is
shown, so the numbers live in one place. `ui/items.rs` builds one card per
item kind. Tiles whose item changes carry `ItemCard(ItemSource)`, and
`sync_item_cards` points their `CarbonReferenceTrigger` at the current
item's card; merchant stock tiles have a fixed trigger. Rarity, stats, and
effects are placeholders until items have real design: no game system
applies them yet. Rarity colours: Common in ink, Uncommon in the positive
green, Rare in the accent blue, Epic in purple (`CarbonHighlight`).

## Items: bag, gear, and drop

Items stack without limit: there is no drawback to a large stack, so the
bag and the drop grid each hold at most one stack per kind. An
`ItemInstance` is a stack: an id, a kind, and a count of at least 1. Gaining
an item (`add_item_manually`, as buying does) adds to the bag's stack of its
kind or starts it; selling or leaving an item takes one from a stack, which
goes when empty. A gear slot holds a stack of its own, separate from the
bag's. Capacity counts every
item in a stack. Every item tile (bag, gear, "to drop", both sides of the
shop) shows its amount at the right of the name strip, like the shop's
stock.

`InventoryModel` keeps every stack in exactly one place
(`ItemPlace`): carried in the bag, worn in a `GearSlot`, or marked to drop
(`ToDrop`). All three count toward capacity, since marked items are still
with the player. `move_item(id, to)` is the one way stacks change place, and
they move whole: dropping onto a taken gear slot swaps, sending the slot's
stack to where the moved one came from, and a stack put back in the bag
(dragged there, swapped out, or kept from the drop grid) joins the bag's
stack of its kind. Items have no equipment rules yet, so any item fits any
slot. `drop_marked` removes the marked items and returns them, so a later
change can place them on the ground to pick up again; for now they are gone.
Closing the inventory without dropping puts marked items back in the bag
(`keep_items_not_dropped`). Worn items are saved; marked ones are saved as
carried, since they have not been dropped yet.

The UI asks for changes through `InventoryRequest`, a list of
`InventoryAction`s (`Move(id, place)` and `DropMarked`) that
`apply_inventory_request` applies before projection runs.

The inventory window draws the bag as an `item_grid` of up to eight square
cells per row that share its width (empty ones visible); when the grid is too
narrow for cells of at least `ITEM_GRID_MIN_CELL` (52 px), rows hold fewer
(`CarbonItemGrid`, `fit_item_grid_columns`), and `bag_cells` fills whole rows
of the current count. The gear slots sit over

the portrait. The bag has no slot
limit, so the grid grows: `sync_bag_grid` gives it just enough rows for the
carried items, plus one empty row when every cell of those rows is taken so
the bag never looks full (`bag_cells`, eight per row: `ITEM_GRID_COLUMNS`).
It adds missing cells as BSN scenes (`bag_cell`, via
`queue_spawn_related_scenes`) and hides unneeded ones. Queued scenes spawn
later, so `BagGrid` counts the cells it has queued rather than the cells
that exist. For testing the growing bag, the merchant has 200 free Flasks. The
window uses Carbon `window_columns_scrolling`: the character column stays in
place and the right column (resources, drop zone, bag) scrolls as a whole,
with its own scrollbar. The shop's "Your goods" grows the same way
(`GridContents::ShopGoods`): one tile per carried stack, with no limit.
Every item is a draggable `item_grid_tile`.

Dropping works on items and resources, not whole stacks. "Drop items"
beside the "Carried items" header opens the drop zone (`DropMode`, a mode of the inventory window
rather than a UI layer): a danger-tinted, outlined box above the bag with its
own "To drop" title, Cancel, and Drop. While it is open, clicking an item in
the bag or a gear slot marks one item of its stack to drop, and clicking a
marked stack puts one back (`toggle_drop_mark`). Resources work the same:
clicking a resource in the Resources panel marks some
(`InventoryAction::MarkResource`), and clicking it among the marked goods
takes some back (`UnmarkResource`); marked resources leave the carried
amount but still count toward capacity and are saved as carried. The zone's
title row counts the capacity being dropped (`marked_capacity_subunits`).
Holding the bulk modifiers
moves ten (`InputAction::BulkTen`, Shift) or a hundred (`BulkHundred`, Ctrl),
which also covers any whole stack (`bulk_amount`, `InventoryAction::MoveSome`,
`InventoryModel::move_some`). Marked items gather in the zone's own growing
grid, merging into stacks like the bag. Drop leaves the marked goods behind
in a bundle on the ground (see Bundles); Cancel, or
closing the inventory, puts them back (`InventoryAction::KeepMarked`), and
both close the zone. Dragging still moves whole stacks: the zone also shows
while an item is dragged, its whole box is one drop target, and dropping
there opens it. `DropControl` names the parts `sync_drop_controls` shows.
Each drop target (the bag grid, each gear slot, the drop zone) observes
`CarbonItemDropped` and calls `request_item_move`, which maps
the dropped tile's `ItemSource` to an item id. From the keyboard, Enter on a
focused item picks it up and Enter on a focused slot, grid, or the Drop
button puts it there; on the button that marks the item rather than
dropping everything (`drop_on_activated_target` takes the activation, and the
button ignores presses while a drag is active).

## Bundles

Dropped goods lie on the ground in a bundle (`gameplay/bundles.rs`).
`InventoryModel::drop_marked` returns them as `Goods` (one stack per item
kind, and resource amounts), and `apply_inventory_request` announces them
with a `GoodsDropped` message; `spawn_dropped_goods` puts them in the bundle
at the player's feet, or a new `ItemBundle` there, drawn as the bag icon
(`CarbonIcon::Inventory` from the HUD icon atlas) on a camera-facing
billboard. Bundles last for the session; they are not saved.

Within reach of a bundle (`NearbyBundle`, 1.75 m), Interact opens the bundle
window (`UiLayer::Bundle`, which pauses gameplay like a zone panel). It lists
what the bundle holds with a Take button per good (one, or ten or a hundred
with the bulk modifiers) and Take all; `BundleRequest` carries the choice and
`apply_bundle_requests` moves it into the inventory. Taking is a manual
action, so it may go over capacity. An emptied bundle goes, and the window
closes; it also closes when the bundle is out of reach.

Auto pickup is a global setting, off by default
(`PlayerSettings::auto_pickup_bundles`, "Auto pick up bundles" in Settings).
With it on, walking within reach of a bundle that fits within capacity
(`InventoryModel::fits`) picks it up whole, with a toast. A bundle the player
dropped waits until they have walked `AUTO_PICKUP_REARM_DISTANCE` (4 m) away
(`arm_dropped_bundles`), so dropping does not pick it straight back up;
dropping more onto it disarms it again. Picked-up stacks get new ids.

## Interaction prompt

Several things can be in reach at once: a portal, a pickup, a bundle, and a
zone. The interaction prompt at the bottom of the screen lists each on its
own row, stacked in a column in priority order (portal, pickup, bundle,
zone; `interaction_targets` in `ui/interaction.rs`), named by what it does
("Gather Wood", "Open bundle", "Visit the Shop"). The first row is what the
Interact key does: it alone shows the key cap (Carbon `key_badge`, kept on
the current binding by `ActionKeyText`) and is outlined in the accent
colour. Every row has a Use button for its own action; `PopupConfirmRequested`
carries the row, and `handle_ui_input` acts on the same list.
`sync_interaction_prompt` fills and shows the rows.

## Shop

Standing in the Shop `TriggerBox` and pressing E pushes
`UiLayer::Panel(ZoneKind::Shop)`, which shows the shop window from
`ui/screens/shop.rs`. Like the inventory, it uses the shared window shell:
a summary strip (balance and capacity), then "Merchant stock" and "Your goods"
panels side by side. In each, resources are compact one-line
`resource_trade_cell`s (icon, name over price, button) in a two-column
`resource_grid`, and items are artwork tiles with the button underneath.
Trade buttons are labelled with the gold that changes hands, signed and in a
status colour: buying shows the cost in the danger colour ("−2 ⦿"), selling
the earnings in the positive colour ("+1 ⦿"). Resource captions give the stock or the
amount owned and the change to carried capacity the same way: added weight in
the danger colour ("+0.98"), shed weight in the positive colour ("−0.99").
The capacity change is net of the coins paid or received, since gold weighs
something too. Rich text draws the coloured amounts with
`CarbonInline::Status`; the coin on buttons has no reference card, so clicks
reach the button. An item the merchant does not want shows "Not wanted" on
its button.
Item tiles keep their caption to one row along the bottom of the artwork:
merchant items show their stock beside the name as a bare number, as every
item tile shows its amount, and carried stacks show their amount. Hovering a resource's icon or name explains it; hovering its
button does not (`resource_trade_cell` takes the reference for the heading only).
Merchant stock lists every buy offer. "Your goods" lists the resources the
merchant buys and only the items the player actually carries, one tile per
carried stack. Each tile's Sell button writes `ShopAction::SellItem(id)`,
which sells one item from that stack. Gold is the currency. The
fixed catalog in `gameplay/shop.rs` lists buy offers with finite stock and
sell offers for Wood, Stone, and every item kind. Each button trades one unit
by writing a `ShopAction` to `ShopRequest`; `apply_shop_request` performs it
only while `NearbyZone` is the shop and announces the resulting `ShopResult`
as a `GameNotice`, which appears as a toast. Purchases are manual inventory actions, so they may exceed
capacity; `SellItem` removes the chosen instance and `Sell(index)` (used for
resources) removes one unit, or the most recently acquired instance of an item. Stock is
restored at the start of each gameplay session and is not saved. Prices are
placeholder values. Zone windows (Shop and Guild) pause the simulation in the
same way as the inventory.
