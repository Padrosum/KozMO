//! Procedural nebula backdrop: layered fractal value noise plus a sparse star field.

use super::canvas::{Canvas, Rgba};

fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841)
        ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0x00ff_ffff) as f32 / 0x00ff_ffff as f32
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn value_noise(x: f32, y: f32, seed: u32) -> f32 {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (tx, ty) = (smooth(x - x.floor()), smooth(y - y.floor()));
    let a = hash(xi, yi, seed);
    let b = hash(xi + 1, yi, seed);
    let c = hash(xi, yi + 1, seed);
    let d = hash(xi + 1, yi + 1, seed);
    let top = a + (b - a) * tx;
    let bottom = c + (d - c) * tx;
    top + (bottom - top) * ty
}

/// Fractal Brownian motion in 0..1.
fn fbm(x: f32, y: f32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut freq, mut norm) = (0.0, 0.5, 1.0, 0.0);
    for octave in 0..5 {
        sum += amp * value_noise(x * freq, y * freq, seed + octave);
        norm += amp;
        amp *= 0.5;
        freq *= 2.03;
    }
    sum / norm
}

/// Translucent nebula so the theme's clear colour still shows through gaps.
pub fn draw_nebula(size: usize, seed: u32, palette: [Rgba; 3]) -> Canvas {
    draw_sky(size, seed, palette, 0.34, true)
}

/// Very large, faint, starless cloud layer behind the nebula, so zooming out
/// never reveals an empty edge.
pub fn draw_far_sky(size: usize, seed: u32, palette: [Rgba; 3]) -> Canvas {
    draw_sky(size, seed, palette, 0.2, false)
}

fn draw_sky(size: usize, seed: u32, palette: [Rgba; 3], strength: f32, stars: bool) -> Canvas {
    let mut c = Canvas::new(size, size);
    let scale = 4.2 / size as f32;
    let half = size as f32 / 2.0;
    for y in 0..size {
        for x in 0..size {
            let (fx, fy) = (x as f32 * scale, y as f32 * scale);
            // Domain warp gives the clouds a swirling, filament-like shape.
            let wx = fx + 1.6 * fbm(fx + 3.1, fy - 1.7, seed + 11);
            let wy = fy + 1.6 * fbm(fx - 5.2, fy + 2.3, seed + 23);
            let dx = (x as f32 - half) / half;
            let dy = (y as f32 - half) / half;
            // Round fade that reaches zero before the texture edge: the square
            // outline of the sprite must never be visible.
            let r = (dx * dx + dy * dy).sqrt();
            let vignette = smooth(((1.0 - r) / 0.45).clamp(0.0, 1.0));
            for (layer, color) in palette.iter().enumerate() {
                let n = fbm(
                    wx + layer as f32 * 7.3,
                    wy - layer as f32 * 4.1,
                    seed + 101 * layer as u32,
                );
                let density = ((n - 0.47) * 3.2).clamp(0.0, 1.0);
                let a = density * density * strength * vignette;
                if a > 0.003 {
                    c.blend(x, y, *color, a);
                }
            }
            let star = hash(x as i32, y as i32, seed + 999);
            if stars && star > 0.9975 && vignette > 0.0 {
                let twinkle = (star - 0.9975) / 0.0025;
                c.blend(x, y, Rgba::WHITE, (0.35 + 0.65 * twinkle) * vignette);
            }
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nebula_is_deterministic_and_partly_transparent() {
        let palette = [
            Rgba::from_hex("#6D28D9"),
            Rgba::from_hex("#0E7490"),
            Rgba::from_hex("#B45309"),
        ];
        let a = draw_nebula(64, 7, palette).to_rgba8();
        let b = draw_nebula(64, 7, palette).to_rgba8();
        assert_eq!(a, b);
        let alphas: Vec<u8> = a.chunks(4).map(|px| px[3]).collect();
        assert!(alphas.contains(&0));
        assert!(alphas.iter().any(|&v| v > 40));
        // Corners and edge midpoints are fully transparent: no visible square.
        for (x, y) in [(0, 0), (63, 0), (0, 63), (63, 63), (32, 0), (0, 32)] {
            assert_eq!(a[(y * 64 + x) * 4 + 3], 0, "edge pixel {x},{y}");
        }
    }
}
