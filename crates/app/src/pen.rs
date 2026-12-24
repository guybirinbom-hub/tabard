//! Drawing on the canvas: a pen for curves through points, a freehand brush, and editing of points.
//!
//! [`take_over`] is called by the canvas every frame, before its own selecting and dragging.

use crate::app::App;
use crate::canvas::{self, Map};
use crate::panels::Tool;
use crate::theme::{self, tones, Tones};
use crate::widgets::{icon_button_if, primary, toggle};
use crate::{icons, inks};
use eframe::egui::{self, pos2, vec2, Align2, Color32, CursorIcon, Key, Modifiers, Popup, Pos2, Rect, Shape, Stroke, StrokeKind, Ui};
use tabard_core::kurbo::{self, Affine, Point, Vec2};
use tabard_core::suggest::Site;
use tabard_core::{draw, Contour, Drawing, Figure, Fill, Geom, Ink, Layer, LayerKind, Node};

/// How much wider than an even line a quill is at its widest.
const QUILL: f64 = 1.5;

/// How close, in screen pixels, counts as on something.
const REACH: f32 = 9.0;

pub struct Pen {
    mode: Mode,
    /// Draw one half; the other is its reflection.
    pub mirror: bool,
    pub brush: Brush,
    /// Line width as a fraction of the field.
    pub width: f64,
    pub smooth: f64,
    /// Chosen by the user; otherwise what shows on the field.
    pub ink: Option<Ink>,
    /// When the last line was ended on the canvas.
    ended: f64,
    /// How things were before the button went down, while it is down.
    before: Option<Before>,
}

enum Before {
    /// Points of the line, and those taken back.
    Line(Vec<Node>, Vec<Node>),
    /// The drawing and its chosen point.
    Points(Box<Drawing>, Option<(usize, usize)>),
}

impl Default for Pen {
    fn default() -> Self {
        Pen { mode: Mode::Off, mirror: false, brush: Brush::Swell, width: 0.03, smooth: 0.4, ink: None, ended: f64::MIN, before: None }
    }
}

/// What a freehand stroke becomes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Brush {
    Even,
    Swell,
    Filled,
}

#[derive(Default)]
enum Mode {
    #[default]
    Off,
    /// The line so far, in the field's axes; `bending` while the pointer pulls out a handle,
    /// `ending` while the button is down on the last point. `undone`: points taken back, the last one
    /// at the end.
    Lines { nodes: Vec<Node>, undone: Vec<Node>, bending: bool, closing: bool, ending: bool },
    Freehand(Vec<Point>),
    Points(Editing),
}

struct Editing {
    layer: u64,
    /// Contour and node.
    picked: Option<(usize, usize)>,
    grab: Option<Grab>,
}

#[derive(Clone, Copy)]
struct Grab {
    part: Part,
    /// The reflected node, moved along when drawing symmetrically.
    twin: Option<usize>,
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Node,
    Before,
    After,
}

impl Pen {
    pub fn start_lines(&mut self) {
        self.mode = Mode::Lines { nodes: vec![], undone: vec![], bending: false, closing: false, ending: false };
    }

    pub fn start_freehand(&mut self) {
        self.mode = Mode::Freehand(vec![]);
    }

    pub fn edit(&mut self, layer: u64) {
        self.mode = Mode::Points(Editing { layer, picked: None, grab: None });
    }

    pub fn stop(&mut self) {
        self.mode = Mode::Off;
    }

    pub fn is_drawing_lines(&self) -> bool {
        matches!(self.mode, Mode::Lines { .. })
    }

    pub fn is_freehand(&self) -> bool {
        matches!(self.mode, Mode::Freehand(_))
    }

    pub fn is_editing(&self) -> bool {
        matches!(self.mode, Mode::Points(_))
    }

    pub fn is_on(&self) -> bool {
        !matches!(self.mode, Mode::Off)
    }

    /// Takes back the last points of the line being drawn.
    pub fn undo_points(&mut self, n: usize) {
        if let Mode::Lines { nodes, undone, .. } = &mut self.mode {
            undone.extend((0..n).map_while(|_| nodes.pop()));
        }
    }

    pub fn redo_points(&mut self, n: usize) {
        if let Mode::Lines { nodes, undone, .. } = &mut self.mode {
            nodes.extend((0..n).map_while(|_| undone.pop()));
        }
    }

    /// Whether there are points that were taken back.
    pub fn can_redo(&self) -> bool {
        matches!(&self.mode, Mode::Lines { undone, .. } if !undone.is_empty())
    }

    /// A line has at least one point.
    fn has_begun(&self) -> bool {
        matches!(&self.mode, Mode::Lines { nodes, .. } if !nodes.is_empty())
    }

    /// Points of the line being drawn.
    #[cfg(test)]
    pub fn points_so_far(&self) -> usize {
        if let Mode::Lines { nodes, .. } = &self.mode { nodes.len() } else { 0 }
    }
}

/// The field being drawn on and its place on the screen.
#[derive(Clone, Copy)]
struct Frame {
    map: Map,
    field: kurbo::Rect,
    to_doc: Affine,
}

impl Frame {
    fn of(app: &App, map: Map) -> Option<Frame> {
        let out = &app.preview.picture.as_ref()?.output;
        let s = Site::new(&app.studio.doc, out, &app.studio.path);
        Some(Frame { map, field: s.field, to_doc: s.to_doc })
    }

    fn screen(&self, p: Point) -> Pos2 {
        self.map.screen(self.to_doc * p)
    }

    fn point(&self, p: Pos2) -> Point {
        self.to_doc.inverse() * self.map.doc(p)
    }

    /// Length in field units of some screen pixels.
    fn length(&self, px: f32) -> f64 {
        self.point(pos2(px, 0.0)).distance(self.point(pos2(0.0, 0.0)))
    }

    fn geom(&self) -> Geom {
        Geom::rect(self.field)
    }

    fn axis(&self) -> f64 {
        self.field.center().x
    }
}

/// Whether undo is for the line being drawn and not for the design.
pub fn undoes(app: &App) -> bool {
    is_busy(app) && !app.styles.sheet_open() && app.pen.has_begun()
}

/// The same for redo. Without points it is for the design, unless there is nothing to do again in it.
pub fn redoes(app: &App) -> bool {
    is_busy(app) && !app.styles.sheet_open() && (app.pen.has_begun() || app.pen.can_redo() && !app.studio.can_redo())
}

/// Takes back what the press began that is still held: a second finger came down, and the two only
/// move the view.
pub fn take_back(app: &mut App) {
    if let Mode::Freehand(points) = &mut app.pen.mode {
        points.clear();
    }
    match (app.pen.before.take(), &app.pen.mode) {
        (Some(Before::Line(nodes, undone)), Mode::Lines { .. }) => {
            app.pen.mode = Mode::Lines { nodes, undone, bending: false, closing: false, ending: false };
        }
        (Some(Before::Points(d, picked)), Mode::Points(e)) => {
            let layer = e.layer;
            app.pen.mode = Mode::Points(Editing { layer, picked, grab: None });
            if let Some(to) = drawing_mut(app, layer) {
                *to = *d;
            }
        }
        _ => {}
    }
}

/// Keys for the tool in use; true when nothing else should react to the keyboard.
pub fn shortcuts(app: &mut App, ctx: &egui::Context) -> bool {
    if !app.pen.is_on() {
        return false;
    }
    // An open popup and the eyedropper have the plain keys to themselves.
    let plain = !Popup::is_any_open(ctx) && !inks::is_probing(ctx);
    let count = |m: Modifiers, k: Key| ctx.input_mut(|i| i.count_and_consume_key(m, k));
    let hit = |k: Key| plain && count(Modifiers::NONE, k) > 0;
    let done = hit(Key::Enter);
    let leave = hit(Key::Escape);
    let redoes = redoes(app);
    match &app.pen.mode {
        Mode::Lines { .. } => {
            let begun = app.pen.has_begun();
            // Shift first: egui ignores an extra Shift when matching the plain combination.
            if redoes {
                app.pen.redo_points(count(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z));
            }
            let undo = if begun { count(Modifiers::COMMAND, Key::Z) } else { 0 };
            let erase = if plain { count(Modifiers::NONE, Key::Backspace) + count(Modifiers::NONE, Key::Delete) } else { 0 };
            app.pen.undo_points(undo + erase);
            if done {
                finish_lines(app, false);
            } else if leave {
                if begun { app.pen.undo_points(usize::MAX) } else { app.pen.stop() }
            }
            begun
        }
        Mode::Freehand(_) => {
            if done || leave {
                app.pen.stop();
            }
            // Finished strokes are ordinary drawings, so undo works on them as usual.
            false
        }
        Mode::Points(e) => {
            // Without a chosen point they delete what is selected, as always.
            let some = e.picked.is_some();
            if done || leave {
                app.pen.stop();
            } else if some && (hit(Key::Backspace) || hit(Key::Delete)) {
                remove_picked(app);
            }
            false
        }
        Mode::Off => false,
    }
}

/// Whether the canvas belongs to the pen.
pub fn is_busy(app: &App) -> bool {
    app.tool == Tool::Draw && app.pen.is_on()
}

/// Takes the pen up or puts it down. Before a double click goes into arms: it opens what was
/// selected, not what it is about to select. True when the double click began by ending a line and
/// means nothing else.
pub fn begin(app: &mut App, resp: &egui::Response) -> bool {
    keep_to_tool(app);
    if !resp.double_clicked() || app.pen.is_on() || inks::is_probing(&resp.ctx) {
        return false;
    }
    let echo = resp.ctx.input(|i| i.time) - app.pen.ended < 0.5;
    if !echo {
        open_selected(app);
    }
    echo
}

/// The pen is for the Draw tool only.
pub fn keep_to_tool(app: &mut App) {
    if app.tool != Tool::Draw && app.pen.is_on() {
        leave(app);
    }
}

/// Puts the pen away. A line that was begun is kept as a drawing, since it could not be got back.
pub fn leave(app: &mut App) {
    if app.pen.is_drawing_lines() {
        finish_lines(app, false);
        // A step of its own, apart from what is done next.
        app.studio.record();
    }
    app.pen.stop();
}

/// Lets the drawing tools use the canvas. True when they have dealt with the
/// pointer and drawn everything there is to show over the design.
pub fn take_over(app: &mut App, ui: &mut Ui, resp: &egui::Response, map: Map) -> bool {
    if !app.pen.is_on() {
        return false;
    }
    let Some(f) = Frame::of(app, map) else { return true };
    let t = tones(ui);
    let painter = ui.painter_at(resp.rect);
    if app.pen.mirror && !app.pen.is_editing() {
        axis_line(&painter, f, t);
    }
    match &app.pen.mode {
        Mode::Lines { .. } => lines(app, ui, resp, &painter, f),
        Mode::Freehand(_) => freehand(app, ui, resp, &painter, f),
        Mode::Points(_) => points(app, ui, resp, &painter, f),
        Mode::Off => {}
    }
    toolbar(app, ui, resp.rect);
    true
}

/// A double click on a drawing opens its points, on lettering the text panel.
fn open_selected(app: &mut App) {
    match app.studio.selected_layer().map(|l| (l.id, &l.kind, l.locked)) {
        Some((id, LayerKind::Drawing(_), false)) => {
            app.tool = Tool::Draw;
            app.pen.edit(id);
        }
        Some((_, LayerKind::Text(_), _)) => app.tool = Tool::Marks,
        _ => {}
    }
}

fn axis_line(p: &egui::Painter, f: Frame, t: Tones) {
    let (a, b) = (f.screen(Point::new(f.axis(), f.field.y0)), f.screen(Point::new(f.axis(), f.field.y1)));
    p.line_segment([a, b], Stroke::new(3.0, t.on_accent.gamma_multiply(0.6)));
    for s in egui::Shape::dashed_line(&[a, b], Stroke::new(1.5, t.accent), 7.0, 5.0) {
        p.add(s);
    }
}

/// A line that stays visible on any colour.
fn dual(p: &egui::Painter, pts: Vec<Pos2>, t: Tones) {
    if pts.len() > 1 {
        p.add(Shape::line(pts.clone(), Stroke::new(4.5, t.on_accent)));
        p.add(Shape::line(pts, Stroke::new(2.0, t.accent)));
    }
}

fn outline(p: &egui::Painter, c: &Contour, f: Frame, t: Tones) {
    let path = f.to_doc * draw::contour_path(c);
    let mut line: Vec<Pos2> = vec![];
    kurbo::flatten(&path, 0.4 * f.length(1.0).max(1e-3), |el| match el {
        kurbo::PathEl::MoveTo(q) => {
            dual(p, std::mem::take(&mut line), t);
            line.push(f.map.screen(q));
        }
        kurbo::PathEl::LineTo(q) => line.push(f.map.screen(q)),
        kurbo::PathEl::ClosePath => line.extend(line.first().copied()),
        _ => {}
    });
    dual(p, line, t);
}

fn knob(p: &egui::Painter, at: Pos2, round: bool, on: bool, t: Tones) {
    let (fill, line) = if on { (t.accent, t.on_accent) } else { (t.on_accent, t.accent) };
    if round {
        p.circle(at, 5.0, fill, Stroke::new(1.6, line));
    } else {
        p.rect(Rect::from_center_size(at, vec2(9.5, 9.5)), 1.5, fill, Stroke::new(1.6, line), StrokeKind::Middle);
    }
}

fn handle(p: &egui::Painter, from: Pos2, to: Pos2, t: Tones) {
    if from.distance(to) > 1.0 {
        dual(p, vec![from, to], t);
        p.circle(to, 4.0, t.accent, Stroke::new(1.3, t.on_accent));
    }
}

/// Primary button on the canvas itself: just pressed, held, just let go.
struct Press {
    at: Option<Pos2>,
    down: bool,
    pressed: bool,
    released: bool,
}

fn press(app: &App, ui: &Ui, resp: &egui::Response) -> Press {
    // Two fingers move the view, and until the next press nothing else is meant.
    let ours = !app.canvas.pinched;
    let over = resp.contains_pointer();
    // The buttons on the canvas are over it as well, and a press on them is not for the pen.
    let own = resp.is_pointer_button_down_on() || resp.clicked();
    ui.input(|i| {
        let panning = i.key_down(Key::Space);
        Press {
            at: i.pointer.interact_pos().filter(|_| over || i.pointer.primary_down() || i.pointer.primary_released()),
            down: i.pointer.primary_down() && !panning && ours,
            pressed: i.pointer.primary_pressed() && own && !panning && ours,
            released: i.pointer.primary_released() && ours,
        }
    })
}

/// Pulls a new point to the axis, to grid lines, and with Shift to steps of 45° from `last`.
fn snapped(app: &App, ui: &Ui, f: Frame, at: Pos2, last: Option<Point>) -> Point {
    let mut p = f.point(at);
    let near = f.length(7.0);
    if let (Some(l), true) = (last, ui.input(|i| i.modifiers.shift)) {
        let v = p - l;
        let step = std::f64::consts::FRAC_PI_4;
        let a = (v.atan2() / step).round() * step;
        return l + Vec2::new(a.cos(), a.sin()) * v.hypot();
    }
    if app.canvas.grid {
        let pull = |v: f64, from: f64, size: f64| {
            let line = from + ((v - from) / size * 12.0).round() * size / 12.0;
            if (line - v).abs() < near { line } else { v }
        };
        p = Point::new(pull(p.x, f.field.x0, f.field.width()), pull(p.y, f.field.y0, f.field.height()));
    }
    if (app.pen.mirror || app.canvas.snap) && (p.x - f.axis()).abs() < near {
        p.x = f.axis();
    }
    p
}

// ---- The pen ----

fn lines(app: &mut App, ui: &Ui, resp: &egui::Response, painter: &egui::Painter, f: Frame) {
    let t = tones(ui);
    let m = press(app, ui, resp);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
    }
    let Mode::Lines { nodes, undone, bending, closing, ending } = &app.pen.mode else { return };
    let (mut nodes, mut undone, mut bending, mut closing, mut ending) = (nodes.clone(), undone.clone(), *bending, *closing, *ending);
    let last = nodes.last().map(Node::point);
    let target = m.at.map(|at| snapped(app, ui, f, at, last));
    let close = |at: Option<Pos2>, p: Option<&Node>| at.zip(p).is_some_and(|(at, n)| f.screen(n.point()).distance(at) < REACH);
    let on_first = nodes.len() > 1 && close(m.at, nodes.first());
    let mut end = None;
    let before = m.pressed.then(|| Before::Line(nodes.clone(), undone.clone()));
    if m.pressed {
        if on_first {
            (closing, bending) = (true, true);
        } else if close(m.at, nodes.last()) {
            // A second point in the same place would not show. The first one can still be bent.
            (ending, bending) = (nodes.len() > 1, nodes.len() == 1);
        } else if let Some(p) = target {
            nodes.push(Node::corner(p));
            undone.clear();
            bending = true;
        }
    } else if ending {
        // Not before the button is up: the rest of a double click still belongs to the pen.
        if !m.down {
            end = Some(false);
        }
    } else if bending && m.down {
        pull(&mut nodes, closing, target, f.length(5.0));
    } else if bending {
        bending = false;
        if closing {
            end = Some(true);
        }
    }
    if resp.secondary_clicked() && !app.canvas.pinched {
        end = Some(false);
    }
    // The line so far, and where a click would take it.
    let mut shown = nodes.clone();
    if let (Some(p), false, false) = (target, bending, on_first) {
        if !nodes.is_empty() && resp.hovered() {
            shown.push(Node::corner(p));
        }
    }
    let closes = on_first && encloses(&nodes);
    let line = Contour { nodes: shown, closed: closing || closes };
    show_with_reflection(app, painter, &line, f, t);
    for (i, n) in nodes.iter().enumerate() {
        let at = f.screen(n.point());
        if i + 1 == nodes.len() || (closing && i == 0) {
            handle(painter, at, f.screen(n.point() + Vec2::from(n.after)), t);
            handle(painter, at, f.screen(n.point() + Vec2::from(n.before)), t);
        }
        knob(painter, at, n.smooth, i == 0 && closes, t);
    }
    if closes {
        let text = painter.layout_no_wrap("Close the shape".into(), theme::bold(14.0), t.on_accent);
        let label = Rect::from_min_size(f.screen(nodes[0].point()) + vec2(16.0, -36.0), text.size() + vec2(14.0, 6.0));
        painter.rect_filled(label, 6.0, t.accent);
        painter.galley(label.min + vec2(7.0, 3.0), text, t.on_accent);
    }
    app.pen.mode = Mode::Lines { nodes, undone, bending, closing, ending };
    app.pen.before = before.or(app.pen.before.take()).filter(|_| m.down);
    if m.pressed {
        // What happens on the release is due even if that came in the same frame.
        ui.ctx().request_repaint();
    }
    if let Some(closed) = end {
        app.pen.ended = ui.input(|i| i.time);
        finish_lines(app, closed);
    }
}

/// Dragging after a press bends the line at the new point.
fn pull(nodes: &mut [Node], closing: bool, to: Option<Point>, least: f64) {
    let node = if closing { nodes.first_mut() } else { nodes.last_mut() };
    let (Some(n), Some(to)) = (node, to) else { return };
    let v = to - n.point();
    if v.hypot() < least {
        return;
    }
    n.before = (-v.x, -v.y);
    if !closing || n.after == (0.0, 0.0) || n.smooth {
        n.after = (v.x, v.y);
    }
    n.smooth = true;
}

fn show_with_reflection(app: &App, painter: &egui::Painter, c: &Contour, f: Frame, t: Tones) {
    if app.pen.mirror {
        for c in draw::mirrored(c, f.axis(), f.length(7.0)) {
            outline(painter, &c, f, t);
        }
    } else {
        outline(painter, c, f, t);
    }
}

/// Whether an outline through these points has an area once it is closed.
fn encloses(nodes: &[Node]) -> bool {
    let Some(first) = nodes.first().map(Node::point) else { return false };
    let all: Vec<Vec2> = nodes.iter().flat_map(|n| {
        let v = n.point() - first;
        [v, v + Vec2::from(n.before), v + Vec2::from(n.after)]
    }).collect();
    let far = all.iter().copied().max_by(|a, b| a.hypot2().total_cmp(&b.hypot2())).unwrap_or_default();
    all.iter().any(|v| v.cross(far).abs() > far.hypot2() * 1e-3)
}

fn finish_lines(app: &mut App, closed: bool) {
    let Mode::Lines { nodes, .. } = std::mem::take(&mut app.pen.mode) else { return };
    if nodes.len() < 2 {
        return;
    }
    // Filled, a straight line would not show.
    let line = Contour { closed: closed && encloses(&nodes), nodes };
    let Some((field, _)) = site(app) else { return };
    let mut contours = if app.pen.mirror { draw::mirrored(&line, field.center().x, field.width() * 0.012) } else { vec![line.clone()] };
    if contours.iter().all(|c| c.closed && !encloses(&c.nodes)) {
        // Along the middle, where it is its own reflection.
        contours = vec![line];
    }
    add(app, contours, field, None);
}

/// Colour of what is drawn next.
pub fn ink(app: &App) -> Ink {
    app.pen.ink.unwrap_or_else(|| crate::library::Livery::of(app).ink)
}

fn site(app: &App) -> Option<(kurbo::Rect, Affine)> {
    crate::library::with_site(app, |s| (s.field, s.to_doc))
}

/// Puts new outlines on the design. Closed ones are filled, open ones are lines.
fn add(app: &mut App, contours: Vec<Contour>, field: kurbo::Rect, filled: Option<bool>) {
    let geom = Geom::rect(field);
    let filled = filled.unwrap_or_else(|| contours.iter().all(|c| c.closed));
    let mut d = draw::drawing(contours, &geom);
    let ink = ink(app);
    d.fill = filled.then(|| Fill::from(ink));
    if !filled {
        d.stroke.ink = ink;
        d.stroke.width = app.pen.width;
    }
    app.studio.add(Layer::new(LayerKind::Drawing(d)));
}

// ---- The brush ----

fn freehand(app: &mut App, ui: &Ui, resp: &egui::Response, painter: &egui::Painter, f: Frame) {
    let t = tones(ui);
    let m = press(app, ui, resp);
    let unit = f.geom().unit;
    let Mode::Freehand(points) = &mut app.pen.mode else { return };
    if m.pressed {
        points.clear();
    }
    if let (Some(at), true) = (m.at, m.pressed || (m.down && !points.is_empty())) {
        let p = f.point(at);
        if points.last().is_none_or(|l| l.distance(p) > f.length(1.5)) && points.len() < 10_000 {
            points.push(p);
        }
        ui.ctx().request_repaint();
    }
    if m.released && !points.is_empty() {
        let points = std::mem::take(points);
        let line = draw::freehand(&points, unit, app.pen.smooth);
        if line.nodes.len() > 1 {
            finish_stroke(app, line, f);
        }
        return;
    }
    let shown = crate::widgets::color(app.studio.doc.palette.resolve(ink(app)));
    let width = (app.pen.width * unit / f.length(1.0)) as f32;
    let Mode::Freehand(points) = &app.pen.mode else { return };
    let line = Contour { nodes: points.iter().map(|p| Node::corner(*p)).collect(), closed: false };
    if app.pen.brush == Brush::Filled {
        show_with_reflection(app, painter, &line, f, t);
    } else {
        let flip = |p: &Point| Point::new(2.0 * f.axis() - p.x, p.y);
        let sides: &[bool] = if app.pen.mirror { &[false, true] } else { &[false] };
        for reflected in sides {
            let pts: Vec<Pos2> = points.iter().map(|p| f.screen(if *reflected { flip(p) } else { *p })).collect();
            if app.pen.brush == Brush::Swell {
                quill(painter, &pts, width * QUILL as f32, shown);
            } else {
                painter.add(Shape::line(pts, Stroke::new(width.clamp(1.0, 200.0), shown)));
            }
        }
    }
    if let (Some(at), true) = (m.at, resp.hovered()) {
        ui.ctx().set_cursor_icon(CursorIcon::None);
        painter.circle(at, (width / 2.0).max(2.0), shown.gamma_multiply(0.6), Stroke::new(1.5, t.on_accent));
        painter.circle_stroke(at, (width / 2.0).max(2.0) + 1.5, Stroke::new(1.0, Color32::from_black_alpha(140)));
    }
}

/// The stroke so far as it would become: thin at its ends, `width` where it is widest.
fn quill(p: &egui::Painter, pts: &[Pos2], width: f32, color: Color32) {
    let total: f32 = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
    let half = |s: f32| (width / 2.0 * draw::swell((s / total.max(1e-3)).into()) as f32).clamp(0.5, 150.0);
    let mut s = 0.0;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let side = (b - a).normalized().rot90();
        let from = side * half(s);
        s += a.distance(b);
        let to = side * half(s);
        p.add(Shape::convex_polygon(vec![a + from, b + to, b - to, a - from], color, Stroke::NONE));
        // Fills the notch between two pieces.
        p.circle_filled(b, half(s), color);
    }
}

fn finish_stroke(app: &mut App, line: Contour, f: Frame) {
    let geom = f.geom();
    let near = geom.unit * 0.02;
    let reflect = |c: Contour| if app.pen.mirror { draw::mirrored(&c, f.axis(), near) } else { vec![c] };
    let (contours, filled) = match app.pen.brush {
        Brush::Even => (reflect(line), false),
        Brush::Filled => {
            let mut all = reflect(line);
            all.iter_mut().for_each(|c| c.closed = true);
            (all, true)
        }
        Brush::Swell => {
            let body = |c: &Contour| draw::swelling(c, app.pen.width * geom.unit * QUILL);
            (reflect(line).iter().map(body).filter(|c| c.nodes.len() > 2).collect(), true)
        }
    };
    if !contours.is_empty() {
        add(app, contours, f.field, Some(filled));
        // The next stroke is a new layer on top, not a change to this one.
        app.studio.selection = crate::studio::Selection::None;
    }
}

// ---- Editing points ----

fn drawing_mut(app: &mut App, id: u64) -> Option<&mut Drawing> {
    match app.studio.doc.find_layer_mut(id).filter(|l| !l.locked).map(|l| &mut l.kind) {
        Some(LayerKind::Drawing(d)) => Some(d),
        _ => None,
    }
}

/// The outlines of a drawing, which from now on has them instead of the settings of a star or box.
fn contours_mut(app: &mut App, id: u64) -> Option<&mut Vec<Contour>> {
    let d = drawing_mut(app, id)?;
    if !matches!(d.figure, Figure::Shape { .. }) {
        d.figure = Figure::Shape { contours: draw::contours(&d.figure) };
    }
    if let Figure::Shape { contours } = &mut d.figure { Some(contours) } else { None }
}

fn points(app: &mut App, ui: &Ui, resp: &egui::Response, painter: &egui::Painter, f: Frame) {
    let t = tones(ui);
    let m = press(app, ui, resp);
    let alt = ui.input(|i| i.modifiers.alt);
    let double = resp.double_clicked() && !app.canvas.pinched;
    let mirror = app.pen.mirror;
    let Mode::Points(e) = &app.pen.mode else { return };
    let (id, mut picked, mut grab) = (e.layer, e.picked, e.grab);
    let still_selected = app.studio.selection == crate::studio::Selection::Layer(id);
    let Some(d) = drawing_mut(app, id).filter(|_| still_selected) else {
        app.pen.stop();
        return;
    };
    let was = m.pressed.then(|| Before::Points(Box::new(d.clone()), picked));
    let place = draw::placement(&d.transform, &f.geom());
    // A star stays a star, with its number of points, until something is really changed.
    let before = draw::contours(&d.figure);
    let mut contours = before.clone();
    picked = picked.filter(|&(c, n)| contours.get(c).is_some_and(|c| n < c.nodes.len()));
    let screen = |p: Point| f.screen(place * p);
    let local = |at: Pos2| place.inverse() * f.point(at);
    let hover = m.at.and_then(|at| under_pointer(&contours, picked, at, &screen));

    if double {
        if let Some(Target::Part(c, n, Part::Node)) = hover {
            toggle_node(&mut contours[c], n, mirror);
            picked = Some((c, n));
        }
        grab = None;
    } else if m.pressed {
        grab = None;
        match hover {
            Some(Target::Part(c, n, part)) => {
                picked = Some((c, n));
                grab = Some(Grab { part, twin: twin(&contours[c], n).filter(|_| mirror) });
            }
            Some(Target::Side(c, side, t)) => {
                let reflected = contours[c].side(side).map(|s| kurbo::ParamCurve::eval(&s, t)).map(|p| Point::new(-p.x, p.y));
                if let Some(mut n) = contours[c].insert(side, t) {
                    // The reflected side gets a point as well, so that both halves stay alike.
                    if let Some(p) = reflected.filter(|p| mirror && p.x.abs() > 0.01) {
                        if let Some((s, t, _)) = contours[c].nearest(p).filter(|near| near.2 < 0.01) {
                            if contours[c].insert(s, t).is_some_and(|other| other <= n) {
                                n += 1;
                            }
                        }
                    }
                    picked = Some((c, n));
                    grab = Some(Grab { part: Part::Node, twin: twin(&contours[c], n).filter(|_| mirror) });
                }
            }
            None => picked = None,
        }
    } else if let (Some(g), Some((c, n)), Some(at), true) = (grab, picked, m.at, m.down) {
        // Small movements during a click do not count.
        let moved = ui.input(|i| i.pointer.is_decidedly_dragging());
        if moved && place.determinant().abs() > 1e-9 {
            drag(&mut contours[c], n, g, local(at), alt);
        }
    }
    let shown = contours.clone();
    if contours != before {
        d.figure = Figure::Shape { contours };
    }
    if m.released && grab.take().is_some() {
        draw::normalise(d, &f.geom());
    }

    for c in &shown {
        outline(painter, &c.map(place), f, t);
    }
    if let Some((c, n)) = picked {
        let node = &shown[c].nodes[n];
        let p = node.point();
        for h in [node.before, node.after] {
            handle(painter, screen(p), screen(p + Vec2::from(h)), t);
        }
    }
    for (ci, c) in shown.iter().enumerate() {
        for (ni, n) in c.nodes.iter().enumerate() {
            knob(painter, screen(n.point()), n.smooth, picked == Some((ci, ni)), t);
        }
    }
    if let (Some(Target::Side(c, s, at)), false) = (hover, m.down) {
        if let Some(seg) = shown[c].side(s) {
            let p = screen(kurbo::ParamCurve::eval(&seg, at));
            painter.circle(p, 7.0, t.accent, Stroke::new(1.5, t.on_accent));
            painter.text(p, Align2::CENTER_CENTER, icons::PLUS, theme::icon(11.0), t.on_accent);
        }
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(match hover {
            Some(Target::Part(..)) => CursorIcon::Move,
            Some(Target::Side(..)) => CursorIcon::Copy,
            None => CursorIcon::Default,
        });
    }
    app.pen.mode = Mode::Points(Editing { layer: id, picked, grab });
    app.pen.before = was.or(app.pen.before.take()).filter(|_| m.down);
}

#[derive(Clone, Copy)]
enum Target {
    Part(usize, usize, Part),
    /// Contour, side, position on the side.
    Side(usize, usize, f64),
}

fn under_pointer(contours: &[Contour], picked: Option<(usize, usize)>, at: Pos2, screen: &dyn Fn(Point) -> Pos2) -> Option<Target> {
    let near = |p: Point| screen(p).distance(at);
    if let Some((c, n)) = picked {
        let node = &contours[c].nodes[n];
        for (h, part) in [(node.after, Part::After), (node.before, Part::Before)] {
            if h != (0.0, 0.0) && near(node.point() + Vec2::from(h)) < REACH {
                return Some(Target::Part(c, n, part));
            }
        }
    }
    let nodes = contours.iter().enumerate().flat_map(|(c, k)| k.nodes.iter().enumerate().map(move |(n, node)| (c, n, node.point())));
    let best = nodes.map(|(c, n, p)| (near(p), c, n)).min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((d, c, n)) = best {
        if d < REACH {
            return Some(Target::Part(c, n, Part::Node));
        }
    }
    // Sides are compared on the screen, where the pointer is.
    let to_screen = |c: &Contour| {
        let s = |p: Point| {
            let q = screen(p);
            Point::new(q.x.into(), q.y.into())
        };
        let nodes = c.nodes.iter().map(|n| {
            let p = s(n.point());
            let h = |h: (f64, f64)| {
                let v = s(n.point() + Vec2::from(h)) - p;
                (v.x, v.y)
            };
            Node { at: (p.x, p.y), before: h(n.before), after: h(n.after), smooth: n.smooth }
        });
        Contour { nodes: nodes.collect(), closed: c.closed }
    };
    let at = Point::new(at.x.into(), at.y.into());
    let near = contours.iter().enumerate().filter_map(|(c, k)| to_screen(k).nearest(at).map(|(s, t, d)| (d, c, s, t)));
    near.min_by(|a, b| a.0.total_cmp(&b.0)).filter(|n| n.0 < 7.0).map(|(_, c, s, t)| Target::Side(c, s, t))
}

/// The node opposite to `n` about the figure's own upright axis.
fn twin(c: &Contour, n: usize) -> Option<usize> {
    let p = c.nodes.get(n)?.point();
    if p.x.abs() < 0.008 {
        return Some(n);
    }
    let q = Point::new(-p.x, p.y);
    let near = c.nodes.iter().enumerate().map(|(i, k)| (k.point().distance(q), i)).filter(|(d, i)| *i != n && *d < 0.03);
    near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|n| n.1)
}

fn drag(c: &mut Contour, n: usize, g: Grab, to: Point, alt: bool) {
    let on_axis = g.twin == Some(n);
    let node = &mut c.nodes[n];
    let v = to - node.point();
    match g.part {
        Part::Node => node.at = (if on_axis { 0.0 } else { to.x }, to.y),
        Part::Before | Part::After => {
            if alt {
                node.smooth = false;
            }
            let (this, other) = if g.part == Part::After { (&mut node.after, &mut node.before) } else { (&mut node.before, &mut node.after) };
            *this = (v.x, v.y);
            if on_axis {
                *other = (-v.x, v.y);
                node.smooth = v.y.abs() < v.x.abs() * 0.02;
            } else if node.smooth && *other != (0.0, 0.0) {
                let len = Vec2::from(*other).hypot() / v.hypot().max(1e-9);
                *other = (-v.x * len, -v.y * len);
            }
        }
    }
    let node = c.nodes[n];
    if let Some(t) = g.twin.filter(|t| *t != n && *t < c.nodes.len()) {
        c.nodes[t] = reflected(node);
    }
}

fn remove_picked(app: &mut App) {
    let mirror = app.pen.mirror;
    let Mode::Points(e) = &mut app.pen.mode else { return };
    let (id, Some((c, n))) = (e.layer, e.picked.take()) else { return };
    let Some(contours) = contours_mut(app, id) else { return };
    let Some(k) = contours.get_mut(c).filter(|k| n < k.nodes.len()) else { return };
    let mut gone = vec![n];
    gone.extend(twin(k, n).filter(|t| mirror && *t != n));
    gone.sort_unstable();
    gone.iter().rev().for_each(|&i| {
        k.nodes.remove(i);
    });
    contours.retain(|k| k.nodes.len() > 1);
    if contours.is_empty() {
        app.studio.delete_selected();
        app.pen.stop();
    }
}

/// Corner or curve. When drawing symmetrically the reflected point becomes the same.
fn toggle_node(c: &mut Contour, n: usize, mirror: bool) {
    let twin = twin(c, n).filter(|t| mirror && *t != n);
    c.toggle_smooth(n);
    if let (Some(t), Some(node)) = (twin, c.nodes.get(n).copied()) {
        c.nodes[t] = reflected(node);
    }
}

fn reflected(n: Node) -> Node {
    let flip = |p: (f64, f64)| (-p.0, p.1);
    Node { at: flip(n.at), before: flip(n.after), after: flip(n.before), smooth: n.smooth }
}

fn toggle_picked(app: &mut App) {
    let mirror = app.pen.mirror;
    let Mode::Points(Editing { layer, picked: Some((c, n)), .. }) = app.pen.mode else { return };
    if let Some(k) = contours_mut(app, layer).and_then(|all| all.get_mut(c)) {
        toggle_node(k, n, mirror);
    }
}

// ---- Toolbar ----

fn toolbar(app: &mut App, ui: &Ui, area: Rect) {
    let hint = match &app.pen.mode {
        Mode::Lines { nodes, .. } => match nodes.len() {
            0 => "Click to place the first point",
            1 => "Click for a corner, drag for a curve",
            _ => "Click the first point to close, or press Enter to end the line",
        },
        Mode::Freehand(_) => "Draw with the button held down",
        Mode::Points(e) if e.picked.is_some() => "Drag the point or its handles. Double-click: corner or curve",
        Mode::Points(_) => "Drag a point, or click the outline to add one",
        Mode::Off => return,
    };
    // Below the ruler and the way back from nested arms.
    let rulers = if app.canvas.rulers { canvas::RULER } else { 0.0 };
    let crumbs = if app.studio.path.is_empty() { 0.0 } else { canvas::CRUMBS };
    let at = pos2(area.center().x, area.min.y + 10.0 + rulers + crumbs);
    egui::Area::new(egui::Id::unique("pen bar")).order(egui::Order::Middle).pivot(Align2::CENTER_TOP).fixed_pos(at).show(ui.ctx(), |ui| {
        let t = tones(ui);
        egui::Frame::new().fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(9.0).inner_margin(egui::Margin::symmetric(12, 5)).show(ui, |ui| {
            // In a narrow window the hint gets a line of its own.
            let narrow = area.width() < 640.0;
            if narrow {
                ui.add(egui::Label::new(hint).extend());
            }
            ui.horizontal(|ui| {
                if !narrow {
                    ui.add(egui::Label::new(hint).extend());
                    ui.add_space(4.0);
                }
                toggle(ui, &mut app.pen.mirror, icons::FLIP_HORIZONTAL, "Symmetrical: the other half follows");
                match &mut app.pen.mode {
                    Mode::Lines { nodes, undone, .. } => {
                        if icon_button_if(ui, icons::ARROW_U_UP_LEFT, "Take back the last point (Backspace)", !nodes.is_empty()).clicked() {
                            undone.extend(nodes.pop());
                        }
                    }
                    Mode::Points(e) => {
                        let some = e.picked.is_some();
                        if icon_button_if(ui, icons::BEZIER_CURVE, "Corner or curve", some).clicked() {
                            toggle_picked(app);
                        }
                        if icon_button_if(ui, icons::TRASH, "Remove the point (Delete)", some).clicked() {
                            remove_picked(app);
                        }
                    }
                    _ => {}
                }
                if primary(ui, "Done").clicked() {
                    if app.pen.is_drawing_lines() {
                        finish_lines(app, false);
                    }
                    app.pen.stop();
                }
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> Contour {
        Contour { nodes: [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|p| Node::corner(Point::from(p))).to_vec(), closed: true }
    }

    #[test]
    fn twins_move_together() {
        let mut c = square();
        assert_eq!(twin(&c, 0), Some(1));
        drag(&mut c, 0, Grab { part: Part::Node, twin: Some(1) }, Point::new(-0.3, -0.7), false);
        assert_eq!((c.nodes[0].at, c.nodes[1].at), ((-0.3, -0.7), (0.3, -0.7)));
        drag(&mut c, 0, Grab { part: Part::After, twin: Some(1) }, Point::new(-0.2, -0.8), false);
        assert!((c.nodes[1].before.0 + c.nodes[0].after.0).abs() < 1e-9 && (c.nodes[1].before.1 - c.nodes[0].after.1).abs() < 1e-9);
    }

    #[test]
    fn smooth_points_keep_their_handles_in_line() {
        let mut c = square();
        c.nodes[2] = Node::curve(Point::new(0.5, 0.5), Vec2::new(0.1, 0.0));
        drag(&mut c, 2, Grab { part: Part::After, twin: None }, Point::new(0.5, 0.9), false);
        let n = c.nodes[2];
        assert!((n.before.0).abs() < 1e-9 && (n.before.1 + 0.1).abs() < 1e-9);
        drag(&mut c, 2, Grab { part: Part::After, twin: None }, Point::new(0.9, 0.5), true);
        assert!(!c.nodes[2].smooth && (c.nodes[2].before.1 + 0.1).abs() < 1e-9);
    }

    #[test]
    fn the_pointer_finds_points_before_sides() {
        let c = [square()];
        let screen = |p: Point| pos2(p.x as f32 * 100.0, p.y as f32 * 100.0);
        assert!(matches!(under_pointer(&c, None, pos2(-48.0, -50.0), &screen), Some(Target::Part(0, 0, Part::Node))));
        assert!(matches!(under_pointer(&c, None, pos2(0.0, -48.0), &screen), Some(Target::Side(0, 0, t)) if (t - 0.5).abs() < 0.01));
        assert!(under_pointer(&c, None, pos2(0.0, 0.0), &screen).is_none());
    }

    #[test]
    fn corners_and_curves_stay_symmetrical() {
        let mut c = Contour { nodes: [(0.0, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|p| Node::corner(p.into())).to_vec(), closed: true };
        toggle_node(&mut c, 0, true);
        assert!(c.nodes[0].smooth && !c.nodes[1].smooth, "{c:?}");
        toggle_node(&mut c, 2, true);
        assert!(c.nodes[1].smooth && c.nodes[1] == reflected(c.nodes[2]), "{c:?}");
        toggle_node(&mut c, 1, false);
        assert!(!c.nodes[1].smooth && c.nodes[2].smooth);
    }

    #[test]
    fn only_outlines_with_an_area_can_be_closed() {
        let line = |p: &[(f64, f64)]| p.iter().map(|p| Node::corner((*p).into())).collect::<Vec<_>>();
        assert!(!encloses(&[]) && !encloses(&line(&[(1.0, 1.0)])) && !encloses(&line(&[(1.0, 1.0), (5.0, 9.0)])));
        assert!(!encloses(&line(&[(1.0, 1.0), (2.0, 2.0), (5.0, 5.0)])));
        assert!(encloses(&line(&[(1.0, 1.0), (2.0, 5.0), (5.0, 5.0)])));
        let mut bent = line(&[(0.0, 0.0), (5.0, 0.0)]);
        bent[0].after = (0.0, 3.0);
        assert!(encloses(&bent));
    }
}
