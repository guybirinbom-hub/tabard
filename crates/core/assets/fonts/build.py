#!/usr/bin/env python3
"""Rebuilds the embedded fonts and docs/FONTS.md from the Google Fonts repository.

    pip install fonttools skia-pathops
    python3 -I crates/core/assets/fonts/build.py <download-cache-dir> [id ...]

Each family is pinned to one weight, cut down to the characters Tabard needs, stripped of hinting
and stored as raw deflate. The matching table in Rust is in crates/core/src/text/fonts.rs.
"""
import io, re, sys, urllib.parse, urllib.request, zlib
from pathlib import Path
from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.ttLib.removeOverlaps import removeOverlaps
from fontTools.varLib import instancer

BASE = "https://raw.githubusercontent.com/google/fonts/main/"
HERE = Path(__file__).resolve().parent

def span(text):
    out = set()
    for part in text.split():
        a, _, b = part.partition("-")
        out.update(range(int(a, 16), int(b or a, 16) + 1))
    return out

LATIN = span("20-7E A0-17F 18F 192 1A0-1A1 1AF-1B0 1CD-1DC 1E6-1E7 1EA-1EB 1FA-1FF 218-21D 237 259 "
             "2BB-2BC 2C6-2DD 300-304 306-30C 312 323 326-328 1E02-1E03 1E0A-1E0B 1E1E-1E1F 1E40-1E41 "
             "1E56-1E57 1E60-1E61 1E6A-1E6B 1E80-1E85 1E9E 1EF2-1EF3 2010-2027 2030 2032-2033 2039-203A "
             "2044 204A 2070-2079 2080-2089 20AC 2116 2122 2212 2736 2720")
VIET = span("1EA0-1EF9 309 31B")
CYRILLIC = span("400-45F 462-463 46A-46B 472-475 490-493 49A-49B 4A2-4A3 4AE-4B3 4BA-4BB 4D8-4D9 4E8-4E9")
SLAVONIC = span("400-52F 1C80-1C88 2DE0-2DFF A640-A69F 483-487")
GREEK = span("370-3FF")
POLYTONIC = span("1F00-1FFF")
HEBREW = span("591-5F4 FB1D-FB4F 20AA")
ARABIC = span("600-61F 620-65F 660-671 679-67E 686 688 691 698 6A9 6AF 6BA 6BE 6C0-6C3 6CC 6D2-6D5 "
              "6F0-6F9 200C-200F")
SYMBOLS = span("2605 2606 2609 260A 260B 263C 263D 263E 263F-2647 2625-262F 2654-265F 2660-2667 2668 2669-266F "
               "2690-2697 2698 2699 269B 269C 26AD-26AF 26CA 26E4-26E8 26E9 26F0 26F5 2600-2604 2607 2608 2693 "
               "2694 2719-274B 2756 2766 2767 2619 2720 2721 2736 271D-271F 2716 2714 2708 2709 "
               "25A0-25A1 25AA-25AB 25B2-25B3 25BC-25BD 25C6-25CB 25CF 25E6 25EF 2190-2199 2B1B 2B50-2B52 1F540-1F547 "
               "1F700-1F70F 16A0")

F = {}
def font(id, folder, file, chars=LATIN, axes=None, root="ofl"):
    F[id] = dict(folder=f"{root}/{folder}", file=file, chars=chars, axes=axes)

W = lambda w, **k: {"wght": w, **k}
font("cinzel", "cinzel", "Cinzel[wght].ttf", axes=W(600))
font("cinzel_black", "cinzel", "Cinzel[wght].ttf", axes=W(900))
font("cinzel_decorative", "cinzeldecorative", "CinzelDecorative-Bold.ttf")
font("forum", "forum", "Forum-Regular.ttf", LATIN | CYRILLIC)
font("marcellus", "marcellus", "Marcellus-Regular.ttf")
font("cormorant_sc", "cormorantsc", "CormorantSC-Bold.ttf", LATIN | CYRILLIC)
font("limelight", "limelight", "Limelight-Regular.ttf")
font("medieval_sharp", "medievalsharp", "MedievalSharp.ttf")
font("almendra", "almendra", "Almendra-Bold.ttf")
font("metamorphous", "metamorphous", "Metamorphous-Regular.ttf")
font("uncial_antiqua", "uncialantiqua", "UncialAntiqua-Regular.ttf")
font("im_fell", "imfellenglish", "IMFeENrm28P.ttf")
font("fondamento", "fondamento", "Fondamento-Regular.ttf")
font("eagle_lake", "eaglelake", "EagleLake-Regular.ttf")
font("unifraktur_cook", "unifrakturcook", "UnifrakturCook-Bold.ttf")
font("unifraktur_maguntia", "unifrakturmaguntia", "UnifrakturMaguntia-Book.ttf")
font("manufacturing_consent", "manufacturingconsent", "ManufacturingConsent-Regular.ttf")
font("pirata_one", "pirataone", "PirataOne-Regular.ttf")
font("grenze_gotisch", "grenzegotisch", "GrenzeGotisch[wght].ttf", axes=W(600))
font("new_rocker", "newrocker", "NewRocker-Regular.ttf")
font("germania_one", "germaniaone", "GermaniaOne-Regular.ttf")
font("jacquard_24", "jacquard24", "Jacquard24-Regular.ttf")
font("eb_garamond", "ebgaramond", "EBGaramond[wght].ttf", LATIN | VIET | CYRILLIC | GREEK | POLYTONIC, W(500))
font("playfair", "playfairdisplay", "PlayfairDisplay[wght].ttf", LATIN | CYRILLIC, W(700))
font("old_standard", "oldstandardtt", "OldStandard-Bold.ttf", LATIN | CYRILLIC | GREEK)
font("plain", "notosans", "NotoSans[wdth,wght].ttf", LATIN | VIET | CYRILLIC | GREEK, W(500, wdth=100))
font("jost", "jost", "Jost[wght].ttf", LATIN | CYRILLIC, W(600))
font("oswald", "oswald", "Oswald[wght].ttf", LATIN | CYRILLIC, W(600))
font("bebas_neue", "bebasneue", "BebasNeue-Regular.ttf")
font("anton", "anton", "Anton-Regular.ttf")
font("graduate", "graduate", "Graduate-Regular.ttf")
font("alfa_slab", "alfaslabone", "AlfaSlabOne-Regular.ttf")
font("rye", "rye", "Rye-Regular.ttf")
font("special_elite", "specialelite", "SpecialElite-Regular.ttf", root="apache")
font("black_ops", "blackopsone", "BlackOpsOne-Regular.ttf")
font("stardos_stencil", "stardosstencil", "StardosStencil-Bold.ttf")
font("saira_stencil", "sairastencilone", "SairaStencilOne-Regular.ttf")
font("orbitron", "orbitron", "Orbitron[wght].ttf", axes=W(700))
font("audiowide", "audiowide", "Audiowide-Regular.ttf")
font("michroma", "michroma", "Michroma-Regular.ttf")
font("great_vibes", "greatvibes", "GreatVibes-Regular.ttf")
font("pinyon_script", "pinyonscript", "PinyonScript-Regular.ttf")
font("petit_formal", "petitformalscript", "PetitFormalScript-Regular.ttf")
font("lobster", "lobster", "Lobster-Regular.ttf", LATIN | CYRILLIC)
font("ruslan", "ruslandisplay", "RuslanDisplay-Regular.ttf", LATIN | CYRILLIC)
font("ponomar", "ponomar", "Ponomar-Regular.ttf", LATIN | SLAVONIC)
font("yeseva", "yesevaone", "YesevaOne-Regular.ttf", LATIN | CYRILLIC)
font("gfs_didot", "gfsdidot", "GFSDidot-Regular.ttf", LATIN | GREEK | POLYTONIC)
font("frank_ruhl", "frankruhllibre", "FrankRuhlLibre[wght].ttf", LATIN | HEBREW, W(600))
font("suez_one", "suezone", "SuezOne-Regular.ttf", LATIN | HEBREW)
font("amiri", "amiri", "Amiri-Bold.ttf", LATIN | ARABIC)
font("reem_kufi", "reemkufi", "ReemKufi[wght].ttf", LATIN | ARABIC, W(600))
font("aref_ruqaa", "arefruqaa", "ArefRuqaa-Bold.ttf", LATIN | ARABIC)
# Letters typed in this one become runes, so of the Latin part only signs and numbers are needed.
font("runic", "notosansrunic", "NotoSansRunic-Regular.ttf", span("20-40 5B-60 7B-7E 16A0-16F8"))
# Afterwards run tools/carve_font.py, which adds numbers to this one.
font("ogham", "notosansogham", "NotoSansOgham-Regular.ttf", span("20 1680-169C"))
font("georgian", "notoserifgeorgian", "NotoSerifGeorgian[wdth,wght].ttf", span("20 10A0-10FF 1C90-1CBF"), W(600, wdth=100))
font("armenian", "notoserifarmenian", "NotoSerifArmenian[wdth,wght].ttf", span("20 531-58F"), W(600, wdth=100))
font("devanagari", "notoserifdevanagari", "NotoSerifDevanagari[wdth,wght].ttf", span("20 900-97F 200C 200D 25CC"), W(600, wdth=100))
font("thai", "notoserifthai", "NotoSerifThai[wdth,wght].ttf", span("20 E01-E5B 25CC"), W(600, wdth=100))
font("ethiopic", "notoserifethiopic", "NotoSerifEthiopic[wdth,wght].ttf", span("20 1200-139F"), W(600, wdth=100))
font("symbols", "notosanssymbols", "NotoSansSymbols[wght].ttf", SYMBOLS | {0x20}, W(500))
font("symbols_2", "notosanssymbols2", "NotoSansSymbols2-Regular.ttf", SYMBOLS | {0x20})

FEATURES = ("kern liga clig calt ccmp locl mark mkmk rlig curs init medi fina isol fin2 fin3 med2 mset "
            "abvm blwm abvs blws pres psts haln akhn rphf rkrf blwf half vatu cjct pref pstf nukt dist abvf").split()

def fetch(cache, path):
    target = cache / path
    if not target.exists():
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(urllib.request.urlopen(BASE + urllib.parse.quote(path)).read())
    return target

def build(cache, id, spec):
    f = TTFont(fetch(cache, f"{spec['folder']}/{spec['file']}"))
    if spec["axes"]:
        axes = {a.axisTag: a.defaultValue for a in f["fvar"].axes} | spec["axes"]
        f = instancer.instantiateVariableFont(f, axes)
    o = subset.Options()
    o.layout_features = FEATURES
    o.hinting = False
    o.notdef_outline = False
    o.glyph_names = False
    o.legacy_kern = True
    o.name_IDs = [0, 1, 2, 13, 14]
    o.drop_tables += ["DSIG", "STAT", "MATH", "meta", "BASE", "gasp", "VDMX", "hdmx", "LTSH", "PCLT", "FFTM"]
    s = subset.Subsetter(o)
    s.populate(unicodes=spec["chars"])
    s.subset(f)
    if spec["axes"]:
        removeOverlaps(f, ignoreErrors=True)
    buf = io.BytesIO()
    f.save(buf)
    z = zlib.compressobj(9, zlib.DEFLATED, -15)
    packed = z.compress(buf.getvalue()) + z.flush()
    (HERE / f"{id}.ttf.z").write_bytes(packed)
    print(f"{id:24}{len(f.getBestCmap()):6} chars {len(buf.getvalue()):8} {len(packed):8}")

def docs(cache):
    out = ["# Embedded fonts", "",
           "Tabard draws text as outlines from these families, so exported files need no fonts. Every file is a",
           "modified copy: one weight, a subset of the characters, no hinting. Rebuild them with",
           "`crates/core/assets/fonts/build.py`. Source of all files: <https://github.com/google/fonts>.", "",
           "| Id | Family | Source | Licence and copyright |", "| --- | --- | --- | --- |"]
    for id, spec in F.items():
        meta = fetch(cache, spec["folder"] + "/METADATA.pb").read_text()
        name = re.search(r'name: "(.*?)"', meta).group(1)
        cr = re.search(r'copyright: "(.*?)"', meta).group(1).replace("|", "/").replace("\\'", "'")
        lic = "OFL 1.1" if "ofl/" in spec["folder"] else "Apache 2.0"
        url = f"https://github.com/google/fonts/tree/main/{spec['folder']}"
        out.append(f"| `{id}` | {name} | [{spec['folder']}]({url}) | {lic}. {cr} |")
    ofl = fetch(cache, "ofl/cinzel/OFL.txt").read_text()
    ofl = ofl[ofl.index("-----"):].strip()
    out += ["", "## Runes and other alphabets", "",
            "`carved` and `carved_rough` were drawn for Tabard, stroke by stroke, by `tools/carve_font.py`: runes, Ogham and",
            "Latin letters that look like runes. They are part of Tabard and under its licence (MIT). The same script adds",
            "numbers to `ogham`; run it again after rebuilding that file.", "",
            "Several fonts of the list share a file and differ in what they write: `futhark`, `futhark_younger`, `futhorc`,",
            "`runes_medieval` and `ogham_carved` use `carved`, `futhark_rough` uses `carved_rough`, `greek_letters` uses",
            "`gfs_didot`, `cyrillic_letters` `ruslan`, `hebrew_letters` `frank_ruhl` and `arabic_letters` `amiri`. Latin letters",
            "typed in one of these, or in a font without Latin letters, are set in its alphabet, sound by sound; the tables are in",
            "`crates/core/src/text/writing.rs`. Designs keep the letters that were typed. Runes had no numerals of their own in",
            "daily use, so numbers are cut as the staves of old wooden calendars: a stroke is one, a bow is five. In Ogham they",
            "are tallies.",
            "", "## The interface", "",
            "The windows of the app are set in subsets of [Alegreya Sans and Alegreya SC](https://github.com/huertatipografica),",
            "OFL 1.1, with their notices in `crates/app/assets/Alegreya-OFL.txt`. The icons are a subset of",
            "[Phosphor](https://phosphoricons.com), by Tobias Fried and Helena Zhang, MIT:",
            "<https://raw.githubusercontent.com/phosphor-icons/homepage/master/LICENSE>.",
            "", "## SIL Open Font License 1.1", "",
            "Applies to every family above marked OFL 1.1, together with its copyright notice.", "",
            "```text", ofl, "```", "", "## Apache License 2.0", "",
            "Applies to Special Elite. Full text: <https://www.apache.org/licenses/LICENSE-2.0>.", ""]
    (HERE.parents[3] / "docs/FONTS.md").write_text("\n".join(out))

if __name__ == "__main__":
    cache = Path(sys.argv[1])
    for id in sys.argv[2:] or F:
        build(cache, id, F[id])
    docs(cache)
    print("total", sum(p.stat().st_size for p in HERE.glob("*.z")))
