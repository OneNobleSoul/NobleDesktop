//! The drawings of all cursors except for the pixel style, on a grid of 32 units.
//!
//! A style consists of a pointer and a small emblem. The other roles use the forms everybody
//! knows from Windows and carry the emblem, so a heart cursor still shows a hand over links.

use super::raster::{point, Drawing, Paint, Point, Shape};
use super::CursorRole;
use crate::model::CursorShape;

const CENTER: Point = point(16.0, 16.0);
/// Tip of all pointers that point to the upper left.
const TIP: Point = point(2.6, 2.4);

/// Draws one role. `turn` is the position of the animation, 0.0..1.0.
pub fn drawing(style: CursorShape, role: CursorRole, turn: f32) -> Drawing {
    match role {
        CursorRole::Arrow => pointer(style),
        CursorRole::Hand => hand(style),
        CursorRole::Text => text(style),
        CursorRole::Wait => wait(style, turn),
        CursorRole::Busy => small_pointer(style).with(spinner(point(23.8, 23.8), 4.8, 1.2, turn)),
        CursorRole::Cross => cross(style),
        CursorRole::No => no(),
        CursorRole::SizeNs => resize(style, 90.0),
        CursorRole::SizeWe => resize(style, 0.0),
        CursorRole::SizeNwse => resize(style, 45.0),
        CursorRole::SizeNesw => resize(style, -45.0),
        CursorRole::SizeAll => resize_all(style),
        CursorRole::Up => up(style),
        CursorRole::Help => small_pointer(style).with(question_mark(point(24.0, 21.0))),
    }
}

// Pointers --------------------------------------------------------------------

fn pointer(style: CursorShape) -> Drawing {
    match style {
        CursorShape::Heart => heart_pointer(),
        CursorShape::Star => star_pointer(),
        CursorShape::Paw => paw_pointer(),
        CursorShape::Dot => dot_pointer(),
        CursorShape::Crosshair => crosshair_pointer(),
        CursorShape::Blade => blade_pointer(),
        CursorShape::System | CursorShape::Arrow | CursorShape::Pixel => Drawing::new(TIP).fill(arrow()),
    }
}

/// A simpler pointer that leaves room for a second symbol at the lower right.
fn small_pointer(style: CursorShape) -> Drawing {
    let center = point(10.8, 10.8);
    match style {
        CursorShape::Dot => Drawing::new(center).fill(Shape::circle(center, 4.6)),
        CursorShape::Crosshair => {
            let ticks = [0.0, 90.0, 180.0, 270.0].map(|a| Shape::line([center + Point::polar(a, 5.4), center + Point::polar(a, 7.4)], 0.9));
            Drawing::new(center)
                .fill(Shape::arc(center, 5.4, 0.0, 360.0, 0.9))
                .fill_all(ticks)
                .fill(Shape::circle(center, 1.3))
        }
        CursorShape::Paw => Drawing::new(TIP)
            .fill(arrow())
            .scaled(0.6, TIP)
            .fill_all(paw(point(9.2, 23.8), 11.6, -12.0)),
        CursorShape::Star | CursorShape::Blade => pointer(style).scaled(0.62, TIP),
        _ => pointer(style).scaled(0.7, TIP),
    }
}

fn arrow() -> Shape {
    Shape::area([point(3.4, 3.6), point(3.4, 24.6), point(9.2, 19.2), point(18.6, 18.6)], 1.0)
}

/// The tip of a heart is a natural pointer when it points to the upper left.
fn heart_pointer() -> Drawing {
    let size = 26.0;
    let center = TIP + Point::polar(45.0, 17.0 * size / 32.0);
    Drawing::new(TIP).fill(heart(center, size, 135.0))
}

/// One spike is longer than the others and shows where the click lands.
fn star_pointer() -> Drawing {
    let center = point(15.6, 15.4);
    let mut points = star_points(center, 11.4, 5.4, 225.0);
    points[0] = TIP + point(0.6, 0.6);
    Drawing::new(TIP).fill(Shape::area(points, 0.7))
}

fn paw_pointer() -> Drawing {
    Drawing::new(TIP)
        .fill(arrow())
        .scaled(0.62, TIP)
        .fill_all(paw(point(21.6, 22.0), 14.5, -20.0))
}

fn dot_pointer() -> Drawing {
    Drawing::new(CENTER)
        .fill(Shape::arc(CENTER, 9.6, 0.0, 360.0, 0.9))
        .fill(Shape::circle(CENTER, 3.6))
}

fn crosshair_pointer() -> Drawing {
    let ticks = [0.0, 90.0, 180.0, 270.0].map(|a| Shape::line([CENTER + Point::polar(a, 5.2), CENTER + Point::polar(a, 12.6)], 0.9));
    Drawing::new(CENTER)
        .fill(Shape::arc(CENTER, 8.6, 0.0, 360.0, 0.9))
        .fill_all(ticks)
        .fill(Shape::circle(CENTER, 1.5))
}

fn blade_pointer() -> Drawing {
    // Along the blade and across it, seen from the tip.
    let at = |along: f32, across: f32| TIP + point(0.3, 0.3) + point(along, across).turned(45.0);
    let edge = [at(0.0, 0.0), at(6.0, -2.9), at(20.6, -2.5), at(20.6, 2.5), at(6.0, 2.9)];
    let shadow = [at(0.6, 0.0), at(6.0, 2.9), at(20.6, 2.5), at(20.6, 0.0)];
    Drawing::new(TIP)
        .add(Paint::Soft, Shape::line([at(23.0, 0.0), at(29.0, 0.0)], 1.5))
        .fill(Shape::area(edge, 0.2))
        .add(Paint::Soft, Shape::area(shadow, 0.0))
        .fill(Shape::line([at(20.6, -6.0), at(22.0, -3.0), at(22.0, 3.0), at(20.6, 6.0)], 1.2))
        .fill(Shape::circle(at(31.0, 0.0), 2.0))
}

// Emblems ---------------------------------------------------------------------

/// The small symbol of a style, about `size` units wide.
fn emblem(style: CursorShape, center: Point, size: f32) -> Vec<Shape> {
    match style {
        CursorShape::Heart => vec![heart(center + point(0.0, -size * 0.04), size, 0.0)],
        CursorShape::Star => vec![Shape::area(
            star_points(center + point(0.0, size * 0.04), size * 0.5, size * 0.23, -90.0),
            size * 0.04,
        )],
        CursorShape::Paw => paw(center, size * 1.08, 0.0),
        CursorShape::Dot => vec![Shape::circle(center, size * 0.32)],
        CursorShape::Crosshair => {
            let half = size * 0.36;
            let bar = |step: Point| Shape::line([center - step, center + step], size * 0.09);
            vec![bar(point(half, 0.0)), bar(point(0.0, half))]
        }
        CursorShape::Blade => {
            let (w, h) = (size * 0.3, size * 0.52);
            let corners = [point(0.0, -h), point(w, 0.0), point(0.0, h), point(-w, 0.0)];
            vec![Shape::area(corners.map(|p| center + p), 0.1)]
        }
        CursorShape::System | CursorShape::Arrow | CursorShape::Pixel => Vec::new(),
    }
}

/// `size` is the width. Without a turn the tip points down.
fn heart(center: Point, size: f32, turn: f32) -> Shape {
    let at = |i: i32| {
        let t = (i as f32 * 10.0).to_radians();
        let x = 16.0 * t.sin().powi(3);
        let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
        center + point(x, -y).turned(turn) * (size / 32.0)
    };
    Shape::area((0..36).map(at).collect::<Vec<_>>(), 0.0)
}

/// Five spikes and the corners between them, the first spike in direction `start`.
fn star_points(center: Point, outer: f32, inner: f32, start: f32) -> Vec<Point> {
    (0..10)
        .map(|i| center + Point::polar(start + i as f32 * 36.0, if i % 2 == 0 { outer } else { inner }))
        .collect()
}

fn paw(center: Point, size: f32, turn: f32) -> Vec<Shape> {
    let at = |x: f32, y: f32| center + point(x, y).turned(turn) * size;
    let toe = |x: f32, y: f32, tilt: f32| Shape::ellipse(at(x, y), size * 0.2, size * 0.29, turn + tilt);
    let pad = [at(0.0, 0.02), at(0.2, 0.27), at(0.1, 0.33), at(-0.1, 0.33), at(-0.2, 0.27)];
    vec![
        Shape::area(pad, size * 0.1),
        toe(-0.4, -0.02, -24.0),
        toe(-0.145, -0.28, -8.0),
        toe(0.145, -0.28, 8.0),
        toe(0.4, -0.02, 24.0),
    ]
}

// Other roles -----------------------------------------------------------------

fn hand(style: CursorShape) -> Drawing {
    let finger = |x: f32, top: f32| Shape::line([point(x, top), point(x, 19.0)], 2.05);
    let palm = [
        point(9.6, 17.0),
        point(26.0, 17.0),
        point(26.0, 22.6),
        point(23.4, 27.4),
        point(13.4, 27.4),
        point(9.6, 22.4),
    ];
    let gap = |x: f32, top: f32| Shape::line([point(x, top), point(x, 17.6)], 0.4);
    let hand = Drawing::new(point(11.4, 3.2))
        .fill(Shape::line([point(5.6, 16.8), point(10.6, 23.0)], 2.0))
        .fill(finger(11.4, 5.2))
        .fill(finger(16.0, 12.6))
        .fill(finger(20.6, 13.4))
        .fill(finger(25.0, 14.8))
        .fill(Shape::area(palm, 1.2))
        .add(Paint::Ink, gap(13.7, 12.2))
        .add(Paint::Ink, gap(18.3, 13.0))
        .add(Paint::Ink, gap(22.8, 14.2));
    let cut_out = emblem(style, point(18.0, 23.2), 7.0);
    cut_out.into_iter().fold(hand, |hand, shape| hand.add(Paint::Ink, shape))
}

fn text(style: CursorShape) -> Drawing {
    let end = |sign: f32| {
        let at = |x: f32, y: f32| CENTER + point(x, y * sign);
        [
            Shape::line([at(-4.2, -12.0), at(-1.4, -11.4), at(0.0, -9.6)], 0.95),
            Shape::line([at(4.2, -12.0), at(1.4, -11.4), at(0.0, -9.6)], 0.95),
        ]
    };
    Drawing::new(CENTER)
        .fill_all(end(1.0))
        .fill_all(end(-1.0))
        .fill(Shape::line([point(16.0, 6.4), point(16.0, 25.6)], 0.95))
        .fill_all(emblem(style, point(24.4, 23.4), 8.0))
}

fn wait(style: CursorShape, turn: f32) -> Drawing {
    let beat = 1.0 + 0.09 * (turn * std::f32::consts::TAU).sin();
    spinner(CENTER, 10.8, 1.8, turn).fill_all(emblem(style, CENTER, 10.0 * beat))
}

/// A ring with a bright part that runs around.
fn spinner(center: Point, radius: f32, line: f32, turn: f32) -> Drawing {
    Drawing::new(center)
        .add(Paint::Soft, Shape::arc(center, radius, 0.0, 360.0, line))
        .fill(Shape::arc(center, radius, turn * 360.0 - 90.0, 110.0, line))
}

fn cross(style: CursorShape) -> Drawing {
    let arms = [0.0, 90.0, 180.0, 270.0].map(|a| Shape::line([CENTER + Point::polar(a, 4.2), CENTER + Point::polar(a, 12.8)], 0.95));
    Drawing::new(CENTER)
        .fill_all(arms)
        .fill(Shape::circle(CENTER, 1.0))
        .fill_all(emblem(style, point(25.0, 25.0), 7.6))
}

fn no() -> Drawing {
    let corner = Point::polar(45.0, 10.2);
    Drawing::new(CENTER)
        .fill(Shape::arc(CENTER, 10.4, 0.0, 360.0, 2.0))
        .fill(Shape::line([CENTER - corner, CENTER + corner], 1.8))
}

/// An arrowhead with its tip `reach` units to the right of the centre, turned by `angle`.
fn arrowhead(style: CursorShape, reach: f32, size: f32, angle: f32) -> Shape {
    let corners = match style {
        CursorShape::Blade => vec![point(0.0, 0.0), point(-1.75, -0.8), point(-1.2, 0.0), point(-1.75, 0.8)],
        _ => vec![point(0.0, 0.0), point(-1.05, -1.0), point(-1.05, 1.0)],
    };
    let round = if style == CursorShape::Blade { 0.1 } else { 0.8 };
    let place = |p: Point| CENTER + (point(reach - round, 0.0) + p * size).turned(angle);
    Shape::area(corners.into_iter().map(place).collect::<Vec<_>>(), round)
}

fn resize(style: CursorShape, angle: f32) -> Drawing {
    let shaft = Point::polar(angle, 7.5);
    Drawing::new(CENTER)
        .fill(Shape::line([CENTER - shaft, CENTER + shaft], 1.4))
        .fill(arrowhead(style, 13.6, 5.4, angle))
        .fill(arrowhead(style, 13.6, 5.4, angle + 180.0))
        .badge(emblem(style, CENTER, 9.0))
}

fn resize_all(style: CursorShape) -> Drawing {
    let mut drawing = Drawing::new(CENTER);
    for angle in [0.0, 90.0, 180.0, 270.0] {
        drawing = drawing
            .fill(Shape::line([CENTER, CENTER + Point::polar(angle, 9.0)], 1.3))
            .fill(arrowhead(style, 13.8, 4.2, angle));
    }
    drawing.badge(emblem(style, CENTER, 8.6))
}

fn up(style: CursorShape) -> Drawing {
    let tip = point(16.0, 2.6);
    let head = match style {
        CursorShape::Blade => Shape::area([point(16.0, 2.8), point(23.0, 15.0), point(16.0, 11.4), point(9.0, 15.0)], 0.1),
        _ => Shape::area([point(16.0, 3.8), point(23.2, 12.0), point(8.8, 12.0)], 1.0),
    };
    let emblem = emblem(style, point(16.0, 24.2), 10.0);
    let end = if emblem.is_empty() { 26.8 } else { 20.0 };
    Drawing::new(tip)
        .fill(Shape::line([point(16.0, 10.0), point(16.0, end)], 2.2))
        .fill(head)
        .badge(emblem)
}

fn question_mark(center: Point) -> Drawing {
    let mut hook: Vec<Point> = (0..=11)
        .map(|i| center + point(0.0, -3.0) + Point::polar(190.0 + i as f32 * 20.0, 3.5))
        .collect();
    hook.extend([center + point(0.2, 1.4), center + point(0.0, 3.0)]);
    Drawing::new(center)
        .fill(Shape::line(hook, 1.25))
        .fill(Shape::circle(center + point(0.0, 7.0), 1.5))
}
