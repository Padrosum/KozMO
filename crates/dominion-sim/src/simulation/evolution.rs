//! Phase 1: universe and civilization evolution, including unobserved universes.

use super::*;

impl SimulationState {
    pub(super) fn phase_1_evolve_universes_and_civilizations(&mut self) {
        let tick = self.tick;
        let mut pending_events = Vec::new();

        for u_idx in 0..self.universes.len() {
            if self.universes[u_idx].is_destroyed {
                continue;
            }

            // Background approximation for distant unobserved universes with no player influence:
            // Evolve every 2nd tick with 2.0x scaled continuous updates to cut CPU work in half.
            // This is deterministic for a given seed, but is not guaranteed to match the exact
            // state of an unoptimized run because nonlinear/clamped updates and random events
            // do not necessarily commute with the skipped tick.
            let is_distant_unobserved = self.enable_background_optimization
                && !self.universes[u_idx].discovered_by_player
                && self.universes[u_idx].region_tier >= 2
                && self.universes[u_idx].influence_of(PLAYER_DEITY_ID) == 0.0;

            if is_distant_unobserved && !(tick + u_idx as u64).is_multiple_of(2) {
                continue;
            }
            let step_scale = if is_distant_unobserved { 2.0 } else { 1.0 };

            let u_type = self.universes[u_idx].universe_type;
            let u_id = self.universes[u_idx].id;

            // Natural cosmic essence regeneration (prevents permanent depletion after extraction)
            let essence_regen = match u_type {
                UniverseType::Primordial | UniverseType::Chaos | UniverseType::Collapsing => 0.015,
                _ => 0.006,
            } * step_scale;
            if self.universes[u_idx].essence_richness < 1.35 {
                self.universes[u_idx].essence_richness =
                    (self.universes[u_idx].essence_richness + essence_regen).min(1.35);
            }

            // Natural universe stability drift by type
            let stab_delta = (match u_type {
                UniverseType::Collapsing => -self.rng.range_f32(0.4, 1.3),
                UniverseType::Chaos => self.rng.range_f32(-0.8, 0.5),
                UniverseType::Life | UniverseType::Faith | UniverseType::Tech => {
                    self.rng.range_f32(-0.15, 0.35)
                }
                UniverseType::Primordial => self.rng.range_f32(-0.1, 0.2),
            }) * step_scale;
            self.universes[u_idx].stability =
                (self.universes[u_idx].stability + stab_delta).clamp(0.0, 100.0);

            if self.universes[u_idx].stability <= 0.5 {
                let u_name = self.universes[u_idx].name.clone();
                self.universes[u_idx].is_destroyed = true;
                self.universes[u_idx].civilizations.clear();
                self.universes[u_idx].record_history(
                    tick,
                    HistoryCategory::CosmicAnomaly,
                    None,
                    "Gerçeklik tamamen çöktü; evren hiçliğe gömüldü.",
                );
                pending_events.push((
                    Some(u_id),
                    None,
                    CosmicEventKind::UniverseCollapsed,
                    EventSeverity::Critical,
                    format!("{u_name} Çöktü!"),
                    format!("{u_name} evreninin gerçeklik dokusu tamamen parçalandı."),
                ));
                continue;
            } else if self.universes[u_idx].stability < 22.0
                && u_type != UniverseType::Collapsing
                && self.rng.chance((0.15 * step_scale).min(0.45))
            {
                self.universes[u_idx].universe_type = UniverseType::Collapsing;
                self.universes[u_idx].record_history(
                    tick,
                    HistoryCategory::CosmicAnomaly,
                    None,
                    "Aşırı istikrarsızlık nedeniyle evren çöküş sürecine girdi.",
                );
                if self.universes[u_idx].discovered_by_player {
                    let u_name = self.universes[u_idx].name.clone();
                    pending_events.push((
                        Some(u_id),
                        None,
                        CosmicEventKind::UniverseCollapseWarning,
                        EventSeverity::Warning,
                        format!("{u_name} Çöküş Tehlikesinde"),
                        format!("{u_name} evreni istikrarını kaybediyor! Müdahale edilmezse yok olabilir."),
                    ));
                }
            }

            let u_stab = self.universes[u_idx].stability;
            let u_soul_mult = self.universes[u_idx].soul_potential;
            let dom_deity = self.universes[u_idx].dominant_deity().map(|(id, _)| id);

            // Apply continuous passive power effects of the dominant deity
            if let Some(d_id) = dom_deity {
                if let Some(dom_d) = self.deities.get(d_id as usize) {
                    if !dom_d.is_sealed {
                        let has_anchor = dom_d.has_power(PowerId::RealityAnchor);
                        let has_prophecy = dom_d.has_power(PowerId::VoiceOfProphecy);
                        let has_siphon = dom_d.has_power(PowerId::SoulSiphon);
                        let has_genesis = dom_d.has_power(PowerId::GenesisSpark);
                        let has_dogma = dom_d.has_power(PowerId::AbsoluteDogma);

                        if has_anchor {
                            self.universes[u_idx].stability =
                                (self.universes[u_idx].stability + 0.65 * step_scale).min(100.0);
                            self.universes[u_idx].essence_richness =
                                (self.universes[u_idx].essence_richness + 0.008 * step_scale)
                                    .min(2.5);
                        }
                        if has_prophecy {
                            self.universes[u_idx].add_influence(d_id, 0.75 * step_scale);
                        }
                        if has_siphon {
                            self.universes[u_idx].soul_reservoir += (6.0 * step_scale) as i64;
                        }
                        if has_genesis
                            && matches!(u_type, UniverseType::Life | UniverseType::Primordial)
                        {
                            for civ in &mut self.universes[u_idx].civilizations {
                                civ.population =
                                    (civ.population + (12.0 * step_scale) as u64).min(50_000);
                                civ.stability = (civ.stability + 1.2 * step_scale).min(100.0);
                            }
                        }
                        if has_dogma && self.universes[u_idx].has_full_allegiance(d_id) {
                            let rivals: Vec<u32> = self.universes[u_idx]
                                .deity_influence
                                .keys()
                                .copied()
                                .filter(|&id| id != d_id)
                                .collect();
                            for r_id in rivals {
                                self.universes[u_idx].add_influence(r_id, -0.8 * step_scale);
                            }
                        }
                    }
                }
            }

            let mut idx_c = 0;
            while idx_c < self.universes[u_idx].civilizations.len() {
                // If universe has a dominant deity and civ has no patron, adopt dominant deity
                if self.universes[u_idx].civilizations[idx_c]
                    .patron_deity
                    .is_none()
                {
                    if let Some(d_id) = dom_deity {
                        self.universes[u_idx].civilizations[idx_c].patron_deity = Some(d_id);
                    }
                }

                let rep = self.universes[u_idx].civilizations[idx_c].step_tick_scaled(
                    u_stab,
                    u_soul_mult,
                    u_type == UniverseType::Tech,
                    u_type == UniverseType::Faith,
                    u_type == UniverseType::Chaos,
                    step_scale,
                    &mut self.rng,
                );

                // Add unclaimed mortal death souls to universe reservoir
                self.universes[u_idx].soul_reservoir +=
                    (rep.mortal_deaths_souls / 2).max(step_scale as i64);

                if rep.shield_activated && self.universes[u_idx].discovered_by_player {
                    let u_name = self.universes[u_idx].name.clone();
                    let civ_name = self.universes[u_idx].civilizations[idx_c].name.clone();
                    pending_events.push((
                        Some(u_id),
                        rep.patron_deity,
                        CosmicEventKind::ScientificAwakening,
                        EventSeverity::Warning,
                        "Tanrısal Müdahale Deşifre Edildi".to_string(),
                        format!(
                            "{u_name} evrenindeki {civ_name}, bilimsel araştırmalarla ilahi müdahaleyi tespit etti ve kalkan kurdu!"
                        ),
                    ));
                }

                if rep.rebellion_started && self.universes[u_idx].discovered_by_player {
                    let u_name = self.universes[u_idx].name.clone();
                    let civ_name = self.universes[u_idx].civilizations[idx_c].name.clone();
                    pending_events.push((
                        Some(u_id),
                        rep.patron_deity,
                        CosmicEventKind::CivilizationRebellion,
                        EventSeverity::Warning,
                        "Uygarlık İsyanı".to_string(),
                        format!("{u_name} evrenindeki {civ_name} içinde dini ayaklanma başladı."),
                    ));
                }

                if rep.collapsed {
                    let civ_name = self.universes[u_idx].civilizations[idx_c].name.clone();
                    self.universes[u_idx].record_history(
                        tick,
                        HistoryCategory::CivilizationRiseFall,
                        None,
                        format!("{civ_name} uygarlığı tarihten silindi."),
                    );
                    self.universes[u_idx].civilizations.remove(idx_c);
                } else {
                    idx_c += 1;
                }
            }

            // Faz 2.2.2: Rival Cults & Sectarian Schism (Rakip Kültler ve Mezhep Savaşları)
            if self.universes[u_idx].civilizations.len() >= 2 {
                let mut contenders: Vec<(u32, f32)> = self.universes[u_idx]
                    .deity_influence
                    .iter()
                    .filter(|(_, &inf)| inf >= 25.0)
                    .map(|(&id, &inf)| (id, inf))
                    .collect();
                contenders.sort_by(|a, b| {
                    b.1.partial_cmp(&a.1)
                        .unwrap_or(std::cmp::Ordering::Equal)
                        .then_with(|| a.0.cmp(&b.0))
                });

                if contenders.len() >= 2 {
                    let d1 = contenders[0].0;
                    let d2 = contenders[1].0;
                    let d1_name = self
                        .deities
                        .get(d1 as usize)
                        .map(|d| d.name.clone())
                        .unwrap_or_else(|| format!("İlah #{d1}"));
                    let d2_name = self
                        .deities
                        .get(d2 as usize)
                        .map(|d| d.name.clone())
                        .unwrap_or_else(|| format!("İlah #{d2}"));

                    let has_d2_cult = self.universes[u_idx]
                        .civilizations
                        .iter()
                        .any(|c| c.patron_deity == Some(d2));
                    if !has_d2_cult {
                        if let Some(challenger_civ) = self.universes[u_idx].civilizations.get_mut(1)
                        {
                            challenger_civ.patron_deity = Some(d2);
                            challenger_civ.religion_name = format!("{d2_name} Mezhebi");
                        }
                        if let Some(primary_civ) = self.universes[u_idx].civilizations.get_mut(0) {
                            primary_civ.patron_deity = Some(d1);
                            primary_civ.religion_name = format!("{d1_name} Kültü");
                        }
                    }
                }

                // Check if two civilizations follow rival patron deities
                let mut rival_pair: Option<(usize, u32, usize, u32)> = None;
                let civ_len = self.universes[u_idx].civilizations.len();
                'outer: for i_a in 0..civ_len {
                    if let Some(da) = self.universes[u_idx].civilizations[i_a].patron_deity {
                        for i_b in (i_a + 1)..civ_len {
                            if let Some(db) = self.universes[u_idx].civilizations[i_b].patron_deity
                            {
                                if da != db {
                                    rival_pair = Some((i_a, da, i_b, db));
                                    break 'outer;
                                }
                            }
                        }
                    }
                }

                if let Some((i_a, da, i_b, db)) = rival_pair {
                    if (tick + u_id as u64).is_multiple_of(12) {
                        let score_a = self.universes[u_idx].civilizations[i_a].faith_fervor * 0.6
                            + self.universes[u_idx].civilizations[i_a].militarism * 0.4;
                        let score_b = self.universes[u_idx].civilizations[i_b].faith_fervor * 0.6
                            + self.universes[u_idx].civilizations[i_b].militarism * 0.4;
                        let (win_d, lose_d, win_civ_name, lose_civ_name) = if score_a >= score_b {
                            (
                                da,
                                db,
                                self.universes[u_idx].civilizations[i_a].name.clone(),
                                self.universes[u_idx].civilizations[i_b].name.clone(),
                            )
                        } else {
                            (
                                db,
                                da,
                                self.universes[u_idx].civilizations[i_b].name.clone(),
                                self.universes[u_idx].civilizations[i_a].name.clone(),
                            )
                        };

                        self.universes[u_idx].soul_reservoir += 18;
                        self.universes[u_idx].add_influence(win_d, 6.0);
                        self.universes[u_idx].add_influence(lose_d, -5.0);
                        let u_name = self.universes[u_idx].name.clone();
                        let desc = format!(
                            "{u_name} evreninde mezhep çatışması: {win_civ_name} kültü, {lose_civ_name} mezhebini bastırdı (+6% Nüfuz, +18 Ruh Havuzu)."
                        );
                        self.universes[u_idx].record_history(
                            tick,
                            HistoryCategory::ReligiousConflict,
                            Some(win_d),
                            &desc,
                        );
                        if self.universes[u_idx].discovered_by_player
                            && (win_d == PLAYER_DEITY_ID || lose_d == PLAYER_DEITY_ID)
                        {
                            pending_events.push((
                                Some(u_id),
                                Some(win_d),
                                CosmicEventKind::ReligiousSchism,
                                EventSeverity::Warning,
                                "Mezhep Çatışması".to_string(),
                                desc,
                            ));
                        }
                    }
                }
            }
        }

        for (u_id, d_id, kind, sev, title, desc) in pending_events {
            self.push_event(u_id, d_id, kind, sev, title, desc);
        }

        // Cross-gateway faith & influence propagation: strong deities spread faith through Open Gateways
        let mut gateway_spillovers: Vec<(usize, u32, f32)> = Vec::new();
        for u in &self.universes {
            if u.is_destroyed {
                continue;
            }
            if let Some((dom_id, dom_inf)) = u.dominant_deity() {
                if dom_inf >= 50.0 {
                    let gw_mult = if self
                        .deities
                        .get(dom_id as usize)
                        .is_some_and(|d| d.has_power(PowerId::GatewayMastery))
                    {
                        2.0
                    } else {
                        1.0
                    };
                    for gw in &u.gateways {
                        if matches!(gw.state, GatewayState::Open) {
                            gateway_spillovers.push((
                                gw.target_universe_id as usize,
                                dom_id,
                                (dom_inf - 45.0) * 0.025 * gw_mult,
                            ));
                        }
                    }
                }
            }
        }
        for (target_idx, d_id, inf_delta) in gateway_spillovers {
            if let Some(target_u) = self.universes.get_mut(target_idx) {
                if !target_u.is_destroyed {
                    target_u.add_influence(d_id, inf_delta);
                }
            }
        }

        // AstralSight passive cosmic revelation: every 4 ticks, automatically reveal 1 connected undiscovered universe
        if tick.is_multiple_of(4)
            && self
                .deities
                .get(PLAYER_DEITY_ID as usize)
                .is_some_and(|d| d.has_power(PowerId::AstralSight))
        {
            let next_unrevealed = self
                .universes
                .iter()
                .filter(|u| !u.is_destroyed && u.discovered_by_player)
                .flat_map(|u| u.gateways.iter().map(|g| g.target_universe_id))
                .find(|&tid| {
                    self.universes
                        .get(tid as usize)
                        .is_some_and(|tu| !tu.is_destroyed && !tu.discovered_by_player)
                });
            if let Some(tid) = next_unrevealed {
                self.universes[tid as usize].discovered_by_player = true;
                let t_name = self.universes[tid as usize].name.clone();
                self.push_event(
                    Some(tid),
                    Some(PLAYER_DEITY_ID),
                    CosmicEventKind::GatewayOpened,
                    EventSeverity::Info,
                    "Astral Görüş Keşfi",
                    format!("Astral Görüş gücü sayesinde {t_name} evreni haritada belirdi."),
                );
            }
        }

        // Focused universe stability support
        if let Some(focus_id) = self.focused_universe_id {
            if let Some(fu) = self.universes.get_mut(focus_id as usize) {
                if !fu.is_destroyed {
                    fu.stability = (fu.stability + 0.45).min(100.0);
                    fu.add_influence(PLAYER_DEITY_ID, 0.8);
                }
            }
        }
    }
}
