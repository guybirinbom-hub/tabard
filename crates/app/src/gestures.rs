//! Keeps quick gestures apart. When a frame takes long, a press, a movement and the release come in
//! together, and egui then sees neither a click nor a drag. It also takes the last place of the
//! pointer for the one where the button went down or up. So events are given out in portions: the
//! pointer is always where the button was used, a drag is seen before it ends, and it has ended
//! before a key acts.

use eframe::egui::{Context, Event, Pos2, RawInput};

/// Movement that makes a press a drag, as in egui.
const DRAG: f32 = 6.0;

#[derive(Default)]
pub struct Gestures {
    /// Events for the next frames.
    waiting: Vec<Event>,
    /// Where the button went down, while it is down.
    from: Option<Pos2>,
    /// The drag has been seen for at least a frame.
    is_drag: bool,
}

impl Gestures {
    pub fn portion(&mut self, ctx: &Context, input: &mut RawInput) {
        self.waiting.append(&mut input.events);
        input.events = self.next();
        if !self.waiting.is_empty() {
            ctx.request_repaint();
        }
    }

    fn next(&mut self) -> Vec<Event> {
        let mut used = None;
        let mut far = false;
        for (n, e) in self.waiting.iter().enumerate() {
            match *e {
                Event::PointerMoved(p) => {
                    if used.is_some_and(|at| at != p) {
                        return self.first(n);
                    }
                    far |= self.from.is_some_and(|f| f.distance(p) > DRAG);
                }
                Event::PointerButton { pos, pressed: true, .. } => {
                    (self.from, self.is_drag) = (Some(pos), false);
                    used = Some(pos);
                }
                Event::PointerButton { pos, pressed: false, .. } => {
                    let dragged = far || self.from.is_some_and(|f| f.distance(pos) > DRAG);
                    if dragged && !self.is_drag {
                        // A frame with the pointer there and the button still down.
                        self.waiting.insert(n, Event::PointerMoved(pos));
                        self.is_drag = used.is_none();
                        return self.first(if self.is_drag { n + 1 } else { n });
                    }
                    self.from = None;
                    used = Some(pos);
                }
                // What a key does must not be undone by the end of the drag before it.
                Event::Key { pressed: true, .. } | Event::Text(_) | Event::Copy | Event::Cut | Event::Paste(_) if used.is_some() => return self.first(n),
                _ => {}
            }
        }
        self.is_drag |= far;
        std::mem::take(&mut self.waiting)
    }

    fn first(&mut self, n: usize) -> Vec<Event> {
        let rest = self.waiting.split_off(n);
        std::mem::replace(&mut self.waiting, rest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{self, pos2, vec2, Modifiers, PointerButton, Rect, Sense};

    fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    }

    /// What two neighbouring areas notice when all of this happens within one frame: per frame the
    /// number of the area, "drag", "drop" or "click", and where the pointer is.
    fn seen(events: Vec<Event>) -> Vec<(usize, &'static str, Pos2)> {
        let ctx = Context::default();
        let mut g = Gestures::default();
        let mut log = vec![];
        let mut incoming = vec![vec![], vec![], events];
        incoming.resize(12, vec![]);
        for events in incoming {
            let mut input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 200.0))), events, ..Default::default() };
            g.portion(&ctx, &mut input);
            let mut out = ctx.run_ui(input, |ui| {
                for n in 0..2 {
                    let r = ui.interact(Rect::from_min_size(pos2(200.0 * n as f32, 0.0), vec2(200.0, 200.0)), egui::Id::unique(n), Sense::click_and_drag());
                    let at = r.interact_pointer_pos().unwrap_or_default();
                    for (is, what) in [(r.drag_started(), "drag"), (r.drag_stopped(), "drop"), (r.clicked(), "click")] {
                        if is {
                            log.push((n, what, at));
                        }
                    }
                }
            });
            out.textures_delta.clear();
        }
        assert!(g.waiting.is_empty());
        log
    }

    #[test]
    fn quick_gestures_are_noticed() {
        let (a, b, c) = (pos2(50.0, 50.0), pos2(300.0, 90.0), pos2(20.0, 180.0));
        let moved = Event::PointerMoved;
        // Out of one area into the other and on, before anything is drawn.
        let flick = vec![moved(a), button(a, true), moved(pos2(120.0, 60.0)), moved(b), button(b, false), moved(c)];
        assert_eq!(seen(flick), [(0, "drag", b), (0, "drop", b)]);
        // Without a word of the way.
        assert_eq!(seen(vec![moved(a), button(a, true), button(b, false)]), [(0, "drag", b), (0, "drop", b)]);
        let twice = vec![moved(a), button(a, true), moved(b), button(b, false), button(b, true), moved(c), button(c, false)];
        assert_eq!(seen(twice), [(0, "drag", b), (0, "drop", b), (1, "drag", c), (1, "drop", c)]);
        assert_eq!(seen(vec![moved(a), button(a, true), button(a, false), moved(b)]), [(0, "click", a)]);
    }

    #[test]
    fn other_events_do_not_wait() {
        let mut g = Gestures::default();
        let a = pos2(50.0, 50.0);
        g.waiting = vec![Event::PointerMoved(a), button(a, true), button(a, false), Event::Copy];
        assert_eq!((g.next().len(), g.next().len()), (3, 1));
        g.waiting = vec![button(a, true)];
        assert_eq!(g.next().len(), 1);
        g.waiting = vec![Event::PointerMoved(a + vec2(20.0, 0.0)), Event::PointerMoved(a + vec2(40.0, 0.0))];
        assert_eq!(g.next().len(), 2);
        g.waiting = vec![Event::PointerMoved(a + vec2(50.0, 0.0)), button(a + vec2(50.0, 0.0), false)];
        assert_eq!(g.next().len(), 2);
    }
}
