//! Deity territory borders, painted into a texture that covers the map.
//!
//! Every dominated universe claims a disc of [`TERRITORY_RADIUS`]. Discs of the same
//! deity merge into one realm; where two realms meet, the border runs along the
//! line of equal distance between their nearest universes, so neighbours share a
//! single clean edge. The player's realm gets a sacred double border on its own
//! layer so the map can make it breathe.

use super::canvas::{Canvas, Rgba};

/// World units covered by the territory texture (centred on the origin).
pub const TERRITORY_WORLD_SIZE: f32 = 2000.0;
/// Texture side in pixels (~1.4 world units per pixel).
pub const TERRITORY_TEXTURE_SIZE: usize = 1400;
/// How far a universe's claim reaches, in world units.
pub const TERRITORY_RADIUS: f32 = 82.0;

/// A claimed universe: world position and owning deity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Claim {
    pub x: f32,
    pub y: f32,
    pub owner: u32,
}

#[derive(Clone, Copy)]
struct Nearest {
    d1: f32,
    o1: u32,
    /// Nearest distance among owners other than `o1`.
    d2: f32,
    o2: u32,
}

const NONE: u32 = u32::MAX;

impl Nearest {
    const EMPTY: Self = Self {
        d1: f32::MAX,
        o1: NONE,
        d2: f32::MAX,
        o2: NONE,
    };

    fn add(&mut self, d: f32, o: u32) {
        if o == self.o1 {
            self.d1 = self.d1.min(d);
        } else if d < self.d1 {
            self.d2 = self.d1;
            self.o2 = self.o1;
            self.d1 = d;
            self.o1 = o;
        } else if o == self.o2 || d < self.d2 {
            self.d2 = if o == self.o2 { self.d2.min(d) } else { d };
            self.o2 = o;
        }
    }
}

/// Paints all realms. Returns `(rival_layer, player_layer)`.
pub fn paint_territories(
    claims: &[Claim],
    player: u32,
    color_of: impl Fn(u32) -> Rgba,
) -> (Canvas, Canvas) {
    let n = TERRITORY_TEXTURE_SIZE;
    let unit = TERRITORY_WORLD_SIZE / n as f32; // world units per pixel
    let half = TERRITORY_WORLD_SIZE / 2.0;
    let reach = TERRITORY_RADIUS + 4.0;

    let mut field = vec![Nearest::EMPTY; n * n];
    for claim in claims {
        // Pixel rows grow downwards while world y grows upwards.
        let (cx, cy) = ((claim.x + half) / unit, (half - claim.y) / unit);
        let r = reach / unit;
        let x0 = (cx - r).floor().max(0.0) as usize;
        let y0 = (cy - r).floor().max(0.0) as usize;
        let x1 = ((cx + r).ceil().max(0.0) as usize).min(n);
        let y1 = ((cy + r).ceil().max(0.0) as usize).min(n);
        for py in y0..y1 {
            for px in x0..x1 {
                let dx = (px as f32 + 0.5 - cx) * unit;
                let dy = (py as f32 + 0.5 - cy) * unit;
                field[py * n + px].add((dx * dx + dy * dy).sqrt(), claim.owner);
            }
        }
    }

    // Only the area around claims can be painted.
    let (mut bx0, mut by0, mut bx1, mut by1) = (n, n, 0, 0);
    for claim in claims {
        let (cx, cy) = ((claim.x + half) / unit, (half - claim.y) / unit);
        let r = reach / unit + 1.0;
        bx0 = bx0.min((cx - r).max(0.0) as usize);
        by0 = by0.min((cy - r).max(0.0) as usize);
        bx1 = bx1.max(((cx + r).max(0.0) as usize).min(n));
        by1 = by1.max(((cy + r).max(0.0) as usize).min(n));
    }

    let mut rivals = Canvas::new(n, n);
    let mut mine = Canvas::new(n, n);
    for py in by0..by1 {
        for px in bx0..bx1 {
            let f = field[py * n + px];
            if f.o1 == NONE || f.d1 > reach {
                continue;
            }
            // Distance (world units) from this point to its realm's edge: the outer
            // rim of the claim discs or the bisector towards a rival realm.
            let mut edge = TERRITORY_RADIUS - f.d1;
            if f.o2 != NONE {
                edge = edge.min((f.d2 - f.d1) * 0.5);
            }
            let color = color_of(f.o1);
            let is_player = f.o1 == player;
            let canvas = if is_player { &mut mine } else { &mut rivals };

            // Soft fill that brightens towards the border, like ink pooling at a rim.
            if edge > 0.0 {
                let rim = (1.0 - edge / 22.0).clamp(0.0, 1.0);
                let base = if is_player { 0.085 } else { 0.06 };
                canvas.blend(px, py, color, base + 0.17 * rim * rim);
            }
            // Main border line, centred 2.5 units inside the edge.
            let line = |center: f32, half_w: f32| {
                (1.0 - ((edge - center).abs() - half_w) / (unit * 1.3)).clamp(0.0, 1.0)
            };
            let main = line(2.5, 1.4);
            if main > 0.0 {
                let ink = if is_player {
                    color.mix(Rgba::new(1.0, 0.86, 0.5, 1.0), 0.35)
                } else {
                    color
                };
                canvas.blend(px, py, ink, 0.85 * main);
            }
            // The player's realm carries a second, finer inner line.
            if is_player {
                let inner = line(8.5, 0.6);
                if inner > 0.0 {
                    canvas.blend(px, py, color.mix(Rgba::WHITE, 0.4), 0.55 * inner);
                }
            }
        }
    }
    (rivals, mine)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel_of(x: f32, y: f32) -> (usize, usize) {
        let unit = TERRITORY_WORLD_SIZE / TERRITORY_TEXTURE_SIZE as f32;
        let half = TERRITORY_WORLD_SIZE / 2.0;
        (((x + half) / unit) as usize, ((half - y) / unit) as usize)
    }

    #[test]
    fn nearest_tracks_two_distinct_owners() {
        let mut n = Nearest::EMPTY;
        n.add(10.0, 1);
        n.add(5.0, 2);
        n.add(3.0, 2);
        n.add(7.0, 1);
        assert_eq!((n.o1, n.d1, n.o2, n.d2), (2, 3.0, 1, 7.0));
    }

    #[test]
    fn realms_split_on_the_bisector_and_player_gets_its_own_layer() {
        let claims = [
            Claim {
                x: -60.0,
                y: 0.0,
                owner: 0,
            },
            Claim {
                x: 60.0,
                y: 0.0,
                owner: 3,
            },
        ];
        let (rivals, mine) = paint_territories(&claims, 0, |o| {
            if o == 0 {
                Rgba::new(0.6, 0.5, 1.0, 1.0)
            } else {
                Rgba::new(1.0, 0.3, 0.3, 1.0)
            }
        });
        let (lx, ly) = pixel_of(-60.0, 0.0);
        let (rx, ry) = pixel_of(60.0, 0.0);
        assert!(mine.alpha_at(lx, ly) > 0.0 && rivals.alpha_at(lx, ly) == 0.0);
        assert!(rivals.alpha_at(rx, ry) > 0.0 && mine.alpha_at(rx, ry) == 0.0);
        // Both realms draw a border near the shared edge at x = 0.
        let (bx, by) = pixel_of(-2.5, 0.0);
        assert!(mine.alpha_at(bx, by) > 0.5);
        let (bx, by) = pixel_of(2.5, 0.0);
        assert!(rivals.alpha_at(bx, by) > 0.5);
        // Far away nothing is claimed.
        let (fx, fy) = pixel_of(400.0, 400.0);
        assert_eq!(rivals.alpha_at(fx, fy) + mine.alpha_at(fx, fy), 0.0);
    }
}
