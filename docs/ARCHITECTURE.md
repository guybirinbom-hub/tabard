# How Tabard fits together

```
crates/core    model + geometry + SVG renderer + blazon + templates (pure Rust, also runs on the web)
crates/raster  SVG -> PNG/JPEG/PDF/GIF, mockups
crates/cli     tabard-cli: render files, contact sheets of every registry
crates/app     the desktop / web app (egui)
```

One path for everything: `Document` -> `core::layout` -> a `Scene`, made of small pieces of SVG in
groups (clipped, filtered, with a shadow). From there

* `core::render` writes the whole scene as one SVG, for files, PDF and `raster::rasterize`;
* `raster::Painter` draws the scene piece by piece and keeps the pieces for the next picture. The
  canvas and thumbnails use it.

Both end in the same drawing code (`raster/src/paint`), so what you see is what you export.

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
  Element ids come only from `ctx.def`, which makes them from the content: the same markup always
  has the same id. That is how `Painter` knows a piece again.
* **What is remembered is found by all that it depends on.** `ctx.remember` takes a plain function
  and gives it one input; both that input and everything `Ctx` holds go into the key. New fields of
  `Ctx` or `StylePlan` do not compile until the key has them. Never pass something in around it.
  `crates/raster/tests/painter.rs` compares long chains of changed designs with fresh pictures.
* **A pixel does not depend on the part of the picture that is drawn.** `Painter` redraws only the
  rectangle that changed, so anything new in `raster/src/paint` has to give the same pixels there
  as in the whole picture. Filters say how far they reach (`filter::reach`).
* **Text is stored as typed.** A font may write it in another alphabet (`text::written`: "hello" in a
  font of runes is ᚺᛖᛚᛚᛟ), which happens only when it is laid out or shown to the user. Words
  that lay on the field stay there while they are typed: `panels::marks::keep_inside` sets the size with
  `suggest::Site::shrunk` and lets it grow back.
* **Deterministic.** No clocks, no global randomness: `util::Rng` with a seed.
* `wasm32-unknown-unknown` must keep compiling: no files or time in `core` and `raster`,
  and threads only through `raster/src/threads.rs`, which uses none on the web.

## Checking your work by eye

    cargo run -q -p tabard-cli -- sheet divisions /tmp/x.png 160
    cargo run -q -p tabard-cli -- render design.json out.png 1000

After a change to the drawing code that should not be seen, `examples/same.rs` in `crates/raster`
compares nearly 400 designs with pictures saved before it, and `examples/time.rs` measures how long
first and later pictures take.

## The canvas

`preview/easel.rs` decides what to draw next and what to show. The interface never waits for it.

* **Moving layers draws nothing.** The design is taken apart around the layers that may be moved
  next (`preview/stack.rs`): the design without them, they alone, and what lies over them on black,
  grey and white. `core::motion` says how they got from there to where they are now, and
  `preview/glass.rs` puts everything together on the graphics card. `Side::shaded` is the sum that
  gives them the light of their new place. The real picture takes over when it is there. Styles that
  turn the lit coat into something else, such as lines of ink, get by with three pictures.
* **The hand comes first.** `canvas::show` acts on the pointer and only then asks for the picture and
  paints it. The other way round everything shows a frame late.
* **No gesture is too quick.** A slow frame may bring a press, a movement and the release at once,
  which egui takes for nothing at all. `gestures.rs` hands them out one after the other. For keys
  that move something use `count_and_consume_key`: `consume_key` does not tell two presses from one.
* **Everything else is drawn twice**: at once in a size that is there in time (`preview/pace.rs`
  learns what drawing costs), then with one pixel for each on the screen.
* A new kind of layer needs an arm in `motion::outline` and `motion::moved`. A new style whose light
  over the field is not plain or soft light, or that has a filter for the coat or for the design as
  a whole, may need a line in `style::lifting`. `crates/raster/tests/lift.rs` compares moved layers
  with a design drawn anew, in every style.

## Keeping the interface quick

* A frame may take 4 ms, and a single step such as opening a panel never more than 50. Do not hash,
  compare or copy the whole design in a frame: `Studio::version` tells whether it has changed.
* Small pictures come from `Thumbs`. `get` is for pictures that their key says everything about,
  `live` for a *place* whose picture depends on the design: the old one stays until the new one is
  there. The document is only built when it is needed.
* Thumbnails stand back while the design is changing or the canvas is waiting for a picture.
* `cargo test --release -p tabard-app frames:: -- --ignored --nocapture --test-threads 1` drives the
  whole app without a window, in windows of several sizes. It prints the time of its frames and how
  soon edits are seen, plays about for some minutes, and fails if a frame is too long or the memory
  grows. `ONLY="wide grand_ashcombe"` and `MINUTES=20` choose what to look at.

## When something goes wrong

* On Windows there is no console. `crash.rs` says in a window why Tabard cannot start or had to
  close, writes `crash.txt` beside the settings, and keeps the open design for the next start.
* Every window is a program of its own. The first one holds a lock (`store::is_alone`); only a
  window that is alone goes on with the last design.

* Windows, and tabs of a browser, share one storage. `App::take_in` puts together what each has
  changed since it last looked (`merge.rs`) before `App::store` writes. Whatever is stored for all of
  them needs its line in both.

## The browser version

`tools/web.sh` builds it into `web/dist`, a folder of static files that needs nothing from
elsewhere. `web/` has the page, `crates/app/src/web.rs` and `web/` the Rust side of it.

* There are no threads. Pictures are drawn by web workers that run the same program without a
  window; `preview.rs` picks the native or the web `worker` and `lane` modules, which offer the same.
* Work that takes longer than a frame is an `Errand` (`errand.rs`): plain data that a thread or a web
  worker carries out. A new one needs a line in `ERRANDS`.
* A tab keeps its own copy of the design in `sessionStorage`, to come back to when it is loaded again.
  The one in `localStorage` is for the next tab.
* Published pages may refuse file endings, storage, the clipboard and workers. `web/tabard.js` finds
  the way around, or says what is wrong.
