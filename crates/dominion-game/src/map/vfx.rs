//! Transient map VFX pulses and rising world-space toast notifications.

use super::gizmos::{draw_diamond, draw_regular_polygon};
use super::*;
use crate::plugins::{GameRuntimeState, MapVfxKind};
use bevy::math::Isometry2d;
use std::f32::consts::{FRAC_PI_6, PI, TAU};

pub(super) fn update_and_draw_map_vfx(
    mut gizmos: Gizmos,
    time: Res<Time>,
    mut runtime: ResMut<GameRuntimeState>,
) {
    // Freeze active map VFX progression when the game is paused!
    let is_paused = runtime.speed.anim_multiplier() == 0.0;
    let dt = if is_paused { 0.0 } else { time.delta_secs() };
    let col_purple = Color::srgb_u8(0xC4, 0xB4, 0x98);
    let col_gold = Color::srgb_u8(0xD4, 0x9A, 0x45);
    let col_turquoise = Color::srgb_u8(0xE6, 0xB8, 0x6A);
    let col_crimson = Color::srgb_u8(0xD9, 0x65, 0x4F);
    let col_white = Color::srgb_u8(0xEC, 0xE3, 0xD2);

    runtime.active_vfx.retain_mut(|vfx| {
        // Selection pulse can still complete when clicking while paused, all other cosmos VFX pause
        let step_dt = if matches!(vfx.kind, MapVfxKind::SelectionPulse) {
            time.delta_secs()
        } else {
            dt
        };
        vfx.elapsed += step_dt;
        if vfx.elapsed >= vfx.duration {
            return false;
        }
        let progress = (vfx.elapsed / vfx.duration).clamp(0.0, 1.0);
        // Smooth ease-out curve: 1 - (1 - p)^2
        let ease_out = 1.0 - (1.0 - progress) * (1.0 - progress);
        let fade = 1.0 - progress;
        let center = vfx.origin;

        match vfx.kind {
            MapVfxKind::SelectionPulse => {
                let r1 = 14.0 + ease_out * 28.0;
                let r2 = 10.0 + ease_out * 18.0;
                gizmos
                    .circle_2d(
                        Isometry2d::from_translation(center),
                        r1,
                        col_gold.with_alpha(fade * 0.85),
                    )
                    .resolution(48);
                gizmos
                    .circle_2d(
                        Isometry2d::from_translation(center),
                        r2,
                        col_white.with_alpha(fade * 0.65),
                    )
                    .resolution(36);
            }
            MapVfxKind::ProphecyRings => {
                // Concentric faith rings + 8 radial rays (TASARIM.md 4.3)
                for ring_idx in 0..3 {
                    let ring_p = (progress - (ring_idx as f32) * 0.16).clamp(0.0, 1.0);
                    if ring_p > 0.0 {
                        let r = 12.0 + ring_p * 42.0;
                        let c = if ring_idx % 2 == 0 {
                            col_gold.with_alpha((1.0 - ring_p) * 0.9)
                        } else {
                            col_purple.with_alpha((1.0 - ring_p) * 0.85)
                        };
                        gizmos
                            .circle_2d(Isometry2d::from_translation(center), r, c)
                            .resolution(48);
                    }
                }
                for ray in 0..8 {
                    let angle = (ray as f32) * (TAU / 8.0) + progress * 0.6;
                    let r_in = 14.0 + ease_out * 10.0;
                    let r_out = 20.0 + ease_out * 28.0;
                    let p1 = center + Vec2::new(angle.cos() * r_in, angle.sin() * r_in);
                    let p2 = center + Vec2::new(angle.cos() * r_out, angle.sin() * r_out);
                    gizmos.line_2d(p1, p2, col_gold.with_alpha(fade * 0.8));
                }
            }
            MapVfxKind::SoulHarvestSwirl => {
                // Orbiting soul point clusters converging inward (TASARIM.md 3.1: Nokta kümeleri)
                let radius = 44.0 * (1.0 - ease_out * 0.82);
                for k in 0..10 {
                    let angle = (k as f32) * (TAU / 10.0) + progress * TAU * 1.4;
                    let pt = center + Vec2::new(angle.cos() * radius, angle.sin() * radius);
                    let col = if k % 2 == 0 {
                        col_purple.with_alpha(fade * 0.95)
                    } else {
                        col_turquoise.with_alpha(fade * 0.95)
                    };
                    gizmos.circle_2d(Isometry2d::from_translation(pt), 2.8, col);
                }
                gizmos
                    .circle_2d(
                        Isometry2d::from_translation(center),
                        8.0 + (progress * PI).sin() * 10.0,
                        col_purple.with_alpha(fade * 0.85),
                    )
                    .resolution(36);
            }
            MapVfxKind::HexagonOrder => {
                // Counter-rotating hexagons of stability & creation (TASARIM.md 3.1: Altıgenler)
                let r_outer = 14.0 + ease_out * 34.0;
                let r_inner = 10.0 + ease_out * 22.0;
                draw_regular_polygon(
                    &mut gizmos,
                    center,
                    r_outer,
                    6,
                    progress * 1.2,
                    col_turquoise.with_alpha(fade * 0.9),
                );
                draw_regular_polygon(
                    &mut gizmos,
                    center,
                    r_inner,
                    6,
                    -progress * 1.2 + FRAC_PI_6,
                    col_gold.with_alpha(fade * 0.85),
                );
            }
            MapVfxKind::DivineStrike => {
                // Sharp triangles for power, rebellion & smite (TASARIM.md 3.1: Üçgenler)
                let r1 = 12.0 + ease_out * 36.0;
                draw_regular_polygon(
                    &mut gizmos,
                    center,
                    r1,
                    3,
                    progress * 2.2,
                    col_crimson.with_alpha(fade * 0.95),
                );
                draw_regular_polygon(
                    &mut gizmos,
                    center,
                    r1 * 0.82,
                    3,
                    -progress * 2.2 + PI,
                    col_purple.with_alpha(fade * 0.9),
                );
            }
            MapVfxKind::GatewayBeam { to_pos } => {
                // Energy surge along gateway connection (TASARIM.md 3.1 & 6)
                gizmos.line_2d(center, to_pos, col_turquoise.with_alpha(fade * 0.9));
                let head = center.lerp(to_pos, ease_out);
                draw_diamond(&mut gizmos, head, 6.5, col_gold.with_alpha(fade));
                gizmos
                    .circle_2d(
                        Isometry2d::from_translation(to_pos),
                        10.0 + ease_out * 20.0,
                        col_turquoise.with_alpha(fade * 0.8),
                    )
                    .resolution(36);
            }
        }

        true
    });
}

pub(super) fn animate_floating_map_toasts(
    mut commands: Commands,
    time: Res<Time>,
    mut runtime: ResMut<GameRuntimeState>,
    mut q_toasts: Query<(
        Entity,
        &mut FloatingMapToast,
        &mut Transform,
        &mut TextColor,
    )>,
) {
    let is_paused = runtime.speed.anim_multiplier() == 0.0;
    let dt = if is_paused { 0.0 } else { time.delta_secs() };

    // Spawn any newly queued world-space floating toasts
    for pending in runtime.pending_toasts.drain(..) {
        commands.spawn((
            FloatingMapToast {
                elapsed: 0.0,
                duration: 1.45,
                base_color: pending.color,
            },
            Text2d::new(pending.text),
            TextFont {
                font_size: FontSize::Px(13.5 / MAP_TEXT_SUPERSAMPLE),
                ..default()
            },
            TextColor(pending.color),
            Transform::from_xyz(pending.world_pos.x, pending.world_pos.y, 12.0)
                .with_scale(Vec3::splat(MAP_TEXT_SUPERSAMPLE)),
        ));
    }

    if dt == 0.0 {
        return;
    }

    for (entity, mut toast, mut transform, mut color) in &mut q_toasts {
        toast.elapsed += dt;
        if toast.elapsed >= toast.duration {
            commands.entity(entity).despawn();
            continue;
        }
        let progress = (toast.elapsed / toast.duration).clamp(0.0, 1.0);
        transform.translation.y += 22.0 * dt * (1.0 - progress * 0.4);
        let alpha = (1.0 - progress * progress).clamp(0.0, 1.0);
        *color = TextColor(toast.base_color.with_alpha(alpha));
    }
}
