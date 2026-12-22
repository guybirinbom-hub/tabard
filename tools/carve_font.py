#!/usr/bin/env python3
"""Draws the carved lettering: runes, Ogham and Latin letters that look like runes.

    pip install fonttools skia-pathops
    python3 -I tools/carve_font.py [preview-folder]

Every sign is a handful of straight cuts, written down below as the line the chisel follows. The
script gives the cuts their width, flares and slants their ends, spaces the signs and writes
crates/core/assets/fonts/carved.ttf.z and carved_rough.ttf.z. Original work, made for Tabard and under
its licence.
"""
import io, math, random, sys, zlib
from pathlib import Path as File
import pathops
from fontTools.feaLib.builder import addOpenTypeFeaturesFromString
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont

OUT = File(__file__).resolve().parent.parent / "crates/core/assets/fonts"
# One step of the drawing grid, and the height of the letters.
K = 70
CAP = 10 * K

# ---- The signs. "x,y x,y; x,y ..." are cuts from point to point, "*x,y" is a pecked dot,
# "!x,y x,y" a single blow that ends in a point.
# A letter stands between y 0 and y 10.

RUNES = {
    0x16A0: "0,0 0,10; 0,5.7 2.6,9.3; 0,2.7 4.1,8.4",
    0x16A1: "@0.92 0,0 0,10; 0,4.6 3.4,8.6; 0,2 4.8,7.4; *1.5,9",
    0x16A2: "0,0 0,10 4,6.4 4,0",
    0x16A3: "@0.92 0,0 0,10 5,0; 2,0 2,3.2",
    0x16A4: "0,0 0,10 4,6.4 4,0; *2,3.6",
    0x16A5: "0,0 0,10 4,6.8 4,0; 0,5.6 2,3.8 2,0",
    0x16A6: "0,0 0,10; 0,8 3.3,5 0,2",
    0x16A7: "@0.92 0,0 0,10; 0,8.8 4.4,5 0,1.2; *1.75,5",
    0x16A8: "0,0 0,10 3.2,7.7; 0,6.6 3.2,4.3",
    0x16A9: "0,0 0,10 2,8.2 3.7,9.8; 0,6.4 2,4.6 3.7,6.2",
    0x16AA: "0,0 0,10 2,8.2 3.7,9.8; 0,6.4 2.9,4.1",
    0x16AB: "0,0 0,10 3.6,7.2; 0,6.6 3.6,3.8",
    0x16AC: "2,0 2,10; 0,7.8 4,5.4; 0,4.9 4,2.5",
    0x16AD: "0,0 0,10; 0,6.6 2.5,4.9; 0,3.9 2.5,2.2",
    0x16AE: "2.5,0 2.5,10; 2.5,6.6 0,4.9; 2.5,3.9 0,2.2",
    0x16AF: "2,0 2,10; 0,5.4 4,7.8; 0,2.5 4,4.9",
    0x16B0: "2,0 2,10; 0,5.4 4,7.8; 2,3.7 0,2.5",
    0x16B1: "0,0 0,10 3.3,7.5 0.4,4.7 3.5,0",
    0x16B2: "2.9,9.2 0,5 2.9,0.8",
    0x16B3: "0,0 0,10; 0,5.2 3.2,0",
    0x16B4: "0,0 0,10; 0,3.6 3.4,9.4",
    0x16B5: "@0.95 0,0 0,10; 0,3 4.6,9.2; *1.6,8.5",
    0x16B6: "0,0 0,10; 0,3.6 3.4,9.4; *0,3.4",
    0x16B7: "0,0 4.6,10; 0,10 4.6,0",
    0x16B8: "@0.72 1,0 5.6,7 4.6,10 0,3 1,0; 1,10 5.6,3 4.6,0 0,7 1,10",
    0x16B9: "0,0 0,10 3,7.2 0,4.4",
    0x16BA: "0,0 0,10; 4,0 4,10; 0,6.6 4,3.4",
    0x16BB: "0,0 0,10; 4,0 4,10; 0,8 4,5; 0,5 4,2",
    0x16BC: "2.3,0 2.3,10; 0,7.2 4.6,2.8; 0,2.8 4.6,7.2",
    0x16BD: "0,0 0,10; *0,5",
    0x16BE: "2,0 2,10; 0,6.5 4,3.5",
    0x16BF: "0,0 0,10; 0,5.6 2.4,3.7",
    0x16C0: "2,0 2,10; 0,6.5 4,3.5; *2,5",
    0x16C1: "0,0 0,10",
    0x16C2: "0,0 0,10; *0,5",
    0x16C3: "2.1,10 0,7 2.1,4; 3.4,6 5.5,3 3.4,0",
    0x16C4: "2.3,0 2.3,10; 2.3,7.8 0,5 2.3,2.2 4.6,5 2.3,7.8",
    0x16C5: "2,0 2,10; 0,3.5 4,6.5",
    0x16C6: "2.4,0 2.4,10; 2.4,5.6 0,3.7",
    0x16C7: "4.4,8.2 2.2,10 2.2,0 0,1.8",
    0x16C8: "3.7,9.8 2,7.8 0,10 0,0 2,2.2 3.7,0.2",
    0x16C9: "2.4,0 2.4,10; 0,9.8 2.4,5 4.8,9.8",
    0x16CA: "2.6,10 0,7.3 2.9,4.9 0,2.5 2.6,0",
    0x16CB: "0,10 0,4 3.2,6.6 3.2,0",
    0x16CC: "0,5.6 0,10",
    0x16CD: "0,5.6 0,10; *0,5",
    0x16CE: "2,10 2,5; 0,6.8 2,4.8 4,6.8",
    0x16CF: "2.5,0 2.5,10; 0,7.6 2.5,10 5,7.6",
    0x16D0: "2.4,0 2.4,10 0,7.8",
    0x16D1: "2.4,0 2.4,10 0,7.8; *2.4,4.8",
    0x16D2: "0,0 0,10 3.2,7.5 0.55,5 3.2,2.5 0,0",
    0x16D3: "0,0 0,10; 0,5.1 2.5,6.9; 0,2.4 2.5,4.2",
    0x16D4: "@0.8 0,0 0,10 5,7.5 0.5,5 5,2.5 0,0; *1.75,7.5; *1.75,2.5",
    0x16D5: "0,0 0,10; 3.4,9.8 0.4,5 3.6,0",
    0x16D6: "0,0 0,10 2.3,7.6 4.6,10 4.6,0",
    0x16D7: "0,0 0,10 4.6,5.2; 4.6,0 4.6,10 0,5.2",
    0x16D8: "2.6,0 2.6,10; 0,9.6 2.6,5.4 5.2,9.6",
    0x16D9: "0,0 0,8.6; *0,8.9",
    0x16DA: "0,0 0,10 2.9,7.4",
    0x16DB: "0,0 0,10 2.9,7.4; *0,4.8",
    0x16DC: "2.1,7.7 4.2,5 2.1,2.3 0,5 2.1,7.7",
    0x16DD: "0,10 4.2,3.4 2.1,0 0,3.4 4.2,10",
    0x16DE: "0,0 0,10 4.8,0 4.8,10 0,0",
    0x16DF: "0,0 4.2,6.7 2.1,10 0,6.7 4.2,0",
    0x16E0: "3.4,0 3.4,10; 0,9.8 1.7,7.9 3.4,10 5.1,7.9 6.8,9.8",
    0x16E1: "2.3,0 2.3,10; 0,7.2 4.6,2.8; 0,2.8 4.6,7.2",
    0x16E2: "5.9,9.8 4.4,7.9 2.8,10 2.8,0 1.5,2.1 0,0.2",
    0x16E3: "2.4,0 2.4,10; 0,0.2 2.4,5 4.8,0.2",
    0x16E4: "@0.66 2.8,0 2.8,10; 1,0 5.6,7 4.6,10 0,3 1,0; 1,10 5.6,3 4.6,0 0,7 1,10",
    0x16E5: "@0.86 0,0 0,10 4.5,5 0,0; 5,0 5,10 0.5,5 5,0",
    0x16E6: "2.6,0 2.6,10; 0,0.4 2.6,4.6 5.2,0.4",
    0x16E7: "0,0 0,4.4",
    0x16E8: "2.5,0 2.5,10; 0,7.6 2.5,10 5,7.6; 0,2.4 2.5,0 5,2.4",
    0x16E9: "3,0 3,10 0,7.2 3,4.4",
    0x16EA: "1.4,10 1.4,4 4.6,6.6 4.6,0; 0,8.2 2.8,9.4; 3.2,0.6 6,1.8",
    0x16EB: "*0,5",
    0x16EC: "*0,6.7; *0,3.3",
    0x16ED: "2,2.6 2,7.4; 0,4.3 4,5.7",
    0x16EE: "2.2,0 2.2,10 4.8,7.8; 2.2,5.4 0,3.6",
    0x16EF: "2.6,0 2.6,10; 0,9.8 2.6,6 5.2,9.8; 0,0.2 2.6,4 5.2,0.2",
    0x16F0: "2.8,0 2.8,10; 2.8,8.4 0,5 2.8,1.6 5.6,5 2.8,8.4",
    0x16F1: "0,0 0,10; 0,4.4 1.8,5.6 3.6,0",
    0x16F2: "0,0 0,6.4 3.2,3.8 3.2,10",
    0x16F3: "2.6,0 2.6,9; 2.6,10 0,7.4 2.6,4.8 5.2,7.4 2.6,10",
    0x16F4: "1,10 1,3.4; 0,3.8 4.8,6.2; 3.8,6.8 3.8,0",
    0x16F5: "2.4,10 0,8.2 2.4,6.4 0,4.8 2.4,3.2 0,1.6 1.8,0",
    0x16F6: "0,10 3.8,0; 0.2,3 3.8,6.8",
    0x16F7: "0,0 0,10; 0,7.4 3.3,4.8 3.3,0",
    0x16F8: "2.4,10 2.4,4.6; 0,0 2.4,4.8 4.8,0",
}

LATIN = {
    "A": "0,0 2.6,10 5.2,0; 0.95,2.6 4.0,4.2",
    "B": "0,0 0,10 3.3,7.6 0.55,5.2 3.7,2.6 0,0",
    "C": "3.6,9.6 0,6.7 0,3.3 3.6,0.4",
    "D": "0,0 0,10 4.1,5 0,0",
    "E": "3.3,8.4 0,10 0,0 3.4,1.5; 0,5.8 2.8,4.4",
    "F": "0,0 0,10 3.4,8.4; 0,5.9 2.9,4.5",
    "G": "3.7,9.6 0,6.7 0,3.3 3.7,0 3.7,4.6 1.9,5.6",
    "H": "0,0 0,10; 4.2,0 4.2,10; 0,5.9 4.2,4.1",
    "I": "0,0 0,10",
    "J": "2.6,10 2.6,2.2 1.1,0 -0.6,2",
    "K": "0,0 0,10; 3.7,9.8 0.45,5 3.9,0",
    "L": "0,10 0,0 3.3,1.7",
    "M": "0,0 0,10 2.7,4.4 5.4,10 5.4,0",
    "N": "0,0 0,10 4.3,0 4.3,10",
    "O": "2.7,10 5.4,5 2.7,0 0,5 2.7,10",
    "P": "0,0 0,10 3.6,7 0,4",
    "Q": "2.7,10 5.4,5 2.7,0 0,5 2.7,10; 4,2.4 5.4,-0.6",
    "R": "0,0 0,10 3.6,7.2 0.4,4.6 3.9,0",
    "S": "3.3,8.6 1.5,10 0,7.6 3.4,3 1.7,0 -0.1,1.6",
    "T": "2.7,0 2.7,10; 0,7.8 2.7,10 5.4,7.8",
    "U": "0,10 0,2.6 2.1,0 4.2,2.6 4.2,10",
    "V": "0,10 2.6,0 5.2,10",
    "W": "0,10 1.9,0 3.9,6.4 5.9,0 7.8,10",
    "X": "0,0 4.6,10; 0,10 4.6,0",
    "Y": "2.5,0 2.5,5.2; 0,10 2.5,5 5,10",
    "Z": "0,8.4 3.9,10 0,0 4,1.6",
    "Þ": "0,0 0,10; 0,8 3.5,5 0,2",
    "ẞ": "0,0 0,8 1.7,10 3.3,8 1.3,5.6 3.6,2.6 1.6,0",
    "Æ": "@0.92 0,0 3.6,10 6.8,8.4; 3.6,10 3.6,0 6.9,1.5; 1.05,2.7 3.6,3.9; 3.6,5.9 6.3,4.5",
    "Œ": "@0.92 6,8.4 3,10 0,5 3,0 6.1,1.5; 3,0 3,10; 3,5.8 5.5,4.4",
    "Ø": "2.7,10 5.4,5 2.7,0 0,5 2.7,10; 0.2,-0.4 5.2,10.4",
    "Ð": "0.9,0 0.9,10 5,5 0.9,0; -0.6,4.6 2.4,5.8",
    "Ł": "0.8,10 0.8,0 4.1,1.7; -0.6,4 2.5,6.4",
    "Ŋ": "0,0 0,10 4.3,1.6 4.3,10; 4.3,2 3,-1.4",
}

# Taller and narrower than the letters, so that 0 and O differ.
MARKS = {
    "0": "1.8,10 3.6,7.2 3.6,2.8 1.8,0 0,2.8 0,7.2 1.8,10",
    "1": "0,7.6 1.9,10 1.9,0",
    "2": "0,7.9 1.9,10 3.6,7.4 0,0 3.8,1.6",
    "3": "0,8.8 2,10 3.5,7.6 1.2,5.3 3.7,2.7 1.8,0 -0.1,1.5",
    "4": "2.9,0 2.9,10 0,2.6 4.2,4.2",
    "5": "3.4,9.6 0.4,8.6 0.2,4.6 1.9,6 3.7,3.1 1.8,0 0,1.4",
    "6": "@0.95 3.1,10 0,4.2 0,2.8 2.1,0 4.2,2.9 2.2,5.7 0.3,3.8",
    "7": "0,8.4 3.7,10 1,0",
    "8": "@0.9 2.1,10 3.8,7.7 2.1,5.4 0.4,7.7 2.1,10; 2.1,5.4 4.2,2.7 2.1,0 0,2.7 2.1,5.4",
    "9": "@0.95 1.1,0 4.2,5.8 4.2,7.2 2.1,10 0,7.1 2,4.3 3.9,6.2",
    ".": "*0,0.7",
    ",": "!0.5,1.5 -0.2,-1.9",
    ":": "*0,6.4; *0,1.4",
    ";": "*0.4,6.4; !0.6,2 -0.1,-1.4",
    "!": "0,10 0,3.4; *0,0.7",
    "?": "0,8.2 1.8,10 3.4,7.6 1.5,5 1.5,3.4; *1.5,0.7",
    "'": "!0.4,9.9 0,6.9",
    '"': "!0.4,9.9 0,6.9; !2.2,9.9 1.8,6.9",
    "-": "0,4.5 2.4,5.5",
    "–": "0,4.3 3.6,5.7",
    "—": "0,4.1 5.4,5.9",
    "_": "0,-0.9 4,-0.1",
    "(": "1.7,10.8 0,7.6 0,2.4 1.7,-0.8",
    ")": "0,10.8 1.7,7.6 1.7,2.4 0,-0.8",
    "[": "1.8,9.9 0,10.8 0,-0.8 1.8,0.1",
    "]": "0,9.9 1.8,10.8 1.8,-0.8 0,0.1",
    "{": "2.4,10.6 1,8.6 1,6.4 0,5 1,3.6 1,1.4 2.4,-0.6",
    "}": "0,10.6 1.4,8.6 1.4,6.4 2.4,5 1.4,3.6 1.4,1.4 0,-0.6",
    "/": "0,-0.6 3.4,10.6",
    "\\": "0,10.6 3.4,-0.6",
    "|": "0,-1.2 0,11.2",
    "+": "1.9,2.4 1.9,7.6; 0,4.2 3.8,5.8",
    "=": "0,5.6 3.4,7; 0,3 3.4,4.4",
    "<": "3.2,8.2 0,5 3.2,1.8",
    ">": "0,8.2 3.2,5 0,1.8",
    "~": "0,4 1.4,5.8 2.8,4.2 4.2,6",
    "^": "0,7.4 1.6,10 3.2,7.4",
    "`": "!0,10.4 1.4,7.8",
    "*": "@0.62 1.7,9.9 1.7,5.7; 0,8.9 3.4,6.7; 0,6.7 3.4,8.9",
    "#": "@0.78 0.9,1 1.9,9; 3.1,1 4.1,9; 0,3 4.6,4.2; 0.4,5.8 5,7",
    "%": "@0.8 0.6,0 4.8,10; 1.1,9.8 2.2,8 1.1,6.2 0,8 1.1,9.8; 4.3,3.8 5.4,2 4.3,0.2 3.2,2 4.3,3.8",
    "&": "@0.92 5,0 0.8,7.8 2.2,10 3.6,7.8 0,2.8 1.9,0 4.8,3.8",
    "$": "@0.8 3.3,8.3 1.6,9.4 0,7.4 3.4,3.2 1.7,0.6 -0.1,1.9; 1.6,-0.9 1.6,10.9",
    "@": "@0.62 4.2,3.4 2.7,2.6 1.9,5 3.3,7 4.4,6.4 4.4,2.8 5.8,4 5.8,7 3.4,9.8 0,6.4 0,3.4 2.6,0 5,1",
    "£": "3.8,8.6 2.3,10 1.1,7.6 1.1,2 0,0 4,1.6; 0,4.4 2.9,5.6",
    "€": "4.2,9.6 0.9,6.7 0.9,3.3 4.2,0.4; -0.3,5.2 3,6.4; -0.3,3.2 3,4.4",
    "§": "@0.75 3,8.8 1.5,10 0.1,8.2 3.2,4.9 1.6,3.1; 1.7,6.9 0.1,5.1 3.2,1.8 1.7,0 0.3,1.2",
    "°": "@0.75 1.2,10.2 2.4,8.5 1.2,6.8 0,8.5 1.2,10.2",
    "·": "*0,5",
    "•": "*0,5",
    "…": "*0,0.7; *2.4,0.7; *4.8,0.7",
    "«": "1.8,7.6 0,5 1.8,2.4; 4,7.6 2.2,5 4,2.4",
    "»": "0,7.6 1.8,5 0,2.4; 2.2,7.6 4,5 2.2,2.4",
    "†": "1.7,0 1.7,10; 0,6.4 3.4,7.8",
    "‡": "1.7,0 1.7,10; 0,6.6 3.4,8; 0,2 3.4,3.4",
    "×": "0,3 2.8,7; 0,7 2.8,3",
    "¡": "0,0 0,6.6; *0,9.3",
    "¿": "3.4,1.8 1.6,0 0,2.4 1.9,5 1.9,6.6; *1.9,9.3",
}
SAME = {"‘": "'", "’": "'", "“": '"', "”": '"', "‚": ",", "´": "'", "−": "-", "¦": "|", "ʼ": "'", "№": None}

# Numerals of the old wooden calendars: every stroke is one, the bow is five.
def stave(n):
    cuts = ["0,0 0,10"]
    if n == 0:
        cuts.append("0,10 1.6,8.2 0,6.4 -1.6,8.2 0,10")
        return "; ".join(cuts)
    y = 9.6
    if n >= 5:
        cuts.append("0,10 2.9,8.1 0,6.2")
        y = 5.4
    return "; ".join(cuts + [f"0,{y - i * 1.45:.2f} 2.4,{y - 1.5 - i * 1.45:.2f}" for i in range(n % 5)])

# Accents, around the middle of a letter 10 high; "low" ones hang below.
ACCENTS = {
    "acute": "!0.9,13.5 -0.7,11", "grave": "!-0.9,13.5 0.7,11", "circumflex": "-1.4,11.3 0,13.1 1.4,11.3", "caron": "-1.4,13.2 0,11.4 1.4,13.2",
    "dieresis": "*-1.25,12.1; *1.25,12.1", "dot": "*0,12.1", "tilde": "-1.9,11.5 -0.6,12.9 0.6,11.7 1.9,13.1", "ring": "0,14.5 1.1,13.1 0,11.7 -1.1,13.1 0,14.5",
    "macron": "-1.5,11.8 1.5,12.8", "breve": "-1.5,13 0,11.6 1.5,13", "double": "!-0.4,13.5 -1.5,11; !1.7,13.5 0.6,11",
    "cedilla": "0.2,-0.6 1,-1.9 -0.5,-3", "ogonek": "1.4,-0.3 0.4,-1.9 1.8,-2.8", "comma": "!0.3,-1 -0.4,-3.4",
}
ACCENTED = {
    "acute": "AÁ CĆ EÉ IÍ LĹ NŃ OÓ RŔ SŚ UÚ YÝ ZŹ ÆǼ ØǾ GǴ KḰ MḾ PṔ WẂ", "grave": "AÀ EÈ IÌ OÒ UÙ NǸ WẀ YỲ",
    "circumflex": "AÂ CĈ EÊ GĜ HĤ IÎ JĴ OÔ SŜ UÛ WŴ YŶ", "caron": "CČ DĎ EĚ LĽ NŇ RŘ SŠ TŤ ZŽ AǍ IǏ OǑ UǓ GǦ KǨ",
    "dieresis": "AÄ EË IÏ OÖ UÜ YŸ WẄ", "dot": "CĊ EĖ GĠ Iİ ZŻ BḂ DḊ FḞ MṀ PṖ SṠ TṪ", "tilde": "AÃ IĨ NÑ OÕ UŨ EẼ YỸ", "ring": "AÅ UŮ",
    "macron": "AĀ EĒ IĪ OŌ UŪ YȲ ÆǢ", "breve": "AĂ EĔ GĞ IĬ OŎ UŬ", "double": "OŐ UŰ",
    "cedilla": "CÇ SŞ TŢ", "ogonek": "AĄ EĘ IĮ UŲ OǪ", "comma": "GĢ KĶ LĻ NŅ RŖ SȘ TȚ",
}

def ogham():
    """Strokes along a stem line that runs through the middle, as on the edge of a stone."""
    out = {0x1680: (3.6, "")}
    step, room = 1.68, 1.15
    for family, (a, b) in enumerate([((0, 5), (0, 0)), ((0, 5), (0, 10)), ((-0.9, 0), (0.9, 10))]):
        for n in range(1, 6):
            pad = room + (0.7 if family == 2 else 0)
            cuts = [f"{pad + i * step + a[0]},{a[1]} {pad + i * step + b[0]},{b[1]}" for i in range(n)]
            out[0x1681 + family * 5 + n - 1] = (2 * pad + (n - 1) * step, "; ".join(cuts))
    for n in range(1, 6):
        out[0x1690 + n - 1] = (2 * room + (n - 1) * 1.95, "; ".join(f"*{room + i * 1.95},5" for i in range(n)))
    out |= {
        0x1695: (4.8, "1,0.4 3.8,9.6; 1,9.6 3.8,0.4"),
        0x1696: (5.2, "2.6,9.8 4.3,5 2.6,0.2 0.9,5 2.6,9.8"),
        0x1697: (5, "1.2,5 1.2,0.4 3.7,1 3.7,3.4 2.3,3"),
        0x1698: (6, "@0.7 0.9,0.4 3.3,4.8; 2.7,0.4 5.1,4.8; 0.9,4.8 3.3,0.4; 2.7,4.8 5.1,0.4"),
        0x1699: (6, "@0.55 1.2,5 1.2,10; 2.4,5 2.4,10; 3.6,5 3.6,10; 4.8,5 4.8,10; 0.5,6.4 5.5,6.8; 0.5,7.8 5.5,8.2; 0.5,9.1 5.5,9.5"),
        0x169A: (4.8, "0.7,2.6 4.1,3.2"),
        0x169B: (3.4, "0.4,9.4 2.4,5 0.4,0.6"),
        0x169C: (3.4, "3,9.4 1,5 3,0.6"),
    }
    # Tally marks for numbers, a knot for any other sign.
    out[ord("·")] = (3.4, "1.7,6.5 2.9,5 1.7,3.5 0.5,5 1.7,6.5")
    out[ord("0")] = (4.6, "2.3,8 3.9,5 2.3,2 0.7,5 2.3,8")
    for n in range(1, 10):
        five, rest = divmod(n, 5)
        cuts, x = [], 1.1
        if five:
            cuts += [f"{x + i * 1.6},2 {x + i * 1.6},8" for i in range(4)] + [f"{x - 0.7},2.6 {x + 5.5},7.4"]
            x += 4 * 1.6 + (0.9 if rest else 0)
        cuts += [f"{x + i * 1.6},2 {x + i * 1.6},8" for i in range(rest)]
        out[ord(str(n))] = (x + rest * 1.6 - (0.25 if rest or not five else 0.25), "; ".join(cuts))
    return out

# ---- Cutting ----

class Cut:
    """How the chisel works: widths in font units."""
    def __init__(self, width, flare, waist, slant, tip, dot=0.8, rough=0):
        self.width, self.flare, self.waist, self.slant, self.tip = width, flare, waist, math.radians(slant), tip
        self.dot, self.rough = dot, rough

    def wide(self, k):
        c = Cut(self.width * k, self.flare, self.waist, 0, self.tip, self.dot, self.rough)
        c.slant = self.slant
        return c

def parse(s):
    """Lines, blows, dots and the thickness of a sign; crowded ones begin with "@0.8", say."""
    lines, blows, dots, thick = [], [], [], 1
    if s[:1] == "@":
        first, s = s.split(None, 1)
        thick = float(first[1:])
    for part in filter(None, (p.strip() for p in s.split(";"))):
        if part[0] == "*":
            dots.append(tuple(float(v) * K for v in part[1:].split(",")))
        else:
            pts = [tuple(float(v) * K for v in p.split(",")) for p in part.strip("!").split()]
            (blows if part[0] == "!" else lines).append(pts)
    return lines, blows, dots, thick

def sub(a, b): return (a[0] - b[0], a[1] - b[1])
def add(a, b, k=1): return (a[0] + b[0] * k, a[1] + b[1] * k)
def dot(a, b): return a[0] * b[0] + a[1] * b[1]
def cross(a, b): return a[0] * b[1] - a[1] * b[0]
def unit(a):
    n = math.hypot(*a) or 1
    return (a[0] / n, a[1] / n)
def left(d): return (-d[1], d[0])

def near(p, a, b):
    """Distance from a point to a segment."""
    d = sub(b, a)
    t = max(0, min(1, dot(sub(p, a), d) / (dot(d, d) or 1)))
    return math.dist(p, add(a, d, t))

def polygon(path, pts):
    if sum(cross(a, b) for a, b in zip(pts, pts[1:] + pts[:1])) < 0:
        pts = pts[::-1]
    path.moveTo(pts[0])
    for p in pts[1:]:
        path.lineTo(p)
    path.closePath()

# How far a sharp corner may stick out, in half widths.
MITER = 5.4

def pull(line, w, low, high):
    """Moves corners inwards so that their pointed outsides, not their middles, reach the edge."""
    closed = line[0] == line[-1]
    n = len(line) - 1 if closed else len(line)
    out = list(line)
    for _ in range(40):
        for i in range(0 if closed else 1, n if closed else n - 1):
            edge = line[i][1]
            if edge not in (low, high):
                continue
            sign = 1 if edge == high else -1
            p = out[i]
            a, b = unit(sub(out[(i - 1) % n], p)), unit(sub(out[(i + 1) % n], p))
            half = math.acos(max(-1, min(1, dot(a, b)))) / 2
            away = unit((-(a[0] + b[0]), -(a[1] + b[1])))
            if half > 1.45 or away[1] * sign < 0.15:
                continue
            reach = w / 2 * min(1 / math.sin(half), MITER)
            y = edge - sign * max(0, reach * abs(away[1]) - 0.16 * w)
            out[i] = (p[0], p[1] + (y - p[1]) * 0.5)
        if closed:
            out[n] = out[0]
    return out

def outline(pts):
    path = pathops.Path()
    pen = path.getPen(glyphSet=None)
    polygon(pen, pts)
    return path

def short(end, before, by):
    return add(end, unit(sub(before, end)), min(by, 0.3 * math.dist(end, before)))

def towards(n, target, most):
    """The direction `n` turned towards `target`, by a limited angle."""
    if dot(n, target) < 0:
        target = (-target[0], -target[1])
    turn = math.atan2(cross(n, target), dot(n, target))
    turn = max(-most, min(most, turn))
    return (n[0] * math.cos(turn) - n[1] * math.sin(turn), n[0] * math.sin(turn) + n[1] * math.cos(turn))

def carve(s, cut, on=()):
    """The outline of a sign: every line widened, with flared and slanted ends. `on` are lines
    that others begin at but that are drawn elsewhere."""
    lines, blows, dots, thick = parse(s)
    w = cut.width * thick
    drawn, lines = lines, [pull(l, w, 0, CAP) for l in lines]
    # A stem that ends in a corner of another line goes in under that corner.
    corners = {a: b for l, m in zip(drawn, lines) for a, b in list(zip(l, m))[0 if l[0] == l[-1] else 1 : -1]}
    buried = [(l[0] in corners, l[-1] in corners) for l in drawn]
    for l, m, ends in zip(drawn, lines, buried):
        for i in (0, -1):
            if ends[i]:
                m[i] = corners[l[i]]
    pieces = []
    for l, ends in zip(lines, buried):
        closed = l[0] == l[-1] and len(l) > 2
        straight = len(l) == 2
        thin = 0.5 * w * (cut.waist if straight else 1)
        stroke = pathops.Path()
        pen = stroke.getPen(glyphSet=None)
        # Open ends stop short: the wedge set on them has the shape that shows.
        path = l[:-1] if closed else [l[0] if ends[0] else short(l[0], l[1], w * 0.6), *l[1:-1], l[-1] if ends[1] else short(l[-1], l[-2], w * 0.6)]
        pen.moveTo(path[0])
        for p in path[1:]:
            pen.lineTo(p)
        pen.closePath() if closed else pen.endPath()
        stroke.stroke(2 * thin, pathops.LineCap.BUTT_CAP, pathops.LineJoin.MITER_JOIN, MITER)
        pieces.append(stroke)
        if closed:
            continue
        for end, before, hidden in ((l[0], l[1], ends[0]), (l[-1], l[-2], ends[1])):
            if hidden:
                continue
            d = unit(sub(end, before))
            length = math.dist(end, before)
            others = [(a, b) for m in lines for a, b in zip(m, m[1:]) if (a, b) not in ((end, before), (before, end))] + list(on)
            joined = any(near(end, a, b) < w * 0.45 for a, b in others)
            half = 0.5 * w * (1.0 if joined else cut.flare)
            n = left(d)
            back = min(length * 0.5, 3.6 * w)
            slant = (math.cos(cut.slant), math.sin(cut.slant))
            # Cut level where it runs into the line above or below the letters.
            edge = CAP if d[1] > 0 else 0
            level = abs(d[1]) > 0.8 or (abs(d[1]) > 0.55 and abs(end[1] - edge) < 0.7 * K)
            slant = slant if level else (math.copysign(slant[1], d[0] * d[1]), slant[0])
            across = n if joined else towards(n, slant, math.radians(24))
            k = dot(across, n)
            one, two = add(end, across, half / k), add(end, across, -half / k)
            start, mid = add(end, d, -back), add(end, d, -back * 0.35)
            wedge = pathops.Path()
            pen = wedge.getPen(glyphSet=None)
            pen.moveTo(add(start, n, thin))
            pen.qCurveTo(add(mid, n, thin * 1.04), one)
            if not joined and cut.tip:
                pen.lineTo(add(end, d, cut.tip * w))
            pen.lineTo(two)
            pen.qCurveTo(add(mid, n, -thin * 1.04), add(start, n, -thin))
            pen.closePath()
            pieces.append(wedge)
    r = w * cut.dot
    for a, b in blows:
        d = unit(sub(b, a))
        across = towards(left(d), (math.cos(cut.slant), math.sin(cut.slant)), math.radians(35))
        pieces.append(outline([add(a, across, w * 0.66), add(a, across, -w * 0.66), add(b, d, w * 0.2)]))
    for x, y in dots:
        pieces.append(outline([(x, y + r * 1.2), (x + r, y), (x, y - r * 1.2), (x - r, y)]))
    return union(pieces)

def union(paths):
    out = paths[0]
    for p in paths[1:] or [pathops.Path()]:
        out = pathops.op(out, p, pathops.PathOp.UNION, fix_winding=True, keep_starting_points=False)
    return out

def moved(path, dx=0, dy=0, k=1):
    return path.transform(k, 0, 0, k, dx, dy)

def edges(path):
    """The outline as straight edges, for measuring."""
    out = []
    for contour in path.contours:
        first = last = None
        for verb, pts in contour.segments:
            if verb == "moveTo":
                first = last = pts[0]
            elif verb == "lineTo":
                out.append((last, pts[0])); last = pts[0]
            elif verb == "qCurveTo":
                ctrl = list(pts)
                while len(ctrl) >= 2:
                    c = ctrl.pop(0)
                    e = ctrl.pop(0) if len(ctrl) == 1 else ((c[0] + ctrl[0][0]) / 2, (c[1] + ctrl[0][1]) / 2)
                    m = (0.25 * last[0] + 0.5 * c[0] + 0.25 * e[0], 0.25 * last[1] + 0.5 * c[1] + 0.25 * e[1])
                    out += [(last, m), (m, e)]; last = e
                    if not ctrl: break
            elif verb == "closePath" and last != first:
                out.append((last, first)); last = first
    return out

HEIGHTS = [CAP * (i + 0.5) / 14 for i in range(14)]

def sides(path):
    """Left and right edge at each of the heights."""
    es, out = edges(path), []
    for y in HEIGHTS:
        xs = [a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) for a, b in es if (a[1] <= y) != (b[1] <= y)]
        out.append((min(xs), max(xs)) if xs else None)
    return out

# ---- The font ----

SMALL = 0.8
SPACE = 330

def roughen(path, amount, seed):
    """Breaks the clean edges into facets, as a chisel does in stone."""
    rng = random.Random(seed)
    out = pathops.Path()
    pen = out.getPen(glyphSet=None)
    pts, loops = [], []
    for a, b in edges(path) + [(None, None)]:
        if pts and (a is None or a != pts[-1]):
            loops.append(pts[:-1] if pts[0] == pts[-1] else pts)
            pts = []
        if a is not None:
            pts = pts or [a]
            pts.append(b)
    for loop in loops:
        new = []
        for a, b in zip(loop, loop[1:] + loop[:1]):
            length = math.dist(a, b)
            if length < 1:
                continue
            d = unit(sub(b, a))
            n = left(d)
            j = amount * 0.5
            new.append(add(add(a, d, rng.uniform(0, j) if length > 40 else 0), n, rng.uniform(-j, j)))
            at = rng.uniform(35, 90)
            while at < length - 30:
                new.append(add(add(a, d, at), n, rng.uniform(-amount, amount) * 0.62))
                at += rng.uniform(35, 105)
        if len(new) > 2:
            pen.moveTo(new[0])
            for p in new[1:]:
                pen.lineTo(p)
            pen.closePath()
    out.simplify(fix_winding=True, keep_starting_points=False)
    return out

DEEP = 120

def spaced(path, air):
    """Sets a sign down so that it has as much air beside it as every other, with its width."""
    rows = [r for r in sides(path) if r]
    x0, _, x1, _ = path.bounds
    if len(rows) < 5:
        return moved(path, air - x0), x1 - x0 + 2 * air
    l = sum(min(a - x0, DEEP) for a, _ in rows) / len(rows)
    r = sum(min(x1 - b, DEEP) for _, b in rows) / len(rows)
    a, b = max(air - l * 0.62, 12), max(air - r * 0.62, 12)
    return moved(path, a - x0), x1 - x0 + a + b

def signs(cut):
    """Outline and width of every character, and the numerals as strokes."""
    air = 62
    out = {}
    def put(c, path, air=air):
        out[c] = spaced(path, air)
    small = cut.wide(0.93 / SMALL)
    letters = {}
    for c, s in LATIN.items():
        letters[c] = [carve(s, cut), moved(carve(s, small), k=SMALL)]
    for kind, words in ACCENTED.items():
        s = ACCENTS[kind]
        for base, c in words.split():
            low = kind in ("cedilla", "ogonek", "comma")
            both = []
            for size, body in enumerate(letters[base]):
                k = 0.86 if size else 1
                mark = moved(carve(s, cut.wide(0.8)), k=k, dy=0 if low else CAP * (SMALL - k) if size else 0)
                x0, _, x1, _ = body.bounds
                x = (x0 + x1) / 2
                if base in "LTDK" and low is False and kind == "caron":
                    x = x1
                if base in "AE" and kind == "ogonek":
                    x = x1 - 60
                # They do not touch, so there is nothing to merge.
                whole = pathops.Path(body)
                whole.addPath(moved(mark, dx=x))
                both.append(whole)
            letters[c] = both
    for c, (big, little) in letters.items():
        put(c, big)
        if c != "İ":
            put(c.lower(), little)
    put("ı", letters["I"][1])
    for c, s in MARKS.items():
        put(c, carve(s, cut), 70 if c in ".,:;!'\"" else air)
    for c, like in SAME.items():
        if like:
            out[c] = out[like]
    for u, s in RUNES.items():
        put(chr(u), carve(s, cut), 80 if 0x16EB <= u <= 0x16ED else air)
    staves = {}
    for n in range(10):
        staves[str(n)] = spaced(carve(stave(n), cut), air)
    blank = pathops.Path()
    out[" "] = out["\u00a0"] = (blank, SPACE)
    return out, staves

def branches(cut):
    """Ogham, whose stem line runs on from letter to letter."""
    thin = cut.width * 0.36
    out = {}
    for u, (wide, s) in ogham().items():
        wide *= K
        a, b = -8, wide + 8
        if u == 0x169B: a = 2.4 * K - 20
        if u == 0x169C: b = 1.0 * K + 20
        line = outline([(a, 5 * K - thin / 2), (b, 5 * K - thin / 2), (b, 5 * K + thin / 2), (a, 5 * K + thin / 2)])
        strokes = Cut(cut.width * 0.74, cut.flare, cut.waist, math.degrees(cut.slant), cut.tip, 0.98, cut.rough)
        out[u] = (union([line, carve(s, strokes, [((-K, 5 * K), (wide + K, 5 * K))])]) if s else line, wide)
    return out

def build(name, file, cut):
    latin, staves = signs(cut)
    og = branches(cut)
    glyphs, widths, cmap = {".notdef": pathops.Path()}, {".notdef": 500}, {}
    def put(g, path, wide, seed):
        glyphs[g] = roughen(path, cut.rough, seed) if cut.rough else path
        widths[g] = round(wide)
    for c, (path, wide) in latin.items():
        g = f"u{ord(c):04X}"
        put(g, path, wide, ord(c)); cmap[ord(c)] = g
    for c, (path, wide) in staves.items():
        put(f"stave{c}", path, wide, 5000 + ord(c))
    for u, (path, wide) in og.items():
        # The knot and the numbers belong to other characters in the rest of the font.
        g = f"u{u:04X}" if u > 0x1000 else f"ogham{u:04X}"
        put(g, path, wide, 6000 + u)
        if u > 0x1000: cmap[u] = g
    # Pairs with a hole between them move together.
    tall = [c for c in latin if c.isalpha()]
    profile = {c: (sides(latin[c][0]), latin[c][1]) for c in tall}
    def pairs(some):
        for a in some:
            for b in some:
                (sa, wa), (sb, _) = profile[a], profile[b]
                both = [(wa - l[1], r[0]) for l, r in zip(sa, sb) if l and r]
                if len(both) < 9: continue
                gap = sum(min(x + y, 230) for x, y in both) / len(both)
                least = min(x + y for x, y in both)
                k = -min(gap - 150, least - 78)
                if k < -16: yield a, b, max(round(k), -170)
    plain = [c for c in tall if c in "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyzÆæØøÞþÐð"]
    runes = [chr(u) for u in RUNES if chr(u) in profile]
    kern = [f"pos u{ord(a):04X} u{ord(b):04X} {k};" for group in (plain, runes) for a, b, k in pairs(group)]
    order = list(glyphs)
    fb = FontBuilder(1000, isTTF=True)
    fb.setupGlyphOrder(order)
    fb.setupCharacterMap(cmap)
    tt = {}
    for g, path in glyphs.items():
        pen = TTGlyphPen(None)
        path.draw(pen)
        tt[g] = pen.glyph()
        # Whole numbers, and glyphs whose left side is where the outline begins.
    fb.setupGlyf(tt)
    fb.setupHorizontalMetrics({g: (widths[g], getattr(tt[g], "xMin", 0) or 0) for g in order})
    fb.setupHorizontalHeader(ascent=1000, descent=-250)
    fb.setupNameTable({"familyName": name, "styleName": "Regular", "copyright": "Made for Tabard", "licenseDescription": "MIT"})
    fb.setupOS2(sTypoAscender=1000, sTypoDescender=-250, usWinAscent=1000, usWinDescent=250)
    fb.setupPost(keepGlyphNames=False)
    fea = "languagesystem DFLT dftl; languagesystem latn dflt; languagesystem runr dflt; languagesystem ogam dflt;".replace("dftl", "dflt")
    fea += " feature kern { " + " ".join(kern) + " } kern;"
    fea += " feature ss01 { " + " ".join(f"sub u{ord(c):04X} by stave{c};" for c in staves) + " } ss01;"
    fea += " feature ss02 { " + " ".join(f"sub u{u:04X} by ogham{u:04X};" for u in og if u < 0x1000) + " } ss02;"
    addOpenTypeFeaturesFromString(fb.font, fea)
    buf = io.BytesIO()
    fb.font.save(buf)
    z = zlib.compressobj(9, zlib.DEFLATED, -15)
    packed = z.compress(buf.getvalue()) + z.flush()
    (OUT / f"{file}.ttf.z").write_bytes(packed)
    print(f"{file:16}{len(cmap):5} chars {len(kern):6} pairs {len(buf.getvalue()):8} {len(packed):8}")
    return buf.getvalue()

def complete_ogham():
    """Gives the plain Ogham font the numbers and the knot, in its own straight strokes."""
    file = OUT / "ogham.ttf.z"
    font = TTFont(io.BytesIO(zlib.decompress(file.read_bytes(), -15)))
    glyf, cmap = font["glyf"], font.getBestCmap()
    line, long = glyf[cmap[0x1680]], glyf[cmap[0x168B]]
    middle, k = (line.yMin + line.yMax) / 2, (long.yMax - long.yMin) / CAP
    order = font.getGlyphOrder()
    for u, (wide, s) in ogham().items():
        if u > 0x1000:
            continue
        cut = Cut(0.078 * CAP, 1, 1, 0, 0)
        path = moved(carve(s, cut, [((-K, 5 * K), (wide * K + K, 5 * K))]), dy=middle - CAP / 2 * k, k=k)
        w = round(wide * K * k)
        whole = union([path, outline([(-5, line.yMin), (w + 5, line.yMin), (w + 5, line.yMax), (-5, line.yMax)])])
        pen = TTGlyphPen(None)
        whole.draw(pen)
        name = f"extra{u:04X}"
        if name not in order:
            order.append(name)
        glyf[name] = pen.glyph()
        font["hmtx"][name] = (w, getattr(glyf[name], "xMin", 0))
        for t in font["cmap"].tables:
            t.cmap[u] = name
    font.setGlyphOrder(order)
    buf = io.BytesIO()
    font.save(buf)
    z = zlib.compressobj(9, zlib.DEFLATED, -15)
    file.write_bytes(z.compress(buf.getvalue()) + z.flush())
    return buf.getvalue()

CUTS = {
    "carved": ("Tabard Carved", Cut(width=92, flare=1.32, waist=0.86, slant=16, tip=0, dot=0.9)),
    "carved_rough": ("Tabard Carved Rough", Cut(width=100, flare=1.2, waist=0.94, slant=12, tip=0, rough=15)),
}

if __name__ == "__main__":
    for file, (name, cut) in CUTS.items():
        data = build(name, file, cut)
        if len(sys.argv) > 1:
            (File(sys.argv[1]) / f"{file}.ttf").write_bytes(data)
    data = complete_ogham()
    if len(sys.argv) > 1:
        (File(sys.argv[1]) / "ogham.ttf").write_bytes(data)
