"""icons.ttf for Linux and macOS: Phosphor icons (MIT, see LICENSE-phosphor.txt) at the code points of
Segoe Fluent Icons, so src/ui/theme/ic.rs is the same everywhere.

Usage: python mkicons.py <Phosphor.ttf> <Phosphor-Fill.ttf> <codepoints.rs>

All three are in the egui-phosphor crate, in res/ and src/variants/. Needs fontTools.
"""

import math
import re
import sys
from pathlib import Path

from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont

# Segoe code point -> (variant, Phosphor name)
ICONS = {
    0xE768: ("fill", "PLAY"),
    0xE892: ("fill", "SKIP_BACK"),
    0xE893: ("fill", "SKIP_FORWARD"),
    0xE8B1: ("regular", "SHUFFLE"),
    0xE8EE: ("regular", "REPEAT"),
    0xE8ED: ("regular", "REPEAT_ONCE"),
    0xE993: ("regular", "SPEAKER_NONE"),
    0xE994: ("regular", "SPEAKER_LOW"),
    0xE995: ("regular", "SPEAKER_HIGH"),
    0xE74F: ("regular", "SPEAKER_X"),
    0xE80F: ("regular", "HOUSE"),
    0xE721: ("regular", "MAGNIFYING_GLASS"),
    0xE8F1: ("regular", "BOOKS"),
    0xEB51: ("regular", "HEART"),
    0xEB52: ("fill", "HEART"),
    0xE72B: ("regular", "ARROW_LEFT"),
    0xE72A: ("regular", "ARROW_RIGHT"),
    0xE8FD: ("regular", "LIST_DASHES"),
    0xEC4F: ("regular", "MUSIC_NOTE"),
    0xE77B: ("regular", "USER"),
    0xE823: ("regular", "CLOCK"),
    0xF3B1: ("regular", "SIGN_OUT"),
    0xE711: ("regular", "X"),
    0xE93C: ("regular", "VINYL_RECORD"),
    0xE8A4: ("regular", "LIST"),
    0xE713: ("regular", "GEAR"),
    0xE710: ("regular", "PLUS"),
    0xE70E: ("regular", "CARET_UP"),
    0xE70D: ("regular", "CARET_DOWN"),
    0xE7F4: ("regular", "DESKTOP"),
    0xE921: ("regular", "MINUS"),
    0xE922: ("regular", "SQUARE"),
    0xE923: ("regular", "COPY_SIMPLE"),
    0xE8BB: ("regular", "X"),
    0xE8BD: ("regular", "CHAT_TEXT"),
    0xE740: ("regular", "ARROWS_OUT"),
    0xE73F: ("regular", "ARROWS_IN"),
    0xE718: ("regular", "PUSH_PIN"),
    0xE8B7: ("regular", "FOLDER"),
    0xE72C: ("regular", "ARROWS_CLOCKWISE"),
    0xE77A: ("regular", "PUSH_PIN_SLASH"),
    0xE8CB: ("regular", "ARROWS_DOWN_UP"),
    0xE71C: ("regular", "FUNNEL"),
    0xE73E: ("regular", "CHECK"),
    0xE8C8: ("regular", "COPY"),
    0xE89F: ("regular", "SIDEBAR_SIMPLE"),
    0xE8A0: ("regular", "SIDEBAR"),
    0xE80A: ("regular", "SQUARES_FOUR"),
}

LOCK = 0xE72E


def lock():
    """Not from Phosphor, but with the same line width"""
    pen = TTGlyphPen(None)

    def arc(x, y, r, start, end):
        n = max(1, round(abs(end - start) / 45))
        step = math.radians(end - start) / n
        for i in range(n):
            a = math.radians(start) + i * step
            k = r / math.cos(step / 2)
            mid = (round(x + k * math.cos(a + step / 2)), round(y + k * math.sin(a + step / 2)))
            pen.qCurveTo(mid, (round(x + r * math.cos(a + step)), round(y + r * math.sin(a + step))))

    # body, with its corners
    pen.moveTo((160, 576))
    arc(224, 576, 64, 180, 90)
    pen.lineTo((800, 640))
    arc(800, 576, 64, 90, 0)
    pen.lineTo((864, 160))
    arc(800, 160, 64, 0, -90)
    pen.lineTo((224, 96))
    arc(224, 160, 64, 270, 180)
    pen.closePath()
    pen.moveTo((224, 576))
    for p in [(224, 160), (800, 160), (800, 576)]:
        pen.lineTo(p)
    pen.closePath()
    # shackle
    pen.moveTo((320, 608))
    pen.lineTo((320, 736))
    arc(512, 736, 192, 180, 0)
    pen.lineTo((704, 608))
    pen.lineTo((640, 608))
    pen.lineTo((640, 736))
    arc(512, 736, 128, 0, 180)
    pen.lineTo((384, 608))
    pen.closePath()
    # keyhole
    pen.moveTo((464, 368))
    arc(512, 368, 48, 180, -180)
    pen.closePath()
    return pen.glyph()


def main(regular_path, fill_path, codepoints_path):
    names = {
        m[1]: int(m[2], 16)
        for m in re.finditer(r'pub const (\w+): &str = "\\u\{([0-9A-Fa-f]+)\}"', Path(codepoints_path).read_text())
    }
    regular, fill = TTFont(regular_path), TTFont(fill_path)
    out = TTFont(regular_path)
    assert "glyf" in out, "expected TrueType outlines"
    glyph_order = [".notdef"]
    glyf, hmtx = {".notdef": out["glyf"][".notdef"]}, {".notdef": out["hmtx"][".notdef"]}
    cmap = {}
    for segoe, (variant, name) in ICONS.items():
        src = regular if variant == "regular" else fill
        src_name = src.getBestCmap()[names[name]]
        new_name = f"{variant}-{name.lower()}"
        if new_name not in glyf:
            g = src["glyf"][src_name]
            assert not g.isComposite(), f"{name} is a composite glyph"
            glyf[new_name], hmtx[new_name] = g, src["hmtx"][src_name]
            glyph_order.append(new_name)
        cmap[segoe] = new_name
    glyph_order.append("lock")
    glyf["lock"], hmtx["lock"], cmap[LOCK] = lock(), (1024, 160), "lock"

    out.setGlyphOrder(glyph_order)
    out["glyf"].glyphs, out["glyf"].glyphOrder = glyf, glyph_order
    out["hmtx"].metrics = hmtx
    out["maxp"].numGlyphs = len(glyph_order)
    for t in out["cmap"].tables:
        t.cmap = dict(cmap)
    for tag in ("GSUB", "GPOS", "GDEF", "post"):
        if tag == "post":
            out["post"].formatType = 3.0
        elif tag in out:
            del out[tag]
    name_table = out["name"]
    for rec in list(name_table.names):
        if rec.nameID in (1, 4, 6, 16):
            name_table.setName("AppIcons" if rec.nameID == 6 else "App Icons", rec.nameID, rec.platformID, rec.platEncID, rec.langID)
    target = Path(__file__).with_name("icons.ttf")
    out.save(target)
    print(f"{target.name}: {len(glyph_order) - 1} glyphs, {target.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main(*sys.argv[1:4])
