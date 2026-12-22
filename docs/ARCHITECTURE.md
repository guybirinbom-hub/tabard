# How Tabard fits together

```
crates/core    model + geometry + SVG renderer + blazon + templates (pure Rust, also runs on the web)
crates/raster  SVG -> PNG/JPEG/PDF/GIF, mockups
crates/cli     tabard-cli: render files, contact sheets of every registry
crates/app     the desktop / web app (egui)
```

One path for everything: `Document` -> `core::render` -> SVG string -> `raster::rasterize`. The
canvas, thumbnails and exports all use it, so what you see is what you export.

Read [ART_DIRECTION.md](ART_DIRECTION.md) before drawing anything.

## Rules

* **Kinds are string ids** (`"per_bend"`, `"lion_rampant"`) looked up in the owning module's
  registry (`divisions::ALL`, `charges::all()`…). Unknown ids fall back to a default and never
  panic. Ids are stored in files: once released they do not change.
* **Files are untrusted.** Any number in a document can be 0, negative, huge or NaN. Clamp counts
  and sizes before looping or allocating. Escape text that goes into SVG with `svg::esc`.
* **Coordinates.** The main field's shorter side is `geom::UNIT` (1000) user units, y down. Layer
  positions are fractions of the enclosing field's box; sizes are fractions of its `Geom::unit`.
  Nothing may assume a shield: the same code draws on 1:2 flags, circles, and slivers of a quarter.
* **Paint through `Ctx`.** Use `ctx.paint(fill, unit)` / `ctx.ink(ink, unit)` / `style::tone`, never
  a raw palette colour, so that styles (engraving, monochrome, neon…) can restyle everything. Use
  `ctx.line()` for ink lines and respect width 0.
* **SVG subset.** Output must be plain SVG 1.1 that resvg, browsers and Inkscape all show: no CSS
  classes, no `<style>`, no `<text>`, no external references. Share repeated markup with `ctx.def`.
  Element ids come only from `ctx.def`.
* **Deterministic.** No clocks, no global randomness: `util::Rng` with a seed.
* `wasm32-unknown-unknown` must keep compiling: no threads, files or time in `core` and `raster`.

## Checking your work by eye

    cargo run -q -p tabard-cli -- sheet divisions /tmp/x.png 160
    cargo run -q -p tabard-cli -- render design.json out.png 1000

## Keeping the interface quick

* A frame may take 4 ms, and a single step such as opening a panel never more than 50. Do not hash,
  compare or copy the whole design in a frame: `Studio::version` tells whether it has changed.
* Small pictures come from `Thumbs`. `get` is for pictures that their key says everything about,
  `live` for a *place* whose picture depends on the design: the old one stays until the new one is
  there. The document is only built when it is needed.
* Thumbnails stand back while the design is changing or the canvas is waiting for a picture.
* `cargo test --release -p tabard-app frames:: -- --ignored --nocapture --test-threads 1` drives the
  whole app without a window, prints the time of its frames, and fails if one is too long.

## The browser version

`tools/web.sh` builds it into `web/dist`, a folder of static files that needs nothing from
elsewhere. `web/` has the page, `crates/app/src/web.rs` and `web/` the Rust side of it.

* There are no threads. Pictures are drawn by web workers that run the same program without a
  window; `preview.rs` picks the native or the web `worker` module, which offer the same.
* Work that takes longer than a frame is an `Errand` (`errand.rs`): plain data that a thread or a web
  worker carries out. A new one needs a line in `ERRANDS`.
* Published pages may refuse file endings, storage, the clipboard and workers. `web/tabard.js` finds
  the way around, or says what is wrong.
