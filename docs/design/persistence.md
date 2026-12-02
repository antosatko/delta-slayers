# Persistence

Part of [DESIGN.md](../../DESIGN.md).

The game never writes to the working directory. `app/storage.rs` chooses the
folders once at startup and inserts them as the `Storage` resource before any
plugin reads a file:

1. `DELTA_SLAYERS_DATA` (environment variable): one folder for everything, for
   development and tests.
2. Portable mode: a file named `portable` next to the executable keeps
   everything in `user-data/` beside it.
3. Otherwise the platform's per-user folders, from the `directories` crate:
   on Windows `%APPDATA%\Delta Slayers\config` and `…\data`, on Linux
   `~/.config/delta-slayers` and `~/.local/share/delta-slayers`, on macOS
   `~/Library/Application Support/Delta Slayers`. If none exists, the working
   directory is used with a warning.

Keybinds (`keybinds.txt`), settings (`settings.txt`), and the language
(`language.txt`) go in the config folder; the quick-save in
`saves/quicksave.txt` under the data folder. The game saves when the player
leaves it (see [ui.md](ui.md)). Every

write goes to a temporary file that then replaces the old one, which is kept
as `.bak`; loading falls back to the backup save if the save is missing or
unreadable. Files that earlier versions wrote to the working directory
(`save.txt`, `keybinds.txt`, `language.txt`) are moved over on first start
unless the new file exists. The startup log names the folder in use.
Translations are read from Bevy's asset folder, not the working directory.

The quick-save format: version 3
stores the player's full world position, yaw, camera pitch, visited zone kinds,
inventory capacity, resource quantities, item stacks (`items id:kind:count,…`;
an entry without a count, from before items stacked, is one item), and the
worn gear (an optional `equipped slot:id:kind:count,…` line; saves without it
have nothing equipped), and the character (`character dr-korba` or
`character four-dice`; saves without it are Dr. Korba).
Versionless saves and versions 1–2 receive the starter inventory; versionless
and version 1 saves use legacy camera-pitch migration, while version 2 already
stores pitch. A valid save at world origin is still a
save; absence or invalid content is represented separately from its position.
Save read/write failures are logged rather than silently ignored.
