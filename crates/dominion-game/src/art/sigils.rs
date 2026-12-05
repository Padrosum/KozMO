//! Deity seals and signature-miracle icons, drawn from data on a [`Canvas`].

use super::canvas::{p, regular_polygon, Canvas, Rgba, P};
use dominion_content::SigilSpec;
use dominion_sim::SignatureMiracle;

const INK: Rgba = Rgba::new(0.035, 0.03, 0.075, 0.92);

/// Points of a `{points/step}` star polygon, one closed path per cycle.
fn star_paths(center: P, radius: f32, points: usize, step: usize, rotation: f32) -> Vec<Vec<P>> {
    let verts = regular_polygon(center, radius, points, rotation);
    let mut visited = vec![false; points];
    let mut paths = Vec::new();
    for start in 0..points {
        if visited[start] {
            continue;
        }
        let mut path = Vec::new();
        let mut i = start;
        while !visited[i] {
            visited[i] = true;
            path.push(verts[i]);
            i = (i + step) % points;
        }
        paths.push(path);
    }
    paths
}

/// Draws a deity seal: halo, dark medallion, frame, rings, rays, star and core.
pub fn draw_sigil(spec: &SigilSpec, color: Rgba, size: usize) -> Canvas {
    let mut c = Canvas::new(size, size);
    let s = size as f32;
    let o = c.center();
    let r = s * 0.40;
    let thin = (s * 0.012).max(1.0);
    let bold = (s * 0.024).max(1.4);
    let rot = spec.rotation;
    let bright = color.mix(Rgba::WHITE, 0.35);

    c.glow(o, s * 0.5, color.with_alpha(0.45));
    c.disc(o, r * 1.04, INK);

    if spec.frame_sides == 0 {
        c.ring(o, r, bold, bright);
    } else {
        let frame = regular_polygon(o, r * 1.03, spec.frame_sides as usize, rot);
        c.polyline(&frame, true, bold, bright);
    }
    c.ring(o, r * 0.9, thin, color.with_alpha(0.55));
    for k in 0..spec.rings {
        c.ring(
            o,
            r * (0.8 - 0.09 * f32::from(k)),
            thin,
            color.with_alpha(0.4),
        );
    }
    for i in 0..spec.orbit_dots {
        let at = P::polar(o, r * 0.9, rot + f32::from(i) / f32::from(spec.orbit_dots));
        c.disc(at, s * 0.02, bright);
    }
    for i in 0..spec.rays {
        let t = rot + (f32::from(i) + 0.5) / f32::from(spec.rays);
        c.line(
            P::polar(o, r * 0.2, t),
            P::polar(o, r * 0.7, t),
            thin,
            color.with_alpha(0.7),
        );
    }

    let points = spec.star_points as usize;
    let star_r = r * 0.62;
    c.polygon(
        &regular_polygon(o, star_r, points, rot),
        color.with_alpha(0.16),
    );
    for path in star_paths(o, star_r, points, spec.star_step.max(1) as usize, rot) {
        c.polyline(&path, true, bold, bright);
    }

    c.glow(o, r * 0.35, Rgba::WHITE.with_alpha(0.35));
    if spec.crescent {
        c.disc(o, r * 0.17, bright);
        c.disc(p(o.x + r * 0.08, o.y - r * 0.05), r * 0.14, INK);
    } else {
        c.disc(o, r * 0.12, Rgba::WHITE.mix(color, 0.2));
    }
    c
}

/// Draws the icon of a signature miracle: a tinted glyph on a dark medallion.
pub fn draw_signature_icon(miracle: SignatureMiracle, color: Rgba, size: usize) -> Canvas {
    let mut c = Canvas::new(size, size);
    let s = size as f32;
    let o = c.center();
    let r = s * 0.42;
    let w = (s * 0.05).max(1.5);
    let glyph = color.mix(Rgba::WHITE, 0.45);

    c.glow(o, s * 0.5, color.with_alpha(0.35));
    c.disc(o, r, INK);
    c.ring(o, r, (s * 0.03).max(1.0), color);

    let g = r * 0.62; // glyph radius
    match miracle {
        SignatureMiracle::EchoOfAwakening => {
            c.disc(o, g * 0.18, glyph);
            for k in 1..=3 {
                let rr = g * (0.3 + 0.24 * k as f32);
                c.arc(
                    o,
                    rr,
                    w * 0.8,
                    0.05,
                    0.45,
                    glyph.with_alpha(1.1 - 0.25 * k as f32),
                );
                c.arc(
                    o,
                    rr,
                    w * 0.8,
                    0.55,
                    0.95,
                    glyph.with_alpha(1.1 - 0.25 * k as f32),
                );
            }
        }
        SignatureMiracle::IronCrownCampaign => {
            let (y0, y1, half) = (o.y + g * 0.45, o.y - g * 0.55, g * 0.85);
            let crown = [
                p(o.x - half, y0),
                p(o.x - half, y1 + g * 0.35),
                p(o.x - half * 0.5, o.y - g * 0.05),
                p(o.x, y1),
                p(o.x + half * 0.5, o.y - g * 0.05),
                p(o.x + half, y1 + g * 0.35),
                p(o.x + half, y0),
            ];
            c.polygon(&crown, glyph);
            c.line(
                p(o.x - half, y0 + g * 0.2),
                p(o.x + half, y0 + g * 0.2),
                w,
                glyph,
            );
        }
        SignatureMiracle::BlackScythe => {
            let blade = p(o.x - g * 0.1, o.y - g * 0.25);
            let cut = p(o.x + g * 0.15, o.y - g * 0.05);
            let (br, cr) = (g * 0.8, g * 0.72);
            c.fill_sdf(p(0.0, 0.0), p(s, s), glyph, |q| {
                let d1 = ((q.x - blade.x).powi(2) + (q.y - blade.y).powi(2)).sqrt() - br;
                let d2 = ((q.x - cut.x).powi(2) + (q.y - cut.y).powi(2)).sqrt() - cr;
                d1.max(-d2).max(q.y - o.y - g * 0.1)
            });
            c.line(
                p(o.x - g * 0.55, o.y + g * 0.95),
                p(o.x + g * 0.25, o.y - g * 0.15),
                w,
                glyph,
            );
        }
        SignatureMiracle::VerdantSanctuary => {
            let (a, b) = (p(o.x - g * 0.45, o.y), p(o.x + g * 0.45, o.y));
            let lr = g * 0.95;
            c.fill_sdf(p(0.0, 0.0), p(s, s), glyph.with_alpha(0.85), |q| {
                let d1 = ((q.x - a.x).powi(2) + (q.y - a.y).powi(2)).sqrt() - lr;
                let d2 = ((q.x - b.x).powi(2) + (q.y - b.y).powi(2)).sqrt() - lr;
                d1.max(d2)
            });
            c.line(p(o.x, o.y + g * 0.95), p(o.x, o.y - g * 0.7), w * 0.7, INK);
            for k in 0..3 {
                let y = o.y + g * (0.35 - 0.35 * k as f32);
                c.line(p(o.x, y), p(o.x - g * 0.3, y - g * 0.25), w * 0.5, INK);
                c.line(p(o.x, y), p(o.x + g * 0.3, y - g * 0.25), w * 0.5, INK);
            }
        }
        SignatureMiracle::GoldenCompass => {
            let hinge = p(o.x, o.y - g * 0.85);
            let (la, lb) = (
                p(o.x - g * 0.6, o.y + g * 0.85),
                p(o.x + g * 0.6, o.y + g * 0.85),
            );
            c.line(hinge, la, w, glyph);
            c.line(hinge, lb, w, glyph);
            c.arc(hinge, g * 1.15, w * 0.6, 0.42, 0.58, glyph.with_alpha(0.8));
            c.disc(hinge, g * 0.17, glyph);
            c.ring(o, g * 0.95, w * 0.4, glyph.with_alpha(0.4));
        }
        SignatureMiracle::EdictOfTheSun => {
            c.disc(o, g * 0.42, glyph);
            for i in 0..12 {
                let t = i as f32 / 12.0;
                let len = if i % 2 == 0 { 0.98 } else { 0.78 };
                c.line(
                    P::polar(o, g * 0.58, t),
                    P::polar(o, g * len, t),
                    w * 0.7,
                    glyph,
                );
            }
        }
        SignatureMiracle::VoidRift => {
            c.ring(o, g * 0.8, w * 0.8, glyph.with_alpha(0.75));
            let crack = [
                p(o.x - g * 0.15, o.y - g * 0.95),
                p(o.x + g * 0.12, o.y - g * 0.35),
                p(o.x - g * 0.18, o.y + g * 0.05),
                p(o.x + g * 0.15, o.y + g * 0.45),
                p(o.x - g * 0.05, o.y + g * 0.95),
            ];
            c.polyline(&crack, false, w * 1.4, glyph);
            c.polyline(&crack, false, w * 0.5, INK);
        }
        SignatureMiracle::Clockwork => {
            let teeth = 10;
            let outline: Vec<P> = (0..teeth * 4)
                .map(|i| {
                    let rr = if (i / 2) % 2 == 0 { g * 0.95 } else { g * 0.72 };
                    P::polar(o, rr, i as f32 / (teeth * 4) as f32)
                })
                .collect();
            c.polygon(&outline, glyph);
            c.disc(o, g * 0.38, INK);
            c.line(o, P::polar(o, g * 0.3, 0.0), w * 0.6, glyph);
            c.line(o, P::polar(o, g * 0.22, 0.3), w * 0.6, glyph);
        }
        SignatureMiracle::WebOfWhispers => {
            for i in 0..6 {
                let t = i as f32 / 6.0;
                c.line(o, P::polar(o, g, t), w * 0.45, glyph.with_alpha(0.85));
            }
            for k in 1..=3 {
                let ring = regular_polygon(o, g * 0.32 * k as f32, 6, 0.0);
                c.polyline(&ring, true, w * 0.45, glyph.with_alpha(0.85));
            }
            c.disc(P::polar(o, g * 0.64, 0.17), g * 0.13, glyph);
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use dominion_content::{deity_lore, PANTHEON_ARCHETYPES};

    fn ink_coverage(c: &Canvas) -> f32 {
        let mut sum = 0.0;
        for y in 0..c.height {
            for x in 0..c.width {
                sum += c.alpha_at(x, y);
            }
        }
        sum / (c.width * c.height) as f32
    }

    #[test]
    fn star_paths_cover_every_vertex_once() {
        let paths = star_paths(p(0.0, 0.0), 1.0, 6, 2, 0.0);
        assert_eq!(paths.len(), 2, "{{6/2}} is two triangles");
        assert_eq!(paths.iter().map(Vec::len).sum::<usize>(), 6);
    }

    #[test]
    fn every_sigil_and_icon_renders_distinct_visible_images() {
        let mut fingerprints = Vec::new();
        for archetype in PANTHEON_ARCHETYPES {
            let lore = deity_lore(archetype);
            let sigil = draw_sigil(&lore.sigil, Rgba::from_hex("#9B7BFF"), 96);
            let icon = draw_signature_icon(lore.signature, Rgba::from_hex("#9B7BFF"), 64);
            for img in [&sigil, &icon] {
                let cov = ink_coverage(img);
                assert!(cov > 0.2 && cov < 0.95, "{archetype:?} coverage {cov}");
            }
            let bytes = sigil.to_rgba8();
            assert!(
                !fingerprints.contains(&bytes),
                "{archetype:?} sigil duplicates another"
            );
            fingerprints.push(bytes);
        }
    }
}
