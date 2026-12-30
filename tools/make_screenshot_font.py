#!/usr/bin/env python3
"""Regenerate the PNG screenshot writer's embedded fonts:
src/render/screenshot_font_data.rs (1-bit 8x16, drawn at scale 1) and
src/render/screenshot_font_hires_data.rs (antialiased 16x32, 16 alpha
levels, drawn at scale >= 2).

    pip install pillow matplotlib      # matplotlib only ships the font
    python3 tools/make_screenshot_font.py

Source font: DejaVu Sans Mono, under the Bitstream Vera Fonts Copyright
(a permissive, MIT-style licence: redistribution and embedding allowed
with the notice, no copyleft). Only the glyph BITMAPS land in the crate,
credited in ACKNOWLEDGEMENTS.md.

The 1-bit table rasterizes at 13px into an 8x16 cell, thresholded at
80/255 — the settings that keep thin stems ($, %, i, l) intact without
letting heavy glyphs (@, W, M) bleed into the neighbouring cell. The
hires table rasterizes the same glyph set at 26px into a 16x32 cell and
keeps the rasterizer's coverage as 4-bit alpha — that is where the
antialiasing in scale >= 2 captures comes from. Re-running in the same
environment writes byte-identical output; the 4-bit coverage levels
can shift across Pillow/FreeType versions, so regeneration is a
reviewed diff, never a build step.

Ranges that TILE (box drawing, block elements, braille, sextants) are
deliberately NOT in these tables: they are drawn geometrically by
screenshot_png.rs so their strokes meet exactly at every cell boundary,
which no font rasterization can guarantee. Same for the dentistry
corners and the record disc (⎾ ⎿ ⏺): DejaVu Sans Mono has no glyph for
them, and screenshot_png.rs draws them as geometry.
"""
import os
import sys

import matplotlib
from PIL import Image, ImageDraw, ImageFont

CELL_W, CELL_H = 8, 16
SIZE, THRESHOLD, BASELINE = 13, 80, 12

# ASCII plus the symbols a terminal UI actually reaches for. Anything
# outside this table and the geometric ranges draws a labeled
# placeholder — never a wrong glyph, never a silent blank.
SYMBOLS = (
    " §°±·×÷"          # nbsp § ° ± · × ÷
    "‐–—‘’“”"          # dashes, curly quotes
    "†•…‰‹›«»"    # † • … ‰ ‹ › « »
    "←↑→↓↔↕↖↗↘↙↵⇒"  # arrows (↕↖↗↘↙: the software pointer's grip glyphs)
    "−≈≠≤≥∞"                # − ≈ ≠ ≤ ≥ ∞
    "─│"                                        # ─ │ (see note below)
    "■□▪▫▲▶▸▾"    # ■ □ ▪ ▫ ▲ ▶ ▸ ▾
    "▼◀◆◇○●◦"          # ▼ ◀ ◆ ◇ ○ ● ◦
    "★☆☑☐✓✗⚠"          # ★ ☆ ☑ ☐ ✓ ✗ ⚠
    "☾✧➤⌘⏎␈⦿"          # ☾ ✧ ➤ ⌘ ⏎ ␈ ⦿
    "◎▤▷⌸◈"                # the graph/mermaid badge sigils
    "✳✶❮❯"                  # agent-console vocabulary (✳ status, ❯ prompt)
)
# U+2500/U+2502 appear above only so a caller inspecting the table finds
# them; screenshot_png.rs draws the whole box-drawing range itself and
# never consults these entries.


HIRES_W, HIRES_H = 16, 32
HIRES_SIZE, HIRES_BASELINE = 26, 24


def rasterize(font, ch, w, h, baseline):
    cell = Image.new("L", (w, h), 0)
    ImageDraw.Draw(cell).text((0, baseline), ch, font=font, fill=255, anchor="ls")
    return cell.load()


def is_notdef(font, ch, notdef_rows):
    """True when the font has no glyph and substituted its .notdef box.

    Embedding .notdef would be a lie: the table would claim a glyph and
    draw a hollow box, which is EXACTLY what the renderer's own
    honest placeholder looks like — but without the honesty. Skip it
    and let the placeholder path own the case.
    """
    return render(font, ch) == notdef_rows


def render(font, ch):
    px = rasterize(font, ch, CELL_W, CELL_H, BASELINE)
    rows = []
    for y in range(CELL_H):
        bits = 0
        for x in range(CELL_W):
            if px[x, y] > THRESHOLD:
                bits |= 1 << (CELL_W - 1 - x)   # bit 7 = leftmost pixel
        rows.append(bits)
    return rows


def render_hires(font, ch):
    """256 bytes: 32 rows x 16 pixels, 4-bit alpha, high nibble = left."""
    px = rasterize(font, ch, HIRES_W, HIRES_H, HIRES_BASELINE)
    out = []
    for y in range(HIRES_H):
        for x in range(0, HIRES_W, 2):
            out.append(((px[x, y] >> 4) << 4) | (px[x + 1, y] >> 4))
    return out


def rust_char(ch):
    esc = {"\\": "\\\\", "'": "\\'"}.get(ch)
    if esc:
        return f"'{esc}'"
    return f"'\\u{{{ord(ch):04x}}}'" if ord(ch) > 126 or ord(ch) < 33 else f"'{ch}'"


def write_lores(chars, font, out):
    lines = [
        "//! 8x16 bitmap glyphs for the PNG screenshot writer (generated).",
        "//!",
        "//! Regenerate with `python3 tools/make_screenshot_font.py`; the",
        "//! script documents the font, the licence, and the rasterization",
        "//! settings. Each entry is a codepoint and 16 rows of 8 pixels,",
        "//! bit 7 = leftmost. The table is sorted by codepoint so lookup is",
        "//! a binary search with no allocation and no map.",
        "//!",
        "//! Glyphs come from DejaVu Sans Mono (Bitstream Vera Fonts",
        "//! Copyright — permissive, attribution only; see",
        "//! ACKNOWLEDGEMENTS.md). Box drawing, block elements, braille and",
        "//! sextants are absent ON PURPOSE: `screenshot_png` draws those",
        "//! geometrically so they tile exactly. Scale >= 2 draws from the",
        "//! antialiased table in",
        "//! [`screenshot_font_hires_data`](super::screenshot_font_hires_data).",
        "",
        "/// Glyph cell size in pixels.",
        "pub const GLYPH_W: u32 = 8;",
        "pub const GLYPH_H: u32 = 16;",
        "",
        f"/// Codepoint + 16 pixel rows, sorted by codepoint ({len(chars)} glyphs).",
        f"pub static GLYPHS: [(char, [u8; 16]); {len(chars)}] = [",
    ]
    for ch in chars:
        body = ", ".join(f"0x{r:02x}" for r in render(font, ch))
        lines.append(f"    ({rust_char(ch)}, [{body}]),")
    lines.append("];")
    lines.append("")
    with open(out, "w") as f:
        f.write("\n".join(lines))
    print(f"wrote {out}: {len(chars)} glyphs")


def write_hires(chars, font, out):
    lines = [
        "//! Antialiased 16x32 glyphs for the PNG screenshot writer",
        "//! (generated) — the table scale >= 2 captures draw text from.",
        "//!",
        "//! Regenerate with `python3 tools/make_screenshot_font.py`. Each",
        "//! entry is a codepoint and 32 rows of 16 pixels at 4-bit alpha,",
        "//! two pixels per byte, HIGH nibble = left pixel. Same glyph set",
        "//! and font as [`screenshot_font_data`](super::screenshot_font_data)",
        "//! (DejaVu Sans Mono, Bitstream Vera Fonts Copyright — see",
        "//! ACKNOWLEDGEMENTS.md); the alpha levels carry the rasterizer's",
        "//! own coverage, which is where the antialiasing comes from.",
        "",
        "/// Hires glyph cell size in pixels.",
        "pub const HIRES_W: u32 = 16;",
        "pub const HIRES_H: u32 = 32;",
        "",
        f"/// Codepoint + 32 rows x 8 packed bytes ({len(chars)} glyphs).",
        f"pub static HIRES_GLYPHS: [(char, [u8; 256]); {len(chars)}] = [",
    ]
    for ch in chars:
        data = render_hires(font, ch)
        lines.append(f"    ({rust_char(ch)}, [")
        for i in range(0, 256, 16):
            row = ", ".join(f"0x{b:02x}" for b in data[i:i + 16])
            lines.append(f"        {row},")
        lines.append("    ]),")
    lines.append("];")
    lines.append("")
    with open(out, "w") as f:
        f.write("\n".join(lines))
    print(f"wrote {out}: {len(chars)} glyphs")


def main(out_dir="src/render"):
    if out_dir.endswith(".rs"):
        sys.exit(f"pass the output DIRECTORY (e.g. src/render), not a file: {out_dir}")
    ttf = os.path.join(
        os.path.dirname(matplotlib.__file__), "mpl-data", "fonts", "ttf", "DejaVuSansMono.ttf"
    )
    font = ImageFont.truetype(ttf, SIZE)
    chars = [chr(c) for c in range(0x20, 0x7F)] + sorted(set(SYMBOLS))
    chars = sorted(set(chars), key=ord)
    # U+E000 is private-use: no font ships a glyph for it, so whatever
    # comes back IS this font's .notdef.
    notdef_rows = render(font, "\ue000")
    missing = [c for c in chars if c != " " and is_notdef(font, c, notdef_rows)]
    if missing:
        print("skipped (font has no glyph): " + " ".join(
            f"U+{ord(c):04X} {c}" for c in missing))
    chars = [c for c in chars if c not in missing]

    write_lores(chars, font, os.path.join(out_dir, "screenshot_font_data.rs"))
    hires_font = ImageFont.truetype(ttf, HIRES_SIZE)
    write_hires(chars, hires_font, os.path.join(out_dir, "screenshot_font_hires_data.rs"))


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "src/render")
