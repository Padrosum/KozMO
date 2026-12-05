//! Phase 3: randomized cosmic events and dilemmas.

use super::*;

impl SimulationState {
    pub(super) fn phase_3_generate_cosmic_events(&mut self) {
        // Trigger random cosmic events at randomized intervals (every 2..=6 ticks)
        if self.tick < self.next_random_event_tick {
            return;
        }
        let interval = self.rng.range_u32(2, 6) as u64;
        self.next_random_event_tick = self.tick + interval;

        let u_len = self.universes.len();
        if u_len == 0 {
            return;
        }

        // Prefer discovered active universes 75% of the time so the player can see and interact with random events
        let discovered_indices: Vec<usize> = self
            .universes
            .iter()
            .enumerate()
            .filter(|(_, u)| !u.is_destroyed && u.discovered_by_player)
            .map(|(idx, _)| idx)
            .collect();

        let u_idx = if !discovered_indices.is_empty() && self.rng.chance(0.75) {
            discovered_indices[self.rng.range_usize(0, discovered_indices.len())]
        } else {
            self.rng.range_usize(0, u_len)
        };

        if self.universes[u_idx].is_destroyed {
            return;
        }

        let u_id = self.universes[u_idx].id;
        let u_name = self.universes[u_idx].name.clone();
        let discovered = self.universes[u_idx].discovered_by_player;
        self.last_event_universe_id = Some(u_id);
        let roll = self.rng.range_u32(0, 100);

        if roll < 14 {
            // 1. Golden Age Prophet (Altın Çağ Peygamberi)
            self.universes[u_idx].stability = (self.universes[u_idx].stability + 10.0).min(100.0);
            self.universes[u_idx].soul_reservoir += 65;
            for civ in &mut self.universes[u_idx].civilizations {
                civ.faith_fervor = (civ.faith_fervor + 18.0).min(100.0);
                civ.population = (civ.population + 45).min(50_000);
                civ.in_rebellion = false;
            }
            if let Some((dom_id, _)) = self.universes[u_idx].dominant_deity() {
                self.universes[u_idx].add_influence(dom_id, 12.0);
            }
            self.universes[u_idx].record_history(
                self.tick,
                HistoryCategory::DivineIntervention,
                None,
                "Ölümlüler arasında yükselen bir Altın Çağ Peygamberi tapınakları ve nüfusu coşturdu.",
            );
            if discovered {
                self.push_event(
                    Some(u_id),
                    None,
                    CosmicEventKind::GoldenAgeProphet,
                    EventSeverity::Positive,
                    format!("{u_name}: Altın Çağ Peygamberi"),
                    format!(
                        "{u_name} evreninde karizmatik bir peygamber doğdu; inanç (+18) ve ruh havuzu (+65) yükseldi."
                    ),
                );
                if self.active_dilemma.is_none() {
                    self.active_dilemma = Some(CosmicDilemma {
                        id: self.next_event_id,
                        universe_id: u_id,
                        title: format!("{u_name}: Peygamberin İlahi Vizyonu"),
                        description: format!(
                            "{u_name} peygamberi gökyüzüne seslenerek ilahi bir işaret talep ediyor."
                        ),
                        choice_a_label: "Peygamberi Kutsa (+65R +30N +5Ö +16 İstikrar)".to_string(),
                        choice_b_label: "Vecd Enerjisini Hasat Et (+105R +35Ö)".to_string(),
                    });
                }
            }
        } else if roll < 26 {
            // 2. Interstellar Migration (Yıldızlararası Göç Dalgası)
            self.universes[u_idx].stability = (self.universes[u_idx].stability + 8.0).min(100.0);
            self.universes[u_idx].soul_reservoir += 50;
            if self.universes[u_idx].civilizations.is_empty() {
                let cid = self.next_civ_id;
                self.next_civ_id += 1;
                let dom_id = self.universes[u_idx].dominant_deity().map(|(id, _)| id);
                self.universes[u_idx].civilizations.push(Civilization {
                    id: cid,
                    name: format!("Göçebe Koloni #{cid}"),
                    universe_id: u_id,
                    doctrine: CivilizationDoctrine::from_seed(u_id, cid),
                    population: 150,
                    tech_level: 35.0,
                    faith_fervor: 68.0,
                    stability: 78.0,
                    militarism: 22.0,
                    deity_awareness: 10.0,
                    patron_deity: dom_id,
                    religion_name: "Gezgin Yıldız Kültü".to_string(),
                    in_rebellion: false,
                    divine_shield_active: false,
                });
            } else {
                for civ in &mut self.universes[u_idx].civilizations {
                    civ.population = (civ.population + 85).min(50_000);
                }
            }
            self.universes[u_idx].record_history(
                self.tick,
                HistoryCategory::CivilizationRiseFall,
                None,
                "Geçitlerden akan yıldızlararası göç filoları evrenin nüfusunu ve ticaretini büyüttü.",
            );
            if discovered {
                self.push_event(
                    Some(u_id),
                    None,
                    CosmicEventKind::InterstellarMigration,
                    EventSeverity::Positive,
                    format!("{u_name}: Yıldızlararası Göç"),
                    format!(
                        "{u_name} evrenine ulaşan göçmen filolar nüfusu (+85M) ve ruh akışını güçlendirdi."
                    ),
                );
            }
        } else if roll < 38 {
            // 3. Singularity Experiment (Tekillik Deneyi)
            self.universes[u_idx].essence_richness =
                (self.universes[u_idx].essence_richness + 0.28).min(3.0);
            self.universes[u_idx].stability = (self.universes[u_idx].stability - 5.0).max(10.0);
            for civ in &mut self.universes[u_idx].civilizations {
                civ.tech_level = (civ.tech_level + 12.0).min(100.0);
            }
            self.universes[u_idx].record_history(
                self.tick,
                HistoryCategory::CosmicAnomaly,
                None,
                "Ölümlü bilginlerin gerçekleştirdiği kuantum tekillik deneyi gerçeklik dokusunda öz kristalleri oluşturdu.",
            );
            if discovered {
                self.push_event(
                    Some(u_id),
                    None,
                    CosmicEventKind::SingularityExperiment,
                    EventSeverity::Info,
                    format!("{u_name}: Tekillik Deneyi"),
                    format!(
                        "{u_name} bilginleri yapay bir tekillik yarattı (+0.28x Öz Zenginliği, +12 Teknoloji)."
                    ),
                );
                if self.active_dilemma.is_none() {
                    self.active_dilemma = Some(CosmicDilemma {
                        id: self.next_event_id,
                        universe_id: u_id,
                        title: format!("{u_name}: Kuantum Tekillik Çekirdeği"),
                        description: format!(
                            "{u_name} laboratuvarlarında dönen tekillik çekirdeği hem tehlikeli hem de saf öz dolu."
                        ),
                        choice_a_label: "Deneyi Kutsayıp İstikrara Kavuştur (+65R +30N +5Ö)".to_string(),
                        choice_b_label: "Tekilliği Soğur (+105R +35 Kozmik Öz)".to_string(),
                    });
                }
            }
        } else if roll < 50 {
            // 4. Cosmic Soul Storm (Kozmik Ruh Fırtınası)
            self.universes[u_idx].soul_reservoir += 110;
            self.universes[u_idx].soul_potential =
                (self.universes[u_idx].soul_potential + 0.15).min(3.0);
            if let Some((dom_id, _)) = self.universes[u_idx].dominant_deity() {
                let d_idx = dom_id as usize;
                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    dom_id,
                    ResourceSource::AnomalyDiscovery,
                    Resources::new(35, 0, 0),
                    Some(u_id),
                    format!("{u_name} kozmik ruh fırtınası"),
                );
            }
            self.universes[u_idx].record_history(
                self.tick,
                HistoryCategory::CosmicAnomaly,
                None,
                "Astral rüzgârların taşıdığı kozmik ruh fırtınası evrenin ruh havuzunu doldurdu.",
            );
            if discovered {
                self.push_event(
                    Some(u_id),
                    None,
                    CosmicEventKind::SoulStorm,
                    EventSeverity::Positive,
                    format!("{u_name}: Kozmik Ruh Fırtınası"),
                    format!(
                        "{u_name} üzerinden geçen astral fırtına +110 Ruh Havuzu ve +0.15x Ruh Potansiyeli bıraktı!"
                    ),
                );
            }
        } else if roll < 62 {
            // 5. Ancient Relic Discovered (Kadim Tanrı Kalıntısı)
            if let Some((dom_id, _)) = self.universes[u_idx].dominant_deity() {
                let d_idx = dom_id as usize;
                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    dom_id,
                    ResourceSource::AnomalyDiscovery,
                    Resources::new(25, 18, 18),
                    Some(u_id),
                    format!("{u_name} kadim kalıntı keşfi"),
                );
            }
            self.universes[u_idx].essence_richness =
                (self.universes[u_idx].essence_richness + 0.20).min(3.0);
            self.universes[u_idx].record_history(
                self.tick,
                HistoryCategory::AncientOrigin,
                None,
                "Evrenin derinliklerinde unutulmuş bir ilk çağ ilahına ait mühür ve öz kalıntısı bulundu.",
            );
            if discovered {
                self.push_event(
                    Some(u_id),
                    None,
                    CosmicEventKind::AncientRelicDiscovered,
                    EventSeverity::Positive,
                    format!("{u_name}: Kadim Tanrı Kalıntısı"),
                    format!(
                        "{u_name} evreninde bulunan kadim mühür baskın tanrıya +25 Ruh, +18 Nüfuz ve +18 Öz kazandırdı!"
                    ),
                );
                if self.active_dilemma.is_none() {
                    self.active_dilemma = Some(CosmicDilemma {
                        id: self.next_event_id,
                        universe_id: u_id,
                        title: format!("{u_name}: Kadim İlahın Mirası"),
                        description: format!(
                            "{u_name} yüzeyinde parlayan kadim anıt ölümlüleri büyülemeye devam ediyor."
                        ),
                        choice_a_label: "Anıtı Kutsal Tapınak Yap (+65R +30N +16 İstikrar)".to_string(),
                        choice_b_label: "Kalıntıyı Eritip Öz Çıkar (+105R +35Ö)".to_string(),
                    });
                }
            }
        } else if roll < 76 {
            // 6. Cosmic Reality Anomaly (Boyutsal Anomali)
            self.universes[u_idx].essence_richness =
                (self.universes[u_idx].essence_richness + 0.35).min(3.0);
            self.universes[u_idx].soul_reservoir += 60;
            if let Some((dom_id, _)) = self.universes[u_idx].dominant_deity() {
                let d_idx = dom_id as usize;
                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    dom_id,
                    ResourceSource::AnomalyDiscovery,
                    Resources::new(25, 0, 15),
                    Some(u_id),
                    format!("{u_name} kozmik anomali keşfi"),
                );
            }
            self.universes[u_idx].record_history(
                self.tick,
                HistoryCategory::CosmicAnomaly,
                None,
                "Boyutlar arası bir anomali evrenin kozmik öz yoğunluğunu artırdı.",
            );
            if discovered {
                self.push_event(
                    Some(u_id),
                    None,
                    CosmicEventKind::RealityAnomaly,
                    EventSeverity::Positive,
                    format!("{u_name}: Kozmik Anomali"),
                    format!(
                        "{u_name} evreninde parlayan bir anomali Kozmik Öz zenginliğini artırdı."
                    ),
                );
                if self.active_dilemma.is_none() {
                    self.active_dilemma = Some(CosmicDilemma {
                        id: self.next_event_id,
                        universe_id: u_id,
                        title: format!("{u_name}: Boyutsal Yarığın Çağrısı"),
                        description: format!(
                            "{u_name} evreninde açılan kozmik yarık ölümlüleri korkutuyor fakat saf öz saçıyor."
                        ),
                        choice_a_label: "Kutsama ile Yatıştır (+65R +30N +16 İstikrar)".to_string(),
                        choice_b_label: "Yarığı Sömür (+105R +35 Kozmik Öz)".to_string(),
                    });
                }
            }
        } else if roll < 90 && !self.universes[u_idx].civilizations.is_empty() {
            // 7. Inter-civilization war or conflict -> spike in mortal deaths & soul reservoir
            let war_souls = self.rng.range_u32(45, 130) as i64;
            self.universes[u_idx].soul_reservoir += war_souls;
            self.universes[u_idx].stability = (self.universes[u_idx].stability - 6.0).max(10.0);
            for civ in &mut self.universes[u_idx].civilizations {
                civ.population = civ.population.saturating_sub(12);
            }
            self.universes[u_idx].record_history(
                self.tick,
                HistoryCategory::CivilizationRiseFall,
                None,
                format!("Büyük bir yıkım savaşı yaşandı; {war_souls} ruh kozmik havuza karıştı."),
            );
            if discovered {
                self.push_event(
                    Some(u_id),
                    None,
                    CosmicEventKind::CivilizationWar,
                    EventSeverity::Info,
                    format!("{u_name}: Uygarlıklar Savaşı"),
                    format!("{u_name} evreninde patlak veren savaş {war_souls} yeni ruhu serbest bıraktı."),
                );
            }
        } else {
            // 8. Religious schism
            if let Some((dom_id, _)) = self.universes[u_idx].dominant_deity() {
                self.universes[u_idx].add_influence(dom_id, -10.0);
                self.universes[u_idx].record_history(
                    self.tick,
                    HistoryCategory::ReligiousConflict,
                    Some(dom_id),
                    "Mezhep ayrılığı baskın inancın gücünü sarsarak yeni kültler doğurdu.",
                );
                if discovered {
                    self.push_event(
                        Some(u_id),
                        Some(dom_id),
                        CosmicEventKind::ReligiousSchism,
                        EventSeverity::Warning,
                        format!("{u_name}: Mezhep Ayrılığı"),
                        format!("{u_name} evreninde sapkın kültler baskın nüfuzu zayıflattı."),
                    );
                }
            }
        }
    }
}
