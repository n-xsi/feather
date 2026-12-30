"""Builds Figtree-digits.ttf from Figtree.ttf: only the digits and what stands between them in a
time, all digits equally wide, so a running clock doesn't jitter and lengths line up in a list.
(Figtree has these as its "tnum" feature, which egui can't turn on.)

Usage: python mkdigits.py        Needs fontTools.
"""

from pathlib import Path

from fontTools.subset import Options, Subsetter
from fontTools.ttLib import TTFont

here = Path(__file__).parent
font = TTFont(here / "Figtree.ttf")

# What the feature swaps each glyph for.
even = {}
gsub = font["GSUB"].table
for record in gsub.FeatureList.FeatureRecord:
    if record.FeatureTag == "tnum":
        for i in record.Feature.LookupListIndex:
            for table in gsub.LookupList.Lookup[i].SubTable:
                even.update(getattr(table, "ExtSubTable", table).mapping)

for table in font["cmap"].tables:
    for code, glyph in list(table.cmap.items()):
        if chr(code) in "0123456789:":
            table.cmap[code] = even.get(glyph, glyph)

options = Options()
options.layout_features = []
options.name_IDs = ["*"]
subsetter = Subsetter(options)
subsetter.populate(text="0123456789:-/ ")
subsetter.subset(font)

widths = {font["hmtx"][font.getBestCmap()[ord(c)]][0] for c in "0123456789"}
assert len(widths) == 1, widths
font.save(here / "Figtree-digits.ttf")
