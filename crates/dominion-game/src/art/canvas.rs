//! Tiny anti-aliased software rasterizer used to draw every procedural image.
//!
//! Shapes are described by signed distance functions (negative inside). Coverage
//! is `clamp(0.5 - distance, 0, 1)`, which gives one pixel of anti-aliasing.
//! Pixels are stored premultiplied so layered translucent strokes blend cleanly.

use std::f32::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// Parses `#RRGGBB`; falls back to soft violet for malformed input.
    pub fn from_hex(hex: &str) -> Self {
        let digits = hex.trim_start_matches('#');
        let channel = |i: usize| {
            digits
                .get(i..i + 2)
                .and_then(|s| u8::from_str_radix(s, 16).ok())
                .map(|v| f32::from(v) / 255.0)
        };
        match (channel(0), channel(2), channel(4)) {
            (Some(r), Some(g), Some(b)) if digits.len() == 6 => Self::new(r, g, b, 1.0),
            _ => Self::new(0.61, 0.48, 1.0, 1.0),
        }
    }

    pub fn with_alpha(self, a: f32) -> Self {
        Self { a, ..self }
    }

    pub fn mix(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self::new(
            self.r + (other.r - self.r) * t,
            self.g + (other.g - self.g) * t,
            self.b + (other.b - self.b) * t,
            self.a + (other.a - self.a) * t,
        )
    }

    pub const WHITE: Self = Self::new(1.0, 1.0, 1.0, 1.0);
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct P {
    pub x: f32,
    pub y: f32,
}

pub const fn p(x: f32, y: f32) -> P {
    P { x, y }
}

impl P {
    pub fn polar(center: P, radius: f32, turns: f32) -> P {
        let a = turns * TAU - TAU / 4.0; // turn 0 points up
        p(center.x + radius * a.cos(), center.y + radius * a.sin())
    }

    fn sub(self, o: P) -> P {
        p(self.x - o.x, self.y - o.y)
    }

    fn dot(self, o: P) -> f32 {
        self.x * o.x + self.y * o.y
    }

    fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
}

pub fn dist_segment(q: P, a: P, b: P) -> f32 {
    let ab = b.sub(a);
    let denom = ab.dot(ab);
    let t = if denom > 0.0 {
        (q.sub(a).dot(ab) / denom).clamp(0.0, 1.0)
    } else {
        0.0
    };
    q.sub(p(a.x + ab.x * t, a.y + ab.y * t)).len()
}

/// Signed distance to a closed polygon (even-odd rule), negative inside.
pub fn sd_polygon(q: P, pts: &[P]) -> f32 {
    let n = pts.len();
    if n < 3 {
        return f32::MAX;
    }
    let mut d = f32::MAX;
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (pts[i], pts[j]);
        d = d.min(dist_segment(q, a, b));
        if (a.y > q.y) != (b.y > q.y) && q.x < (b.x - a.x) * (q.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        j = i;
    }
    if inside {
        -d
    } else {
        d
    }
}

pub fn regular_polygon(center: P, radius: f32, sides: usize, rotation: f32) -> Vec<P> {
    (0..sides)
        .map(|i| P::polar(center, radius, rotation + i as f32 / sides as f32))
        .collect()
}

pub struct Canvas {
    pub width: usize,
    pub height: usize,
    /// Premultiplied RGBA.
    px: Vec<[f32; 4]>,
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            px: vec![[0.0; 4]; width * height],
        }
    }

    pub fn center(&self) -> P {
        p(self.width as f32 / 2.0, self.height as f32 / 2.0)
    }

    pub fn blend(&mut self, x: usize, y: usize, color: Rgba, coverage: f32) {
        let a = (color.a * coverage).clamp(0.0, 1.0);
        if a <= 0.0 {
            return;
        }
        let dst = &mut self.px[y * self.width + x];
        let keep = 1.0 - a;
        dst[0] = color.r * a + dst[0] * keep;
        dst[1] = color.g * a + dst[1] * keep;
        dst[2] = color.b * a + dst[2] * keep;
        dst[3] = a + dst[3] * keep;
    }

    /// Fills the area where `sdf` is negative inside the given bounding box.
    pub fn fill_sdf(&mut self, min: P, max: P, color: Rgba, sdf: impl Fn(P) -> f32) {
        let x0 = (min.x.floor().max(0.0)) as usize;
        let y0 = (min.y.floor().max(0.0)) as usize;
        let x1 = (max.x.ceil().max(0.0) as usize).min(self.width);
        let y1 = (max.y.ceil().max(0.0) as usize).min(self.height);
        for y in y0..y1 {
            for x in x0..x1 {
                let d = sdf(p(x as f32 + 0.5, y as f32 + 0.5));
                let coverage = (0.5 - d).clamp(0.0, 1.0);
                if coverage > 0.0 {
                    self.blend(x, y, color, coverage);
                }
            }
        }
    }

    fn bounds(&self) -> (P, P) {
        (p(0.0, 0.0), p(self.width as f32, self.height as f32))
    }

    pub fn disc(&mut self, c: P, r: f32, color: Rgba) {
        self.fill_sdf(
            p(c.x - r - 1.0, c.y - r - 1.0),
            p(c.x + r + 1.0, c.y + r + 1.0),
            color,
            |q| q.sub(c).len() - r,
        );
    }

    pub fn ring(&mut self, c: P, r: f32, width: f32, color: Rgba) {
        let e = r + width + 1.0;
        self.fill_sdf(p(c.x - e, c.y - e), p(c.x + e, c.y + e), color, |q| {
            (q.sub(c).len() - r).abs() - width / 2.0
        });
    }

    /// Arc from `t0` to `t1` turns (clockwise from the top), with round caps.
    pub fn arc(&mut self, c: P, r: f32, width: f32, t0: f32, t1: f32, color: Rgba) {
        let e = r + width + 1.0;
        let (a, b) = (P::polar(c, r, t0), P::polar(c, r, t1));
        self.fill_sdf(p(c.x - e, c.y - e), p(c.x + e, c.y + e), color, |q| {
            let v = q.sub(c);
            let turns = ((v.y.atan2(v.x) + TAU / 4.0) / TAU).rem_euclid(1.0);
            let within = (turns - t0).rem_euclid(1.0) <= (t1 - t0).rem_euclid(1.0);
            if within {
                (v.len() - r).abs() - width / 2.0
            } else {
                q.sub(a).len().min(q.sub(b).len()) - width / 2.0
            }
        });
    }

    pub fn line(&mut self, a: P, b: P, width: f32, color: Rgba) {
        let e = width + 1.0;
        let min = p(a.x.min(b.x) - e, a.y.min(b.y) - e);
        let max = p(a.x.max(b.x) + e, a.y.max(b.y) + e);
        self.fill_sdf(min, max, color, |q| dist_segment(q, a, b) - width / 2.0);
    }

    pub fn polyline(&mut self, pts: &[P], closed: bool, width: f32, color: Rgba) {
        let (min, max) = self.bounds();
        let segments: Vec<(P, P)> = pts
            .windows(2)
            .map(|w| (w[0], w[1]))
            .chain(closed.then(|| (pts[pts.len() - 1], pts[0])))
            .collect();
        self.fill_sdf(min, max, color, |q| {
            segments
                .iter()
                .map(|&(a, b)| dist_segment(q, a, b))
                .fold(f32::MAX, f32::min)
                - width / 2.0
        });
    }

    pub fn polygon(&mut self, pts: &[P], color: Rgba) {
        let (min, max) = self.bounds();
        self.fill_sdf(min, max, color, |q| sd_polygon(q, pts));
    }

    /// Soft radial light: alpha falls off quadratically to zero at `r`.
    pub fn glow(&mut self, c: P, r: f32, color: Rgba) {
        let x0 = (c.x - r).floor().max(0.0) as usize;
        let y0 = (c.y - r).floor().max(0.0) as usize;
        let x1 = ((c.x + r).ceil().max(0.0) as usize).min(self.width);
        let y1 = ((c.y + r).ceil().max(0.0) as usize).min(self.height);
        for y in y0..y1 {
            for x in x0..x1 {
                let d = p(x as f32 + 0.5, y as f32 + 0.5).sub(c).len() / r;
                if d < 1.0 {
                    let k = (1.0 - d) * (1.0 - d);
                    self.blend(x, y, color, k);
                }
            }
        }
    }

    /// Straight-alpha sRGB bytes, row-major, suitable for `Rgba8UnormSrgb`.
    pub fn to_rgba8(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.px.len() * 4);
        for &[r, g, b, a] in &self.px {
            let un = |c: f32| {
                if a > 0.0 {
                    (c / a).clamp(0.0, 1.0)
                } else {
                    0.0
                }
            };
            let byte = |v: f32| (v * 255.0 + 0.5) as u8;
            out.extend_from_slice(&[
                byte(un(r)),
                byte(un(g)),
                byte(un(b)),
                byte(a.clamp(0.0, 1.0)),
            ]);
        }
        out
    }

    #[cfg(test)]
    pub fn alpha_at(&self, x: usize, y: usize) -> f32 {
        self.px[y * self.width + x][3]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disc_covers_center_and_leaves_corners_empty() {
        let mut c = Canvas::new(32, 32);
        c.disc(c.center(), 10.3, Rgba::WHITE);
        assert!(c.alpha_at(16, 16) > 0.99);
        assert_eq!(c.alpha_at(0, 0), 0.0);
        let edge = c.alpha_at(26, 16);
        assert!(
            edge > 0.0 && edge < 1.0,
            "edge should be anti-aliased: {edge}"
        );
    }

    #[test]
    fn polygon_sign_and_hex_parsing() {
        let square = [p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 10.0)];
        assert!(sd_polygon(p(5.0, 5.0), &square) < 0.0);
        assert!(sd_polygon(p(15.0, 5.0), &square) > 0.0);
        let c = Rgba::from_hex("#38BDF8");
        assert!((c.r - 0x38 as f32 / 255.0).abs() < 1e-6);
        assert_eq!(Rgba::from_hex("bad").a, 1.0);
    }

    #[test]
    fn export_is_straight_alpha() {
        let mut c = Canvas::new(4, 4);
        c.blend(1, 1, Rgba::new(1.0, 0.0, 0.0, 0.5), 1.0);
        let bytes = c.to_rgba8();
        let i = (4 + 1) * 4;
        assert_eq!(&bytes[i..i + 4], &[255, 0, 0, 128]);
    }
}
