# Tabard

A studio for coats of arms, flags, seals and badges, written in Rust.

![Tabard](docs/pictures/app.png)

## Download for Windows

### [⬇ Download Tabard](https://github.com/guybirinbom-hub/tabard/releases/latest/download/Tabard-Setup.exe)

1. Click the link above. It always gives you the newest version. You need to be signed in to GitHub, because this repository is private.
2. Open **Tabard-Setup.exe** and press **Install**.
3. Windows may show a blue box saying it protected your PC, because the installer is not signed. Press **More info**, then **Run anyway**.

To update, do the same again. Your designs and settings stay. Older versions are under [Releases](https://github.com/guybirinbom-hub/tabard/releases).

## What it does

* **Start** from one of 320 ready designs, a blank shield, flag, seal or badge, or let Tabard invent something.
* **Build** with 114 shapes, 71 divisions, 34 kinds of line, 81 patterns, 88 bands and borders and
  almost 800 charges. Add text in 60 typefaces, draw your own figures, trace pictures, set arms within arms.
* **Dress it** with helm, crest, mantling, crown, supporters, compartment, motto, orders and pavilions.
* **Switch styles** at any time: armorial, engraving, stained glass, tapestry, woodcut, neon and
  54 more, always shown on your own design. Compare two side by side and save looks of your own.
* **Read and write blazon.** Type *Azure, a lion rampant Or* and get the arms; every design gets its
  description, with advice on the rules of heraldry if you want it.
* **See it in use** on a flagpole, a coin, a shirt, a castle gate, or waving in the wind.
* **Export** PNG, JPEG, WebP, SVG, PDF, icons, stickers, game sprites, animations and print sheets.

![One design in many styles](docs/pictures/styles.png)

## Building it yourself

You need [Rust](https://rustup.rs). Build and start the desktop app:

```bash
cargo run --release -p tabard-app
```

On Linux it needs OpenGL and, under X11, the package `libxkbcommon-x11-0`.
[packaging/README.md](packaging/README.md) tells how to install it with its icon.

The browser version is a folder of static files, made by `tools/web.sh` (its first lines say what it needs).

## Command line

```bash
cargo run --release -p tabard-cli -- blazon "Gules, three lions passant guardant in pale Or" arms.png
```

`tabard-cli help` lists the rest: rendering folders of designs, random designs, mockups, contact
sheets of everything the program can draw.

## Your work

Designs are saved as `.tabard` files, which are readable JSON. Tabard also keeps the current design,
earlier versions and your own looks by itself; nothing leaves your computer.

## Artwork

Every charge carries its source and licence, and the export window says when a design uses artwork
that may not be sold. The charge library can be limited to artwork that is free for any use.
See [docs/CREDITS.md](docs/CREDITS.md) and [docs/FONTS.md](docs/FONTS.md).

For how the program is made, see [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).
