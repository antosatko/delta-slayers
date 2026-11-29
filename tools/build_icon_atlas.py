#!/usr/bin/env python3
"""Rasterize assets/ui/icons/hud-icons.svg into the CarbonIcon atlas PNG.

The atlas is a grid of white glyphs; widgets tint them at runtime. The symbol
order below defines atlas cells and must match `CarbonIcon::atlas_rect` in
crates/delta-slayers-ui/src/widgets.rs, as must CELL_SIZE and COLUMNS.

Requires the `resvg` CLI (`cargo install resvg`) on PATH, or set RESVG to its
path. Usage: python3 tools/build_icon_atlas.py
"""

import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

CELL_SIZE = 64
COLUMNS = 6
SYMBOLS = [
    "health", "shield", "sword", "mana", "stamina", "skull",
    "potion", "coin", "chest", "key", "quest", "lock",
    "nav-back", "nav-forward", "nav-confirm", "nav-cancel", "nav-menu", "nav-settings",
    "contracts", "character", "book", "map", "trade", "anvil",
    "search", "add", "compass", "wood", "stone",
]

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "assets/ui/icons/hud-icons.svg"
OUTPUT = ROOT / "assets/ui/icons/hud-icons.png"


def main() -> int:
    source = SOURCE.read_text()
    body = re.search(r"<svg[^>]*>(.*)</svg>", source, re.S)
    if body is None:
        print(f"no <svg> root in {SOURCE}", file=sys.stderr)
        return 1
    defined = set(re.findall(r'<symbol id="icon-([^"]+)"', source))
    missing = [name for name in SYMBOLS if name not in defined]
    if missing:
        print(f"symbols missing from {SOURCE}: {missing}", file=sys.stderr)
        return 1

    rows = (len(SYMBOLS) + COLUMNS - 1) // COLUMNS
    width, height = COLUMNS * CELL_SIZE, rows * CELL_SIZE
    uses = "\n".join(
        f'  <use href="#icon-{name}" x="{(i % COLUMNS) * CELL_SIZE}" '
        f'y="{(i // COLUMNS) * CELL_SIZE}" width="{CELL_SIZE}" height="{CELL_SIZE}" />'
        for i, name in enumerate(SYMBOLS)
    )
    sheet = (
        f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" '
        f'width="{width}" height="{height}" viewBox="0 0 {width} {height}" color="#ffffff">\n'
        f"{body.group(1)}\n{uses}\n</svg>\n"
    )

    resvg = os.environ.get("RESVG", "resvg")
    with tempfile.TemporaryDirectory() as tmp:
        sheet_path = Path(tmp) / "sheet.svg"
        sheet_path.write_text(sheet)
        subprocess.run([resvg, str(sheet_path), str(OUTPUT)], check=True)
    print(f"wrote {OUTPUT} ({width}x{height}, {len(SYMBOLS)} icons)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
