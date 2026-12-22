#!/usr/bin/env python3
"""Rebuilds the two sans fonts of the interface with figures of full height.

    tools/ui_fonts.py FOLDER

FOLDER holds AlegreyaSans-Medium.ttf and AlegreyaSans-Bold.ttf from Google Fonts. Their usual
figures are old-style, in which "0" reads as "o" and "100 %" as "ioo %". Keeps the characters the
present files have. Needs fonttools.
"""
import pathlib, sys
from fontTools import subset
from fontTools.ttLib import TTFont

assets = pathlib.Path(__file__).resolve().parent.parent / "crates/app/assets"
for name in ["AlegreyaSans-Medium.ttf", "AlegreyaSans-Bold.ttf"]:
    keep = set(TTFont(assets / name).getBestCmap())
    font = TTFont(pathlib.Path(sys.argv[1]) / name)
    for table in font["cmap"].tables:
        for i, digit in enumerate("zero one two three four five six seven eight nine".split()):
            if ord("0") + i in table.cmap:
                table.cmap[ord("0") + i] = digit + ".lf"
    options = subset.Options()
    options.layout_features = ["ccmp", "kern", "liga", "locl", "mark", "mkmk"]
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=keep)
    subsetter.subset(font)
    font.save(assets / name)
