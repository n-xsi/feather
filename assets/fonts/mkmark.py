"""Builds mark.ttf: the app's logo as the letters of a font whose size is the mark's height. F is the
mark (../mark.svg), and L is the mark with the name beside it (../logo.svg). The app draws them like
text, so they're as sharp as text at every size.

Usage: python mkmark.py        Needs fontTools.
"""

import re
from pathlib import Path

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.svgLib.path import parse_path

LETTERS = {"F": "mark.svg", "L": "logo.svg"}
# In hundredths of the mark's height: from one of the feather's bars to the next, and where the
# second bar starts. The letters begin two such steps before it: they're drawn from whole pixels on,
# so when a step is whole pixels too, so is every bar.
STEP, SECOND = 15.69, 22.37
SIDE = 2 * STEP - SECOND
# What the name stands on, which is the letters' base line.
BASE = 78.74

here = Path(__file__).parent
glyphs, metrics = {".notdef": TTGlyphPen(None).glyph()}, {".notdef": (990, 0)}
for letter, name in LETTERS.items():
    svg = (here.parent / name).read_text("utf-8")
    pen = TTGlyphPen(None)
    outline = TransformPen(Cu2QuPen(pen, max_err=0.5), (10, 0, 0, -10, SIDE * 10, BASE * 10))
    parse_path(re.search(r' d="([^"]+)"', svg)[1], outline)
    glyphs[letter] = pen.glyph()
    wide = int(re.search(r'viewBox="0 0 (\d+) 100"', svg)[1])
    metrics[letter] = (round((wide + 2 * SIDE) * 10), 0)

font = FontBuilder(1000, isTTF=True)
font.setupGlyphOrder(list(glyphs))
font.setupCharacterMap({ord(letter): letter for letter in LETTERS})
font.setupGlyf(glyphs)
# Where each letter's outline starts, which its own numbers have to agree with.
font.setupHorizontalMetrics({n: (w, getattr(font.font["glyf"][n], "xMin", 0)) for n, (w, _) in metrics.items()})
above = round(BASE * 10)
font.setupHorizontalHeader(ascent=above, descent=above - 1000)
font.setupNameTable({"familyName": "Feather mark", "styleName": "Regular"})
font.setupOS2(sTypoAscender=above, sTypoDescender=above - 1000, sTypoLineGap=0, usWinAscent=above, usWinDescent=1000 - above)
font.setupPost()
# One fixed date (the start of 2026), so it's the same file every time it's built.
font.font["head"].created = font.font["head"].modified = 3_850_070_400
font.font.recalcTimestamp = False
font.save(here / "mark.ttf")
