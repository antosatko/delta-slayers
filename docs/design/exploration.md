# Exploration maps

Part of [DESIGN.md](../../DESIGN.md).

An exploration portal is an interaction volume, not an automatic touch trigger:
the player enters its bounds and presses E to open a setup dialog. The dialog
starts with the portal's authored values and exposes the seed, hex radius,
rendered tile radius, height multiplier, maximum jump height, terrain
frequency, and biome scale. A seed of 0 generates a new map per visit; **Randomize
seed** chooses a visible, reproducible seed without changing the other
parameters. Number inputs enforce the generator's safe runtime ranges, and a
live tile count reflects the selected radius. Reset restores the portal's
authored values; Generate submits the selected configuration to gameplay.
Tile radius defaults to 6 m. The supplied meshes have a 5 m source radius and
are scaled to the selected radius. Tile centers use the full rendered radius
for regular hex spacing. The player and NPC walk on the tile models'
navmeshes, which are stitched across tile edges whose height difference is
within the configured maximum jump height; steeper edges are blocked. The
return beacon's interaction volume reaches 3 m from the spawn tile's center,
past the obstacle the tile models keep there. A flood fill from the spawn tile marks the other
tiles as unreachable with an `UnreachableTile` component, which is available
to future gameplay systems and highlighted on the minimap. The imported tile
models retain their vertical sides. No procedural vegetation is spawned.
While the dialog is open, UiStack owns its visibility and world simulation is
suspended. Debug builds also show a dismissible panel on map entry with the
resolved seed and effective generation parameters. The town scene stays loaded
while the generated map is placed in a distant world area. Its return beacon
restores the town-side transform. The current save format stores town state
only; leaving the game while exploring saves the return anchor, so Continue
starts back in town rather than at the generated map's world offset.

The generator is a first exploration pass, not the final ecosystem system. It
does not yet save map discovery, resource nodes, time progression, tribal
relations, or NPC populations.
