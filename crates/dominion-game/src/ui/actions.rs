//! Button activation: maps `UiAction`s to runtime changes and divine actions.

use super::*;

pub(super) fn on_ui_button_activate(
    activate: On<Activate>,
    q_actions: Query<&UiAction>,
    mut runtime: ResMut<GameRuntimeState>,
    mut q_tab_containers: Query<(&TabContainer, &mut Node)>,
    mut app_exit: MessageWriter<AppExit>,
    mut display: ResMut<DisplaySettings>,
) {
    let Ok(&action) = q_actions.get(activate.entity) else {
        return;
    };

    let sel_u = runtime.selected_universe_id;
    let sel_rival = runtime.selected_rival_deity_id;
    let prev_tutorial = runtime.sim.tutorial_step;
    let prev_outcome_ongoing = matches!(runtime.sim.outcome, GameOutcome::Ongoing);

    match action {
        UiAction::ToggleMainMenu => {
            runtime.show_main_menu = !runtime.show_main_menu;
            runtime.status_message = if runtime.show_main_menu {
                "Ana Menü açıldı.".to_string()
            } else {
                format!(
                    "Kozmik haritaya dönüldü: İlah: {}",
                    runtime.sim.player_deity().name
                )
            };
        }
        UiAction::MainMenuStartNewGame => {
            let idx = runtime.active_scenario_index;
            runtime.start_scenario(idx);
        }
        UiAction::ToggleMainMenuSettings => {
            runtime.main_menu_settings_open = !runtime.main_menu_settings_open;
        }
        UiAction::CycleRandomDeityName => {
            runtime.cycle_random_deity_name();
        }
        UiAction::CycleUiTheme => {
            runtime.cycle_ui_theme();
        }
        UiAction::CycleMapOverlayMode => {
            runtime.cycle_map_overlay_mode();
        }
        UiAction::ToggleAudio => {
            runtime.toggle_audio();
        }
        UiAction::ToggleMusic => {
            runtime.toggle_music();
        }
        UiAction::ToggleBackgroundOptimization => {
            runtime.sim.enable_background_optimization =
                !runtime.sim.enable_background_optimization;
            runtime.status_message = format!(
                "Uzak evren arka plan optimizasyonu: {}",
                if runtime.sim.enable_background_optimization {
                    "AÇIK"
                } else {
                    "KAPALI"
                }
            );
        }
        UiAction::ExitGame => {
            app_exit.write(AppExit::Success);
        }
        UiAction::CycleDisplayMode => {
            display.mode = display.mode.next();
            runtime.status_message = format!("Görüntü modu: {}", display.mode.label_tr());
        }
        UiAction::CycleTextScale => {
            display.text_scale = display.next_text_scale();
            runtime.status_message =
                format!("Arayüz yazı boyutu: %{:.0}", display.text_scale * 100.0);
        }
        UiAction::ToggleBloom => {
            display.bloom = !display.bloom;
            runtime.status_message = format!(
                "Harita ışıması: {}",
                if display.bloom { "AÇIK" } else { "KAPALI" }
            );
        }
        UiAction::SetSpeed(spd) => {
            runtime.speed = spd;
            runtime.status_message = format!("Zaman akışı: {}", spd.label_tr());
        }
        UiAction::StepOneTick => {
            runtime.step_tick_with_visual_feedback();
            runtime.anim_time += 0.45;
            runtime.status_message =
                format!("Simülasyon 1 tur ilerletildi (Tur {}).", runtime.sim.tick);
        }
        UiAction::QuickSave => save_game_state(&mut runtime),
        UiAction::QuickLoad => load_game_state(&mut runtime),
        UiAction::SetOwnershipFilter(of) => {
            runtime.ownership_filter = of;
            runtime.pool_page = 0;
            runtime.status_message = format!("Aidiyet/Durum filtresi: {}", of.label_tr());
        }
        UiAction::CycleTypeFilter => {
            runtime.cycle_type_filter();
            runtime.status_message = match runtime.type_filter {
                Some(t) => format!("Evren kategorisi filtresi: {}", t.name_tr()),
                None => "Evren kategorisi filtresi: Tüm Türler".to_string(),
            };
        }
        UiAction::CycleSortMode => {
            runtime.sort_mode = runtime.sort_mode.next();
            runtime.pool_page = 0;
            runtime.status_message = format!("Sıralama ölçütü: {}", runtime.sort_mode.label_tr());
        }
        UiAction::PrevPoolPage => {
            let total = runtime.filtered_sorted_universes().len();
            let max_page = total.saturating_sub(1) / POOL_SLOTS_PER_PAGE;
            runtime.pool_page = if runtime.pool_page == 0 {
                max_page
            } else {
                runtime.pool_page - 1
            };
        }
        UiAction::NextPoolPage => {
            let total = runtime.filtered_sorted_universes().len();
            let max_page = total.saturating_sub(1) / POOL_SLOTS_PER_PAGE;
            runtime.pool_page = if runtime.pool_page >= max_page {
                0
            } else {
                runtime.pool_page + 1
            };
        }
        UiAction::SelectFilteredSlot(slot) => {
            let list = runtime.filtered_sorted_universes();
            let abs_idx = runtime.pool_page * POOL_SLOTS_PER_PAGE + slot;
            if let Some(&u_id) = list.get(abs_idx) {
                runtime.selected_universe_id = u_id;
                runtime.inspected_gateway = None;
                let u_pos = Vec2::new(
                    runtime.sim.universes[u_id as usize].position[0],
                    runtime.sim.universes[u_id as usize].position[1],
                );
                runtime.camera_snap_target = Some(u_pos);
                runtime.spawn_universe_vfx(u_id, MapVfxKind::SelectionPulse, 0.9);
                let u_name = runtime.sim.universes[u_id as usize].name.clone();
                runtime.status_message = format!("{u_name} seçildi.");
            }
        }
        UiAction::SelectTab(tab) => {
            runtime.active_tab = tab;
            for (tc, mut node) in &mut q_tab_containers {
                node.display = if tc.0 == tab {
                    Display::Flex
                } else {
                    Display::None
                };
            }
        }
        UiAction::ExecuteOrShowTutorialStep => {
            runtime.execute_or_highlight_tutorial_step();
        }
        UiAction::ToggleTutorialCollapse => {
            runtime.tutorial_collapsed = !runtime.tutorial_collapsed;
        }
        UiAction::ResetTutorial => {
            runtime.tutorial_collapsed = false;
            runtime.reset_tutorial();
        }
        UiAction::ClearInspectedGateway => {
            runtime.inspected_gateway = None;
            runtime.status_message = "Evren denetçisi görünümüne dönüldü.".to_string();
        }
        UiAction::SpreadProphecy => {
            runtime.inspected_gateway = None;
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::SpreadProphecy { universe_id: sel_u },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.5;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::ProphecyRings, 1.25);
                runtime.spawn_universe_toast(sel_u, "+Kehanet & İnanç", COL_ACCENT_GOLD);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::HarvestSouls => {
            runtime.inspected_gateway = None;
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::HarvestSouls { universe_id: sel_u },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.65;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::SoulHarvestSwirl, 1.25);
                runtime.spawn_universe_toast(sel_u, "+Ruh Hasadı", COL_ACCENT_PURPLE);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::BestowMiracle => {
            runtime.inspected_gateway = None;
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::BestowMiracle { universe_id: sel_u },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.5;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::HexagonOrder, 1.3);
                runtime.spawn_universe_toast(sel_u, "+İlahi Mucize", COL_ACCENT_TURQUOISE);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::SeedLifeAndOrder => {
            runtime.inspected_gateway = None;
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::SeedLifeAndOrder { universe_id: sel_u },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.65;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::HexagonOrder, 1.4);
                runtime.spawn_universe_toast(sel_u, "+Yaşam & Düzen", COL_ACCENT_TURQUOISE);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::StabilizeReality => {
            runtime.inspected_gateway = None;
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::StabilizeReality { universe_id: sel_u },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.55;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::HexagonOrder, 1.35);
                runtime.spawn_universe_toast(sel_u, "+Gerçeklik Onarıldı", COL_ACCENT_TURQUOISE);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::ExtractCosmicEssence => {
            runtime.inspected_gateway = None;
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::ExtractCosmicEssence { universe_id: sel_u },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.65;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::SoulHarvestSwirl, 1.3);
                runtime.spawn_universe_toast(sel_u, "+Kozmik Öz Damıtıldı", COL_ACCENT_PURPLE);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::EnlightenCivilizations => {
            runtime.inspected_gateway = None;
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::EnlightenCivilizations { universe_id: sel_u },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.65;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::ProphecyRings, 1.35);
                runtime.spawn_universe_toast(sel_u, "☀ Uygarlık Aydınlatıldı!", COL_ACCENT_GOLD);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::ReshapeUniverseDomain => {
            runtime.inspected_gateway = None;
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::ReshapeUniverseDomain { universe_id: sel_u },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.7;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::HexagonOrder, 1.45);
                runtime.spawn_universe_toast(
                    sel_u,
                    "☸ Evren Dokusu Dönüştürüldü!",
                    COL_ACCENT_TURQUOISE,
                );
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::ChannelAmbientEnergy => {
            runtime.inspected_gateway = None;
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::ChannelAmbientEnergy { universe_id: sel_u },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.65;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::SoulHarvestSwirl, 1.35);
                let targets: Vec<Vec2> = runtime.sim.universes[sel_u as usize]
                    .gateways
                    .iter()
                    .filter(|g| matches!(g.state, GatewayState::Open))
                    .filter_map(|g| runtime.sim.universes.get(g.target_universe_id as usize))
                    .map(|u| Vec2::new(u.position[0], u.position[1]))
                    .collect();
                for to_pos in targets {
                    runtime.spawn_universe_vfx(sel_u, MapVfxKind::GatewayBeam { to_pos }, 1.2);
                }
                runtime.spawn_universe_toast(
                    sel_u,
                    "Kozmik Rezonans (+Ruh & Akış)",
                    COL_ACCENT_PURPLE,
                );
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::SmiteRival => {
            runtime.inspected_gateway = None;
            let target_deity = runtime.sim.universes[sel_u as usize]
                .dominant_deity()
                .map(|(id, _)| id)
                .filter(|&id| id != PLAYER_DEITY_ID)
                .unwrap_or(sel_rival);
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::SmiteRivalInfluence {
                    universe_id: sel_u,
                    target_deity_id: target_deity,
                },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.5;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::DivineStrike, 1.2);
                runtime.spawn_universe_toast(sel_u, "✖ İlahi Darbe!", COL_ACCENT_CRIMSON);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::InciteRebellion => {
            runtime.inspected_gateway = None;
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::InciteRebellion { universe_id: sel_u },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.5;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::DivineStrike, 1.2);
                runtime.spawn_universe_toast(sel_u, "✖ İsyan Başlatıldı!", COL_ACCENT_CRIMSON);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::ScoutRegion => {
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::ScoutRegion { universe_id: sel_u },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.5;
                let targets: Vec<Vec2> = runtime.sim.universes[sel_u as usize]
                    .gateways
                    .iter()
                    .filter_map(|g| runtime.sim.universes.get(g.target_universe_id as usize))
                    .map(|u| Vec2::new(u.position[0], u.position[1]))
                    .collect();
                for to_pos in targets {
                    runtime.spawn_universe_vfx(sel_u, MapVfxKind::GatewayBeam { to_pos }, 1.25);
                }
                runtime.spawn_universe_toast(sel_u, "+Kozmik Keşif", COL_ACCENT_TURQUOISE);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::OpenConnectedGateways => {
            let (from_u, target_opt) = if let Some((a, b)) = runtime.inspected_gateway {
                (a, Some(b))
            } else {
                let t = runtime.sim.universes[sel_u as usize]
                    .gateways
                    .iter()
                    .find(|g| !matches!(g.state, GatewayState::Open))
                    .or_else(|| runtime.sim.universes[sel_u as usize].gateways.first())
                    .map(|g| g.target_universe_id);
                (sel_u, t)
            };
            if let Some(to_id) = target_opt {
                let res = runtime.sim.execute_action(
                    PLAYER_DEITY_ID,
                    DivineAction::OpenGateway {
                        from_universe_id: from_u,
                        to_universe_id: to_id,
                    },
                );
                if res.is_ok() {
                    let to_pos = Vec2::new(
                        runtime.sim.universes[to_id as usize].position[0],
                        runtime.sim.universes[to_id as usize].position[1],
                    );
                    runtime.spawn_universe_vfx(from_u, MapVfxKind::GatewayBeam { to_pos }, 1.25);
                    runtime.spawn_universe_toast(from_u, "⇄ Geçit Açıldı", COL_ACCENT_TURQUOISE);
                }
                runtime.status_message = res.unwrap_or_else(|e| e);
            } else {
                runtime.status_message = "Bu evrende açılacak geçit bulunamadı.".to_string();
            }
        }
        UiAction::CloseConnectedGateways => {
            let (from_u, target_opt) = if let Some((a, b)) = runtime.inspected_gateway {
                (a, Some(b))
            } else {
                let t = runtime.sim.universes[sel_u as usize]
                    .gateways
                    .iter()
                    .find(|g| matches!(g.state, GatewayState::Open))
                    .map(|g| g.target_universe_id);
                (sel_u, t)
            };
            if let Some(to_id) = target_opt {
                let res = runtime.sim.execute_action(
                    PLAYER_DEITY_ID,
                    DivineAction::CloseGateway {
                        from_universe_id: from_u,
                        to_universe_id: to_id,
                    },
                );
                if res.is_ok() {
                    let to_pos = Vec2::new(
                        runtime.sim.universes[to_id as usize].position[0],
                        runtime.sim.universes[to_id as usize].position[1],
                    );
                    runtime.spawn_universe_vfx(from_u, MapVfxKind::GatewayBeam { to_pos }, 1.0);
                    runtime.spawn_universe_toast(from_u, "✖ Geçit Kapatıldı", COL_ACCENT_GOLD);
                }
                runtime.status_message = res.unwrap_or_else(|e| e);
            } else {
                runtime.status_message = "Bu evrende açık geçit bulunmuyor.".to_string();
            }
        }
        UiAction::FocusSelectedUniverse => {
            runtime.focus_selected_universe();
        }
        UiAction::FocusLatestEventUniverse => {
            runtime.focus_latest_event_universe();
        }
        UiAction::ResolveDilemmaChoice(choose_first) => {
            let dilemma_u = runtime
                .sim
                .active_dilemma
                .as_ref()
                .map(|d| d.universe_id)
                .unwrap_or(sel_u);
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::ResolveDilemma { choose_first },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.65;
                runtime.ui_banner_flash_timer = 0.75;
                runtime.spawn_universe_vfx(dilemma_u, MapVfxKind::ProphecyRings, 1.3);
                runtime.spawn_universe_toast(dilemma_u, "İkilem Kararı Verildi", COL_ACCENT_GOLD);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::UnlockNextInTree(tree) => {
            let next_power = PowerId::ALL
                .into_iter()
                .find(|p| p.tree() == tree && !runtime.sim.player_deity().has_power(*p));
            if let Some(power) = next_power {
                let res = runtime
                    .sim
                    .execute_action(PLAYER_DEITY_ID, DivineAction::UnlockPower { power });
                if res.is_ok() {
                    runtime.ui_resource_flash_timer = 0.7;
                    runtime.spawn_universe_vfx(sel_u, MapVfxKind::ProphecyRings, 1.35);
                    runtime.spawn_universe_toast(
                        sel_u,
                        format!("Güç Açıldı: {}", power.name_tr()),
                        COL_ACCENT_GOLD,
                    );
                }
                runtime.status_message = res.unwrap_or_else(|e| e);
            } else {
                runtime.status_message =
                    format!("{} ağacındaki tüm güçler zaten açıldı!", tree.name_tr());
            }
        }
        UiAction::PrevRivalDeity => {
            let max_rival = (runtime.sim.deities.len().saturating_sub(1)).max(1) as u32;
            runtime.selected_rival_deity_id = if sel_rival <= 1 {
                max_rival
            } else {
                sel_rival - 1
            };
            runtime.pantheon_deity_id = runtime.selected_rival_deity_id;
        }
        UiAction::NextRivalDeity => {
            let max_rival = (runtime.sim.deities.len().saturating_sub(1)).max(1) as u32;
            runtime.selected_rival_deity_id = if sel_rival >= max_rival {
                1
            } else {
                sel_rival + 1
            };
            runtime.pantheon_deity_id = runtime.selected_rival_deity_id;
        }
        UiAction::FocusRivalUniverse => {
            runtime.focus_rival_deity_universe();
        }
        UiAction::SelectPantheonDeity(d_id) => {
            let max_id = runtime.sim.deities.len().saturating_sub(1) as u32;
            runtime.pantheon_deity_id = d_id.min(max_id);
            if runtime.pantheon_deity_id != PLAYER_DEITY_ID {
                runtime.selected_rival_deity_id = runtime.pantheon_deity_id;
            }
        }
        UiAction::InvokeSignature => {
            runtime.inspected_gateway = None;
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::InvokeSignatureMiracle {
                    universe_id: Some(sel_u),
                    target_deity_id: None,
                },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.65;
                runtime.ui_banner_flash_timer = 0.9;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::ProphecyRings, 1.6);
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::HexagonOrder, 1.3);
                let name = runtime.sim.player_deity().signature().name_tr();
                runtime.spawn_universe_toast(sel_u, name.to_string(), COL_ACCENT_GOLD);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::SendDivineGift => {
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::SendDivineGift {
                    target_deity_id: sel_rival,
                },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.55;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::HexagonOrder, 1.15);
                runtime.spawn_universe_toast(sel_u, "Ruh Armağanı (+28 İlişki)", COL_ACCENT_GOLD);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::OfferPact => {
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::OfferDiplomaticPact {
                    target_deity_id: sel_rival,
                },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.5;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::HexagonOrder, 1.15);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::DemandTribute => {
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::DemandTribute {
                    target_deity_id: sel_rival,
                },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.65;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::SoulHarvestSwirl, 1.2);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::DeclareHolyWar => {
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::DeclareHolyWar {
                    target_deity_id: sel_rival,
                },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.65;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::DivineStrike, 1.3);
                runtime.spawn_universe_toast(
                    sel_u,
                    "⚔ Kutsal Rekabet İlan Edildi!",
                    COL_ACCENT_CRIMSON,
                );
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::DisruptRivalRitual => {
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::DisruptRivalAscension {
                    target_deity_id: sel_rival,
                },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.75;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::DivineStrike, 1.35);
                runtime.spawn_universe_toast(
                    sel_u,
                    "Rakip Ritüeli Sabote Edildi!",
                    COL_ACCENT_CRIMSON,
                );
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::SealRival => {
            let res = runtime.sim.execute_action(
                PLAYER_DEITY_ID,
                DivineAction::SealWeakenedDeity {
                    target_deity_id: sel_rival,
                },
            );
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.85;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::DivineStrike, 1.5);
                runtime.spawn_universe_toast(sel_u, "Rakip Tanrı Mühürlendi!", COL_ACCENT_GOLD);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::ConsecrateSouls => {
            let res = runtime
                .sim
                .execute_action(PLAYER_DEITY_ID, DivineAction::ConsecrateSouls);
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.65;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::ProphecyRings, 1.2);
                runtime.spawn_universe_toast(sel_u, "+Ruh Sunusu (Nüfuz)", COL_ACCENT_GOLD);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::AdvanceAscension => {
            let res = runtime
                .sim
                .execute_action(PLAYER_DEITY_ID, DivineAction::AdvanceAscensionRitual);
            if res.is_ok() {
                runtime.ui_resource_flash_timer = 0.8;
                runtime.spawn_universe_vfx(sel_u, MapVfxKind::ProphecyRings, 1.5);
                runtime.spawn_universe_toast(sel_u, "Aşkınlık Ritüeli +%10", COL_ACCENT_GOLD);
            }
            runtime.status_message = res.unwrap_or_else(|e| e);
        }
        UiAction::ContinueInSandbox => {
            runtime.sim.continue_in_sandbox_mode();
            runtime.endgame_modal_dismissed = true;
            runtime.speed = SimSpeed::Normal1x;
            runtime.status_message =
                "Sonsuz Havuz (Sandbox) moduna geçildi; kozmik tarihin akmaya devam ediyor!"
                    .to_string();
        }
        UiAction::DismissEndgameModal => {
            runtime.endgame_modal_dismissed = true;
        }
        UiAction::PrevGuideChapter => {
            let total = built_in_guide_chapters().len().max(1);
            runtime.guide_chapter_index = if runtime.guide_chapter_index == 0 {
                total - 1
            } else {
                runtime.guide_chapter_index - 1
            };
        }
        UiAction::NextGuideChapter => {
            let total = built_in_guide_chapters().len().max(1);
            runtime.guide_chapter_index = (runtime.guide_chapter_index + 1) % total;
        }
        UiAction::SelectGuideChapter(idx) => {
            let total = built_in_guide_chapters().len().max(1);
            runtime.guide_chapter_index = idx.min(total - 1);
        }
        UiAction::StartScenario(idx) => {
            runtime.start_scenario(idx);
        }
        UiAction::ToggleHighContrastSymbols => {
            runtime.high_contrast_symbols = !runtime.high_contrast_symbols;
            runtime.status_message = format!(
                "Yüksek kontrastlı tehlike sembolleri: {}",
                if runtime.high_contrast_symbols {
                    "AÇIK"
                } else {
                    "KAPALI"
                }
            );
        }
    }

    if prev_outcome_ongoing && !matches!(runtime.sim.outcome, GameOutcome::Ongoing) {
        runtime.endgame_modal_dismissed = false;
        if matches!(runtime.sim.outcome, GameOutcome::PlayerVictory { .. }) {
            runtime.play_sfx(CosmicSfxKind::VictoryFanfare);
        } else {
            runtime.play_sfx(CosmicSfxKind::DivineStrike);
        }
    }

    // Trigger procedural synthesizer feedback tailored to the action category
    let sfx_kind = match action {
        UiAction::ToggleAudio | UiAction::ToggleMusic | UiAction::CycleMapOverlayMode => None,
        UiAction::SpreadProphecy
        | UiAction::EnlightenCivilizations
        | UiAction::SendDivineGift
        | UiAction::OfferPact
        | UiAction::ConsecrateSouls => Some(CosmicSfxKind::ProphecyChime),
        UiAction::HarvestSouls | UiAction::ExtractCosmicEssence | UiAction::DemandTribute => {
            Some(CosmicSfxKind::SoulHarvest)
        }
        UiAction::BestowMiracle
        | UiAction::SeedLifeAndOrder
        | UiAction::StabilizeReality
        | UiAction::ReshapeUniverseDomain
        | UiAction::UnlockNextInTree(_)
        | UiAction::InvokeSignature
        | UiAction::AdvanceAscension => Some(CosmicSfxKind::MiracleChord),
        UiAction::SmiteRival
        | UiAction::InciteRebellion
        | UiAction::DeclareHolyWar
        | UiAction::DisruptRivalRitual
        | UiAction::SealRival => Some(CosmicSfxKind::DivineStrike),
        UiAction::ScoutRegion
        | UiAction::OpenConnectedGateways
        | UiAction::CloseConnectedGateways
        | UiAction::ChannelAmbientEnergy => Some(CosmicSfxKind::GatewayPulse),
        UiAction::SelectFilteredSlot(_)
        | UiAction::FocusSelectedUniverse
        | UiAction::FocusLatestEventUniverse
        | UiAction::FocusRivalUniverse => Some(CosmicSfxKind::UniverseSelect),
        UiAction::ResolveDilemmaChoice(_) | UiAction::ExecuteOrShowTutorialStep => {
            Some(CosmicSfxKind::CosmicEventAlert)
        }
        _ => Some(CosmicSfxKind::UiClick),
    };
    if let Some(kind) = sfx_kind {
        runtime.play_sfx(kind);
    }

    // Celebrate tutorial step advancement with banner flash + floating map toast
    if runtime.sim.tutorial_step != prev_tutorial {
        runtime.ui_banner_flash_timer = 1.1;
        runtime.ui_resource_flash_timer = 0.85;
        runtime.play_sfx(CosmicSfxKind::CosmicEventAlert);
        runtime.spawn_universe_toast(sel_u, "Eğitici Görev Tamamlandı! (+Ödül)", COL_ACCENT_GOLD);
    }
}

pub(super) fn is_action_currently_selected(action: &UiAction, runtime: &GameRuntimeState) -> bool {
    match action {
        UiAction::SetSpeed(spd) => runtime.speed == *spd,
        UiAction::SelectTab(tab) => runtime.active_tab == *tab,
        UiAction::SetOwnershipFilter(of) => runtime.ownership_filter == *of,
        UiAction::SelectGuideChapter(idx) => runtime.guide_chapter_index == *idx,
        UiAction::SelectPantheonDeity(d_id) => runtime.pantheon_deity_id == *d_id,
        UiAction::StartScenario(idx) => runtime.active_scenario_index == *idx,
        UiAction::ToggleMainMenuSettings => runtime.main_menu_settings_open,
        UiAction::ToggleAudio => runtime.audio_enabled,
        UiAction::ToggleMusic => runtime.audio_enabled && runtime.music_enabled,
        UiAction::FocusSelectedUniverse => {
            runtime.sim.focused_universe_id == Some(runtime.selected_universe_id)
        }
        UiAction::ResolveDilemmaChoice(_) => runtime.sim.active_dilemma.is_some(),
        _ => false,
    }
}

/// Returns true if this UI button represents a Sovereign universe action AND the player
/// does NOT currently dominate the selected universe (`!u.is_dominated_by(PLAYER_DEITY_ID)`),
/// or if it is a Dilemma Choice button while no active dilemma is present.
pub(super) fn is_ui_action_sovereign_locked(action: &UiAction, runtime: &GameRuntimeState) -> bool {
    if matches!(action, UiAction::ResolveDilemmaChoice(_)) {
        return runtime.sim.active_dilemma.is_none();
    }
    if matches!(action, UiAction::ConsecrateSouls) {
        return runtime
            .sim
            .player_deity()
            .consecrate_cooldown_remaining(runtime.sim.tick)
            > 0;
    }
    if matches!(action, UiAction::InvokeSignature) {
        let player = runtime.sim.player_deity();
        let ready = player.signature_cooldown_remaining(runtime.sim.tick) == 0;
        let target_ok = runtime
            .sim
            .universes
            .get(runtime.selected_universe_id as usize)
            .is_some_and(|u| u.discovered_by_player && !u.is_destroyed);
        return !(ready && target_ok);
    }
    let is_sovereign_btn = matches!(
        action,
        UiAction::HarvestSouls
            | UiAction::BestowMiracle
            | UiAction::SeedLifeAndOrder
            | UiAction::StabilizeReality
            | UiAction::ExtractCosmicEssence
            | UiAction::EnlightenCivilizations
            | UiAction::ReshapeUniverseDomain
            | UiAction::ChannelAmbientEnergy
            | UiAction::ScoutRegion
            | UiAction::CloseConnectedGateways
            | UiAction::FocusSelectedUniverse
    );
    if !is_sovereign_btn {
        return false;
    }
    let sel_u = runtime.selected_universe_id as usize;
    !runtime
        .sim
        .universes
        .get(sel_u)
        .is_some_and(|u| u.discovered_by_player && u.is_dominated_by(PLAYER_DEITY_ID))
}

pub(super) fn ui_action_to_divine_action(
    action: &UiAction,
    runtime: &GameRuntimeState,
) -> Option<DivineAction> {
    let player = runtime.sim.player_deity();
    let sel_u = runtime.selected_universe_id;
    let sel_rival = runtime.selected_rival_deity_id;
    match action {
        UiAction::SpreadProphecy => Some(DivineAction::SpreadProphecy { universe_id: sel_u }),
        UiAction::HarvestSouls => Some(DivineAction::HarvestSouls { universe_id: sel_u }),
        UiAction::BestowMiracle => Some(DivineAction::BestowMiracle { universe_id: sel_u }),
        UiAction::SeedLifeAndOrder => Some(DivineAction::SeedLifeAndOrder { universe_id: sel_u }),
        UiAction::StabilizeReality => Some(DivineAction::StabilizeReality { universe_id: sel_u }),
        UiAction::ExtractCosmicEssence => {
            Some(DivineAction::ExtractCosmicEssence { universe_id: sel_u })
        }
        UiAction::EnlightenCivilizations => {
            Some(DivineAction::EnlightenCivilizations { universe_id: sel_u })
        }
        UiAction::ReshapeUniverseDomain => {
            Some(DivineAction::ReshapeUniverseDomain { universe_id: sel_u })
        }
        UiAction::ChannelAmbientEnergy => {
            Some(DivineAction::ChannelAmbientEnergy { universe_id: sel_u })
        }
        UiAction::SmiteRival => Some(DivineAction::SmiteRivalInfluence {
            universe_id: sel_u,
            target_deity_id: sel_rival,
        }),
        UiAction::InciteRebellion => Some(DivineAction::InciteRebellion { universe_id: sel_u }),
        UiAction::ScoutRegion => Some(DivineAction::ScoutRegion { universe_id: sel_u }),
        UiAction::InvokeSignature => Some(DivineAction::InvokeSignatureMiracle {
            universe_id: Some(sel_u),
            target_deity_id: None,
        }),
        UiAction::OpenConnectedGateways => Some(DivineAction::OpenGateway {
            from_universe_id: sel_u,
            to_universe_id: 0,
        }),
        UiAction::CloseConnectedGateways => Some(DivineAction::CloseGateway {
            from_universe_id: sel_u,
            to_universe_id: 0,
        }),
        UiAction::SendDivineGift => Some(DivineAction::SendDivineGift {
            target_deity_id: sel_rival,
        }),
        UiAction::OfferPact => Some(DivineAction::OfferDiplomaticPact {
            target_deity_id: sel_rival,
        }),
        UiAction::DemandTribute => Some(DivineAction::DemandTribute {
            target_deity_id: sel_rival,
        }),
        UiAction::DeclareHolyWar => Some(DivineAction::DeclareHolyWar {
            target_deity_id: sel_rival,
        }),
        UiAction::DisruptRivalRitual => Some(DivineAction::DisruptRivalAscension {
            target_deity_id: sel_rival,
        }),
        UiAction::SealRival => Some(DivineAction::SealWeakenedDeity {
            target_deity_id: sel_rival,
        }),
        UiAction::ConsecrateSouls => Some(DivineAction::ConsecrateSouls),
        UiAction::AdvanceAscension => Some(DivineAction::AdvanceAscensionRitual),
        UiAction::UnlockNextInTree(tree) => PowerId::ALL
            .into_iter()
            .find(|p| p.tree() == *tree && !player.has_power(*p))
            .map(|power| DivineAction::UnlockPower { power }),
        _ => None,
    }
}

pub(super) fn can_afford_ui_action(action: &UiAction, runtime: &GameRuntimeState) -> bool {
    let player = runtime.sim.player_deity();
    if let Some(act) = ui_action_to_divine_action(action, runtime) {
        player
            .resources
            .can_afford(&runtime.sim.action_cost(PLAYER_DEITY_ID, &act))
    } else {
        true
    }
}
