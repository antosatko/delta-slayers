#!/usr/bin/env python3
"""Rasterize assets/ui/icons/hud-icons.svg into the CarbonIcon atlas PNG.

The atlas is a grid of white glyphs; widgets tint them at runtime. The symbol
order below defines atlas cells and must match `CarbonIcon::atlas_rect` in
crates/delta-slayers-ui/src/widgets.rs, as must CELL_SIZE and COLUMNS.

Uses the `resvg` CLI (`cargo install resvg`) on PATH, or RESVG set to its path.
Without it, falls back to librsvg through PyGObject and pycairo, which many
Linux desktops already have. Usage: python3 tools/build_icon_atlas.py
"""

import os
import re
import shutil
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
    "helmet", "amulet", "pauldrons", "cuirass", "gauntlet-left", "gauntlet-right",
    "greaves", "boots",
]

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "assets/ui/icons/hud-icons.svg"
OUTPUT = ROOT / "assets/ui/icons/hud-icons.png"


def rasterize(svg_path: Path, png_path: Path) -> None:
    """Render an SVG at its intrinsic size with resvg, or librsvg if absent."""
    resvg = os.environ.get("RESVG", "resvg")
    if shutil.which(resvg):
        subprocess.run([resvg, str(svg_path), str(png_path)], check=True)
        return
    import gi

    gi.require_version("Rsvg", "2.0")
    import cairo
    from gi.repository import Rsvg

    handle = Rsvg.Handle.new_from_file(str(svg_path))
    width, height = (int(v) for v in handle.get_intrinsic_size_in_pixels()[1:])
    surface = cairo.ImageSurface(cairo.FORMAT_ARGB32, width, height)
    viewport = Rsvg.Rectangle()
    viewport.x, viewport.y, viewport.width, viewport.height = 0, 0, width, height
    handle.render_document(cairo.Context(surface), viewport)
    surface.write_to_png(str(png_path))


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

    with tempfile.TemporaryDirectory() as tmp:
        sheet_path = Path(tmp) / "sheet.svg"
        sheet_path.write_text(sheet)
        rasterize(sheet_path, OUTPUT)
    print(f"wrote {OUTPUT} ({width}x{height}, {len(SYMBOLS)} icons)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
