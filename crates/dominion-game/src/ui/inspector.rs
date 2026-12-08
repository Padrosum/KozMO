//! Right-hand inspector panel refresh.

use super::*;

pub(super) type BannerFilter = (
    With<RightTutorialBannerText>,
    Without<RightInspectorBodyText>,
    Without<InspectorBarLabel>,
    Without<UniverseSovereigntyBannerText>,
);

pub(super) type BodyFilter = (
    With<RightInspectorBodyText>,
    Without<RightTutorialBannerText>,
    Without<InspectorBarLabel>,
    Without<UniverseSovereigntyBannerText>,
);

pub(super) type SovereigntyBannerFilter = (
    With<UniverseSovereigntyBannerText>,
    Without<RightTutorialBannerText>,
    Without<RightInspectorBodyText>,
    Without<InspectorBarLabel>,
);

pub(super) type BarLabelFilter = (
    Without<RightTutorialBannerText>,
    Without<RightInspectorBodyText>,
    Without<UniverseSovereigntyBannerText>,
);

pub(super) type TabContainerFilter = (
    Without<DilemmaButtonRow>,
    Without<RightTutorialButtonsRow>,
    Without<InspectorBarFill>,
    Without<TutorialBannerContainer>,
);

pub(super) type TutorialBoxFilter = (
    With<TutorialBannerContainer>,
    Without<TabContainer>,
    Without<DilemmaButtonRow>,
    Without<RightTutorialButtonsRow>,
    Without<InspectorBarFill>,
);

#[allow(clippy::too_many_arguments)]
pub(super) fn refresh_right_inspector_text(
    time: Res<Time>,
    mut runtime: ResMut<GameRuntimeState>,
    mut last_key: Local<RightInspectorCacheKey>,
    mut q_banner: Single<(&mut Text, &mut TextColor), BannerFilter>,
    mut q_banner_box: Single<&mut Node, TutorialBoxFilter>,
    mut q_body: Single<&mut Text, BodyFilter>,
    mut q_sov_banner: Single<(&mut Text, &mut TextColor), SovereigntyBannerFilter>,
    mut q_bar_labels: Query<(&InspectorBarLabel, &mut Text), BarLabelFilter>,
    mut q_bar_fills: Query<(&InspectorBarFill, &mut Node, &mut BackgroundColor)>,
    mut q_tab_containers: Query<(&TabContainer, &mut Node), TabContainerFilter>,
) {
    let dt = time.delta_secs();
    if runtime.ui_banner_flash_timer > 0.0 {
        runtime.ui_banner_flash_timer = (runtime.ui_banner_flash_timer - dt).max(0.0);
    }

    let (ref mut banner_text, ref mut banner_color) = *q_banner;
    let banner_flash = (runtime.ui_banner_flash_timer / 0.85).clamp(0.0, 1.0);
    let target_banner_col = if banner_flash > 0.05 {
        lerp_color(COL_ACCENT_GOLD, COL_ACCENT_TURQUOISE, banner_flash)
    } else if runtime.sim.active_dilemma.is_some() {
        COL_ACCENT_TURQUOISE
    } else {
        COL_ACCENT_GOLD
    };
    if color_differs(banner_color.0, target_banner_col) {
        banner_color.0 = target_banner_col;
    }

    let cur_key = RightInspectorCacheKey {
        initialized: true,
        tick: runtime.sim.tick,
        ledger_len: runtime.sim.ledger.recent_entries.len(),
        next_event_id: runtime.sim.next_event_id,
        selected_universe_id: runtime.selected_universe_id,
        inspected_gateway: runtime.inspected_gateway,
        selected_rival_deity_id: runtime.selected_rival_deity_id,
        active_tab: runtime.active_tab,
        guide_chapter_index: runtime.guide_chapter_index,
        tutorial_step: runtime.sim.tutorial_step,
        tutorial_collapsed: runtime.tutorial_collapsed,
        active_scenario_index: runtime.active_scenario_index,
        focused_universe_id: runtime.sim.focused_universe_id,
        ui_theme_index: runtime.ui_theme_index,
    };

    if *last_key == cur_key {
        return;
    }
    *last_key = cur_key;

    for (tc, mut node) in &mut q_tab_containers {
        let target_disp = if tc.0 == runtime.active_tab {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != target_disp {
            node.display = target_disp;
        }
    }

    // The banner hugs its text; collapsing shortens the text itself.
    let target_banner_h = Val::Auto;
    if q_banner_box.height != target_banner_h {
        q_banner_box.height = target_banner_h;
    }

    // Update top Tutorial & Active Dilemma Banner
    let tut = runtime.sim.tutorial_step;
    let reward = tut.reward();
    let reward_str = if tut == TutorialStep::Completed {
        String::new()
    } else {
        format!(
            " (+{}R, +{}N, +{}Ö)",
            reward.souls, reward.influence, reward.cosmic_essence
        )
    };

    let next_banner_str = if let Some(d) = &runtime.sim.active_dilemma {
        if runtime.tutorial_collapsed {
            format!("Aktif ikilem: {}", d.title)
        } else {
            format!("Aktif ikilem: {}\n{}", d.title, d.description)
        }
    } else if runtime.tutorial_collapsed {
        format!("Eğitici: {}", tut.title_tr())
    } else {
        format!(
            "Eğitici: {}{}\n{}",
            tut.title_tr(),
            reward_str,
            tut.instruction_tr()
        )
    };
    set_text_if_changed(banner_text, next_banner_str);

    // Update Visual Progress Bars (3 bars) + Sovereignty Banner
    let u_idx =
        (runtime.selected_universe_id as usize).min(runtime.sim.universes.len().saturating_sub(1));
    let u = &runtime.sim.universes[u_idx];
    let (ref mut sov_text, ref mut sov_color) = *q_sov_banner;
    if u.discovered_by_player && u.is_dominated_by(PLAYER_DEITY_ID) {
        set_text_if_changed(
            sov_text,
            "♛ Hâkimiyet emirleri (✓ Söz sahibisin, tüm güçler açık)".to_string(),
        );
        if color_differs(sov_color.0, COL_ACCENT_GOLD) {
            sov_color.0 = COL_ACCENT_GOLD;
        }
    } else {
        set_text_if_changed(
            sov_text,
            "⊗ Hâkimiyet emirleri (Kilitli: önce Baskın İlah Olmalısın!)".to_string(),
        );
        if color_differs(sov_color.0, COL_ACCENT_CRIMSON) {
            sov_color.0 = COL_ACCENT_CRIMSON;
        }
    }

    let (dom_ratio, trans_ratio, cre_ratio) = runtime.sim.victory_progress_ratios(PLAYER_DEITY_ID);

    let bar_specs: [(String, f32, Color); 3] = if runtime.active_tab == InspectorTab::Universe
        && runtime.inspected_gateway.is_none()
    {
        if u.discovered_by_player {
            let my_inf = u.influence_of(PLAYER_DEITY_ID);
            [
                (
                    format!("Evren İstikrarı: %{:.0}", u.stability),
                    (u.stability / 100.0).clamp(0.0, 1.0),
                    if u.stability < 35.0 {
                        COL_ACCENT_CRIMSON
                    } else {
                        COL_ACCENT_TURQUOISE
                    },
                ),
                (
                    format!("Tehlike Seviyesi: %{:.0}", u.danger_level),
                    (u.danger_level / 100.0).clamp(0.0, 1.0),
                    COL_ACCENT_CRIMSON,
                ),
                (
                    format!("Aidiyetimiz: %{:.0} (Hedef: %65 Tam Aidiyet)", my_inf),
                    (my_inf / 100.0).clamp(0.0, 1.0),
                    if u.has_full_allegiance(PLAYER_DEITY_ID) {
                        COL_ACCENT_GOLD
                    } else {
                        COL_ACCENT_PURPLE
                    },
                ),
            ]
        } else {
            [
                (
                    "İstikrar: ? (Keşfedilmedi)".to_string(),
                    0.0,
                    COL_TEXT_SECONDARY,
                ),
                (
                    "Tehlike: ? (Keşfedilmedi)".to_string(),
                    0.0,
                    COL_TEXT_SECONDARY,
                ),
                (
                    "Aidiyet: ? (Keşfedilmedi)".to_string(),
                    0.0,
                    COL_TEXT_SECONDARY,
                ),
            ]
        }
    } else {
        [
                (
                    format!(
                        "1. Hâkimiyet Zaferi: %{:.0} ({DOMINION_REQUIRED_DOMINATED} Baskın · {DOMINION_REQUIRED_FULL_ALLEGIANCE} Tam · {DOMINION_REQUIRED_SEALED_RIVALS} Mühür)",
                        dom_ratio * 100.0
                    ),
                    dom_ratio,
                    COL_ACCENT_GOLD,
                ),
                (
                    format!(
                        "2. Aşkınlık Zaferi: %{:.0} (%100 Ritüel · {TRANSCENDENCE_REQUIRED_POWERS} Güç · {TRANSCENDENCE_REQUIRED_FULL_ALLEGIANCE} Tam)",
                        trans_ratio * 100.0
                    ),
                    trans_ratio,
                    COL_ACCENT_PURPLE,
                ),
                (
                    format!(
                        "3. Yaratım Zaferi: %{:.0} ({CREATION_REQUIRED_SHAPED_UNIVERSES} Düzenli Evren · 3/3 Yaratım)",
                        cre_ratio * 100.0
                    ),
                    cre_ratio,
                    COL_ACCENT_TURQUOISE,
                ),
            ]
    };

    for (lbl, mut text) in &mut q_bar_labels {
        if let Some((title, _, _)) = bar_specs.get(lbl.0) {
            set_text_if_changed(&mut text, title.clone());
        }
    }
    for (fill, mut node, mut bg) in &mut q_bar_fills {
        if let Some((_, ratio, col)) = bar_specs.get(fill.0) {
            let target_w = percent((ratio * 100.0).clamp(2.0, 100.0));
            if node.width != target_w {
                node.width = target_w;
            }
            if color_differs(bg.0, *col) {
                bg.0 = *col;
            }
        }
    }

    let next_body = match runtime.active_tab {
        InspectorTab::Universe => {
            // If the player clicked on an inter-universe gateway / animation stream, explain it!
            if let Some((u_a, u_b)) = runtime.inspected_gateway {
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

                let (state_title, anim_explanation) = match gw_state {
                    GatewayState::Open => (
                        "Açık kozmik geçit (Aktif Akış)",
                        "• Çizgi Üzerinde Akan Altın ve Turkuaz Küreler Nedir?\n  İki evren arasındaki açık boyutsal geçitten akan İnanç Yayılımı, Ruh Göçü ve Kozmik Enerji akışını temsil eder.\n• Oyun Duraklatıldığında: Zaman durduğu için kürelerin akışı da tamamen durur.",
                    ),
                    GatewayState::Closed => (
                        "Kapalı kozmik geçit (Akış Yok)",
                        "• Kesik Çizgi Nedir?\n  İki evren arasında doğal bir bağ olduğunu ancak geçidin kapalı olduğunu gösterir.\n• 'Geçit Aç' butonuna tıklayarak bağlantıyı aktif hale getirebilir ve hedef evreni keşfedebilirsin.",
                    ),
                    GatewayState::Locked { owner_deity } => (
                        "Mühürlü geçit (Elmas Mühür)",
                        if owner_deity == PLAYER_DEITY_ID {
                            "• Ortadaki Altın Elmas Mühür Nedir?\n  Bu geçidin senin tarafından mühürlendiğini ve rakip sızıntılarına kapatıldığını gösterir."
                        } else {
                            "• Ortadaki Altın Elmas Mühür Nedir?\n  Bu geçidin rakip bir ilah tarafından kilitlendiğini gösterir."
                        },
                    ),
                };

                // Calculate live cross-gateway faith flow explanation
                let mut flow_detail = String::new();
                if matches!(gw_state, GatewayState::Open) {
                    if let Some((dom_a, inf_a)) = ua.dominant_deity() {
                        if inf_a >= 50.0 {
                            let d_name = &runtime.sim.deities[dom_a as usize].name;
                            flow_detail.push_str(&format!(
                                "  • {name_a} -> {name_b}: Baskın ilah {d_name} (%{inf_a:.0}) her tur bu geçitten komşu evrene inanç yayıyor.\n"
                            ));
                        }
                    }
                    if let Some((dom_b, inf_b)) = ub.dominant_deity() {
                        if inf_b >= 50.0 {
                            let d_name = &runtime.sim.deities[dom_b as usize].name;
                            flow_detail.push_str(&format!(
                                "  • {name_b} -> {name_a}: Baskın ilah {d_name} (%{inf_b:.0}) her tur bu geçitten komşu evrene inanç yayıyor.\n"
                            ));
                        }
                    }
                    if flow_detail.is_empty() {
                        flow_detail.push_str(
                            "  • Henüz iki evrende de %50 üzeri baskın ilah olmadığı için pasif enerji dengesi var.\n",
                        );
                    }
                } else {
                    flow_detail.push_str(
                        "  • Geçit kapalı olduğu için evrenler arası inanç sızıntısı gerçekleşmiyor.\n",
                    );
                }

                format!(
                    "=== ⇄ evrenler arası geçit ve animasyon ===\n\
                    Bağlantı: {} ↔ {}\n\
                    Durum: {}\n\n\
                    --- Görsel ve Animasyon Açıklaması ---\n{}\n\n\
                    --- Canlı Etkileşim ve Akış ---\n{}\n\
                    İPUCU: Alttaki 'Geçit Aç' veya 'Geçit Kapat' butonlarıyla bu bağlantıyı yönetebilir veya 'Evren Görünümüne Dön' ile evren detaylarına dönebilirsin.",
                    name_a, name_b, state_title, anim_explanation, flow_detail
                )
            } else if !u.discovered_by_player {
                format!(
                    "=== ? keşfedilmemiş kozmik bölge #{} ===\n\n\
                    Katman: {}. Kozmik Halka\n\
                    Durum: Henüz keşfedilmedi.\n\n\
                    Bu gizemli evreni açmak için söz sahibi olduğun komşu bir evreni seçip \
                    'Keşif (20R 20N)' veya 'Geçit Aç (40R 20N 10Ö)' emrini verin.\n\n\
                    İPUCU: Haritada evrenler arasındaki çizgilere ve akan kürelere tıklayarak bağlantıların ne olduğunu da inceleyebilirsin!",
                    u.id + 1,
                    u.region_tier + 1
                )
            } else {
                let profile = universe_type_profile(u.universe_type);
                let my_inf = u.influence_of(PLAYER_DEITY_ID);
                let is_sovereign = u.is_dominated_by(PLAYER_DEITY_ID);
                let allegiance_status = if u.has_full_allegiance(PLAYER_DEITY_ID) {
                    format!("Tam aidiyet (Mutlak Söz Sahibisin: %{my_inf:.0} · +%30 Getiri)")
                } else if is_sovereign {
                    format!(
                        "◆ Baskın ilah sensin (Söz Sahibisin: %{my_inf:.0}: %65'te Tam Aidiyet)"
                    )
                } else if let Some((d_id, val)) = u.dominant_deity() {
                    let d_name = &runtime.sim.deities[d_id as usize].name;
                    format!("⊗ Rakip Hâkim: {d_name} (%{val:.0}) | Senin: %{my_inf:.0} (Söz Sahibi Değilsin)")
                } else {
                    format!(
                        "⊗ Sahipsiz / Nötr | Senin: %{my_inf:.0} (Söz Sahibi Olmak İçin Kehanet Yay!)"
                    )
                };

                let econ_line = if let Some((dom_id, bd)) =
                    runtime.sim.universe_economy_breakdown(u.id)
                {
                    let net = bd.net_income();
                    let loss = bd.total_loss();
                    let owner_tag = if dom_id == PLAYER_DEITY_ID {
                        "Sana Getirisi"
                    } else {
                        "Rakibe Getirisi"
                    };
                    if loss.souls > 0 || loss.influence > 0 {
                        format!(
                            "Tur Başı Ekonomi ({owner_tag}): {:+}R, {:+}N, {:+}Ö (Kayıp/Aşınma: -{}R -{}N)",
                            net.souls, net.influence, net.cosmic_essence, loss.souls, loss.influence
                        )
                    } else {
                        format!(
                            "Tur Başı Ekonomi ({owner_tag}): {:+} Ruh, {:+} Nüfuz, {:+} Kozmik Öz / tur",
                            net.souls, net.influence, net.cosmic_essence
                        )
                    }
                } else {
                    "Tur Başı Ekonomi: Henüz baskın ilah yok (Ruh Havuzu birikiyor)".to_string()
                };

                let authority_note = if is_sovereign {
                    "✓ Söz Sahibisin: Ruh Hasadı, Mucize, Öz Çıkarımı, Uygarlığı Aydınlat, Dokuyu Dönüştür, Kozmik Rezonans, Yaşam Tohumla ve Gerçekliği Onar emirlerini kullanabilirsin."
                } else {
                    "⊗ Hâkimiyetin Yok: Yalnızca Sızma & Mücadele emirlerini (Kehanet Yay, Rakip Vur, İsyan, Geçit Aç, Son Olay) kullanabilirsin!"
                };

                let mut civ_lines = String::new();
                if u.civilizations.is_empty() {
                    civ_lines
                        .push_str("  • Aktif uygarlık yok ('Yaşam Tohumla' ile kurabilirsin)\n");
                } else {
                    for civ in &u.civilizations {
                        let tags = match (civ.divine_shield_active, civ.in_rebellion) {
                            (true, true) => " [KALKAN | İSYAN]",
                            (true, false) => " [Bilimsel kalkan]",
                            (false, true) => " [İSYAN]",
                            (false, false) => "",
                        };
                        civ_lines.push_str(&format!(
                            "  • {} [{} · {}]: {}M | Tek {:.0} | İnanç {:.0}{}\n",
                            civ.name,
                            civ.doctrine.short_tag_tr(),
                            civ.religion_name,
                            civ.population,
                            civ.tech_level,
                            civ.faith_fervor,
                            tags
                        ));
                    }
                }

                let mut hist_lines = String::new();
                for h in u.history.iter().rev().take(3) {
                    hist_lines.push_str(&format!("  • [Tur {}] {}\n", h.tick, h.description));
                }

                format!(
                    "=== {} ({}) ===\n\
                    Aidiyet: {}\n\
                    {}\n\
                    Yetki: {}\n\
                    Ruh Havuzu: {}  |  Ruh Çarpanı: x{:.2}  |  Öz Zenginliği: x{:.2}\n\n\
                    --- Uygarlıklar ({}) ---\n{}\n\
                    --- Son Tarih Kayıtları ---\n{}",
                    u.name,
                    profile.name_tr,
                    allegiance_status,
                    econ_line,
                    authority_note,
                    u.soul_reservoir,
                    u.soul_potential,
                    u.essence_richness,
                    u.civilizations.len(),
                    civ_lines,
                    hist_lines
                )
            }
        }

        InspectorTab::Powers => {
            let player = runtime.sim.player_deity();
            let mut out = format!(
                "=== 5 tanrısal güç ağacı ({}/15 Açık · Aşkınlık İçin: 10 Gerekli) ===\n",
                player.unlocked_powers.len()
            );
            out.push_str(
                "Her güç açıldığında anında kozmik patlama etkisi yaratır ve kalıcı pasif/aktif bonus verir. Her açılan güç sonrakilerin fiyatını %20 artırır.\n\n",
            );

            for tree in PowerTree::ALL {
                out.push_str(&format!("■ {}:\n", tree.name_tr()));
                for p_def in powers_for_tree(tree) {
                    let is_unlocked = player.has_power(p_def.id);
                    let is_next = !is_unlocked && player.can_unlock_power(p_def.id);
                    let status = if is_unlocked {
                        "Açık"
                    } else if is_next {
                        "▶ AÇILABİLİR"
                    } else {
                        "⊗ KİLİTLİ"
                    };
                    let cost = player.power_cost(p_def.id);
                    out.push_str(&format!(
                        "  K{}: {} [{}] ({}R/{}N/{}Ö)\n",
                        p_def.tier,
                        p_def.name_tr,
                        status,
                        cost.souls,
                        cost.influence,
                        cost.cosmic_essence,
                    ));
                    if is_unlocked || is_next {
                        out.push_str(&format!("    ↳ {}\n", p_def.id.description_tr()));
                    }
                }
            }
            out
        }

        InspectorTab::Deities => {
            let player = runtime.sim.player_deity();
            let (dom_counts, full_counts) = runtime.sim.all_deity_universe_counts();
            let my_dom = dom_counts
                .get(PLAYER_DEITY_ID as usize)
                .copied()
                .unwrap_or(0);
            let my_full = full_counts
                .get(PLAYER_DEITY_ID as usize)
                .copied()
                .unwrap_or(0);

            let r_idx = (runtime.selected_rival_deity_id as usize)
                .clamp(1, runtime.sim.deities.len().saturating_sub(1));
            let rival = &runtime.sim.deities[r_idx];
            let dom_u = dom_counts.get(rival.id as usize).copied().unwrap_or(0);
            let full_u = full_counts.get(rival.id as usize).copied().unwrap_or(0);
            let rel = rival.relation_toward(PLAYER_DEITY_ID);
            let stance = rival.stance_toward(PLAYER_DEITY_ID);
            let max_seal_dom = if player.has_power(PowerId::EternalSeal) {
                2
            } else {
                1
            };
            let seal_ready = if rival.is_sealed {
                "✓ Zaten mühürlendi".to_string()
            } else if dom_u <= max_seal_dom {
                format!("Mühürlenebilir! (Evren sayısı {dom_u} <= {max_seal_dom})")
            } else {
                format!("Kilitli (Önce evren sayısını {max_seal_dom} veya altına düşür)")
            };

            let mut all_list = String::new();
            for d in runtime.sim.deities.iter().skip(1) {
                let marker = if d.id == rival.id { "▶" } else { " " };
                let seal_tag = if d.is_sealed { " [MÜHÜRLÜ]" } else { "" };
                let d_dom = dom_counts.get(d.id as usize).copied().unwrap_or(0);
                let d_stance = d.stance_toward(PLAYER_DEITY_ID).label_tr();
                all_list.push_str(&format!(
                    "{marker} #{}: {} ({d_stance}) | {d_dom} Evren | Güç: {}/15 | Ritüel: %{:.0}{seal_tag}\n",
                    d.id,
                    d.name,
                    d.unlocked_powers.len(),
                    d.ascension_progress
                ));
            }

            format!(
                "=== tanrılar meclisi & diplomasi (Sen: ♛ {} [{} Evren, {} ★]) ===\n\
                Seçili Rakip: #{} {} ({})\n\
                Arketip Hedefi: {}\n\
                Rakip Evrenleri: {} (★ Tam: {})  |  Ruh: {}  |  Tutum: {} (İlişki: {:+})\n\
                Aşkınlık Ritüeli: %{:.0}/100  |  Mühür Durumu: {}\n\n\
                --- 8 Rakip İlah (Alttaki #1..#8 butonlarıyla doğrudan seç!) ---\n{}",
                player.name,
                my_dom,
                my_full,
                rival.id,
                rival.name,
                rival.title,
                rival.archetype.goal_description_tr(),
                dom_u,
                full_u,
                rival.resources.souls,
                stance.label_tr(),
                rel,
                rival.ascension_progress,
                seal_ready,
                all_list
            )
        }

        InspectorTab::VictoryAndLedger => {
            let player = runtime.sim.player_deity();
            let (dom_counts, full_counts) = runtime.sim.all_deity_universe_counts();
            let dom_u = dom_counts
                .get(PLAYER_DEITY_ID as usize)
                .copied()
                .unwrap_or(0);
            let full_u = full_counts
                .get(PLAYER_DEITY_ID as usize)
                .copied()
                .unwrap_or(0);
            let sealed = runtime.sim.sealed_rival_count();
            let shaped = runtime
                .sim
                .harmonious_shaped_universe_count(PLAYER_DEITY_ID);
            let creation_tree_ok = runtime.sim.has_full_creation_tree(PLAYER_DEITY_ID);
            let next_ritual_cost = runtime
                .sim
                .action_cost(PLAYER_DEITY_ID, &DivineAction::AdvanceAscensionRitual);
            let ritual_wait = player.ascension_cooldown_remaining(runtime.sim.tick);
            let scenarios = built_in_scenarios();
            let cur_preset = &scenarios[runtime
                .active_scenario_index
                .min(scenarios.len().saturating_sub(1))];

            let make_bar = |r: f32| -> String {
                let filled = ((r.clamp(0.0, 1.0) * 10.0).round() as usize).min(10);
                let mut s = String::with_capacity(32);
                s.push('[');
                for i in 0..10 {
                    s.push(if i < filled { '◆' } else { '○' });
                }
                s.push(']');
                s
            };
            let inc = player.last_tick_income;

            // Threats first: they are what the player must answer this turn.
            let threats = runtime.sim.player_threats();
            let mut threats_and_growth = String::from("=== TEHDİTLER ===\n");
            if threats.is_empty() {
                threats_and_growth.push_str("• Şu an acil bir tehdit yok.\n");
            }
            for t in threats.iter().take(6) {
                threats_and_growth.push_str(&format!("• {}\n", describe_threat(t, &runtime)));
            }
            if threats.len() > 6 {
                threats_and_growth
                    .push_str(&format!("• ... ve {} tehdit daha\n", threats.len() - 6));
            }
            let held = dom_u;
            let (consecrate_souls, consecrate_inf) =
                runtime.sim.consecrate_souls_terms(PLAYER_DEITY_ID);
            let consecrate_wait = player.consecrate_cooldown_remaining(runtime.sim.tick);
            let consecrate_status = if consecrate_wait > 0 {
                format!("{consecrate_wait} tur bekleme")
            } else {
                format!("hazır, bekleme {CONSECRATE_SOULS_COOLDOWN} tur")
            };
            threats_and_growth.push_str(&format!(
                "\n=== BÜYÜMENİN BEDELİ ===\n\
                 • Verim: %{:.0} ({held} evren; ilk {OVEREXTENSION_FREE_UNIVERSES} evren tam verim verir)\n\
                 • Yayılma bedeli: +%{} (hâkim olmadığın evrenlere yönelik emirlerde)\n\
                 • Sonraki güç fiyatı: +%{} (açılan her güç için %{POWER_COST_GROWTH_PERCENT})\n\
                 • Ruh sunusu: {consecrate_souls}R -> +{consecrate_inf}N ({consecrate_status}; birikimin %{CONSECRATE_SOULS_STOCK_PERCENT}'ı)\n\n",
                dominion_sim::overextension_yield_mult(held) * 100.0,
                EXPANSION_COST_PERCENT_PER_UNIVERSE * held as i64,
                POWER_COST_GROWTH_PERCENT * player.unlocked_powers.len() as i64,
            ));

            let mut usage: Vec<_> = runtime.sim.player_action_counts.iter().collect();
            if !usage.is_empty() {
                usage.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
                let total: u32 = usage.iter().map(|(_, n)| **n).sum();
                threats_and_growth.push_str(&format!(
                    "=== HAMLE KULLANIMI (bu oyun, {total} hamle) ===\n"
                ));
                for (name, n) in usage.iter().take(8) {
                    threats_and_growth.push_str(&format!(
                        "• {name}: {n} (%{:.0})\n",
                        **n as f32 * 100.0 / total as f32
                    ));
                }
                threats_and_growth.push('\n');
            }

            let mut out = format!(
                "=== zorlu zafer yolları ({}) ===\n\
                1. HÂKİMİYET ZAFERİ {} %{:.0}:\n\
                   • Baskın Evren: {}/{}  |  ★ Tam Aidiyet: {}/{}\n\
                   • Mühürlenen Rakip Tanrı: {}/{}\n\
                2. AŞKINLIK ZAFERİ {} %{:.0}:\n\
                   • Ritüel: %{:.0}/100 (Sonraki Adım: {}R / {}N / {}Ö{})\n\
                   • İlahi Güç: {}/{}  |  ★ Tam Aidiyet: {}/{}\n\
                3. YARATIM ZAFERİ {} %{:.0}:\n\
                   • Kusursuz Düzenli Evren (★ Tam Aidiyet + %75 İstikrar): {}/{}\n\
                   • Yaratım Ağacı (3/3): {}\n\n\
                {}\
                === KOZMİK EKONOMİ VE KAYNAK DEFTERİ ===\n\
                • Net Tur Akışı: {:+} Ruh/t | {:+} Nüfuz/t | {:+} Öz/t\n",
                cur_preset.title_tr,
                make_bar(dom_ratio),
                dom_ratio * 100.0,
                dom_u,
                DOMINION_REQUIRED_DOMINATED,
                full_u,
                DOMINION_REQUIRED_FULL_ALLEGIANCE,
                sealed,
                DOMINION_REQUIRED_SEALED_RIVALS,
                make_bar(trans_ratio),
                trans_ratio * 100.0,
                player.ascension_progress,
                next_ritual_cost.souls,
                next_ritual_cost.influence,
                next_ritual_cost.cosmic_essence,
                if ritual_wait > 0 {
                    format!(", {ritual_wait} tur bekleme")
                } else {
                    format!(", aşamalar arası {TRANSCENDENCE_STEP_COOLDOWN} tur")
                },
                player.unlocked_powers.len(),
                TRANSCENDENCE_REQUIRED_POWERS,
                full_u,
                TRANSCENDENCE_REQUIRED_FULL_ALLEGIANCE,
                make_bar(cre_ratio),
                cre_ratio * 100.0,
                shaped,
                CREATION_REQUIRED_SHAPED_UNIVERSES,
                if creation_tree_ok {
                    "✓ TAMAMLANDI"
                } else {
                    "Eksik (3 Kademeyi Aç)"
                },
                threats_and_growth,
                inc.souls,
                inc.influence,
                inc.cosmic_essence,
            );

            for src in [
                ResourceSource::MortalDeaths,
                ResourceSource::FaithDevotion,
                ResourceSource::UniversePassive,
                ResourceSource::DiplomacyTribute,
                ResourceSource::DivineHarvest,
                ResourceSource::SoulConsecration,
                ResourceSource::AnomalyDiscovery,
            ] {
                let tot = runtime
                    .sim
                    .ledger
                    .player_by_source
                    .get(&src)
                    .copied()
                    .unwrap_or_default();
                out.push_str(&format!(
                    "  + {}: {}R / {}N / {}Ö\n",
                    src.label_tr(),
                    tot.souls,
                    tot.influence,
                    tot.cosmic_essence
                ));
            }
            for exp in [
                ResourceExpenditure::DivineAction,
                ResourceExpenditure::PowerUnlock,
                ResourceExpenditure::AscensionRitual,
                ResourceExpenditure::Exploration,
                ResourceExpenditure::GatewayOperation,
            ] {
                let tot = runtime
                    .sim
                    .ledger
                    .player_by_expenditure
                    .get(&exp)
                    .copied()
                    .unwrap_or_default();
                out.push_str(&format!(
                    "  - {}: {}R / {}N / {}Ö\n",
                    exp.label_tr(),
                    tot.souls,
                    tot.influence,
                    tot.cosmic_essence
                ));
            }
            for rem in [
                ResourceRemovalReason::UniverseCollapse,
                ResourceRemovalReason::RebellionSchism,
                ResourceRemovalReason::UpkeepDecay,
            ] {
                let tot = runtime
                    .sim
                    .ledger
                    .player_by_removal
                    .get(&rem)
                    .copied()
                    .unwrap_or_default();
                if tot.souls > 0 || tot.influence > 0 || tot.cosmic_essence > 0 {
                    out.push_str(&format!(
                        "  ! {}: -{}R / -{}N / -{}Ö\n",
                        rem.label_tr(),
                        tot.souls,
                        tot.influence,
                        tot.cosmic_essence
                    ));
                }
            }

            out
        }

        InspectorTab::GuideAndTutorial => {
            let chapters = built_in_guide_chapters();
            let ch_idx = runtime
                .guide_chapter_index
                .min(chapters.len().saturating_sub(1));
            let ch = &chapters[ch_idx];

            let all_steps = [
                TutorialStep::Step1Prophecy,
                TutorialStep::Step2Explore,
                TutorialStep::Step3HarvestOrEssence,
                TutorialStep::Step4UnlockPower,
                TutorialStep::Step5CreateOrStabilize,
                TutorialStep::Step6RivalInteraction,
            ];
            let cur_num = if runtime.sim.tutorial_step == TutorialStep::Completed {
                7
            } else {
                runtime.sim.tutorial_step.step_number()
            };

            let mut checklist = String::new();
            for st in all_steps {
                let n = st.step_number();
                let tag = if n < cur_num {
                    "✓"
                } else if n == cur_num {
                    "▶ AKTİF:"
                } else {
                    "○"
                };
                checklist.push_str(&format!("  {} {}\n", tag, st.title_tr()));
            }

            format!(
                "=== uygulamalı eğitici görevler ===\n\
                {}\
                İPUCU: Alttaki '▶ Aktif Görevi Uygula' butonuyla mevcut eğitim adımını anında gerçekleştirebilirsin!\n\n\
                === HARİTA SEMBOLLERİ VE ANİMASYON SÖZLÜĞÜ ===\n\
                • ★ Altın Taç ve Çift Mühür Halkası: Tam Aidiyetimiz (%65+ nüfuz) olan evrenler.\n\
                • ⊗ Hâkimiyet Kuralı: Yalnızca baskın olduğun (◆ BİZİM / ★ TAM) evrenlerde Ruh Hasadı, Mucize, Öz Çıkarımı ve Yaşam Tohumlama yapabilirsin!\n\
                • ⇄ Çizgiler ve Akan Küreler: Evrenler arası geçitler ve inanç/ruh akışı (Çizginin üstüne tıklayarak ayrıntısını görebilirsin!).\n\
                • Duraklatma: Oyun duraklatıldığında tüm harita animasyonları da durur.\n\n\
                === KOZMO ANSİKLOPEDİSİ & WİKİ ({}/{}: {}) ===\n\
                {}\n\
                {}",
                checklist,
                ch_idx + 1,
                chapters.len(),
                ch.title_tr,
                ch.body_tr,
                ch.pro_tip_tr,
            )
        }
    };
    set_text_if_changed(&mut q_body, polish_headings(&next_body));
}

/// Turns legacy `=== TITLE ===` lines into plain sentence-case section titles.
pub(super) fn polish_headings(text: &str) -> String {
    text.lines()
        .map(|line| {
            let t = line.trim();
            match t.strip_prefix("===").and_then(|r| r.strip_suffix("===")) {
                Some(inner) if !inner.trim().is_empty() => sentence_case_tr(inner.trim()),
                _ => line.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Turkish-aware sentence case: shouting capitals become normal text, the first
/// letter stays capital. Mixed-case input only gets its first letter raised.
pub(super) fn sentence_case_tr(text: &str) -> String {
    let has_lower = text.chars().any(|c| c.is_lowercase());
    let mut out = String::with_capacity(text.len());
    let mut first = true;
    for c in text.chars() {
        let lowered: String = if has_lower {
            c.to_string()
        } else {
            match c {
                'I' => "ı".to_string(),
                'İ' => "i".to_string(),
                _ => c.to_lowercase().collect(),
            }
        };
        if first && c.is_alphabetic() {
            first = false;
            match lowered.as_str() {
                "i" => out.push('İ'),
                "ı" => out.push('I'),
                _ => out.extend(lowered.chars().flat_map(char::to_uppercase)),
            }
        } else {
            out.push_str(&lowered);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::polish_headings;

    #[test]
    fn legacy_headings_become_section_titles() {
        assert_eq!(
            polish_headings("=== HARİTA KILAVUZU ===\nmetin\n====\n• === a"),
            "Harita kılavuzu\nmetin\n====\n• === a"
        );
        assert_eq!(polish_headings("=== ? keşif ==="), "? Keşif");
    }
}
