//! Divine action dispatch (player and AI) plus target validation and cost payment.

use super::*;

impl SimulationState {
    /// Executes a divine action on behalf of `deity_id` (Player or AI).
    /// Returns `Ok(String)` with a human-readable outcome summary or `Err(String)` if invalid/unaffordable.
    pub fn execute_action(
        &mut self,
        deity_id: u32,
        action: DivineAction,
    ) -> Result<String, String> {
        let d_idx = deity_id as usize;
        if d_idx >= self.deities.len() {
            return Err("Geçersiz tanrı kimliği.".to_string());
        }
        if self.deities[d_idx].is_sealed {
            return Err("Mühürlenmiş bir tanrı eylemde bulunamaz.".to_string());
        }

        let cost = action.base_cost(&self.deities[d_idx]);
        if !self.deities[d_idx].resources.can_afford(&cost) {
            return Err(format!(
                "Yetersiz kaynak! Gereken: {} Ruh, {} Nüfuz, {} Öz",
                cost.souls, cost.influence, cost.cosmic_essence
            ));
        }

        let deity_name = self.deities[d_idx].name.clone();
        let has_prophecy_power = self.deities[d_idx].has_power(PowerId::VoiceOfProphecy);
        let has_miracle_power = self.deities[d_idx].has_power(PowerId::GoldenMiracle);
        let has_siphon_power = self.deities[d_idx].has_power(PowerId::SoulSiphon);
        let has_condenser_power = self.deities[d_idx].has_power(PowerId::EssenceCondenser);
        let has_reaper_power = self.deities[d_idx].has_power(PowerId::ReapersToll);
        let has_genesis_power = self.deities[d_idx].has_power(PowerId::GenesisSpark);
        let has_forge_power = self.deities[d_idx].has_power(PowerId::CosmicForge);
        let has_smite_power = self.deities[d_idx].has_power(PowerId::DivineSmite);
        let has_schism_power = self.deities[d_idx].has_power(PowerId::ShadowSchism);
        let has_seal_power = self.deities[d_idx].has_power(PowerId::EternalSeal);
        let has_astral_power = self.deities[d_idx].has_power(PowerId::AstralSight);
        let has_gateway_power = self.deities[d_idx].has_power(PowerId::GatewayMastery);
        let action_for_tutorial = action.clone();

        let action_result = match action {
            DivineAction::SpreadProphecy { universe_id } => {
                let u_idx = self.validate_universe(universe_id, deity_id == PLAYER_DEITY_ID)?;
                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::DivineAction,
                    cost,
                    Some(universe_id),
                    "Kehanet yayılımı",
                );

                let inf_gain = if has_prophecy_power { 28.0 } else { 18.0 };
                let u = &mut self.universes[u_idx];
                u.add_influence(deity_id, inf_gain);
                let high_influence = u.influence_of(deity_id) >= 35.0;
                for civ in &mut u.civilizations {
                    let shield_mult = if civ.divine_shield_active { 0.45 } else { 1.0 };
                    civ.faith_fervor = (civ.faith_fervor + 14.0 * shield_mult).clamp(0.0, 100.0);
                    if high_influence {
                        civ.patron_deity = Some(deity_id);
                        civ.religion_name = format!("{deity_name} Kehaneti");
                    }
                }
                let u_name = u.name.clone();
                u.record_history(
                    self.tick,
                    HistoryCategory::DivineIntervention,
                    Some(deity_id),
                    format!("{deity_name} ölümlülere kehanetler göndererek nüfuzunu artırdı."),
                );
                let msg =
                    format!("{u_name} evreninde kehanet yayıldı (+{inf_gain:.0} Nüfuz Etkisi).");
                if deity_id == PLAYER_DEITY_ID {
                    self.push_event(
                        Some(universe_id),
                        Some(deity_id),
                        CosmicEventKind::ProphecyFulfilled,
                        EventSeverity::Positive,
                        "Kehanet Yayıldı",
                        &msg,
                    );
                }
                Ok(msg)
            }

            DivineAction::HarvestSouls { universe_id } => {
                let u_idx = self.validate_dominated_universe(universe_id, deity_id)?;
                if self.universes[u_idx].soul_reservoir < 15
                    && self.universes[u_idx].total_population() < 30
                {
                    return Err(
                        "Bu evrenin ruh havuzu tükenmiş durumda (En az 15 Ruh Havuzu veya 30M ölümlü nüfus gerekir)."
                            .to_string(),
                    );
                }
                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::DivineAction,
                    cost,
                    Some(universe_id),
                    "Ruh hasadı",
                );

                let u = &mut self.universes[u_idx];
                let reservoir_take = if u.soul_reservoir > 0 {
                    ((u.soul_reservoir * 65) / 100)
                        .max(10)
                        .min(u.soul_reservoir)
                } else {
                    0
                };
                u.soul_reservoir = (u.soul_reservoir - reservoir_take).max(0);
                let pop_total = u.total_population();
                let pop_take = if pop_total > 0 {
                    ((pop_total / 10) as i64) + 20
                } else {
                    0
                };
                for civ in &mut u.civilizations {
                    civ.population = civ.population.saturating_sub((civ.population / 16).max(2));
                    civ.stability = (civ.stability - 8.0).max(5.0);
                    civ.faith_fervor = (civ.faith_fervor - 6.0).max(5.0);
                }
                u.stability = (u.stability - 6.0).max(5.0);
                u.danger_level = (u.danger_level + 7.0).min(100.0);

                let mult = if has_siphon_power { 1.40 } else { 1.0 };
                let harvested_souls =
                    (((reservoir_take + pop_take) as f32) * u.soul_potential * mult)
                        .round()
                        .max(15.0) as i64;
                let bonus_essence = if has_reaper_power { 12 } else { 0 };
                let u_name = u.name.clone();
                u.record_history(
                    self.tick,
                    HistoryCategory::DivineIntervention,
                    Some(deity_id),
                    format!("{deity_name} bu evrende büyük bir ruh hasadı gerçekleştirdi ({harvested_souls} Ruh)."),
                );

                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::DivineHarvest,
                    Resources::new(harvested_souls, 0, bonus_essence),
                    Some(universe_id),
                    format!("{u_name} ruh hasadı"),
                );

                let msg = format!(
                    "{u_name} evreninden {harvested_souls} Ruh hasat edildi{} (Kalan Havuz: {}).",
                    if bonus_essence > 0 {
                        format!(" (+{bonus_essence} Kozmik Öz)")
                    } else {
                        String::new()
                    },
                    self.universes[u_idx].soul_reservoir
                );
                if deity_id == PLAYER_DEITY_ID {
                    self.push_event(
                        Some(universe_id),
                        Some(deity_id),
                        CosmicEventKind::DivineIntervention,
                        EventSeverity::Info,
                        "Ruh Hasadı Tamamlandı",
                        &msg,
                    );
                }
                Ok(msg)
            }

            DivineAction::BestowMiracle { universe_id } => {
                let u_idx = self.validate_dominated_universe(universe_id, deity_id)?;
                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::DivineAction,
                    cost,
                    Some(universe_id),
                    "İlahi mucize",
                );

                let mult = if has_miracle_power { 1.85 } else { 1.0 };
                let u = &mut self.universes[u_idx];
                u.stability = (u.stability + 15.0 * mult).min(100.0);
                u.danger_level = (u.danger_level - 12.0 * mult).max(0.0);
                u.soul_potential = (u.soul_potential + 0.08 * mult).min(3.0);
                u.soul_reservoir += (25.0 * mult) as i64;
                u.add_influence(deity_id, 14.0 * mult);

                for civ in &mut u.civilizations {
                    civ.population = (civ.population + (45.0 * mult) as u64).min(50_000);
                    civ.stability = (civ.stability + 18.0 * mult).min(100.0);
                    civ.faith_fervor = (civ.faith_fervor + 12.0 * mult).min(100.0);
                    civ.in_rebellion = false;
                    civ.patron_deity = Some(deity_id);
                    civ.religion_name = format!("{deity_name} Kültü");
                    if has_miracle_power {
                        civ.divine_shield_active = false;
                    }
                }
                let u_name = u.name.clone();
                u.record_history(
                    self.tick,
                    HistoryCategory::DivineIntervention,
                    Some(deity_id),
                    format!("{deity_name} altın bir mucize bahşederek evreni kutsadı."),
                );
                Ok(format!(
                    "{u_name} evreninde mucize gerçekleşti; istikrar, nüfus ve ruh akışı yükseldi."
                ))
            }

            DivineAction::SeedLifeAndOrder { universe_id } => {
                let u_idx = self.validate_dominated_universe(universe_id, deity_id)?;
                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::UniverseCreation,
                    cost,
                    Some(universe_id),
                    "Yaşam ve düzen tohumlama",
                );

                let civ_id = self.next_civ_id;
                self.next_civ_id += 1;
                let bonus = if has_genesis_power { 1.35 } else { 1.0 };
                let max_civs = if has_forge_power { 6 } else { 4 };

                let u = &mut self.universes[u_idx];
                if u.universe_type == UniverseType::Primordial {
                    u.universe_type = UniverseType::Life;
                }
                u.stability = (u.stability + 22.0 * bonus).min(100.0);
                u.soul_potential = (u.soul_potential + 0.35 * bonus).min(3.0);
                u.add_influence(deity_id, 32.0 * bonus);
                let newly_shaped = u.shaped_by_deity != Some(deity_id);
                u.shaped_by_deity = Some(deity_id);

                if u.civilizations.len() < max_civs {
                    u.civilizations.push(Civilization {
                        id: civ_id,
                        name: format!("{deity_name} Soyu #{civ_id}"),
                        universe_id,
                        doctrine: CivilizationDoctrine::from_seed(universe_id, civ_id),
                        population: (180.0 * bonus) as u64,
                        tech_level: 20.0,
                        faith_fervor: 82.0,
                        stability: 85.0,
                        militarism: 20.0,
                        deity_awareness: 10.0,
                        patron_deity: Some(deity_id),
                        religion_name: format!("{deity_name} Düzeni"),
                        in_rebellion: false,
                        divine_shield_active: false,
                    });
                }

                let u_name = u.name.clone();
                u.record_history(
                    self.tick,
                    HistoryCategory::CivilizationRiseFall,
                    Some(deity_id),
                    format!("{deity_name} bu evrende yeni yaşam ve kozmik düzen tohumladı."),
                );
                if newly_shaped {
                    self.deities[d_idx].shaped_universes_count += 1;
                }

                let msg = format!("{u_name} evreninde yeni yaşam ve kozmik düzen kuruldu!");
                if deity_id == PLAYER_DEITY_ID {
                    self.push_event(
                        Some(universe_id),
                        Some(deity_id),
                        CosmicEventKind::NewCivilizationBorn,
                        EventSeverity::Positive,
                        "Yaşam Tohumlandı",
                        &msg,
                    );
                }
                Ok(msg)
            }

            DivineAction::StabilizeReality { universe_id } => {
                let u_idx = self.validate_dominated_universe(universe_id, deity_id)?;
                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::UniverseCreation,
                    cost,
                    Some(universe_id),
                    "Gerçeklik onarımı",
                );

                let u = &mut self.universes[u_idx];
                let was_collapsing = u.universe_type == UniverseType::Collapsing;
                if was_collapsing {
                    u.universe_type = UniverseType::Faith;
                }
                u.stability = (u.stability + 30.0).min(100.0);
                u.danger_level = (u.danger_level - 25.0).max(5.0);
                u.essence_richness = (u.essence_richness + 0.25).min(3.0);
                u.add_influence(deity_id, 25.0);
                let newly_shaped = u.shaped_by_deity != Some(deity_id);
                u.shaped_by_deity = Some(deity_id);

                let u_name = u.name.clone();
                u.record_history(
                    self.tick,
                    HistoryCategory::DivineIntervention,
                    Some(deity_id),
                    format!("{deity_name} kırılan gerçeklik halkalarını onararak çöküşü durdurdu."),
                );
                if newly_shaped {
                    self.deities[d_idx].shaped_universes_count += 1;
                }
                Ok(format!(
                    "{u_name} evreninin gerçeklik dokusu ve öz damarları onarıldı (+30 İstikrar, +0.25 Öz Zenginliği)."
                ))
            }

            DivineAction::ExtractCosmicEssence { universe_id } => {
                let u_idx = self.validate_dominated_universe(universe_id, deity_id)?;
                if self.universes[u_idx].essence_richness < 0.45 {
                    return Err(
                        "Bu evrenin kozmik öz damarları geçici olarak yorgun (Min 0.45 Öz Zenginliği gerekir; zamanla veya Gerçeklik Onarımı ile yenilenir)."
                            .to_string(),
                    );
                }
                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::DivineAction,
                    cost,
                    Some(universe_id),
                    "Kozmik öz çıkarımı",
                );

                let u = &mut self.universes[u_idx];
                let type_bonus = match u.universe_type {
                    UniverseType::Primordial | UniverseType::Collapsing | UniverseType::Chaos => {
                        1.5
                    }
                    _ => 1.0,
                };
                let condenser_mult = if has_condenser_power { 1.25 } else { 1.0 };
                let extracted = ((24.0 * u.essence_richness * type_bonus * condenser_mult).round()
                    as i64)
                    .max(10);
                let richness_drain = if has_condenser_power { 0.10 } else { 0.22 };
                u.essence_richness = (u.essence_richness - richness_drain).max(0.35);
                u.stability = (u.stability - 8.0).max(5.0);
                let new_richness = u.essence_richness;
                let u_name = u.name.clone();
                u.record_history(
                    self.tick,
                    HistoryCategory::DivineIntervention,
                    Some(deity_id),
                    format!("{deity_name} evrenin çekirdeğinden {extracted} Kozmik Öz damıttı."),
                );

                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::DivineHarvest,
                    Resources::new(0, 0, extracted),
                    Some(universe_id),
                    format!("{u_name} kozmik öz çıkarımı"),
                );

                Ok(format!(
                    "{u_name} evreninden +{extracted} Kozmik Öz elde edildi (Kalan Öz Zenginliği: {new_richness:.2}x)."
                ))
            }

            DivineAction::SmiteRivalInfluence {
                universe_id,
                target_deity_id,
            } => {
                let u_idx = self.validate_universe(universe_id, deity_id == PLAYER_DEITY_ID)?;
                if target_deity_id == deity_id || target_deity_id as usize >= self.deities.len() {
                    return Err("Geçersiz hedef tanrı.".to_string());
                }
                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::DivineAction,
                    cost,
                    Some(universe_id),
                    "İlahi darbe",
                );

                let dmg = if has_smite_power { 42.0 } else { 24.0 };
                let target_name = self.deities[target_deity_id as usize].name.clone();
                let u = &mut self.universes[u_idx];
                u.add_influence(target_deity_id, -dmg);
                u.add_influence(deity_id, 12.0);
                u.danger_level = (u.danger_level + 8.0).min(100.0);
                let u_name = u.name.clone();
                u.record_history(
                    self.tick,
                    HistoryCategory::ReligiousConflict,
                    Some(deity_id),
                    format!("{deity_name}, {target_name} tapınaklarını ilahi gazapla vurdu."),
                );

                if has_smite_power {
                    self.ledger.record_source(
                        self.tick,
                        &mut self.deities[d_idx].resources,
                        deity_id,
                        ResourceSource::DivineHarvest,
                        Resources::new(30, 0, 0),
                        Some(universe_id),
                        "İlahi gazap ruh ganimeti",
                    );
                }

                self.deities[target_deity_id as usize].adjust_relation(deity_id, -25);
                self.deities[d_idx].adjust_relation(target_deity_id, -15);

                Ok(format!(
                    "{u_name} evreninde {target_name} nüfuzu kırıldı (-{dmg:.0}){}.",
                    if has_smite_power {
                        " (+30 Ruh Ganimeti)"
                    } else {
                        ""
                    }
                ))
            }

            DivineAction::InciteRebellion { universe_id } => {
                let u_idx = self.validate_universe(universe_id, deity_id == PLAYER_DEITY_ID)?;
                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::DivineAction,
                    cost,
                    Some(universe_id),
                    "İsyan kışkırtması",
                );

                let rival_loss = if has_schism_power { -28.0 } else { -18.0 };
                let own_gain = if has_schism_power { 16.0 } else { 10.0 };
                let u = &mut self.universes[u_idx];
                let rival = u.dominant_deity().map(|(id, _)| id);
                for civ in &mut u.civilizations {
                    if civ.patron_deity != Some(deity_id) {
                        civ.in_rebellion = true;
                        civ.stability = (civ.stability - 20.0).max(5.0);
                    }
                }
                if let Some(rival_id) = rival {
                    if rival_id != deity_id {
                        u.add_influence(rival_id, rival_loss);
                    }
                }
                u.add_influence(deity_id, own_gain);
                let u_name = u.name.clone();
                u.record_history(
                    self.tick,
                    HistoryCategory::ReligiousConflict,
                    Some(deity_id),
                    format!(
                        "{deity_name} fısıltılarıyla evrende mezhep ayrılığı ve isyan başlattı."
                    ),
                );
                Ok(format!(
                    "{u_name} evrenindeki rakip uygarlıklarda isyan çıktı! ({rival_loss:.0} Rakip, +{own_gain:.0} Nüfuz)"
                ))
            }

            DivineAction::OpenGateway {
                from_universe_id,
                to_universe_id,
            } => {
                let from_idx =
                    self.validate_universe(from_universe_id, deity_id == PLAYER_DEITY_ID)?;
                if to_universe_id as usize >= self.universes.len() {
                    return Err("Hedef evren bulunamadı.".to_string());
                }
                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::GatewayOperation,
                    cost,
                    Some(from_universe_id),
                    "Geçit açma",
                );

                for g in &mut self.universes[from_idx].gateways {
                    if g.target_universe_id == to_universe_id {
                        g.state = GatewayState::Open;
                    }
                }
                for g in &mut self.universes[to_universe_id as usize].gateways {
                    if g.target_universe_id == from_universe_id {
                        g.state = GatewayState::Open;
                    }
                }
                if deity_id == PLAYER_DEITY_ID {
                    self.universes[to_universe_id as usize].discovered_by_player = true;
                    // If AstralSight is unlocked, also reveal neighbors of `to_universe_id`
                    if has_astral_power {
                        let neighbors: Vec<u32> = self.universes[to_universe_id as usize]
                            .gateways
                            .iter()
                            .map(|g| g.target_universe_id)
                            .collect();
                        for n_id in neighbors {
                            self.universes[n_id as usize].discovered_by_player = true;
                        }
                    }
                }

                let to_name = self.universes[to_universe_id as usize].name.clone();
                self.universes[from_idx].record_history(
                    self.tick,
                    HistoryCategory::GatewayChange,
                    Some(deity_id),
                    format!("{deity_name}, {to_name} evrenine giden kozmik geçidi açtı."),
                );

                let msg =
                    format!("{to_name} evrenine giden kozmik geçit açıldı ve bölge keşfedildi.");
                if deity_id == PLAYER_DEITY_ID {
                    self.push_event(
                        Some(to_universe_id),
                        Some(deity_id),
                        CosmicEventKind::GatewayOpened,
                        EventSeverity::Positive,
                        "Kozmik Geçit Açıldı",
                        &msg,
                    );
                }
                Ok(msg)
            }

            DivineAction::CloseGateway {
                from_universe_id,
                to_universe_id,
            } => {
                let from_idx = self.validate_dominated_universe(from_universe_id, deity_id)?;
                if to_universe_id as usize >= self.universes.len() {
                    return Err("Hedef evren bulunamadı.".to_string());
                }
                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::GatewayOperation,
                    cost,
                    Some(from_universe_id),
                    "Geçit kapatma",
                );

                let new_state = if self.deities[d_idx].has_power(PowerId::DimensionalWard) {
                    GatewayState::Locked {
                        owner_deity: deity_id,
                    }
                } else {
                    GatewayState::Closed
                };

                for g in &mut self.universes[from_idx].gateways {
                    if g.target_universe_id == to_universe_id {
                        g.state = new_state;
                    }
                }
                for g in &mut self.universes[to_universe_id as usize].gateways {
                    if g.target_universe_id == from_universe_id {
                        g.state = new_state;
                    }
                }

                let to_name = self.universes[to_universe_id as usize].name.clone();
                Ok(format!("{to_name} evrenine giden geçit mühürlendi."))
            }

            DivineAction::ScoutRegion { universe_id } => {
                let u_idx = self.validate_dominated_universe(universe_id, deity_id)?;
                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::GatewayOperation,
                    cost,
                    Some(universe_id),
                    "Kozmik keşif",
                );

                let neighbors: Vec<u32> = self.universes[u_idx]
                    .gateways
                    .iter()
                    .map(|g| g.target_universe_id)
                    .collect();

                let mut newly_discovered = 0usize;
                for &n_id in &neighbors {
                    let nu = &mut self.universes[n_id as usize];
                    if !nu.discovered_by_player {
                        nu.discovered_by_player = true;
                        newly_discovered += 1;
                    }
                    if has_astral_power {
                        let second_hop: Vec<u32> =
                            nu.gateways.iter().map(|g| g.target_universe_id).collect();
                        for s_id in second_hop {
                            if !self.universes[s_id as usize].discovered_by_player {
                                self.universes[s_id as usize].discovered_by_player = true;
                                newly_discovered += 1;
                            }
                        }
                    }
                }
                self.universes[u_idx].add_influence(deity_id, 8.0);
                Ok(format!(
                    "Kozmik keşif tamamlandı: {newly_discovered} yeni evren haritada belirdi."
                ))
            }

            DivineAction::UnlockPower { power } => {
                if !self.deities[d_idx].can_unlock_power(power) {
                    return Err(
                        "Bu ilahi güç zaten açık, ön koşulu eksik veya kaynak yetersiz."
                            .to_string(),
                    );
                }
                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::PowerUnlock,
                    cost,
                    None,
                    format!("Güç açıldı: {}", power.name_tr()),
                );
                self.deities[d_idx].unlocked_powers.insert(power);
                let burst_summary = self.apply_power_unlock_burst(deity_id, power);
                let msg = format!(
                    "{} ({}) ilahi gücü uyandırıldı! {}",
                    power.name_tr(),
                    power.tree().name_tr(),
                    burst_summary
                );
                if deity_id == PLAYER_DEITY_ID {
                    self.push_event(
                        None,
                        Some(deity_id),
                        CosmicEventKind::AscensionMilestone,
                        EventSeverity::Positive,
                        format!("Yeni İlahi Güç: {}", power.name_tr()),
                        &msg,
                    );
                }
                Ok(msg)
            }

            DivineAction::OfferDiplomaticPact { target_deity_id } => {
                if target_deity_id == deity_id || target_deity_id as usize >= self.deities.len() {
                    return Err("Geçersiz hedef tanrı.".to_string());
                }
                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::DiplomacyPact,
                    cost,
                    None,
                    "Diplomatik pakt teklifi",
                );

                let target_idx = target_deity_id as usize;
                self.deities[target_idx].adjust_relation(deity_id, 30);
                self.deities[d_idx].adjust_relation(target_deity_id, 30);
                self.deities[target_idx].stances.insert(
                    deity_id,
                    DiplomaticStance::Pact {
                        ticks_remaining: 25,
                    },
                );
                self.deities[d_idx].stances.insert(
                    target_deity_id,
                    DiplomaticStance::Pact {
                        ticks_remaining: 25,
                    },
                );

                let target_name = self.deities[target_idx].name.clone();
                Ok(format!(
                    "{target_name} ile 25 tur sürecek Kozmik Ateşkes Paktı imzalandı."
                ))
            }

            DivineAction::SendDivineGift { target_deity_id } => {
                if target_deity_id == deity_id || target_deity_id as usize >= self.deities.len() {
                    return Err("Geçersiz hedef tanrı.".to_string());
                }
                let target_idx = target_deity_id as usize;
                if self.deities[target_idx].is_sealed {
                    return Err("Bu tanrı zaten mühürlenmiş.".to_string());
                }

                let target_name = self.deities[target_idx].name.clone();
                let gift_amount = Resources::new(70, 0, 5);
                let (actor_res, target_res) = if d_idx < target_idx {
                    let (left, right) = self.deities.split_at_mut(target_idx);
                    (&mut left[d_idx].resources, &mut right[0].resources)
                } else {
                    let (left, right) = self.deities.split_at_mut(d_idx);
                    (&mut right[0].resources, &mut left[target_idx].resources)
                };
                self.ledger.record_transfer(
                    self.tick,
                    actor_res,
                    deity_id,
                    target_res,
                    target_deity_id,
                    gift_amount,
                    format!("{target_name} ruh armağanı"),
                );

                // Also gain +12 diplomatic influence prestige for generosity
                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::UniversePassive,
                    Resources::new(0, 12, 0),
                    None,
                    format!("{target_name} diplomatik saygınlık getirisi"),
                );

                self.deities[target_idx].adjust_relation(deity_id, 28);
                self.deities[d_idx].adjust_relation(target_deity_id, 18);
                let new_rel = self.deities[target_idx].relation_toward(deity_id);
                if new_rel >= 15
                    && !matches!(
                        self.deities[target_idx].stance_toward(deity_id),
                        DiplomaticStance::Pact { .. }
                    )
                {
                    self.deities[target_idx]
                        .stances
                        .insert(deity_id, DiplomaticStance::Neutral);
                    self.deities[d_idx]
                        .stances
                        .insert(target_deity_id, DiplomaticStance::Neutral);
                }

                Ok(format!(
                    "{target_name} ilahına ruh armağanı sunuldu (+28 İlişki, +12 Diplomatik Nüfuz)."
                ))
            }

            DivineAction::DeclareHolyWar { target_deity_id } => {
                if target_deity_id == deity_id || target_deity_id as usize >= self.deities.len() {
                    return Err("Geçersiz hedef tanrı.".to_string());
                }
                let target_idx = target_deity_id as usize;
                if self.deities[target_idx].is_sealed {
                    return Err("Bu tanrı zaten mühürlenmiş.".to_string());
                }

                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::DivineAction,
                    cost,
                    None,
                    "Kutsal rekabet ilanı",
                );

                let target_name = self.deities[target_idx].name.clone();
                self.deities[target_idx].adjust_relation(deity_id, -40);
                self.deities[d_idx].adjust_relation(target_deity_id, -30);
                self.deities[target_idx]
                    .stances
                    .insert(deity_id, DiplomaticStance::Hostile);
                self.deities[d_idx]
                    .stances
                    .insert(target_deity_id, DiplomaticStance::Hostile);

                let mut affected_universes = 0usize;
                for u in &mut self.universes {
                    if !u.is_destroyed && u.influence_of(target_deity_id) > 0.0 {
                        u.add_influence(target_deity_id, -10.0);
                        if u.discovered_by_player || deity_id != PLAYER_DEITY_ID {
                            u.add_influence(deity_id, 6.0);
                        }
                        affected_universes += 1;
                    }
                }

                let msg = format!(
                    "{target_name} ilahına Kutsal Rekabet ilan edildi! {affected_universes} evrende nüfuzu sarsıldı (-10 Rakip Nüfuzu)."
                );
                self.push_event(
                    None,
                    Some(deity_id),
                    CosmicEventKind::DivineIntervention,
                    EventSeverity::Warning,
                    "Kutsal Rekabet İlan Edildi",
                    &msg,
                );
                Ok(msg)
            }

            DivineAction::DemandTribute { target_deity_id } => {
                if target_deity_id == deity_id || target_deity_id as usize >= self.deities.len() {
                    return Err("Geçersiz hedef tanrı.".to_string());
                }
                let target_idx = target_deity_id as usize;
                if self.deities[target_idx].is_sealed {
                    return Err("Bu tanrı zaten mühürlenmiş.".to_string());
                }
                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::DiplomacyPact,
                    cost,
                    None,
                    "Haraç talebi",
                );

                let my_dom = self.dominated_universe_count(deity_id);
                let their_dom = self.dominated_universe_count(target_deity_id);
                let target_name = self.deities[target_idx].name.clone();

                if my_dom >= their_dom {
                    let tribute = if has_schism_power {
                        Resources::new(125, 42, 14)
                    } else {
                        Resources::new(90, 30, 10)
                    };
                    let (actor_res, target_res) = if d_idx < target_idx {
                        let (left, right) = self.deities.split_at_mut(target_idx);
                        (&mut left[d_idx].resources, &mut right[0].resources)
                    } else {
                        let (left, right) = self.deities.split_at_mut(d_idx);
                        (&mut right[0].resources, &mut left[target_idx].resources)
                    };
                    let transferred = self.ledger.record_transfer(
                        self.tick,
                        target_res,
                        target_deity_id,
                        actor_res,
                        deity_id,
                        tribute,
                        format!("{target_name} haracı"),
                    );
                    self.deities[target_idx].adjust_relation(deity_id, -20);
                    Ok(format!(
                        "{target_name} baskına boyun eğdi: +{} Ruh, +{} Nüfuz, +{} Öz haraç alındı.",
                        transferred.souls, transferred.influence, transferred.cosmic_essence
                    ))
                } else {
                    self.deities[target_idx].adjust_relation(deity_id, -30);
                    Ok(format!(
                        "{target_name} haraç talebini reddetti! (Hâkimiyetin ondan yüksek olmalı)"
                    ))
                }
            }

            DivineAction::SealWeakenedDeity { target_deity_id } => {
                if target_deity_id == deity_id || target_deity_id as usize >= self.deities.len() {
                    return Err("Geçersiz hedef tanrı.".to_string());
                }
                let target_idx = target_deity_id as usize;
                if self.deities[target_idx].is_sealed {
                    return Err("Bu tanrı zaten mühürlenmiş.".to_string());
                }
                let their_dom = self.dominated_universe_count(target_deity_id);
                let max_allowed_dom = if has_seal_power { 2 } else { 1 };
                if their_dom > max_allowed_dom {
                    return Err(format!(
                        "Hedef tanrıyı mühürlemek için baskın olduğu evren sayısı en fazla {max_allowed_dom} olmalı (Şu an: {their_dom})."
                    ));
                }

                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::DivineAction,
                    cost,
                    None,
                    "Tanrı mühürleme",
                );

                let target_name = self.deities[target_idx].name.clone();
                self.deities[target_idx].is_sealed = true;
                self.deities[target_idx].sealed_by = Some(deity_id);

                // Absorb remaining essence & souls via ledger transfer
                let remaining = self.deities[target_idx].resources;
                let (actor_res, target_res) = if d_idx < target_idx {
                    let (left, right) = self.deities.split_at_mut(target_idx);
                    (&mut left[d_idx].resources, &mut right[0].resources)
                } else {
                    let (left, right) = self.deities.split_at_mut(d_idx);
                    (&mut right[0].resources, &mut left[target_idx].resources)
                };
                self.ledger.record_transfer(
                    self.tick,
                    target_res,
                    target_deity_id,
                    actor_res,
                    deity_id,
                    remaining,
                    format!("{target_name} mühürleme ganimeti"),
                );

                for u in &mut self.universes {
                    if u.influence_of(target_deity_id) > 0.0 {
                        u.deity_influence.remove(&target_deity_id);
                        u.add_influence(deity_id, 20.0);
                    }
                }

                let msg =
                    format!("{target_name} ebedî boşluğa mühürlendi ve tüm kozmik gücü soğuruldu!");
                self.push_event(
                    None,
                    Some(deity_id),
                    CosmicEventKind::DeitySealed,
                    EventSeverity::Critical,
                    "Tanrı Mühürlendi!",
                    &msg,
                );
                Ok(msg)
            }

            DivineAction::DisruptRivalAscension { target_deity_id } => {
                if target_deity_id == deity_id || target_deity_id as usize >= self.deities.len() {
                    return Err("Geçersiz hedef tanrı.".to_string());
                }
                let target_idx = target_deity_id as usize;
                if self.deities[target_idx].is_sealed {
                    return Err("Bu tanrı zaten mühürlenmiş.".to_string());
                }
                if self.deities[target_idx].ascension_progress <= 0.0 {
                    return Err(
                        "Hedef tanrının aktif bir Aşkınlık Ritüeli ilerlemesi yok.".to_string()
                    );
                }

                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::DivineAction,
                    cost,
                    None,
                    "Rakip aşkınlık ritüeli sabotajı",
                );

                let target_name = self.deities[target_idx].name.clone();
                let before = self.deities[target_idx].ascension_progress;
                let drop_amt = if has_seal_power { 35.0 } else { 20.0 };
                let after = (before - drop_amt).max(0.0);
                self.deities[target_idx].ascension_progress = after;
                self.deities[target_idx].adjust_relation(deity_id, -35);

                let msg = format!(
                    "{target_name} Aşkınlık Ritüeli sabote edildi (%{before:.0} -> %{after:.0})!"
                );
                self.push_event(
                    None,
                    Some(deity_id),
                    CosmicEventKind::DivineIntervention,
                    EventSeverity::Positive,
                    "Rakip Ritüeli Sabote Edildi",
                    &msg,
                );
                Ok(msg)
            }

            DivineAction::AdvanceAscensionRitual => {
                let unlocked_powers = self.deities[d_idx].unlocked_powers.len();
                let full_allegiance = self.full_allegiance_universe_count(deity_id);
                if unlocked_powers < TRANSCENDENCE_MIN_POWERS_TO_START
                    || full_allegiance < TRANSCENDENCE_MIN_FULL_ALLEGIANCE_TO_START
                {
                    return Err(format!(
                        "Aşkınlık Ritüeli için en az {} İlahi Güç (Şu an: {}) ve {} ★ Tam Aidiyet Evreni (Şu an: {}) gerekir!",
                        TRANSCENDENCE_MIN_POWERS_TO_START,
                        unlocked_powers,
                        TRANSCENDENCE_MIN_FULL_ALLEGIANCE_TO_START,
                        full_allegiance
                    ));
                }

                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::AscensionRitual,
                    cost,
                    None,
                    "Aşkınlık ritüeli adımı",
                );
                self.deities[d_idx].ascension_progress =
                    (self.deities[d_idx].ascension_progress + TRANSCENDENCE_STEP_GAIN).min(100.0);
                let progress = self.deities[d_idx].ascension_progress;

                // Rival deities react with alarm when someone nears Transcendence!
                if progress >= 50.0 {
                    for other_idx in 0..self.deities.len() {
                        if other_idx != d_idx && !self.deities[other_idx].is_sealed {
                            self.deities[other_idx].adjust_relation(deity_id, -12);
                        }
                    }
                }

                let msg = format!(
                    "{deity_name} Aşkınlık Ritüelini ilerletti (+%{TRANSCENDENCE_STEP_GAIN:.0} -> İlerleme: %{progress:.0}/100)."
                );
                let sev = if deity_id != PLAYER_DEITY_ID && progress >= 60.0 {
                    EventSeverity::Critical
                } else {
                    EventSeverity::Positive
                };
                self.push_event(
                    None,
                    Some(deity_id),
                    CosmicEventKind::AscensionMilestone,
                    sev,
                    "Aşkınlık Ritüeli",
                    &msg,
                );
                self.phase_6_evaluate_victory_and_defeat();
                Ok(msg)
            }

            DivineAction::FocusUniverse { universe_id } => {
                if let Some(u_id) = universe_id {
                    let u_idx = self.validate_dominated_universe(u_id, deity_id)?;
                    self.focused_universe_id = Some(u_id);
                    let u_name = self.universes[u_idx].name.clone();
                    Ok(format!(
                        "{u_name} ilahi odak altına alındı (+%25 ibadet akışı ve istikrar desteği)."
                    ))
                } else {
                    self.focused_universe_id = None;
                    Ok("Evren odağı kaldırıldı.".to_string())
                }
            }

            DivineAction::ResolveDilemma { choose_first } => {
                let Some(dilemma) = self.active_dilemma.take() else {
                    return Err("Şu anda yanıt bekleyen aktif bir kozmik ikilem yok.".to_string());
                };
                let u_idx =
                    (dilemma.universe_id as usize).min(self.universes.len().saturating_sub(1));
                let u_name = self.universes[u_idx].name.clone();

                let summary = if choose_first {
                    self.universes[u_idx].stability =
                        (self.universes[u_idx].stability + 16.0).min(100.0);
                    self.universes[u_idx].add_influence(deity_id, 18.0);
                    self.ledger.record_source(
                        self.tick,
                        &mut self.deities[d_idx].resources,
                        deity_id,
                        ResourceSource::FaithDevotion,
                        Resources::new(65, 30, 5),
                        Some(dilemma.universe_id),
                        "Kozmik ikilem: Düzen ve kutsama kararı",
                    );
                    format!(
                        "{u_name} ikileminde '{}' seçildi (+65 Ruh, +30 Nüfuz, +5 Öz, +16 İstikrar).",
                        dilemma.choice_a_label
                    )
                } else {
                    self.universes[u_idx].stability =
                        (self.universes[u_idx].stability - 5.0).max(10.0);
                    self.ledger.record_source(
                        self.tick,
                        &mut self.deities[d_idx].resources,
                        deity_id,
                        ResourceSource::AnomalyDiscovery,
                        Resources::new(105, 0, 35),
                        Some(dilemma.universe_id),
                        "Kozmik ikilem: Öz ve kaos hasadı kararı",
                    );
                    format!(
                        "{u_name} ikileminde '{}' seçildi (+105 Ruh, +35 Kozmik Öz).",
                        dilemma.choice_b_label
                    )
                };

                self.universes[u_idx].record_history(
                    self.tick,
                    HistoryCategory::DivineIntervention,
                    Some(deity_id),
                    &summary,
                );
                self.push_event(
                    Some(dilemma.universe_id),
                    Some(deity_id),
                    CosmicEventKind::DivineIntervention,
                    EventSeverity::Positive,
                    "Kozmik Karar Verildi",
                    &summary,
                );
                Ok(summary)
            }

            DivineAction::EnlightenCivilizations { universe_id } => {
                let u_idx = self.validate_dominated_universe(universe_id, deity_id)?;
                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::DivineAction,
                    cost,
                    Some(universe_id),
                    "Uygarlıkları aydınlatma ve kalkan çözme",
                );

                let civ_id_if_empty = self.next_civ_id;
                let u = &mut self.universes[u_idx];
                u.stability = (u.stability + 10.0).min(100.0);
                u.add_influence(deity_id, 14.0);

                if u.civilizations.is_empty() {
                    self.next_civ_id += 1;
                    u.civilizations.push(Civilization {
                        id: civ_id_if_empty,
                        name: format!("{deity_name} Aydınları #{civ_id_if_empty}"),
                        universe_id,
                        doctrine: CivilizationDoctrine::from_seed(universe_id, civ_id_if_empty),
                        population: 140,
                        tech_level: 32.0,
                        faith_fervor: 88.0,
                        stability: 86.0,
                        militarism: 18.0,
                        deity_awareness: 5.0,
                        patron_deity: Some(deity_id),
                        religion_name: format!("{deity_name} Aydınlanması"),
                        in_rebellion: false,
                        divine_shield_active: false,
                    });
                } else {
                    for civ in &mut u.civilizations {
                        civ.divine_shield_active = false;
                        civ.in_rebellion = false;
                        civ.deity_awareness = (civ.deity_awareness - 35.0).max(0.0);
                        civ.faith_fervor = (civ.faith_fervor + 22.0).min(100.0);
                        civ.stability = (civ.stability + 16.0).min(100.0);
                        civ.population = (civ.population + 60).min(50_000);
                        civ.patron_deity = Some(deity_id);
                        civ.religion_name = format!("{deity_name} Aydınlanması");
                    }
                }

                let u_name = u.name.clone();
                u.record_history(
                    self.tick,
                    HistoryCategory::DivineIntervention,
                    Some(deity_id),
                    format!(
                        "{deity_name} uygarlıkları ilahi bilgelikle aydınlattı; bilimsel kalkanlar ve isyanlar sona erdi."
                    ),
                );
                let msg = format!(
                    "{u_name} uygarlıkları aydınlatıldı: Bilimsel kalkanlar çözüldü, isyanlar dindi (+22 İnanç, +60M Nüfus)."
                );
                if deity_id == PLAYER_DEITY_ID {
                    self.push_event(
                        Some(universe_id),
                        Some(deity_id),
                        CosmicEventKind::DivineIntervention,
                        EventSeverity::Positive,
                        "Uygarlıklar Aydınlatıldı",
                        &msg,
                    );
                }
                Ok(msg)
            }

            DivineAction::ReshapeUniverseDomain { universe_id } => {
                let u_idx = self.validate_dominated_universe(universe_id, deity_id)?;
                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::UniverseCreation,
                    cost,
                    Some(universe_id),
                    "Evren dokusunu dönüştürme",
                );

                let u = &mut self.universes[u_idx];
                let old_type = u.universe_type;
                let new_type = match old_type {
                    UniverseType::Primordial | UniverseType::Collapsing | UniverseType::Chaos => {
                        UniverseType::Life
                    }
                    UniverseType::Life => UniverseType::Faith,
                    UniverseType::Faith => UniverseType::Tech,
                    UniverseType::Tech => UniverseType::Life,
                };
                u.universe_type = new_type;
                u.stability = (u.stability + 18.0).min(100.0);
                u.danger_level = (u.danger_level - 18.0).max(5.0);
                u.soul_potential = (u.soul_potential + 0.22).min(3.0);
                u.essence_richness = (u.essence_richness + 0.22).min(3.0);
                u.add_influence(deity_id, 18.0);
                let newly_shaped = u.shaped_by_deity != Some(deity_id);
                u.shaped_by_deity = Some(deity_id);

                let u_name = u.name.clone();
                u.record_history(
                    self.tick,
                    HistoryCategory::DivineIntervention,
                    Some(deity_id),
                    format!(
                        "{deity_name} evrenin dokusunu {} türünden {} türüne dönüştürdü.",
                        old_type.name_tr(),
                        new_type.name_tr()
                    ),
                );
                if newly_shaped {
                    self.deities[d_idx].shaped_universes_count += 1;
                }

                let msg = format!(
                    "{u_name} dokusu '{}' -> '{}' olarak dönüştürüldü (+0.22x Ruh & Öz Çarpanı, +18 İstikrar).",
                    old_type.name_tr(),
                    new_type.name_tr()
                );
                if deity_id == PLAYER_DEITY_ID {
                    self.push_event(
                        Some(universe_id),
                        Some(deity_id),
                        CosmicEventKind::DivineIntervention,
                        EventSeverity::Positive,
                        "Evren Dokusu Dönüştürüldü",
                        &msg,
                    );
                }
                Ok(msg)
            }

            DivineAction::ChannelAmbientEnergy { universe_id } => {
                let u_idx = self.validate_dominated_universe(universe_id, deity_id)?;
                self.spend_for_action(
                    deity_id,
                    ResourceExpenditure::DivineAction,
                    cost,
                    Some(universe_id),
                    "Kozmik rezonans başlatma",
                );

                let soul_gain = if has_siphon_power { 105 } else { 75 };
                let neighbor_inf = if has_gateway_power { 10.0 } else { 6.0 };

                let open_neighbors: Vec<u32> = self.universes[u_idx]
                    .gateways
                    .iter()
                    .filter(|g| matches!(g.state, GatewayState::Open))
                    .map(|g| g.target_universe_id)
                    .collect();

                let u = &mut self.universes[u_idx];
                u.stability = (u.stability + 12.0).min(100.0);
                u.soul_reservoir += 35;
                u.add_influence(deity_id, 10.0);
                let u_name = u.name.clone();
                u.record_history(
                    self.tick,
                    HistoryCategory::DivineIntervention,
                    Some(deity_id),
                    format!(
                        "{deity_name} kozmik rezonans başlatarak ortam enerjisini ruha ve geçit dalgalarına dönüştürdü."
                    ),
                );

                for &n_id in &open_neighbors {
                    if let Some(nu) = self.universes.get_mut(n_id as usize) {
                        if !nu.is_destroyed {
                            nu.add_influence(deity_id, neighbor_inf);
                        }
                    }
                }

                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::UniversePassive,
                    Resources::new(soul_gain, 0, 0),
                    Some(universe_id),
                    format!("{u_name} kozmik rezonans enerjisi"),
                );

                let msg = format!(
                    "{u_name} kozmik rezonansı: +{soul_gain} Ruh üretildi, +12 İstikrar ve {} komşu evrene +{neighbor_inf:.0} Nüfuz yayıldı.",
                    open_neighbors.len()
                );
                if deity_id == PLAYER_DEITY_ID {
                    self.push_event(
                        Some(universe_id),
                        Some(deity_id),
                        CosmicEventKind::DivineIntervention,
                        EventSeverity::Positive,
                        "Kozmik Rezonans",
                        &msg,
                    );
                }
                Ok(msg)
            }
        };

        if let Ok(mut msg) = action_result {
            if deity_id == PLAYER_DEITY_ID {
                if let Some(tut_bonus_msg) = self.advance_tutorial_if_matched(&action_for_tutorial)
                {
                    msg = format!("{msg} | {tut_bonus_msg}");
                }
            }
            Ok(msg)
        } else {
            action_result
        }
    }

    pub(super) fn validate_universe(
        &self,
        universe_id: u32,
        require_player_discovered: bool,
    ) -> Result<usize, String> {
        let idx = universe_id as usize;
        if idx >= self.universes.len() {
            return Err("Geçersiz evren kimliği.".to_string());
        }
        if self.universes[idx].is_destroyed {
            return Err("Bu evren tamamen çökmüş durumda.".to_string());
        }
        if require_player_discovered && !self.universes[idx].discovered_by_player {
            return Err(
                "Bu evren henüz keşfedilmedi. Önce geçit açın veya keşif yapın.".to_string(),
            );
        }
        Ok(idx)
    }

    /// Ensures the universe is valid, discovered (if player), AND currently dominated by `deity_id`.
    /// Non-dominated universes do not grant sovereign authority ("güç ve söz sahibi")!
    pub(super) fn validate_dominated_universe(
        &self,
        universe_id: u32,
        deity_id: u32,
    ) -> Result<usize, String> {
        let idx = self.validate_universe(universe_id, deity_id == PLAYER_DEITY_ID)?;
        if !self.universes[idx].is_dominated_by(deity_id) {
            return Err(format!(
                "{} evreninde henüz hâkimiyetin yok! Söz sahibi olmak için önce Kehanet Yay, Rakip Vur veya İsyan Çıkar ile baskın tanrı (◆ BİZİM / ★ TAM AİDİYET) olmalısın.",
                self.universes[idx].name
            ));
        }
        Ok(idx)
    }

    pub(super) fn spend_for_action(
        &mut self,
        deity_id: u32,
        expenditure: ResourceExpenditure,
        cost: Resources,
        universe_id: Option<u32>,
        description: impl Into<String>,
    ) {
        let d_idx = deity_id as usize;
        self.ledger.try_record_expenditure(
            self.tick,
            &mut self.deities[d_idx].resources,
            deity_id,
            expenditure,
            cost,
            universe_id,
            description,
        );
    }
}
