#!/usr/bin/env python3
"""Fills in web/index.html for tools/web.sh: pictures and letters of the loading screen, and the
size of the program, so that the page can show how much of it has arrived.

    tools/web_page.py DIST PROGRAM
"""
import base64, json, pathlib, subprocess, sys, tempfile

root = pathlib.Path(__file__).resolve().parent.parent
dist, program = pathlib.Path(sys.argv[1]), sys.argv[2]


def data_uri(kind, data):
    return f"data:{kind};base64,{base64.b64encode(data).decode()}"


def font(name):
    """Only the letters the loading screen and messages use."""
    with tempfile.NamedTemporaryFile(suffix=".woff2") as f:
        letters = "".join(map(chr, range(32, 127))) + "’“”"
        subprocess.check_call(["pyftsubset", root / f"crates/app/assets/{name}.ttf", f"--text={letters}",
                               "--flavor=woff2", "--layout-features=kern", f"--output-file={f.name}"])
        return data_uri("font/woff2", pathlib.Path(f.name).read_bytes())


parts = {
    "caps": font("AlegreyaSC-Medium"),
    "body": font("AlegreyaSans-Medium"),
    "arms": data_uri("image/webp", (root / "web/arms.webp").read_bytes()),
    "engraving": data_uri("image/webp", (root / "web/arms-engraved.webp").read_bytes()),
    "program": json.dumps({"file": program, "size": (dist / program).stat().st_size}),
}
page = (root / "web/index.html").read_text()
for name, text in parts.items():
    page = page.replace("{{%s}}" % name, text)
(dist / "index.html").write_text(page)
