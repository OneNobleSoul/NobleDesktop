//! Small anti-aliased rasteriser. Shapes are described by their distance function,
//! which gives smooth edges and outlines of any width from the same data.

use std::ops::{Add, Mul, Sub};

/// All drawings use a square of this many units, independent of the size in pixels.
pub const GRID: f32 = 32.0;
/// Width of the outline in units.
const OUTLINE: f32 = 1.3;
/// Outlines never get thinner than this many pixels.
const MIN_OUTLINE_PX: f32 = 1.1;

pub type Rgb = [f32; 3];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

pub const fn point(x: f32, y: f32) -> Point {
    Point { x, y }
}

impl Add for Point {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        point(self.x + other.x, self.y + other.y)
    }
}

impl Sub for Point {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        point(self.x - other.x, self.y - other.y)
    }
}

impl Mul<f32> for Point {
    type Output = Self;
    fn mul(self, factor: f32) -> Self {
        point(self.x * factor, self.y * factor)
    }
}

impl Point {
    fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y
    }

    fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// Turns clockwise around the origin.
    pub fn turned(self, degrees: f32) -> Self {
        let (sin, cos) = degrees.to_radians().sin_cos();
        point(self.x * cos - self.y * sin, self.x * sin + self.y * cos)
    }

    /// `0°` points to the right, `90°` down.
    pub fn polar(degrees: f32, radius: f32) -> Self {
        point(radius, 0.0).turned(degrees)
    }
}

/// A closed area or a line. Both are widened by `radius`, which also rounds their corners.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    points: Vec<Point>,
    radius: f32,
    closed: bool,
}

impl Shape {
    pub fn area(points: impl Into<Vec<Point>>, radius: f32) -> Self {
        Self {
            points: points.into(),
            radius,
            closed: true,
        }
    }

    pub fn line(points: impl Into<Vec<Point>>, radius: f32) -> Self {
        Self {
            points: points.into(),
            radius,
            closed: false,
        }
    }

    pub fn circle(center: Point, radius: f32) -> Self {
        Self::line([center], radius)
    }

    /// Part of a circle line, clockwise from `start`.
    pub fn arc(center: Point, radius: f32, start: f32, sweep: f32, line_radius: f32) -> Self {
        let steps = (sweep.abs() / 10.0).ceil().max(1.0) as usize;
        let at = |i| center + Point::polar(start + sweep * i as f32 / steps as f32, radius);
        Self::line((0..=steps).map(at).collect::<Vec<_>>(), line_radius)
    }

    pub fn ellipse(center: Point, width: f32, height: f32, turn: f32) -> Self {
        let at = |i: i32| {
            let p = Point::polar(i as f32 * 15.0, 0.5);
            center + point(p.x * width, p.y * height).turned(turn)
        };
        Self::area((0..24).map(at).collect::<Vec<_>>(), 0.0)
    }

    pub fn grown(mut self, by: f32) -> Self {
        self.radius += by;
        self
    }

    /// Moves every point. `scale` is the factor for the rounding and has to match `change`.
    pub fn map(mut self, scale: f32, change: impl Fn(Point) -> Point) -> Self {
        self.points.iter_mut().for_each(|p| *p = change(*p));
        self.radius *= scale;
        self
    }

    /// Distance to the edge, negative inside.
    fn distance(&self, p: Point) -> f32 {
        let count = self.points.len();
        let mut nearest = f32::INFINITY;
        let mut inside = false;
        // The edge from the last point back to the first one only belongs to areas.
        for i in usize::from(!self.closed && count > 1)..count {
            let (a, b) = (self.points[(i + count - 1) % count], self.points[i]);
            let (edge, to_p) = (b - a, p - a);
            let along = (to_p.dot(edge) / edge.dot(edge).max(f32::MIN_POSITIVE)).clamp(0.0, 1.0);
            nearest = nearest.min((to_p - edge * along).length());
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * edge.x {
                inside = !inside;
            }
        }
        let signed = if self.closed && inside { -nearest } else { nearest };
        signed - self.radius
    }

    /// Corners of the box around the shape.
    fn bounds(&self) -> Bounds {
        let mut min = point(f32::INFINITY, f32::INFINITY);
        let mut max = point(f32::NEG_INFINITY, f32::NEG_INFINITY);
        for p in &self.points {
            min = point(min.x.min(p.x), min.y.min(p.y));
            max = point(max.x.max(p.x), max.y.max(p.y));
        }
        let margin = point(self.radius, self.radius);
        (min - margin, max + margin)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paint {
    /// The colour of the user with a slight gradient.
    Fill,
    /// Between fill and outline, for parts in the background.
    Soft,
    /// The colour of the outline. For details inside of other parts, gets no outline itself.
    Ink,
}

#[derive(Debug, Clone)]
struct Layer {
    shape: Shape,
    paint: Paint,
}

/// Layers from back to front plus the point that clicks.
#[derive(Debug, Clone)]
pub struct Drawing {
    layers: Vec<Layer>,
    pub hot: Point,
}

impl Drawing {
    pub fn new(hot: Point) -> Self {
        Self { layers: Vec::new(), hot }
    }

    pub fn add(mut self, paint: Paint, shape: Shape) -> Self {
        self.layers.push(Layer { shape, paint });
        self
    }

    pub fn fill(self, shape: Shape) -> Self {
        self.add(Paint::Fill, shape)
    }

    pub fn fill_all(self, shapes: impl IntoIterator<Item = Shape>) -> Self {
        shapes.into_iter().fold(self, Self::fill)
    }

    /// Puts shapes on top of others, with a gap in the colour of the outline around them.
    pub fn badge(mut self, shapes: Vec<Shape>) -> Self {
        for shape in &shapes {
            self = self.add(Paint::Ink, shape.clone().grown(OUTLINE));
        }
        self.fill_all(shapes)
    }

    /// Puts another drawing on top and keeps the own hot spot.
    pub fn with(mut self, other: Self) -> Self {
        self.layers.extend(other.layers);
        self
    }

    /// Shrinks everything towards `fixed`.
    pub fn scaled(mut self, scale: f32, fixed: Point) -> Self {
        let change = |p: Point| fixed + (p - fixed) * scale;
        self.layers = self
            .layers
            .into_iter()
            .map(|layer| Layer {
                shape: layer.shape.map(scale, change),
                ..layer
            })
            .collect();
        self.hot = change(self.hot);
        self
    }

    /// Draws into a square of `size` pixels. The result is RGBA with straight alpha, top row first.
    pub fn rasterize(&self, size: u32, colors: &Colors) -> Vec<u8> {
        let scale = size as f32 / GRID;
        let outline = OUTLINE.max(MIN_OUTLINE_PX / scale);
        let layers: Vec<_> = self.layers.iter().map(|layer| (layer, layer.shape.bounds())).collect();
        let light = Light::over(&layers);
        let mut rgba = Vec::with_capacity((size * size * 4) as usize);
        for y in 0..size {
            for x in 0..size {
                let p = point(x as f32 + 0.5, y as f32 + 0.5) * (1.0 / scale);
                rgba.extend(shade(p, &layers, &light, outline, scale, colors));
            }
        }
        rgba
    }
}

type Bounds = (Point, Point);

/// Light that falls from the upper left onto the whole drawing.
struct Light {
    start: f32,
    span: f32,
}

impl Light {
    fn over(layers: &[(&Layer, Bounds)]) -> Self {
        let start = layers.iter().map(|(_, (min, _))| min.x + min.y).fold(f32::INFINITY, f32::min);
        let end = layers.iter().map(|(_, (_, max))| max.x + max.y).fold(f32::NEG_INFINITY, f32::max);
        Self { start, span: end - start }
    }

    /// 0.0 in the upper left corner, 1.0 in the lower right one.
    fn position(&self, p: Point) -> f32 {
        (p.x + p.y - self.start) / self.span
    }
}

fn shade(p: Point, layers: &[(&Layer, Bounds)], light: &Light, outline: f32, scale: f32, colors: &Colors) -> [u8; 4] {
    // Share of the pixel that lies inside, for an edge at this distance.
    let cover = |distance: f32| (0.5 - distance * scale).clamp(0.0, 1.0);
    let reach = outline + 1.0 / scale;
    let mut edge = f32::INFINITY;
    let mut color = colors.ink;
    for (layer, (min, max)) in layers {
        if p.x < min.x - reach || p.y < min.y - reach || p.x > max.x + reach || p.y > max.y + reach {
            continue;
        }
        let distance = layer.shape.distance(p);
        if layer.paint != Paint::Ink {
            edge = edge.min(distance);
        }
        color = mix(color, colors.of(layer.paint, light.position(p)), cover(distance));
    }
    let alpha = to_byte(cover(edge - outline));
    if alpha == 0 {
        return [0; 4];
    }
    let [r, g, b] = color.map(to_byte);
    [r, g, b, alpha]
}

/// Colours of one cursor, each channel 0.0..=1.0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colors {
    pub fill: Rgb,
    pub ink: Rgb,
    /// How much the gradient brightens the upper left and darkens the lower right.
    gradient: (f32, f32),
}

impl Colors {
    /// Takes the outline that stands out more, so the cursor is visible on every background:
    /// either the fill or the outline differs from it.
    pub fn new(fill: Rgb) -> Self {
        const DARK: Rgb = [0.05, 0.06, 0.09];
        const LIGHT: Rgb = [1.0, 1.0, 1.0];
        // The gradient mostly moves away from the outline, otherwise thin lines would fade into it.
        let (ink, gradient) = if contrast(fill, DARK) >= contrast(fill, LIGHT) {
            (DARK, (0.32, 0.14))
        } else {
            (LIGHT, (0.1, 0.3))
        };
        Self { fill, ink, gradient }
    }

    fn of(&self, paint: Paint, light: f32) -> Rgb {
        match paint {
            Paint::Fill => {
                let (brighten, darken) = self.gradient;
                let lit = mix(self.fill, [1.0; 3], brighten * (1.0 - 2.0 * light).clamp(0.0, 1.0));
                mix(lit, [0.0; 3], darken * (2.0 * light - 1.0).clamp(0.0, 1.0))
            }
            Paint::Soft => self.soft(),
            Paint::Ink => self.ink,
        }
    }

    pub fn soft(&self) -> Rgb {
        mix(self.fill, self.ink, 0.5)
    }
}

/// Contrast ratio as defined by WCAG, 1.0..=21.0.
pub fn contrast(a: Rgb, b: Rgb) -> f32 {
    let linear = |c: f32| {
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = |[r, g, b]: Rgb| 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b);
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn mix(from: Rgb, to: Rgb, share: f32) -> Rgb {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * share)
}

pub fn to_byte(channel: f32) -> u8 {
    (channel * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Rgb = [1.0, 0.0, 0.0];

    fn alpha(rgba: &[u8], size: usize, x: usize, y: usize) -> u8 {
        rgba[(y * size + x) * 4 + 3]
    }

    #[test]
    fn distances_are_exact() {
        let square = Shape::area([point(0.0, 0.0), point(10.0, 0.0), point(10.0, 10.0), point(0.0, 10.0)], 0.0);
        assert_eq!(square.distance(point(5.0, 5.0)), -5.0);
        assert_eq!(square.distance(point(13.0, 14.0)), 5.0);
        assert_eq!(square.clone().grown(1.0).distance(point(12.0, 5.0)), 1.0);
        let line = Shape::line([point(0.0, 0.0), point(10.0, 0.0)], 2.0);
        assert_eq!(line.distance(point(5.0, 5.0)), 3.0);
        let open = Shape::line([point(0.0, 0.0), point(10.0, 0.0), point(10.0, 10.0)], 0.0);
        assert_eq!(open.distance(point(0.0, 10.0)), 10.0, "lines have no closing edge");
        assert_eq!(Shape::circle(point(1.0, 1.0), 2.0).distance(point(1.0, 6.0)), 3.0);
    }

    #[test]
    fn edges_are_smooth_and_the_inside_is_solid() {
        let drawing = Drawing::new(point(16.0, 16.0)).fill(Shape::circle(point(16.0, 16.0), 9.0));
        let rgba = drawing.rasterize(32, &Colors::new(RED));
        assert_eq!(rgba.len(), 32 * 32 * 4);
        assert_eq!(alpha(&rgba, 32, 16, 16), 255);
        assert_eq!(alpha(&rgba, 32, 0, 0), 0);
        let partial = rgba.chunks(4).filter(|p| !matches!(p[3], 0 | 255)).count();
        assert!((20..200).contains(&partial), "{partial}");
        assert!(rgba.chunks(4).all(|p| p[3] != 0 || p == [0; 4]), "invisible pixels carry no colour");
    }

    #[test]
    fn outlines_keep_a_minimum_width() {
        let drawing = Drawing::new(point(0.0, 0.0)).fill(Shape::circle(point(16.0, 16.0), 8.0));
        let rgba = drawing.rasterize(16, &Colors::new([1.0; 3]));
        let dark = (0..8)
            .filter(|x| alpha(&rgba, 16, *x, 8) > 200 && rgba[(8 * 16 + x) * 4] < 90)
            .count();
        assert!(dark >= 1);
    }

    #[test]
    fn the_outline_always_stands_out() {
        for value in 0..=255_u8 {
            let grey = [f32::from(value) / 255.0; 3];
            assert!(contrast(grey, Colors::new(grey).ink) > 4.2, "{value}");
        }
        assert_eq!(contrast([1.0; 3], [0.0; 3]).round(), 21.0);
    }
}
