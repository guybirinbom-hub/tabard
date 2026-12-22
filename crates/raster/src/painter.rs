//! Draws designs again and again as they are edited.
//!
//! A design comes as separate pieces ([`Scene`]). The pixels of every piece are remembered under
//! a digest of its markup, so pieces that a change leaves alone are never drawn again. Groups of
//! pieces are remembered as they came out as well, together with a list of what is in them: when
//! the list changes, only the part of the picture that the difference covers is put together anew.

use crate::paint::{self, Area, Canvas, Mode};
use crate::{threads, Image};
use resvg::{tiny_skia, usvg};
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;
use tabard_core::scene::{Art, Effect, Memo, Node, Scene};
use tabard_core::util::Digest;
use tabard_core::{Document, RenderOptions, RenderOutput};
use tiny_skia::Transform;

/// Most that one painter remembers of pictures and parsed pieces, in bytes. Browsers replace
/// workers that take a few hundred megabytes in all.
const MOST: usize = if cfg!(target_pointer_width = "32") { 80 << 20 } else { 320 << 20 };
/// The same for painters of small pictures, of which there may be several at work: this much, and
/// this many times the largest picture they still have.
const LITTLE: usize = 16 << 20;
const TIMES: usize = 48;
/// Pictures with fewer pixels than this are drawn on one core.
const LARGE: usize = 200_000;
/// How many kinds of pictures are kept as they came out: another size, or parts lifted out.
const BOARDS: usize = 5;
/// The group that holds everything.
const ROOT: u128 = 1;

/// Draws designs and remembers how, so that the next picture needs only what has changed. Whoever
/// draws keeps one for as long as it lives.
#[derive(Default)]
pub struct Painter {
    memo: Memo,
    trees: HashMap<u128, Tree>,
    patches: HashMap<u128, Patch>,
    /// Latest last.
    boards: Vec<Board>,
    turn: u64,
    /// There was not room for everything in the last picture.
    tight: bool,
}

/// A parsed piece.
struct Tree {
    /// `None` if there is nothing in it.
    tree: Option<Arc<usvg::Tree>>,
    bytes: usize,
    used: u64,
}

/// A drawn piece.
struct Patch {
    /// What the piece covers, and how much of that is drawn.
    extent: Option<Area>,
    mode: Mode,
    /// `None` if there is nothing to see, or if the piece has to be drawn in its place because of
    /// how it mixes with what is below it.
    canvas: Option<Arc<Canvas>>,
    loose: Option<Arc<usvg::Tree>>,
    /// Slow to draw for its size.
    dear: bool,
    used: u64,
}

/// A picture as it came out the last time.
struct Board {
    /// Digest of the size, what is shown and where.
    kind: u128,
    /// Bytes of the whole picture.
    size: usize,
    /// The one that holds everything has colours as files store them, not weakened by opacity.
    groups: HashMap<u128, Kept>,
    used: u64,
}

/// A group as it came out the last time.
struct Kept {
    items: Vec<Item>,
    canvas: Canvas,
    shadow: Option<Canvas>,
}

/// Something that lies in a group.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Item {
    /// A piece by its content, a group by its place in the design.
    key: u128,
    extent: Option<Area>,
}

/// A group of the design at hand and what has to be done about it.
struct Plan<'a> {
    key: u128,
    effect: &'a Effect,
    /// The filter or clip path, and for shadows also what gives the shadow alone.
    tree: Option<Arc<usvg::Tree>>,
    alone: Option<Arc<usvg::Tree>>,
    parts: Vec<Part<'a>>,
    items: Vec<Item>,
    /// What others want to see of the group.
    need: Area,
    /// What is kept of it. More than that is needed for a shadow.
    kept: Area,
    /// Where the pieces in it are not what they were, apart from groups within it.
    changed: Option<Area>,
}

enum Part<'a> {
    Art(&'a Art),
    Group(Plan<'a>),
}

/// A piece that has to be drawn.
struct Missing<'a> {
    art: &'a Art,
    area: Area,
}

/// How the design lies on the picture.
#[derive(Clone, Copy)]
struct View {
    t: Transform,
    most: Area,
    /// Digest of both.
    key: u128,
}

impl Painter {
    pub fn new() -> Painter {
        Painter::default()
    }

    /// Draws so that the longer side is `long_side` pixels, or only some `rows` of that picture.
    /// The picture is the same as from [`tabard_core::render`] and [`crate::rasterize`]; the
    /// output comes without its SVG.
    pub fn draw(&mut self, doc: &Document, opts: &RenderOptions, long_side: u32, rows: Option<Range<u32>>) -> Result<(Image, RenderOutput), String> {
        self.turn += 1;
        let opts = RenderOptions { pixels: long_side, ..opts.clone() };
        let (scene, output) = tabard_core::layout(doc, &opts, &self.memo);
        let image = self.scene(&scene, &opts, long_side, rows)?;
        self.forget();
        Ok((image, output))
    }

    fn scene(&mut self, scene: &Scene, opts: &RenderOptions, long_side: u32, rows: Option<Range<u32>>) -> Result<Image, String> {
        // As the SVG has it.
        let short = |v: f64| tabard_core::svg::num(v).parse::<f32>().unwrap_or(0.0);
        let (sw, sh) = (short(scene.view.width()), short(scene.view.height()));
        let (w, h) = crate::svg::pixels(sw, sh, long_side);
        let rows = rows.map_or(0..h, |r| r.start.min(h)..r.end.clamp(r.start.min(h), h));
        let page = Area { x0: 0, y0: rows.start as i32, x1: w as i32, y1: rows.end as i32 };
        if page.pixels() == 0 {
            return Ok(Image { width: w, height: 0, rgba: vec![] });
        }
        if page.pixels() as u64 * 4 * 8 > crate::svg::MAX_BYTES {
            return Err(format!("{w} × {h} pixels need too much memory; choose a smaller size"));
        }
        let t = Transform::from_scale(w as f32 / sw, h as f32 / sh).pre_translate(-short(scene.view.x0), -short(scene.view.y0));
        let mut key = Digest::new();
        [t.sx, t.sy, t.tx, t.ty].iter().for_each(|v| key.number(v.to_bits() as u64));
        [w, h].iter().for_each(|v| key.number(*v as u64));
        let view = View { t, most: paint::most(w, h), key: key.clone().end() };
        [rows.start, rows.end].iter().for_each(|v| key.number(*v as u64));
        key.text(&format!("{:?}{:?}", opts.lift.as_ref().map(|l| l.show), opts.only));
        let kind = key.end();

        let mut sources = vec![];
        self.collect(scene, &scene.nodes, view, &mut sources);
        self.parse(sources);
        let mut board = match self.boards.iter().position(|b| b.kind == kind) {
            Some(i) => self.boards.remove(i),
            None => Board { kind, size: w as usize * h as usize * 4, groups: HashMap::new(), used: 0 },
        };
        let mut missing = vec![];
        let mut plan = self.plan(&Effect::None, &scene.nodes, ROOT, view, page, &mut missing, &board);
        self.draw_missing(missing, view);
        let mut seen = HashSet::new();
        self.compose(&mut plan, view, &mut board, &mut seen)?;
        board.groups.retain(|k, _| seen.contains(k));
        board.used = self.turn;
        let rgba = board.groups.get(&ROOT).map(|k| k.canvas.pix.data().to_vec()).unwrap_or_default();
        self.boards.push(board);
        Ok(Image { width: w, height: page.height(), rgba })
    }

    /// Finds all pieces and effects that are not known yet.
    fn collect<'a>(&mut self, scene: &'a Scene, nodes: &'a [Node], view: View, out: &mut Vec<Source<'a>>) {
        for n in nodes {
            match n {
                // What is drawn already need not be read again.
                Node::Art(a) if self.patches.contains_key(&(a.key ^ view.key)) => {}
                Node::Art(a) => out.push(Source::Art(a)),
                Node::Group(e, inner) => {
                    out.extend(effect_ids(e).map(|(id, attribute)| Source::Effect(scene, id, attribute)));
                    self.collect(scene, inner, view, out);
                }
            }
        }
    }

    fn parse(&mut self, mut sources: Vec<Source>) {
        let mut wanted = HashSet::new();
        sources.retain(|s| {
            let known = self.trees.get_mut(&s.key()).map(|t| t.used = self.turn).is_some();
            !known && wanted.insert(s.key())
        });
        let turn = self.turn;
        let markup = sources.iter().map(|s| if let Source::Art(a) = s { a.markup.len() } else { 0 }).sum::<usize>();
        let trees = threads::each(sources, if markup > 100_000 { threads::count() } else { 1 }, |s| {
            let svg = match s {
                Source::Art(a) => a.svg(),
                Source::Effect(scene, id, attribute) => scene.effect_svg(attribute, id),
            };
            let tree = usvg::Tree::from_str(&svg, &usvg::Options::default(), &usvg::Resolvers::default()).ok();
            (s.key(), Tree { tree: tree.filter(|t| t.root().has_children()).map(Arc::new), bytes: svg.len() * 3 + 1000, used: turn })
        });
        self.trees.extend(trees);
    }

    fn tree(&self, key: u128) -> Option<&Arc<usvg::Tree>> {
        self.trees.get(&key)?.tree.as_ref()
    }

    /// Finds out what is different from the last time in a group, and which pieces have to be
    /// drawn for that.
    #[allow(clippy::too_many_arguments)]
    fn plan<'a>(&mut self, effect: &'a Effect, nodes: &'a [Node], key: u128, view: View, need: Area, missing: &mut Vec<Missing<'a>>, board: &Board) -> Plan<'a> {
        let [tree, alone] = [0, 1].map(|n| effect_ids(effect).nth(n).and_then(|(id, _)| self.tree(effect_key(id)).cloned()));
        // The shadow of things outside a part of the picture may fall into it.
        let shadow = alone.as_deref().and_then(paint::only_group);
        let kept = shadow.and_then(|g| paint::needs(g, view.t, view.most, need)).map_or(need, |n| n.1.union(need));
        let mut plan = Plan { key, effect, tree, alone, parts: vec![], items: vec![], need, kept, changed: None };
        let within = plan.source(view, kept);
        if let (Effect::Clip(_), Some(inside)) = (effect, within) {
            plan.kept = inside;
        }
        let kept = plan.kept;
        let mut counts: HashMap<u128, u64> = HashMap::new();
        for n in nodes {
            match n {
                Node::Art(a) => {
                    let extent = self.patch(a, view).extent.zip(within).and_then(|(e, w)| e.meet(w));
                    plan.items.push(Item { key: a.key, extent });
                    plan.parts.push(Part::Art(a));
                }
                Node::Group(e, inner) => {
                    let Some(within) = within else { continue };
                    let mut k = Digest::new();
                    k.write(&key.to_le_bytes());
                    k.text(&format!("{e:?}"));
                    let same = counts.entry(k.clone().end()).or_default();
                    k.number(*same);
                    *same += 1;
                    let key = k.end();
                    let group = self.plan(e, inner, key, view, within, missing, board);
                    plan.items.push(Item { key, extent: Some(group.kept) });
                    plan.parts.push(Part::Group(group));
                }
            }
        }
        plan.changed = match board.groups.get(&key) {
            Some(k) if k.canvas.area == kept => difference(&k.items, &plan.items),
            _ => within,
        };
        // What is drawn anew needs its pieces.
        let from = plan.outcome(view, plan.touched(view)).and_then(|fresh| plan.source(view, fresh));
        for (p, i) in plan.parts.iter().zip(&plan.items) {
            let (Part::Art(art), Some(part)) = (p, i.extent.zip(from).and_then(|(e, f)| e.meet(f))) else { continue };
            let tight = self.tight;
            let patch = self.patch(art, view);
            if patch.loose.is_some() || patch.canvas.as_ref().is_some_and(|c| c.area.contains(part)) {
                continue;
            }
            let area = if tight { part } else { i.extent.unwrap_or(part) };
            match missing.iter_mut().find(|m| m.art.key == art.key) {
                Some(m) => m.area = m.area.union(area),
                None => missing.push(Missing { art, area }),
            }
        }
        plan
    }

    /// What is known about how a piece looks.
    fn patch(&mut self, art: &Art, view: View) -> &Patch {
        let key = art.key ^ view.key;
        let turn = self.turn;
        let tree = self.tree(art.key).cloned();
        let p = self.patches.entry(key).or_insert_with(|| {
            let root = tree.as_ref().map(|t| t.root());
            let mode = root.map_or(Some(Mode::Over), paint::sole_mode);
            Patch {
                extent: tree.as_ref().and_then(|t| paint::extent(t, view.t)),
                mode: mode.unwrap_or(Mode::Over),
                canvas: None,
                loose: tree.clone().filter(|_| mode.is_none()),
                dear: art.markup.len() > 20_000 || art.defs.iter().any(|d| d.markup.starts_with("<filter") || d.markup.starts_with("<pattern")),
                used: turn,
            }
        });
        p.used = turn;
        p
    }

    fn draw_missing(&mut self, missing: Vec<Missing>, view: View) {
        self.parse(missing.iter().map(|m| Source::Art(m.art)).collect());
        let pixels: usize = missing.iter().map(|m| m.area.pixels()).sum();
        let threads = if pixels > LARGE { threads::count() } else { 1 };
        // Large pieces are cut into bands, so that all cores have something to do until the end.
        let most = (pixels / threads / 2).max(LARGE / 2);
        let mut jobs = vec![];
        for (n, m) in missing.iter().enumerate() {
            let Some(tree) = self.tree(m.art.key) else { continue };
            let bands = if threads > 1 { m.area.pixels().div_ceil(most) } else { 1 };
            jobs.extend(m.area.bands(bands, 2 * paint::far(tree.root(), view.t).min(1 << 20)).map(|area| (n, area, tree.clone())));
        }
        jobs.sort_by_key(|(_, a, _)| std::cmp::Reverse(a.pixels()));
        let drawn = threads::each(jobs, threads, |(n, area, tree)| (n, area, paint::draw(&tree, view.t, area, view.most)));
        let mut bands: Vec<Vec<(Area, tiny_skia::Pixmap)>> = missing.iter().map(|_| vec![]).collect();
        for (n, area, pix) in drawn {
            if let Some(p) = pix {
                bands[n].push((area, p));
            }
        }
        for (m, mut bands) in missing.iter().zip(bands) {
            bands.sort_by_key(|b| b.0.y0);
            let canvas = if bands.len() == 1 {
                bands.pop().map(|(area, pix)| Canvas { area, pix })
            } else {
                Canvas::new(m.area).map(|mut c| {
                    for (area, pix) in &bands {
                        c.put(*area, pix.data());
                    }
                    c
                })
            };
            if let Some(p) = self.patches.get_mut(&(m.art.key ^ view.key)) {
                p.canvas = canvas.map(Arc::new);
            }
        }
    }

    /// Puts together what is different in a group, groups within it first. Gives where the picture
    /// of the group is not what it was.
    fn compose(&self, plan: &mut Plan, view: View, board: &mut Board, seen: &mut HashSet<u128>) -> Result<Option<Area>, String> {
        seen.insert(plan.key);
        let mut changed = plan.changed;
        for p in &mut plan.parts {
            if let Part::Group(g) = p {
                changed = join(changed, self.compose(g, view, board, seen)?);
            }
        }
        let Some(fresh) = plan.outcome(view, changed) else { return Ok(None) };
        let root = plan.key == ROOT;
        let group = plan.tree.as_deref().and_then(paint::only_group);
        let far = group.map_or(0, |g| paint::reach(g, view.t).unwrap_or(i32::MAX));
        let done = in_bands(fresh, far, |canvas| {
            match (plan.effect, group) {
                (Effect::Clip(_) | Effect::Filter(_), Some(g)) => {
                    paint::effects(g, view.t, view.most, canvas, &|_, layer| self.lay(&plan.parts, view, board, layer));
                }
                (Effect::Lit(n), _) => {
                    let (art, light) = plan.parts.split_at(plan.parts.len().saturating_sub(*n));
                    self.lay(art, view, board, canvas);
                    canvas.lit(|canvas| self.lay(light, view, board, canvas));
                }
                _ => self.lay(&plan.parts, view, board, canvas),
            }
            if root {
                paint::strengthen(canvas.pix.data_mut());
            }
        })?;
        let mut kept = match board.groups.remove(&plan.key) {
            Some(k) if k.canvas.area == plan.kept => k,
            _ => Kept { items: vec![], canvas: Canvas::new(plan.kept).ok_or_else(short_of_memory)?, shadow: None },
        };
        kept.items = std::mem::take(&mut plan.items);
        // Shadows depend only on the outline.
        let mut outline: Option<Area> = None;
        for band in &done {
            if plan.alone.is_some() {
                outline = join(outline, kept.canvas.apart(band));
            }
            kept.canvas.put(band.area, band.pix.data());
        }
        let mut changed = Some(fresh);
        if let Some(g) = plan.alone.as_deref().and_then(paint::only_group) {
            let part = match kept.shadow {
                None => {
                    kept.shadow = Canvas::new(plan.need);
                    Some(plan.need)
                }
                Some(_) => outline.and_then(|o| paint::reach(g, view.t).map_or(Some(plan.need), |r| o.inflate(r).meet(plan.need))),
            };
            if let (Some(part), Some(shadow)) = (part, &mut kept.shadow) {
                let from = &kept.canvas;
                let far = paint::reach(g, view.t).unwrap_or(i32::MAX);
                for band in in_bands(part, far, |canvas| {
                    paint::effects(g, view.t, view.most, canvas, &|_, layer| layer.lay(from, Mode::Over));
                })? {
                    shadow.put(band.area, band.pix.data());
                }
                changed = join(changed, Some(part));
            }
        }
        board.groups.insert(plan.key, kept);
        Ok(changed)
    }

    /// Lays things on one another.
    fn lay(&self, parts: &[Part], view: View, board: &Board, canvas: &mut Canvas) {
        for p in parts {
            match p {
                Part::Art(a) => {
                    let Some(p) = self.patches.get(&(a.key ^ view.key)) else { continue };
                    if let Some(tree) = &p.loose {
                        paint::nodes(tree.root(), view.t, view.most, canvas);
                    } else if let Some(c) = &p.canvas {
                        canvas.lay(c, p.mode);
                    }
                }
                Part::Group(g) => {
                    if let Some(k) = board.groups.get(&g.key) {
                        k.shadow.iter().for_each(|s| canvas.lay(s, Mode::Over));
                        canvas.lay(&k.canvas, Mode::Over);
                    }
                }
            }
        }
    }

    /// Makes room if too much is remembered: what has not been used for longest goes first, and of
    /// things used at the same time what is soon drawn again.
    fn forget(&mut self) {
        if self.boards.len() > BOARDS {
            self.boards.remove(0);
        }
        enum Kind {
            Tree,
            Patch,
            Board,
        }
        let mut all: Vec<(u64, usize, usize, u128, Kind)> = vec![];
        all.extend(self.trees.iter().map(|(k, t)| (t.used, 0, t.bytes, *k, Kind::Tree)));
        all.extend(self.patches.iter().map(|(k, p)| (p.used, 1 + p.dear as usize, 200 + p.canvas.as_ref().map_or(0, |c| c.bytes()), *k, Kind::Patch)));
        all.extend(self.boards.iter().map(|b| (b.used, 3, b.bytes(), b.kind, Kind::Board)));
        let mut held: usize = all.iter().map(|a| a.2).sum();
        let most = MOST.min(LITTLE + TIMES * self.boards.iter().map(|b| b.size).max().unwrap_or(0));
        if held <= most && all.len() < 20_000 {
            self.tight = false;
            return;
        }
        all.sort_by_key(|a| (a.0, a.1));
        let mut left = all.len();
        for (used, _, bytes, key, kind) in all {
            if held <= most / 4 * 3 && left < 10_000 {
                break;
            }
            match kind {
                Kind::Tree => drop(self.trees.remove(&key)),
                Kind::Patch => {
                    self.tight |= used == self.turn;
                    self.patches.remove(&key);
                }
                Kind::Board => self.boards.retain(|b| b.kind != key),
            }
            held -= bytes;
            left -= 1;
        }
    }
}

impl Board {
    fn bytes(&self) -> usize {
        self.groups.values().map(|k| k.canvas.bytes() + k.shadow.as_ref().map_or(0, Canvas::bytes)).sum()
    }
}

impl Plan<'_> {
    fn filter(&self) -> Option<&usvg::Group> {
        matches!(self.effect, Effect::Filter(_)).then(|| self.tree.as_deref().and_then(paint::only_group)).flatten()
    }

    /// What the group needs of its content to draw this part of it.
    fn source(&self, view: View, part: Area) -> Option<Area> {
        match (self.effect, self.tree.as_deref().and_then(paint::only_group)) {
            (Effect::Filter(_), Some(g)) => paint::needs(g, view.t, view.most, part).map(|n| n.1),
            (Effect::Clip(_), Some(g)) => paint::inside(g, view.t).and_then(|i| i.meet(part)),
            _ => Some(part),
        }
    }

    /// What is different of the group when this much of its content is.
    fn outcome(&self, view: View, changed: Option<Area>) -> Option<Area> {
        let changed = changed?;
        match self.filter().map(|g| paint::reach(g, view.t)) {
            Some(None) => Some(self.kept),
            Some(Some(r)) => changed.inflate(r).meet(self.kept),
            None => changed.meet(self.kept),
        }
    }

    /// Where the content is not what it was, at most.
    fn touched(&self, view: View) -> Option<Area> {
        self.parts.iter().fold(self.changed, |all, p| match p {
            Part::Group(g) => {
                let mut here = g.outcome(view, g.touched(view));
                if let Some(s) = g.alone.as_deref().and_then(paint::only_group) {
                    here = here.map(|h| paint::reach(s, view.t).map_or(g.need, |r| h.inflate(r)));
                }
                join(all, here)
            }
            Part::Art(_) => all,
        })
    }
}

/// Something that has to be parsed.
enum Source<'a> {
    Art(&'a Art),
    Effect(&'a Scene, &'a str, &'a str),
}

impl Source<'_> {
    fn key(&self) -> u128 {
        match self {
            Source::Art(a) => a.key,
            Source::Effect(_, id, _) => effect_key(id),
        }
    }
}

/// The definitions that an effect needs, with the attribute that applies them.
fn effect_ids(e: &Effect) -> impl Iterator<Item = (&str, &'static str)> {
    let (a, b) = match e {
        Effect::Clip(id) => (Some((id.as_str(), "clip-path")), None),
        Effect::Filter(id) => (Some((id.as_str(), "filter")), None),
        Effect::Shadow { both, alone } => (Some((both.as_str(), "filter")), Some((alone.as_str(), "filter"))),
        Effect::None | Effect::Lit(_) => (None, None),
    };
    a.into_iter().chain(b)
}

/// Ids of definitions are digests of what they say.
fn effect_key(id: &str) -> u128 {
    let mut d = Digest::new();
    d.text("effect");
    d.text(id);
    d.end()
}

fn join(a: Option<Area>, b: Option<Area>) -> Option<Area> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.union(b)),
        (a, b) => a.or(b),
    }
}

fn short_of_memory() -> String {
    "not enough memory for a picture of this size".into()
}

/// Draws an area, on several cores if it is large.
fn in_bands(area: Area, far: i32, draw: impl Fn(&mut Canvas) + Sync) -> Result<Vec<Canvas>, String> {
    let threads = if area.pixels() > LARGE { threads::count() } else { 1 };
    threads::each(area.bands(threads, far).collect(), threads, |area| {
        let mut canvas = Canvas::new(area).ok_or_else(short_of_memory)?;
        draw(&mut canvas);
        Ok(canvas)
    })
    .into_iter()
    .collect()
}

/// What two lists of things, laid on one another in this order, have not in common.
fn difference(old: &[Item], new: &[Item]) -> Option<Area> {
    let ahead = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let (old, new) = (&old[ahead..], &new[ahead..]);
    let after = old.iter().rev().zip(new.iter().rev()).take_while(|(a, b)| a == b).count();
    let (old, new) = (&old[..old.len() - after], &new[..new.len() - after]);
    // Lengths of the longest common sequences of what is left.
    let wide = new.len() + 1;
    let mut best = vec![0u32; (old.len() + 1) * wide];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            best[i * wide + j] = if old[i] == new[j] { best[(i + 1) * wide + j + 1] + 1 } else { best[(i + 1) * wide + j].max(best[i * wide + j + 1]) };
        }
    }
    let (mut i, mut j, mut all) = (0, 0, None);
    while i < old.len() || j < new.len() {
        if i < old.len() && j < new.len() && old[i] == new[j] {
            (i, j) = (i + 1, j + 1);
        } else if j == new.len() || i < old.len() && best[(i + 1) * wide + j] >= best[i * wide + j + 1] {
            all = join(all, old[i].extent);
            i += 1;
        } else {
            all = join(all, new[j].extent);
            j += 1;
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn differences_cover_what_moved() {
        let item = |key: u128| Item { key, extent: Some(Area::sized(key as i32 * 10, 0, 10, 10)) };
        let list = |keys: &[u128]| keys.iter().map(|k| item(*k)).collect::<Vec<_>>();
        assert_eq!(difference(&list(&[1, 2, 3]), &list(&[1, 2, 3])), None);
        assert_eq!(difference(&list(&[1, 2, 3]), &list(&[1, 5, 3])), Some(Area { x0: 20, y0: 0, x1: 60, y1: 10 }));
        assert_eq!(difference(&list(&[1, 2, 3, 4]), &list(&[1, 3, 4])), Some(Area::sized(20, 0, 10, 10)));
        // One of two that changed places.
        assert_eq!(difference(&list(&[1, 2, 3, 4]), &list(&[1, 3, 2, 4])).unwrap().width(), 10);
        assert_eq!(difference(&[], &list(&[7])), Some(Area::sized(70, 0, 10, 10)));
    }
}
