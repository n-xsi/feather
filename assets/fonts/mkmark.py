"""mark.ttf: the logo as a font, so it's as sharp as text at any size. F is the mark (../mark.svg), L
the mark with the name (../logo.svg). The font size is the height of the mark.

Usage: python mkmark.py (needs fontTools)
"""

import re
from pathlib import Path

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.svgLib.path import parse_path

LETTERS = {"F": "mark.svg", "L": "logo.svg"}
# Distance between two bars, and where the second one starts, in hundredths of the height. Glyphs
# start two steps before that one, so if a step is a whole number of pixels, every bar is on one.
STEP, SECOND = 15.69, 22.37
SIDE = 2 * STEP - SECOND
# base line of the name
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
# the left side bearing has to match the outline
font.setupHorizontalMetrics({n: (w, getattr(font.font["glyf"][n], "xMin", 0)) for n, (w, _) in metrics.items()})
above = round(BASE * 10)
font.setupHorizontalHeader(ascent=above, descent=above - 1000)
font.setupNameTable({"familyName": "Feather mark", "styleName": "Regular"})
font.setupOS2(sTypoAscender=above, sTypoDescender=above - 1000, sTypoLineGap=0, usWinAscent=above, usWinDescent=1000 - above)
font.setupPost()
# fixed date, so the file is the same every time
font.font["head"].created = font.font["head"].modified = 3_850_070_400
font.font.recalcTimestamp = False
font.save(here / "mark.ttf")
