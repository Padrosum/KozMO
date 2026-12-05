//! Universe-shaping actions: prophecy, harvest, miracles, stabilization and resonance.

use super::*;

impl SimulationState {
    pub(super) fn act_spread_prophecy(
        &mut self,
        actor: &ActionActor,
        universe_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            cost,
            ref deity_name,
            has_prophecy_power,
            ..
        } = *actor;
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
        let msg = format!("{u_name} evreninde kehanet yayıldı (+{inf_gain:.0} Nüfuz Etkisi).");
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

    pub(super) fn act_harvest_souls(
        &mut self,
        actor: &ActionActor,
        universe_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            d_idx,
            cost,
            ref deity_name,
            has_siphon_power,
            has_reaper_power,
            ..
        } = *actor;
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
        let harvested_souls = (((reservoir_take + pop_take) as f32) * u.soul_potential * mult)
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

    pub(super) fn act_bestow_miracle(
        &mut self,
        actor: &ActionActor,
        universe_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            cost,
            ref deity_name,
            has_miracle_power,
            ..
        } = *actor;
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

    pub(super) fn act_seed_life_and_order(
        &mut self,
        actor: &ActionActor,
        universe_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            d_idx,
            cost,
            ref deity_name,
            has_genesis_power,
            has_forge_power,
            ..
        } = *actor;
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

    pub(super) fn act_stabilize_reality(
        &mut self,
        actor: &ActionActor,
        universe_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            d_idx,
            cost,
            ref deity_name,
            ..
        } = *actor;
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

    pub(super) fn act_extract_cosmic_essence(
        &mut self,
        actor: &ActionActor,
        universe_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            d_idx,
            cost,
            ref deity_name,
            has_condenser_power,
            ..
        } = *actor;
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
            UniverseType::Primordial | UniverseType::Collapsing | UniverseType::Chaos => 1.5,
            _ => 1.0,
        };
        let condenser_mult = if has_condenser_power { 1.25 } else { 1.0 };
        let extracted =
            ((24.0 * u.essence_richness * type_bonus * condenser_mult).round() as i64).max(10);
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

    pub(super) fn act_enlighten_civilizations(
        &mut self,
        actor: &ActionActor,
        universe_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            cost,
            ref deity_name,
            ..
        } = *actor;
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

    pub(super) fn act_reshape_universe_domain(
        &mut self,
        actor: &ActionActor,
        universe_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            d_idx,
            cost,
            ref deity_name,
            ..
        } = *actor;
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

    pub(super) fn act_channel_ambient_energy(
        &mut self,
        actor: &ActionActor,
        universe_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            d_idx,
            cost,
            ref deity_name,
            has_siphon_power,
            has_gateway_power,
            ..
        } = *actor;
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
}
