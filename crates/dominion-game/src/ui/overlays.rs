//! Event log, endgame modal, main menu overlay and HUD visibility.

use super::*;

pub(super) fn refresh_bottom_event_log_text(
    runtime: Res<GameRuntimeState>,
    mut last_key: Local<BottomLogCacheKey>,
    mut q_log: Single<&mut Text, With<BottomEventLogText>>,
) {
    if last_key.initialized
        && last_key.tick == runtime.sim.tick
        && last_key.next_event_id == runtime.sim.next_event_id
        && last_key.status_message == runtime.status_message
    {
        return;
    }
    last_key.initialized = true;
    last_key.tick = runtime.sim.tick;
    last_key.next_event_id = runtime.sim.next_event_id;
    last_key.status_message.clone_from(&runtime.status_message);

    let mut lines = format!("BİLGİ: {}\n", runtime.status_message);

    match &runtime.sim.outcome {
        GameOutcome::Ongoing => {}
        GameOutcome::PlayerVictory { path, summary, .. } => {
            lines.push_str(&format!(
                "★ KOZMİK ZAFER ({}) — {}\n",
                path.name_tr(),
                summary
            ));
        }
        GameOutcome::PlayerDefeat { reason, .. } => {
            lines.push_str(&format!("✖ KOZMİK YENİLGİ — {reason}\n"));
        }
    }

    for ev in runtime.sim.events.iter().rev().take(3) {
        lines.push_str(&format!(
            "• [Tur {}] {} {} — {}\n",
            ev.tick,
            ev.kind.symbol_tag(),
            ev.title,
            ev.description
        ));
    }

    set_text_if_changed(&mut q_log, lines);
}

pub(super) fn refresh_endgame_modal(
    runtime: Res<GameRuntimeState>,
    mut q_modal: Single<(&mut Node, &mut BorderColor), With<EndgameModalOverlay>>,
    mut q_body: Single<&mut Text, With<EndgameModalBodyText>>,
) {
    let (ref mut node, ref mut border) = *q_modal;
    if matches!(runtime.sim.outcome, GameOutcome::Ongoing) || runtime.endgame_modal_dismissed {
        if node.display != Display::None {
            node.display = Display::None;
        }
        return;
    }

    if node.display != Display::Flex {
        node.display = Display::Flex;
    }
    let player = runtime.sim.player_deity();
    let dom_u = runtime.sim.dominated_universe_count(PLAYER_DEITY_ID);
    let full_u = runtime.sim.full_allegiance_universe_count(PLAYER_DEITY_ID);
    let sealed = runtime.sim.sealed_rival_count();
    let shaped = runtime
        .sim
        .harmonious_shaped_universe_count(PLAYER_DEITY_ID);

    match &runtime.sim.outcome {
        GameOutcome::Ongoing => {}
        GameOutcome::PlayerVictory {
            path,
            tick,
            summary,
        } => {
            border.set_all(COL_ACCENT_GOLD);
            set_text_if_changed(
                &mut q_body,
                format!(
                    "★★★ KOZMİK ZAFER: {} ★★★\n\n\
                    {}\n\n\
                    --- Kozmik İmparatorluk İstatistiklerin ({}) ---\n\
                    • Tamamlanan Tur: {}\n\
                    • ★ Tam Aidiyet Kurulan Evrenler: {}\n\
                    • Toplam Baskın Evrenler: {} / 60\n\
                    • Mühürlenen Rakip Tanrılar: {} / 8\n\
                    • Açılan İlahi Güçler: {} / 15\n\
                    • Kusursuz Düzenli Evrenler: {}\n\n\
                    Dilersen 'Sonsuz Havuz Modunda Devam Et' butonuna tıklayarak mevcut evren havuzunda sınırsız oynamaya devam edebilirsin!",
                    path.name_tr(),
                    summary,
                    player.name,
                    tick,
                    full_u,
                    dom_u,
                    sealed,
                    player.unlocked_powers.len(),
                    shaped
                ),
            );
        }
        GameOutcome::PlayerDefeat { tick, reason } => {
            border.set_all(COL_ACCENT_CRIMSON);
            set_text_if_changed(
                &mut q_body,
                format!(
                    "✖✖✖ KOZMİK YENİLGİ (Tur {}) ✖✖✖\n\n\
                    {}\n\n\
                    --- Son Durum Özeti ({}) ---\n\
                    • ★ Tam Aidiyet Evrenlerin: {}\n\
                    • Baskın Evrenlerin: {}\n\
                    • Mühürlenen Rakipler: {}\n\
                    • Açılan İlahi Güçlerin: {} / 15\n\n\
                    Dilersen 'Sonsuz Havuz Modunda Devam Et' ile bu evrende devam edebilir veya yeni bir senaryo başlatabilirsin.",
                    tick,
                    reason,
                    player.name,
                    full_u,
                    dom_u,
                    sealed,
                    player.unlocked_powers.len()
                ),
            );
        }
    }
}

pub(super) type MainMenuDeityNameFilter = (
    With<MainMenuDeityNameText>,
    Without<MainMenuSettingsText>,
    Without<MainMenuScenarioText>,
);

pub(super) type MainMenuSettingsTextFilter = (
    With<MainMenuSettingsText>,
    Without<MainMenuDeityNameText>,
    Without<MainMenuScenarioText>,
);

pub(super) type MainMenuScenarioTextFilter = (
    With<MainMenuScenarioText>,
    Without<MainMenuDeityNameText>,
    Without<MainMenuSettingsText>,
);

#[allow(clippy::too_many_arguments)] // Bevy system parameters
pub(super) fn refresh_main_menu_overlay(
    runtime: Res<GameRuntimeState>,
    mut q_overlay: Single<&mut Node, (With<MainMenuOverlay>, Without<MainMenuSettingsContainer>)>,
    mut q_settings_box: Single<
        &mut Node,
        (With<MainMenuSettingsContainer>, Without<MainMenuOverlay>),
    >,
    mut q_name_text: Single<&mut Text, MainMenuDeityNameFilter>,
    mut q_settings_text: Single<&mut Text, MainMenuSettingsTextFilter>,
    mut q_scenario_text: Single<&mut Text, MainMenuScenarioTextFilter>,
    display: Res<DisplaySettings>,
    resolution: Res<ResolutionScale>,
    window: Single<&Window, With<bevy::window::PrimaryWindow>>,
) {
    let target_overlay_disp = if runtime.show_main_menu {
        Display::Flex
    } else {
        Display::None
    };
    if q_overlay.display != target_overlay_disp {
        q_overlay.display = target_overlay_disp;
    }

    if !runtime.show_main_menu {
        return;
    }

    let target_settings_disp = if runtime.main_menu_settings_open {
        Display::Flex
    } else {
        Display::None
    };
    if q_settings_box.display != target_settings_disp {
        q_settings_box.display = target_settings_disp;
    }

    let shown_name = if runtime.player_name_input.is_empty() {
        "Aethelgard"
    } else {
        &runtime.player_name_input
    };
    set_text_if_changed(&mut q_name_text, format!("♛  {}", shown_name));

    let scenarios = built_in_scenarios();
    let cur_scen = &scenarios[runtime
        .active_scenario_index
        .min(scenarios.len().saturating_sub(1))];
    set_text_if_changed(
        &mut q_scenario_text,
        format!("{}\n{}", cur_scen.title_tr, cur_scen.subtitle_tr),
    );
    set_text_if_changed(
        &mut q_settings_text,
        format!(
            "Ekran: {} · {}×{} piksel\n\
            Arayüz ölçeği: ×{:.2} (çözünürlük ×{:.2} · yazı %{:.0}) · Işıma: {}\n\
            Senaryo: {} ({})\n\
            Tema: {} · Ses (V): {}\n\
            Tehlike sembolleri (▲): {} · Uzak evren optimizasyonu: {}",
            display.mode.label_tr(),
            window.physical_width(),
            window.physical_height(),
            resolution.0 * display.text_scale,
            resolution.0,
            display.text_scale * 100.0,
            if display.bloom { "AÇIK" } else { "KAPALI" },
            cur_scen.title_tr,
            cur_scen.subtitle_tr,
            runtime.theme_name_tr(),
            if runtime.audio_enabled {
                "AÇIK"
            } else {
                "KAPALI"
            },
            if runtime.high_contrast_symbols {
                "AÇIK"
            } else {
                "KAPALI"
            },
            if runtime.sim.enable_background_optimization {
                "AÇIK"
            } else {
                "KAPALI"
            }
        ),
    );
}

#[derive(Default)]
pub(super) struct MainMenuEntryTransition {
    pub(super) was_open: bool,
    pub(super) elapsed_secs: f32,
}

pub(super) type MainMenuPanelComponents<'a> = (&'a mut UiTransform, &'a mut BackgroundColor);
pub(super) type MainMenuPanelFilter = (With<MainMenuIntroPanel>, Without<MainMenuOverlay>);

pub(super) fn refresh_gameplay_hud_visibility(
    runtime: Res<GameRuntimeState>,
    mut q_hud: Query<&mut Node, With<GameplayHudLayer>>,
) {
    let display = if runtime.show_main_menu {
        Display::None
    } else {
        Display::Flex
    };

    for mut node in &mut q_hud {
        if node.display != display {
            node.display = display;
        }
    }
}

pub(super) fn animate_main_menu_entry(
    time: Res<Time>,
    runtime: Res<GameRuntimeState>,
    mut transition: Local<MainMenuEntryTransition>,
    mut q_overlay: Single<
        &mut BackgroundColor,
        (With<MainMenuOverlay>, Without<MainMenuIntroPanel>),
    >,
    q_panel: Single<MainMenuPanelComponents<'_>, MainMenuPanelFilter>,
) {
    if transition.was_open != runtime.show_main_menu {
        transition.was_open = runtime.show_main_menu;
        transition.elapsed_secs = 0.0;
    }

    if runtime.show_main_menu {
        transition.elapsed_secs = (transition.elapsed_secs + time.delta_secs()).min(0.24);
    }

    let progress = (transition.elapsed_secs / 0.24).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - progress).powi(3);
    let (mut transform, mut panel_background) = q_panel.into_inner();
    transform.translation.x = px(if runtime.show_main_menu {
        -14.0 * (1.0 - eased)
    } else {
        -14.0
    });
    panel_background.0 = COL_BG_DEEP.with_alpha(if runtime.show_main_menu {
        0.96 * eased
    } else {
        0.0
    });
    q_overlay.0 = COL_BG_VOID.with_alpha(if runtime.show_main_menu {
        0.46 * eased
    } else {
        0.0
    });
}
