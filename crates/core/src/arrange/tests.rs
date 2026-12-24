use super::*;
use crate::model::Shape;
use crate::shapes;

fn field(kind: &str) -> Geom {
    shapes::geom(&Shape::of(kind))
}

fn lay(kind: &str, n: u32, geom: &Geom, aspect: f64) -> Vec<Place> {
    places(&Arrangement::of(kind, n), &Transform::default(), geom, aspect)
}

#[test]
fn stars_of_the_union() {
    assert_eq!(star_rows(50, 1.41), [6, 5, 6, 5, 6, 5, 6, 5, 6]);
    assert_eq!(star_rows(48, 1.41), [8; 6]);
    for n in 1..=120 {
        assert_eq!(star_rows(n, 1.41).iter().sum::<u32>(), n);
    }
}

#[test]
fn heraldic_rows() {
    assert_eq!(descending(3), [2, 1]);
    assert_eq!(descending(6), [3, 2, 1]);
    assert_eq!(descending(10), [4, 3, 2, 1]);
    assert_eq!(descending(5), [3, 2]);
}

#[test]
fn right_number_of_copies() {
    let g = field("heater");
    for i in ALL.iter().filter(|i| !["single", "semy", "grid", "corners"].contains(&i.id)) {
        for n in [2, 4, 6, 8] {
            assert_eq!(lay(i.id, n, &g, 1.0).len(), n as usize, "{} {n}", i.id);
        }
    }
}

#[test]
fn copies_keep_apart_and_inside() {
    for shape in ["heater", "flag", "lozenge", "pennant"] {
        let g = field(shape);
        for i in ALL.iter().filter(|i| !["single", "semy"].contains(&i.id)) {
            for (n, aspect) in [(3, 1.0), (5, 0.6), (12, 1.7)] {
                let v = lay(i.id, n, &g, aspect);
                let (w, h) = if aspect >= 1.0 { (1.0, 1.0 / aspect) } else { (aspect, 1.0) };
                for (k, p) in v.iter().enumerate() {
                    assert!(g.contains(p.center), "{} {n} on {shape}: copy {k} outside", i.id);
                    for q in &v[k + 1..] {
                        let d = p.center - q.center;
                        let s = (p.size + q.size) / 2.0;
                        // An inscribed diamond is certainly part of the picture.
                        assert!(d.x.abs() / (w * s) + d.y.abs() / (h * s) > 0.99, "{} {n} on {shape} overlap", i.id);
                    }
                }
            }
        }
    }
}

#[test]
fn survives_nonsense() {
    let g = field("heater");
    let odd = [0.0, -1.0, 1e9, f64::NAN, f64::INFINITY, 1e-12];
    for i in ALL.iter().chain([&Info::new("no such thing", "", "")]) {
        for v in odd {
            for count in [0, 1, u32::MAX] {
                let arr = Arrangement { kind: i.id.into(), count, rows: vec![u32::MAX, 0, 3], item: v, spread: v, follow: true, phase: v };
                let t = Transform { x: v, y: v, size: v, stretch: v, rotate: v, ..Default::default() };
                let p = places(&arr, &t, &g, v);
                assert!(p.len() <= MAX as usize);
                assert!(p.iter().all(|p| p.center.is_finite() && p.size.is_finite() && p.size > 0.0), "{} {v}", i.id);
                assert!(frame(&arr, &t, &g, &p).iter().all(|q| q.is_finite()));
            }
        }
    }
}

/// What takes its places from the field is the same wherever its centre is, also turned and mirrored.
#[test]
fn only_layouts_that_move_have_a_place() {
    let g = field("heater");
    for i in ALL {
        let at = |x: f64, y: f64, rotate: f64| places(&Arrangement::of(i.id, 4), &Transform { x, y, size: 0.5, rotate, flip_x: rotate != 0.0, ..Default::default() }, &g, 1.0);
        for rotate in [0.0, 30.0] {
            assert_eq!(at(0.5, 0.5, rotate) != at(0.42, 0.4, rotate), moves(i.id), "{} at {rotate}", i.id);
        }
    }
}
