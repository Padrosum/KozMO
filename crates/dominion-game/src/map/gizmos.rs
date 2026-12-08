//! Procedural 2D gizmo rendering for starfields, gateways, overlays and universe nodes.

use super::*;
use crate::plugins::{GameRuntimeState, MapOverlayMode};
use bevy::math::Isometry2d;
use dominion_sim::{GatewayState, UniverseType, PLAYER_DEITY_ID};
use std::f32::consts::{FRAC_PI_4, FRAC_PI_6, PI, TAU};

/// Map colours per stone theme: (ring line, primary, accent, gain, danger).
/// Muted mineral tones so the deity colours of the territories stay the loudest
/// thing on the map.
pub(super) fn theme_map_palette(theme_idx: usize) -> (Color, Color, Color, Color, Color) {
    let gain = Color::srgb_u8(0x8F, 0xAE, 0x74);
    let danger = Color::srgb_u8(0xD9, 0x65, 0x4F);
    let ochre = Color::srgb_u8(0xD4, 0x9A, 0x45);
    match theme_idx % 4 {
        // Bazalt
        0 => (
            Color::srgb_u8(0x3A, 0x33, 0x2A),
            Color::srgb_u8(0xC4, 0xB4, 0x98),
            ochre,
            gain,
            danger,
        ),
        // Obsidyen
        1 => (
            Color::srgb_u8(0x2C, 0x33, 0x3B),
            Color::srgb_u8(0xA9, 0xB4, 0xBE),
            ochre,
            gain,
            danger,
        ),
        // Kil
        2 => (
            Color::srgb_u8(0x44, 0x2C, 0x22),
            Color::srgb_u8(0xD2, 0xA6, 0x86),
            ochre,
            gain,
            danger,
        ),
        // Kireçtaşı
        _ => (
            Color::srgb_u8(0x3B, 0x39, 0x34),
            Color::srgb_u8(0xD6, 0xD0, 0xC2),
            ochre,
            gain,
            danger,
        ),
    }
}

pub(super) fn draw_cosmic_map_gizmos(mut gizmos: Gizmos, runtime: Res<GameRuntimeState>) {
    // Use `runtime.anim_time` so ALL map animations genuinely STOP when the game is paused!
    let t = runtime.anim_time;
    let palette = theme_map_palette(runtime.ui_theme_index);

    draw_rings_and_starfield(&mut gizmos, t, palette);
    draw_gateways(&mut gizmos, &runtime, t, palette);
    draw_universe_nodes(&mut gizmos, &runtime, t, palette);
}

fn draw_rings_and_starfield(
    gizmos: &mut Gizmos,
    t: f32,
    (col_panel_line, _, col_gold, col_turquoise, _): (Color, Color, Color, Color, Color),
) {
    let col_text_secondary = Color::srgb_u8(0xB9, 0xAD, 0x97);

    // 1. Concentric cosmic ring guides and a deterministic, softly twinkling starfield.
    for &radius in &[130.0f32, 265.0, 405.0, 545.0] {
        gizmos
            .circle_2d(
                Isometry2d::IDENTITY,
                radius,
                col_panel_line.with_alpha(0.27),
            )
            .resolution(96);
    }

    // Integer hashing keeps the star positions stable across frames and save replays.
    for i in 0..220u32 {
        let mut hash = i.wrapping_add(0x9E37_79B9);
        hash ^= hash >> 16;
        hash = hash.wrapping_mul(0x7FEB_352D);
        hash ^= hash >> 15;
        hash = hash.wrapping_mul(0x846C_A68B);
        hash ^= hash >> 16;
        let angle = (hash as f32 / u32::MAX as f32) * TAU;
        let radius_hash = hash.rotate_left(13);
        let radius = 34.0 + (radius_hash % 625) as f32;
        let star_pos = Vec2::new(angle.cos() * radius, angle.sin() * radius);
        let size = 0.45 + ((hash >> 8) % 100) as f32 / 100.0;
        let phase = ((hash >> 16) % 628) as f32 / 100.0;
        let twinkle = 0.72 + (t * 0.7 + phase).sin().abs() * 0.28;
        let star_color = match i % 17 {
            0 => col_gold,
            1..=3 => col_turquoise,
            _ => col_text_secondary,
        };
        gizmos.circle_2d(
            Isometry2d::from_translation(star_pos),
            size,
            star_color.with_alpha((0.16 + size * 0.22) * twinkle),
        );

        // Sparse four-point glints add a little scale without turning the map noisy.
        if i % 29 == 0 {
            let glint = 2.0 + size;
            let glint_color = star_color.with_alpha(0.28 * twinkle);
            gizmos.line_2d(
                star_pos + Vec2::new(-glint, 0.0),
                star_pos + Vec2::new(glint, 0.0),
                glint_color,
            );
            gizmos.line_2d(
                star_pos + Vec2::new(0.0, -glint),
                star_pos + Vec2::new(0.0, glint),
                glint_color,
            );
        }
    }

    // Distant, dim stars all the way out to the far sky, so zooming out shows
    // more sky instead of an empty edge.
    for i in 0..420u32 {
        let mut hash = i.wrapping_mul(0x2C1B_3C6D).wrapping_add(0x297A_2D39);
        hash ^= hash >> 15;
        hash = hash.wrapping_mul(0x846C_A68B);
        hash ^= hash >> 16;
        let angle = (hash as f32 / u32::MAX as f32) * TAU;
        let radius = 700.0 + (hash.rotate_left(11) % 2600) as f32;
        let pos = Vec2::new(angle.cos() * radius, angle.sin() * radius);
        let size = 0.5 + ((hash >> 9) % 80) as f32 / 100.0;
        gizmos.circle_2d(
            Isometry2d::from_translation(pos),
            size,
            col_text_secondary.with_alpha(0.12 + size * 0.12),
        );
    }
}

fn draw_gateways(
    gizmos: &mut Gizmos,
    runtime: &GameRuntimeState,
    t: f32,
    (col_panel_line, col_purple, col_gold, col_turquoise, _): (Color, Color, Color, Color, Color),
) {
    let col_text_secondary = Color::srgb_u8(0xB9, 0xAD, 0x97);

    // 2. Draw Gateways (Evrenler arası bağlantılar ve akan enerji küreleri)
    for u in &runtime.sim.universes {
        if u.is_destroyed {
            continue;
        }
        let pos_a = Vec2::new(u.position[0], u.position[1]);
        for gw in &u.gateways {
            if gw.target_universe_id <= u.id {
                continue;
            }
            let target = &runtime.sim.universes[gw.target_universe_id as usize];
            if target.is_destroyed {
                continue;
            }
            let pos_b = Vec2::new(target.position[0], target.position[1]);
            let both_hidden = !u.discovered_by_player && !target.discovered_by_player;

            if both_hidden {
                gizmos.line_2d(pos_a, pos_b, col_panel_line.with_alpha(0.25));
                continue;
            }

            let pair = (u.id, target.id);
            let is_inspected_gw = runtime.inspected_gateway == Some(pair);
            let is_hovered_gw = runtime.hovered_gateway == Some(pair);
            let is_highlighted_edge = is_inspected_gw
                || is_hovered_gw
                || u.id == runtime.selected_universe_id
                || target.id == runtime.selected_universe_id
                || runtime.hovered_universe_id == Some(u.id)
                || runtime.hovered_universe_id == Some(target.id);

            let mid = (pos_a + pos_b) * 0.5;

            match gw.state {
                GatewayState::Open => {
                    let line_col = if is_inspected_gw || is_hovered_gw {
                        col_gold
                    } else if is_highlighted_edge {
                        col_gold.with_alpha(0.85)
                    } else if u.discovered_by_player && target.discovered_by_player {
                        col_turquoise.with_alpha(0.55)
                    } else {
                        col_purple.with_alpha(0.35)
                    };
                    gizmos.line_2d(pos_a, pos_b, line_col);

                    // A short train of energy motes makes gateway direction easier to read.
                    // `runtime.anim_time` keeps the flow frozen while simulation is paused.
                    let speed = if is_highlighted_edge { 0.65 } else { 0.35 };
                    let mote_count = if is_highlighted_edge { 4 } else { 3 };
                    for mote_idx in 0..mote_count {
                        let phase = (t * speed
                            + (u.id as f32) * 0.17
                            + mote_idx as f32 / mote_count as f32)
                            .fract();
                        let flow_pos = pos_a.lerp(pos_b, phase);
                        let is_leading_mote = mote_idx == 0;
                        let mote_color = if mote_idx % 2 == 0 {
                            col_gold
                        } else {
                            col_turquoise
                        };
                        let mote_radius = if is_inspected_gw || is_hovered_gw {
                            if is_leading_mote {
                                3.8
                            } else {
                                2.4
                            }
                        } else if is_highlighted_edge {
                            if is_leading_mote {
                                3.1
                            } else {
                                2.0
                            }
                        } else if is_leading_mote {
                            2.3
                        } else {
                            1.5
                        };
                        gizmos.circle_2d(
                            Isometry2d::from_translation(flow_pos),
                            mote_radius,
                            mote_color.with_alpha(if is_leading_mote { 0.9 } else { 0.54 }),
                        );
                    }
                    if is_highlighted_edge {
                        let phase2 = (t * speed + (u.id as f32) * 0.17 + 0.5).fract();
                        let flow_pos2 = pos_b.lerp(pos_a, phase2);
                        gizmos.circle_2d(
                            Isometry2d::from_translation(flow_pos2),
                            2.2,
                            col_turquoise.with_alpha(0.88),
                        );
                    }
                }
                GatewayState::Closed => {
                    let col_closed = if is_inspected_gw || is_hovered_gw {
                        col_gold.with_alpha(0.85)
                    } else if is_highlighted_edge {
                        col_purple.with_alpha(0.55)
                    } else {
                        col_text_secondary.with_alpha(0.22)
                    };
                    gizmos.line_2d(pos_a, pos_a.lerp(mid, 0.72), col_closed);
                    gizmos.line_2d(pos_b, pos_b.lerp(mid, 0.72), col_closed);
                }
                GatewayState::Locked { .. } => {
                    gizmos.line_2d(pos_a, pos_b, col_gold.with_alpha(0.5));
                    draw_diamond(gizmos, mid, 5.0, col_gold);
                }
            }

            // Highlight ring on hovered or clicked inter-universe gateway
            if is_inspected_gw || is_hovered_gw {
                gizmos
                    .circle_2d(
                        Isometry2d::from_translation(mid),
                        7.5,
                        if is_inspected_gw {
                            col_gold
                        } else {
                            col_turquoise
                        },
                    )
                    .resolution(28);
            }
        }
    }
}

fn draw_universe_nodes(
    gizmos: &mut Gizmos,
    runtime: &GameRuntimeState,
    t: f32,
    (_, col_purple, col_gold, col_turquoise, col_crimson): (Color, Color, Color, Color, Color),
) {
    let col_text_primary = Color::srgb_u8(0xEC, 0xE3, 0xD2);
    let col_text_secondary = Color::srgb_u8(0xB9, 0xAD, 0x97);

    // 3. Draw Universe Nodes (60 Universes with TASARIM.md geometric shape language)
    let pulse = (t * 2.4).sin() * 0.5 + 0.5;

    for u in &runtime.sim.universes {
        if u.is_destroyed {
            continue;
        }
        let filtered_out = runtime.type_filter.is_some_and(|ft| ft != u.universe_type);
        let alpha_mult = if filtered_out { 0.18 } else { 1.0 };

        let pos = Vec2::new(u.position[0], u.position[1]);
        let is_selected = u.id == runtime.selected_universe_id;
        let is_hovered = runtime.hovered_universe_id == Some(u.id);

        // Layered, low-alpha aura separates each node from the starfield. Ownership
        // takes precedence; neutral worlds use their universe-type accent instead.
        let aura_color = u.dominant_deity().map_or_else(
            || match u.universe_type {
                UniverseType::Life | UniverseType::Tech => col_turquoise,
                UniverseType::Faith | UniverseType::Primordial => col_gold,
                UniverseType::Chaos | UniverseType::Collapsing => col_crimson,
            },
            |(deity_id, _)| deity_color(deity_id),
        );
        let aura_emphasis = if is_selected {
            1.0
        } else if is_hovered {
            0.8
        } else {
            0.55
        };
        if u.discovered_by_player {
            for (radius, alpha) in [(17.0 + pulse, 0.14), (21.0 + pulse * 1.5, 0.075)] {
                gizmos
                    .circle_2d(
                        Isometry2d::from_translation(pos),
                        radius,
                        aura_color.with_alpha(alpha * aura_emphasis * alpha_mult),
                    )
                    .resolution(40);
            }
        }

        if !u.discovered_by_player {
            // Undiscovered universe: mysterious low-detail circle
            let dim_col = col_text_secondary.with_alpha(0.32 * alpha_mult);
            gizmos.circle_2d(Isometry2d::from_translation(pos), 9.0, dim_col);
            gizmos.circle_2d(Isometry2d::from_translation(pos), 2.5, dim_col);
            if is_hovered {
                gizmos.circle_2d(
                    Isometry2d::from_translation(pos),
                    13.5 + pulse * 1.5,
                    col_turquoise.with_alpha(0.75),
                );
            }
            if is_selected {
                gizmos.circle_2d(
                    Isometry2d::from_translation(pos),
                    16.0 + pulse * 2.5,
                    col_gold,
                );
            }
            continue;
        }

        // Dominant Deity Influence Halo (TASARIM.md Section 5)
        if let Some((dom_id, dom_inf)) = u.dominant_deity() {
            let deity_col = deity_color(dom_id).with_alpha(0.65 * alpha_mult);
            let halo_radius = 15.0 + (dom_inf / 100.0) * 6.5;
            gizmos
                .circle_2d(Isometry2d::from_translation(pos), halo_radius, deity_col)
                .resolution(36);
        }

        // Faz 2.3.2: Four-Layer Map Overlay Mode (Katman Modu — Kısayol: M)
        match runtime.map_overlay_mode {
            MapOverlayMode::StandardCosmos => {}
            MapOverlayMode::DeityDominionBlocks => {
                if let Some((dom_id, dom_inf)) = u.dominant_deity() {
                    let block_col = deity_color(dom_id).with_alpha(0.92 * alpha_mult);
                    let block_r = 22.0 + (dom_inf / 100.0) * 7.5;
                    draw_regular_polygon(gizmos, pos, block_r, 6, t * 0.12, block_col);
                }
            }
            MapOverlayMode::EconomyAndReservoir => {
                let res_ratio = (u.soul_reservoir.clamp(0, 600) as f32) / 600.0;
                let econ_r = 18.5 + res_ratio * 11.5;
                gizmos
                    .circle_2d(
                        Isometry2d::from_translation(pos),
                        econ_r,
                        col_gold.with_alpha((0.55 + res_ratio * 0.4) * alpha_mult),
                    )
                    .resolution(40);
                if u.essence_richness >= 1.35 {
                    draw_diamond(
                        gizmos,
                        pos + Vec2::new(0.0, -21.0),
                        4.2,
                        col_turquoise.with_alpha(alpha_mult),
                    );
                }
            }
            MapOverlayMode::StabilityHeatmap => {
                let heat_col = if u.stability >= 75.0 && u.danger_level < 35.0 {
                    col_turquoise.with_alpha(0.92 * alpha_mult)
                } else if u.stability < 40.0 || u.danger_level >= 60.0 {
                    col_crimson.with_alpha(0.95 * alpha_mult)
                } else {
                    col_gold.with_alpha(0.88 * alpha_mult)
                };
                let heat_r = 21.5 + pulse * 2.2;
                gizmos
                    .circle_2d(Isometry2d::from_translation(pos), heat_r, heat_col)
                    .resolution(44);
                gizmos
                    .circle_2d(
                        Isometry2d::from_translation(pos),
                        heat_r + 2.5,
                        heat_col.with_alpha(0.45 * alpha_mult),
                    )
                    .resolution(44);
            }
        }

        // TAM AİDİYET BELİRTECİ (Full Player Allegiance Indicator: Double Covenant Ring + Golden Crown)
        if u.has_full_allegiance(PLAYER_DEITY_ID) {
            let cov_r = 17.2;
            gizmos
                .circle_2d(
                    Isometry2d::from_translation(pos),
                    cov_r,
                    col_gold.with_alpha(0.92 * alpha_mult),
                )
                .resolution(48);
            for k in 0..4 {
                let a = (k as f32) * (TAU / 4.0) + t * 0.25;
                let stud = pos + Vec2::new(a.cos() * cov_r, a.sin() * cov_r);
                draw_diamond(gizmos, stud, 2.3, col_gold.with_alpha(alpha_mult));
            }
            draw_allegiance_crown(
                gizmos,
                pos + Vec2::new(0.0, 22.0),
                col_gold.with_alpha(alpha_mult),
                col_purple.with_alpha(alpha_mult),
            );
        } else if u.is_dominated_by(PLAYER_DEITY_ID) {
            // Partial dominance indicator (single diamond above node)
            draw_diamond(
                gizmos,
                pos + Vec2::new(0.0, 20.5),
                3.5,
                col_purple.with_alpha(alpha_mult),
            );
        }

        // Universe Category Geometric Core & Aura (Arayüz.md Section 5.1)
        match u.universe_type {
            UniverseType::Life => {
                let c = col_turquoise.with_alpha(alpha_mult);
                gizmos.circle_2d(Isometry2d::from_translation(pos), 12.0, c);
                gizmos.circle_2d(
                    Isometry2d::from_translation(pos),
                    6.5,
                    col_gold.with_alpha(alpha_mult),
                );
                gizmos.circle_2d(
                    Isometry2d::from_translation(pos),
                    2.6 + pulse * 0.8,
                    col_text_primary.with_alpha(alpha_mult),
                );
                for k in 0..4 {
                    let a = (k as f32) * (TAU / 4.0) + t * 0.45;
                    let bud = pos + Vec2::new(a.cos() * 12.0, a.sin() * 12.0);
                    gizmos.circle_2d(Isometry2d::from_translation(bud), 2.3, c);
                }
            }
            UniverseType::Chaos => {
                let c1 = col_crimson.with_alpha(alpha_mult);
                let c2 = col_purple.with_alpha(alpha_mult);
                let jitter = (t * 5.2 + u.id as f32).sin() * 1.1;
                draw_regular_polygon(gizmos, pos, 13.0 + jitter, 3, t * 0.65, c1);
                draw_regular_polygon(gizmos, pos, 11.5 - jitter * 0.6, 3, -t * 0.55 + PI, c2);
                gizmos.circle_2d(
                    Isometry2d::from_translation(pos),
                    3.2,
                    col_gold.with_alpha(0.85 * alpha_mult),
                );
            }
            UniverseType::Faith => {
                let c = col_gold.with_alpha(alpha_mult);
                gizmos.circle_2d(Isometry2d::from_translation(pos), 12.5, c);
                draw_regular_polygon(
                    gizmos,
                    pos,
                    8.5,
                    8,
                    t * 0.18,
                    col_purple.with_alpha(alpha_mult),
                );
                for k in 0..4 {
                    let a = (k as f32) * FRAC_PI_4 + t * 0.15;
                    let d = Vec2::new(a.cos() * 14.2, a.sin() * 14.2);
                    gizmos.line_2d(pos - d, pos + d, c.with_alpha(0.68 * alpha_mult));
                }
            }
            UniverseType::Tech => {
                let c = col_turquoise.with_alpha(alpha_mult);
                draw_regular_polygon(gizmos, pos, 13.0, 6, FRAC_PI_6 + t * 0.12, c);
                draw_regular_polygon(
                    gizmos,
                    pos,
                    7.4,
                    6,
                    FRAC_PI_6 - t * 0.28,
                    col_text_primary.with_alpha(0.8 * alpha_mult),
                );
                gizmos.circle_2d(
                    Isometry2d::from_translation(pos),
                    2.5,
                    col_gold.with_alpha(alpha_mult),
                );
            }
            UniverseType::Primordial => {
                let c = col_text_secondary.with_alpha(alpha_mult);
                gizmos.circle_2d(Isometry2d::from_translation(pos), 12.2, c);
                draw_regular_polygon(
                    gizmos,
                    pos,
                    10.2,
                    6,
                    -t * 0.14,
                    col_purple.with_alpha(0.75 * alpha_mult),
                );
                draw_diamond(
                    gizmos,
                    pos,
                    8.0 + pulse * 1.3,
                    col_gold.with_alpha(alpha_mult),
                );
            }
            UniverseType::Collapsing => {
                let c = col_crimson.with_alpha(alpha_mult);
                let shrink = 1.0 - pulse * 0.16;
                draw_regular_polygon(gizmos, pos, 12.8 * shrink, 5, t * 0.45, c);
                draw_regular_polygon(
                    gizmos,
                    pos,
                    7.2 * shrink,
                    3,
                    -t * 0.8 + PI * 0.5,
                    col_purple.with_alpha(alpha_mult),
                );
            }
        }

        // Uygarlık Yörünge Uyduları (Arayüz.md Section 4: Civilization Orbital Satellites)
        let civ_count = u.civilizations.len();
        for (c_idx, civ) in u.civilizations.iter().enumerate() {
            let orbit_r = 15.6 + (c_idx as f32) * 2.1;
            let speed_dir = if c_idx % 2 == 0 { 0.55 } else { -0.45 };
            let angle =
                t * speed_dir + (c_idx as f32) * (TAU / (civ_count.max(1) as f32)) + u.id as f32;
            let sat_pos = pos + Vec2::new(angle.cos() * orbit_r, angle.sin() * orbit_r);
            gizmos
                .circle_2d(
                    Isometry2d::from_translation(pos),
                    orbit_r,
                    col_text_secondary.with_alpha(0.11 * alpha_mult),
                )
                .resolution(32);
            let sat_col = if civ.in_rebellion {
                col_crimson.with_alpha(alpha_mult)
            } else if civ.divine_shield_active {
                col_turquoise.with_alpha(alpha_mult)
            } else {
                col_text_primary.with_alpha(0.88 * alpha_mult)
            };
            gizmos.circle_2d(Isometry2d::from_translation(sat_pos), 1.9, sat_col);
            if civ.divine_shield_active {
                gizmos.circle_2d(
                    Isometry2d::from_translation(sat_pos),
                    3.4,
                    col_turquoise.with_alpha(0.55 * alpha_mult),
                );
            }
        }

        // Danger / Collapse Warning Indicator (TASARIM.md Section 6: shape + color)
        if (u.danger_level >= 65.0 || u.stability <= 30.0) && runtime.high_contrast_symbols {
            let warn_pos = pos + Vec2::new(-16.0, 16.0 + pulse * 1.2);
            draw_regular_polygon(
                gizmos,
                warn_pos,
                4.8 + pulse * 0.8,
                3,
                PI * 0.5,
                col_crimson.with_alpha(alpha_mult),
            );
        }

        // Focused Universe Orbital Ring (taslak.md Section 4)
        if runtime.sim.focused_universe_id == Some(u.id) {
            let focus_r = 25.5;
            gizmos
                .circle_2d(
                    Isometry2d::from_translation(pos),
                    focus_r,
                    col_purple.with_alpha(0.8 * alpha_mult),
                )
                .resolution(48);
            for k in 0..2 {
                let orbit_angle = t * 1.4 + (k as f32) * PI;
                let sat_pos =
                    pos + Vec2::new(orbit_angle.cos() * focus_r, orbit_angle.sin() * focus_r);
                gizmos.circle_2d(
                    Isometry2d::from_translation(sat_pos),
                    2.8,
                    col_turquoise.with_alpha(alpha_mult),
                );
            }
        }

        // Active Cosmic Dilemma or Recent Random Event Beacon
        let has_dilemma = runtime
            .sim
            .active_dilemma
            .as_ref()
            .is_some_and(|d| d.universe_id == u.id);
        let is_last_event = runtime.sim.last_event_universe_id == Some(u.id);
        if has_dilemma || is_last_event {
            let d_pos = pos + Vec2::new(16.0, 16.0);
            let beacon_col = if has_dilemma { col_crimson } else { col_gold };
            draw_diamond(gizmos, d_pos, 5.2 + pulse * 1.8, beacon_col);
            gizmos
                .circle_2d(
                    Isometry2d::from_translation(d_pos),
                    8.0 + pulse * 3.0,
                    beacon_col.with_alpha(0.65 * alpha_mult),
                )
                .resolution(24);
        }

        // Interactive Hover Reticle (TASARIM.md Section 3.1: Halkalar ve ince çizgiler)
        if is_hovered && !is_selected {
            let hov_r = 18.5 + pulse * 1.5;
            gizmos
                .circle_2d(
                    Isometry2d::from_translation(pos),
                    hov_r,
                    col_turquoise.with_alpha(0.85),
                )
                .resolution(40);
            for k in 0..4 {
                let a = (k as f32) * (TAU / 4.0) + t * 0.8;
                let p_in = pos + Vec2::new(a.cos() * (hov_r - 2.5), a.sin() * (hov_r - 2.5));
                let p_out = pos + Vec2::new(a.cos() * (hov_r + 3.5), a.sin() * (hov_r + 3.5));
                gizmos.line_2d(p_in, p_out, col_gold.with_alpha(0.9));
            }
        }

        // Selected Universe Highlight Ring
        if is_selected {
            let sel_r = 20.0 + pulse * 3.0;
            gizmos
                .circle_2d(Isometry2d::from_translation(pos), sel_r, col_gold)
                .resolution(48);
            gizmos
                .circle_2d(
                    Isometry2d::from_translation(pos),
                    sel_r + 3.0,
                    col_text_primary.with_alpha(0.7),
                )
                .resolution(48);
            for mark in 0..8 {
                let angle = mark as f32 * (TAU / 8.0);
                let direction = Vec2::new(angle.cos(), angle.sin());
                gizmos.line_2d(
                    pos + direction * (sel_r + 4.0),
                    pos + direction * (sel_r + 7.0),
                    col_gold.with_alpha(0.7),
                );
            }
        }
    }
}

/// Draws a geometric 3-peaked Divine Crown emblem above universes with Full Player Allegiance (`Tam Aidiyet`).
fn draw_allegiance_crown(gizmos: &mut Gizmos, center: Vec2, col_gold: Color, col_purple: Color) {
    let base_l = center + Vec2::new(-5.5, -2.5);
    let base_r = center + Vec2::new(5.5, -2.5);
    let peak_l = center + Vec2::new(-6.5, 3.0);
    let valley_l = center + Vec2::new(-2.5, -0.5);
    let peak_m = center + Vec2::new(0.0, 5.2);
    let valley_r = center + Vec2::new(2.5, -0.5);
    let peak_r = center + Vec2::new(6.5, 3.0);

    gizmos.line_2d(base_l, base_r, col_gold);
    gizmos.line_2d(base_l, peak_l, col_gold);
    gizmos.line_2d(peak_l, valley_l, col_gold);
    gizmos.line_2d(valley_l, peak_m, col_gold);
    gizmos.line_2d(peak_m, valley_r, col_gold);
    gizmos.line_2d(valley_r, peak_r, col_gold);
    gizmos.line_2d(peak_r, base_r, col_gold);
    gizmos.circle_2d(Isometry2d::from_translation(peak_m), 1.5, col_purple);
}

pub(super) fn draw_regular_polygon(
    gizmos: &mut Gizmos,
    center: Vec2,
    radius: f32,
    sides: usize,
    rotation: f32,
    color: Color,
) {
    if sides < 3 {
        return;
    }
    for i in 0..sides {
        let a1 = rotation + (i as f32) * TAU / (sides as f32);
        let a2 = rotation + ((i + 1) as f32) * TAU / (sides as f32);
        let p1 = center + Vec2::new(a1.cos() * radius, a1.sin() * radius);
        let p2 = center + Vec2::new(a2.cos() * radius, a2.sin() * radius);
        gizmos.line_2d(p1, p2, color);
    }
}

pub(super) fn draw_diamond(gizmos: &mut Gizmos, center: Vec2, radius: f32, color: Color) {
    draw_regular_polygon(gizmos, center, radius, 4, 0.0, color);
}

fn deity_color(deity_id: u32) -> Color {
    let c = crate::art::deity_rgba(deity_id);
    Color::srgb(c.r, c.g, c.b)
}
