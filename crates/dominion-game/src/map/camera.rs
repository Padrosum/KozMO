//! Map camera setup, pan/zoom controls and universe/gateway pointer picking.

use super::*;
use crate::art::{ArtLibrary, FAR_SKY_WORLD_SIZE, NEBULA_WORLD_SIZE};
use crate::audio::CosmicSfxKind;
use crate::display::{DESIGN_HEIGHT, DESIGN_WIDTH};
use crate::plugins::{GameRuntimeState, InspectorTab, MapVfxKind};
use bevy::camera::ScalingMode;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use dominion_sim::{GatewayState, PLAYER_DEITY_ID};

pub(super) fn setup_cosmic_map_camera(
    mut commands: Commands,
    runtime: Res<GameRuntimeState>,
    art: Res<ArtLibrary>,
) {
    // The camera shows at least the 1600×1080 design canvas, exactly like the HUD's
    // UiScale (display::resolution_scale), so 1080p, 2K and 4K frame the same map.
    commands.spawn((
        Camera2d,
        CosmicMapCamera,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: DESIGN_WIDTH,
                min_height: DESIGN_HEIGHT,
            },
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    // A translucent, procedurally generated nebula layer (art::nebula) gives the map real background color
    // while leaving the theme-dependent clear color visible through the empty areas.
    commands.spawn((
        {
            let mut nebula = Sprite::from_image(art.nebula.clone());
            nebula.custom_size = Some(Vec2::splat(NEBULA_WORLD_SIZE));
            nebula
        },
        Transform::from_xyz(0.0, 0.0, -100.0),
    ));
    commands.spawn((
        {
            let mut far = Sprite::from_image(art.far_sky.clone());
            far.custom_size = Some(Vec2::splat(FAR_SKY_WORLD_SIZE));
            far
        },
        Transform::from_xyz(0.0, 0.0, -110.0),
    ));

    for u in &runtime.sim.universes {
        commands.spawn((
            UniverseMapLabel(u.id),
            Text2d::new(""),
            TextFont {
                font_size: FontSize::Px(13.0 / MAP_TEXT_SUPERSAMPLE),
                ..default()
            },
            TextColor(Color::srgb_u8(0xEC, 0xE3, 0xD2)),
            Transform::from_xyz(u.position[0], u.position[1] - 21.0, 5.0)
                .with_scale(Vec3::splat(MAP_TEXT_SUPERSAMPLE)),
        ));
    }

    commands.spawn((
        GatewayHoverLabel,
        Text2d::new(""),
        TextFont {
            font_size: FontSize::Px(13.5 / MAP_TEXT_SUPERSAMPLE),
            ..default()
        },
        TextColor(Color::srgb_u8(0xD4, 0x9A, 0x45)),
        Transform::from_xyz(0.0, 0.0, 9.0).with_scale(Vec3::splat(MAP_TEXT_SUPERSAMPLE)),
        Visibility::Hidden,
    ));
}

#[allow(clippy::too_many_arguments)] // Bevy system parameters
pub(super) fn control_cosmic_camera(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
    mut runtime: ResMut<GameRuntimeState>,
    mut camera_q: Single<(&mut Transform, &mut Projection), With<CosmicMapCamera>>,
    window: Single<&Window, With<bevy::window::PrimaryWindow>>,
    pointer_over_ui: Res<PointerOverUi>,
    mut dev_zoom_frames: Local<u32>,
) {
    if runtime.show_main_menu {
        return;
    }
    // Dev aid: `KOZMO_ZOOM=F` zooms once, after any scenario start reset.
    *dev_zoom_frames += 1;
    if *dev_zoom_frames == 30 {
        if let Some(z) = std::env::var("KOZMO_ZOOM")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
        {
            runtime.camera_zoom_target = Some(z.clamp(0.45, MAX_ZOOM_OUT));
        }
    }
    let (ref mut transform, ref mut projection) = *camera_q;
    let dt = time.delta_secs();

    let manual_pan_input = keys.pressed(KeyCode::KeyW)
        || keys.pressed(KeyCode::ArrowUp)
        || keys.pressed(KeyCode::KeyS)
        || keys.pressed(KeyCode::ArrowDown)
        || keys.pressed(KeyCode::KeyA)
        || keys.pressed(KeyCode::ArrowLeft)
        || keys.pressed(KeyCode::KeyD)
        || keys.pressed(KeyCode::ArrowRight)
        || mouse_buttons.pressed(MouseButton::Right)
        || mouse_buttons.pressed(MouseButton::Middle);

    if manual_pan_input {
        runtime.camera_snap_target = None;
    }

    // Smooth camera glide toward target universe or origin
    if let Some(target_pos) = runtime.camera_snap_target {
        let cur = Vec2::new(transform.translation.x, transform.translation.y);
        let diff = target_pos - cur;
        if diff.length_squared() < 1.5 {
            transform.translation.x = target_pos.x;
            transform.translation.y = target_pos.y;
            runtime.camera_snap_target = None;
        } else {
            let alpha = (dt * 7.5).min(1.0);
            let next = cur.lerp(target_pos, alpha);
            transform.translation.x = next.x;
            transform.translation.y = next.y;
        }
    }

    let mut zoom_scale = 1.0f32;
    let mut world_per_pixel = 1.0f32;
    if let Projection::Orthographic(ortho) = &mut **projection {
        if keys.pressed(KeyCode::Equal) || keys.pressed(KeyCode::NumpadAdd) {
            runtime.camera_zoom_target = None;
            ortho.scale = (ortho.scale * (1.0 - 1.2 * dt)).clamp(0.45, MAX_ZOOM_OUT);
        }
        if keys.pressed(KeyCode::Minus) || keys.pressed(KeyCode::NumpadSubtract) {
            runtime.camera_zoom_target = None;
            ortho.scale = (ortho.scale * (1.0 + 1.2 * dt)).clamp(0.45, MAX_ZOOM_OUT);
        }
        if mouse_scroll.delta.y.abs() > 0.001 && !pointer_over_ui.0 {
            let factor = (1.0 - mouse_scroll.delta.y * 0.11).clamp(0.75, 1.3);
            let base = runtime.camera_zoom_target.unwrap_or(ortho.scale);
            runtime.camera_zoom_target = Some((base * factor).clamp(0.45, MAX_ZOOM_OUT));
        }
        if keys.just_pressed(KeyCode::Home) || keys.just_pressed(KeyCode::KeyR) {
            runtime.camera_snap_target = Some(Vec2::ZERO);
            runtime.camera_zoom_target = Some(1.0);
        }
        if let Some(target_z) = runtime.camera_zoom_target {
            let diff = target_z - ortho.scale;
            if diff.abs() < 0.004 {
                ortho.scale = target_z;
                runtime.camera_zoom_target = None;
            } else {
                ortho.scale += diff * (dt * 9.0).min(1.0);
            }
        }
        zoom_scale = ortho.scale;
        world_per_pixel = ortho.area.height() / window.height().max(1.0);
    }

    let pan_speed = 420.0 * zoom_scale * dt;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        transform.translation.y += pan_speed;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        transform.translation.y -= pan_speed;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        transform.translation.x -= pan_speed;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        transform.translation.x += pan_speed;
    }

    if mouse_buttons.pressed(MouseButton::Right) || mouse_buttons.pressed(MouseButton::Middle) {
        transform.translation.x -= mouse_motion.delta.x * world_per_pixel;
        transform.translation.y += mouse_motion.delta.y * world_per_pixel;
    }

    transform.translation.x = transform.translation.x.clamp(-750.0, 750.0);
    transform.translation.y = transform.translation.y.clamp(-750.0, 750.0);
}

fn point_to_segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_squared();
    if len_sq < 1.0e-4 {
        return p.distance(a);
    }
    let proj = ((p - a).dot(ab) / len_sq).clamp(0.05, 0.95);
    let closest = a + ab * proj;
    p.distance(closest)
}

pub(super) fn pick_universe_node_on_click(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    window_q: Single<&Window>,
    camera_q: Single<(&Camera, &GlobalTransform), With<CosmicMapCamera>>,
    mut runtime: ResMut<GameRuntimeState>,
) {
    if runtime.show_main_menu {
        runtime.hovered_universe_id = None;
        runtime.hovered_gateway = None;
        return;
    }
    let window = *window_q;
    let Some(cursor_pos) = window.cursor_position() else {
        runtime.hovered_universe_id = None;
        runtime.hovered_gateway = None;
        return;
    };

    // Ignore cursor inside the Top Bar, Left Panel, Right Panel, or Bottom Event Log
    let win_w = window.width();
    let win_h = window.height();
    let left_panel_w = 230.0;
    let right_panel_w = 370.0;
    let top_bar_h = 56.0;
    let bottom_bar_h = 98.0;

    if cursor_pos.x < left_panel_w
        || cursor_pos.x > (win_w - right_panel_w)
        || cursor_pos.y < top_bar_h
        || cursor_pos.y > (win_h - bottom_bar_h)
    {
        runtime.hovered_universe_id = None;
        runtime.hovered_gateway = None;
        return;
    }

    let (camera, cam_transform) = *camera_q;
    let Ok(world_pos) = camera.viewport_to_world_2d(cam_transform, cursor_pos) else {
        runtime.hovered_universe_id = None;
        runtime.hovered_gateway = None;
        return;
    };

    // 1. Find closest universe node within hover/pick radius
    let mut best_match: Option<(u32, f32)> = None;
    for u in &runtime.sim.universes {
        if u.is_destroyed {
            continue;
        }
        if let Some(ft) = runtime.type_filter {
            if u.universe_type != ft {
                continue;
            }
        }
        let u_pos = Vec2::new(u.position[0], u.position[1]);
        let dist = world_pos.distance(u_pos);
        if dist <= 24.0 && best_match.is_none_or(|(_, best_d)| dist < best_d) {
            best_match = Some((u.id, dist));
        }
    }

    runtime.hovered_universe_id = best_match.map(|(id, _)| id);

    // 2. If not hovering directly over a universe node, check inter-universe gateway lines & flowing animations
    let mut best_gateway: Option<((u32, u32), f32)> = None;
    if best_match.is_none() {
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
                if !u.discovered_by_player && !target.discovered_by_player {
                    continue;
                }
                let pos_b = Vec2::new(target.position[0], target.position[1]);
                let seg_dist = point_to_segment_distance(world_pos, pos_a, pos_b);
                if seg_dist <= 11.5 && best_gateway.is_none_or(|(_, best_d)| seg_dist < best_d) {
                    best_gateway = Some(((u.id, target.id), seg_dist));
                }
            }
        }
    }
    runtime.hovered_gateway = best_gateway.map(|(pair, _)| pair);

    if !mouse_buttons.just_pressed(MouseButton::Left) {
        return;
    }

    if let Some((picked_id, _)) = best_match {
        let already_selected =
            runtime.selected_universe_id == picked_id && runtime.inspected_gateway.is_none();
        runtime.selected_universe_id = picked_id;
        runtime.inspected_gateway = None;
        runtime.spawn_universe_vfx(picked_id, MapVfxKind::SelectionPulse, 0.85);

        let (u_pos, status_msg) = {
            let u = &runtime.sim.universes[picked_id as usize];
            let pos = Vec2::new(u.position[0], u.position[1]);
            let msg = if u.discovered_by_player {
                let mut badge_note = String::new();
                if u.has_full_allegiance(PLAYER_DEITY_ID) {
                    badge_note.push_str(" · Tam aidiyet (Altın Taç & Çift Mühür)");
                } else if u.is_dominated_by(PLAYER_DEITY_ID) {
                    badge_note.push_str(" · ◆ Baskın İlah Sensin");
                }
                if runtime.sim.focused_universe_id == Some(u.id) {
                    badge_note.push_str(" · ◎ İlahi Odak Yörüngesi (+%25 Akış)");
                }
                format!(
                    "{} seçildi ({} · İstikrar: %{:.0}{})",
                    u.name,
                    u.universe_type.name_tr(),
                    u.stability,
                    badge_note
                )
            } else {
                format!(
                    "Keşfedilmemiş Kozmik Bölge (#{}). Bağlantılı bir evrenden Geçit Aç veya Keşif yap.",
                    u.id + 1
                )
            };
            (pos, msg)
        };
        if already_selected {
            // Clicking the already selected node smoothly glides the camera to center on it
            runtime.camera_snap_target = Some(u_pos);
        }
        runtime.play_sfx(CosmicSfxKind::UniverseSelect);
        runtime.status_message = status_msg;
    } else if let Some(((u_a, u_b), _)) = best_gateway {
        runtime.inspected_gateway = Some((u_a, u_b));
        runtime.active_tab = InspectorTab::Universe;
        runtime.play_sfx(CosmicSfxKind::GatewayPulse);
        let msg = {
            let ua = &runtime.sim.universes[u_a as usize];
            let ub = &runtime.sim.universes[u_b as usize];
            let name_a = if ua.discovered_by_player {
                ua.name.clone()
            } else {
                format!("Gizemli Bölge #{}", ua.id + 1)
            };
            let name_b = if ub.discovered_by_player {
                ub.name.clone()
            } else {
                format!("Gizemli Bölge #{}", ub.id + 1)
            };
            let gw_state = ua
                .gateways
                .iter()
                .find(|g| g.target_universe_id == u_b)
                .map(|g| g.state)
                .unwrap_or(GatewayState::Closed);
            match gw_state {
                GatewayState::Open => format!(
                    "⇄ Kozmik geçit seçildi ({name_a} ↔ {name_b}): Çizgi üzerindeki akan küreler iki evren arasındaki İnanç Yayılımı ve Ruh/Enerji akışını gösterir. Sağ panelde ayrıntıları incele."
                ),
                GatewayState::Closed => format!(
                    "⇄ Kapalı geçit seçildi ({name_a} ↔ {name_b}): Bağlantı şu an kapalı; inanç veya ruh geçişi olmuyor. 'Geçit Aç' ile aktifleşebilir."
                ),
                GatewayState::Locked { .. } => format!(
                    "⇄ Mühürlü geçit seçildi ({name_a} ↔ {name_b}): Elmas mühür bu geçidin kilitlendiğini gösterir."
                ),
            }
        };
        runtime.status_message = msg;
    }
}
