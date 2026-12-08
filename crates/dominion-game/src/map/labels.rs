//! World-space universe labels and gateway hover tooltips.

use super::*;
use crate::plugins::GameRuntimeState;
use dominion_sim::{GatewayState, PLAYER_DEITY_ID};

type UniverseLabelQuery<'a> = (
    &'a UniverseMapLabel,
    &'a mut Text2d,
    &'a mut TextColor,
    &'a mut Transform,
    &'a mut Visibility,
);

type GatewayLabelQuery<'a> = (
    &'a mut Text2d,
    &'a mut TextColor,
    &'a mut Transform,
    &'a mut Visibility,
);

pub(super) fn sync_universe_map_labels(
    time: Res<Time>,
    runtime: Res<GameRuntimeState>,
    mut clear_color: ResMut<ClearColor>,
    mut q_labels: Query<UniverseLabelQuery, Without<GatewayHoverLabel>>,
    mut q_gw_label: Single<GatewayLabelQuery, With<GatewayHoverLabel>>,
) {
    let dt = time.delta_secs();
    let target_clear = match runtime.ui_theme_index % 4 {
        0 => Color::srgb_u8(0x0A, 0x0B, 0x10),
        1 => Color::srgb_u8(0x07, 0x09, 0x0D),
        2 => Color::srgb_u8(0x0F, 0x0A, 0x0A),
        _ => Color::srgb_u8(0x0C, 0x0D, 0x10),
    };
    if clear_color.0 != target_clear {
        clear_color.0 = target_clear;
    }

    let col_primary = Color::srgb_u8(0xEC, 0xE3, 0xD2);
    let col_secondary = Color::srgb_u8(0xB9, 0xAD, 0x97);
    let col_gold = Color::srgb_u8(0xD4, 0x9A, 0x45);
    let col_turquoise = Color::srgb_u8(0xE6, 0xB8, 0x6A);
    let col_crimson = Color::srgb_u8(0xD9, 0x65, 0x4F);

    for (label_id, mut text, mut color, mut transform, mut vis) in &mut q_labels {
        let idx = label_id.0 as usize;
        let Some(u) = runtime.sim.universes.get(idx) else {
            *vis = Visibility::Hidden;
            continue;
        };
        if u.is_destroyed {
            *vis = Visibility::Hidden;
            continue;
        }

        let is_selected = u.id == runtime.selected_universe_id;
        let is_hovered = runtime.hovered_universe_id == Some(u.id);
        let full_allegiance = u.has_full_allegiance(PLAYER_DEITY_ID);
        let player_dominant = u.is_dominated_by(PLAYER_DEITY_ID);
        let has_dilemma = runtime
            .sim
            .active_dilemma
            .as_ref()
            .is_some_and(|d| d.universe_id == u.id);
        let is_last_event = runtime.sim.last_event_universe_id == Some(u.id);

        let target_scale = if is_selected {
            1.14
        } else if is_hovered {
            1.08
        } else {
            1.0
        };
        let target_scale = target_scale * MAP_TEXT_SUPERSAMPLE;
        let cur_scale = transform.scale.x;
        let next_scale = cur_scale + (target_scale - cur_scale) * (dt * 12.0).min(1.0);
        transform.scale = Vec3::splat(next_scale);

        transform.translation.x = u.position[0];
        transform.translation.y = u.position[1]
            - if is_hovered || is_selected {
                23.5
            } else {
                21.0
            };

        let filtered_out = runtime.type_filter.is_some_and(|ft| ft != u.universe_type);
        if filtered_out {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;

        if u.discovered_by_player {
            let inf = u.influence_of(PLAYER_DEITY_ID);
            let badge = if full_allegiance {
                "★ "
            } else if player_dominant {
                "◆ "
            } else {
                ""
            };
            let event_suffix = if has_dilemma {
                " · İkilem"
            } else if is_last_event {
                " · olay"
            } else {
                ""
            };
            if is_hovered && !is_selected {
                let allegiance_tag = if full_allegiance {
                    " · tam aidiyet"
                } else {
                    ""
                };
                **text = format!(
                    "{}{} [%{:.0} | İst: %{:.0}{}{}]",
                    badge, u.name, inf, u.stability, allegiance_tag, event_suffix
                );
            } else if full_allegiance {
                **text = format!("{} [%{:.0} · bizim{}]", u.name, inf, event_suffix);
            } else if inf >= 10.0 || is_selected || has_dilemma || is_last_event {
                **text = format!("{}{} [%{:.0}{}]", badge, u.name, inf, event_suffix);
            } else {
                **text = u.name.clone();
            }
            *color = TextColor(if has_dilemma {
                col_crimson
            } else if is_selected || full_allegiance || is_last_event {
                col_gold
            } else if is_hovered || player_dominant {
                col_turquoise
            } else {
                col_primary
            });
        } else if is_selected || is_hovered {
            **text = format!("? Gizemli Bölge #{}", u.id + 1);
            *color = TextColor(col_secondary);
        } else {
            **text = String::new();
        }
    }

    // Update floating tooltip on hovered/inspected inter-universe gateway
    let (ref mut gw_text, ref mut gw_color, ref mut gw_tf, ref mut gw_vis) = *q_gw_label;
    let active_gw = runtime.hovered_gateway.or(runtime.inspected_gateway);
    if let Some((u_a, u_b)) = active_gw {
        let ua = &runtime.sim.universes[u_a as usize];
        let ub = &runtime.sim.universes[u_b as usize];
        let mid = Vec2::new(
            (ua.position[0] + ub.position[0]) * 0.5,
            (ua.position[1] + ub.position[1]) * 0.5 + 14.0,
        );
        gw_tf.translation.x = mid.x;
        gw_tf.translation.y = mid.y;
        let gw_state = ua
            .gateways
            .iter()
            .find(|g| g.target_universe_id == u_b)
            .map(|g| g.state)
            .unwrap_or(GatewayState::Closed);
        let state_str = match gw_state {
            GatewayState::Open => "Açık geçit (İnanç ve ruh akışı. Tıkla: ayrıntı)",
            GatewayState::Closed => "Kapalı geçit (Tıkla: Ayrıntı)",
            GatewayState::Locked { .. } => "Mühürlü geçit (Tıkla: Ayrıntı)",
        };
        ***gw_text = format!("⇄ {state_str}");
        **gw_color = TextColor(col_gold);
        **gw_vis = Visibility::Inherited;
    } else {
        **gw_vis = Visibility::Hidden;
    }
}
