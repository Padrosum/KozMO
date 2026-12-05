//! One-off cosmic burst effects applied when a divine power is unlocked.

use super::*;

impl SimulationState {
    /// Triggers an immediate cosmic burst effect when `deity_id` unlocks `power`, making every
    /// single power tree node tangibly impact the universe pool and economy right away.
    pub(super) fn apply_power_unlock_burst(&mut self, deity_id: u32, power: PowerId) -> String {
        let d_idx = deity_id as usize;
        let deity_name = self.deities[d_idx].name.clone();

        match power {
            PowerId::GenesisSpark => {
                let mut affected = 0usize;
                for u in &mut self.universes {
                    if !u.is_destroyed && u.is_dominated_by(deity_id) {
                        affected += 1;
                        u.stability = (u.stability + 12.0).min(100.0);
                        u.soul_potential = (u.soul_potential + 0.15).min(3.0);
                        for civ in &mut u.civilizations {
                            civ.population = (civ.population + 45).min(50_000);
                            civ.stability = (civ.stability + 10.0).min(100.0);
                        }
                        if u.civilizations.is_empty() {
                            let cid = self.next_civ_id;
                            self.next_civ_id += 1;
                            u.civilizations.push(Civilization {
                                id: cid,
                                name: format!("{deity_name} Kıvılcımı #{cid}"),
                                universe_id: u.id,
                                doctrine: CivilizationDoctrine::from_seed(u.id, cid),
                                population: 120,
                                tech_level: 18.0,
                                faith_fervor: 80.0,
                                stability: 82.0,
                                militarism: 15.0,
                                deity_awareness: 5.0,
                                patron_deity: Some(deity_id),
                                religion_name: format!("{deity_name} Düzeni"),
                                in_rebellion: false,
                                divine_shield_active: false,
                            });
                        }
                    }
                }
                format!(
                    "[Anında Etki: {affected} baskın evrende +12 İstikrar, +0.15x Ruh Potansiyeli ve +45M Nüfus patlaması!]"
                )
            }
            PowerId::RealityAnchor => {
                let mut affected = 0usize;
                for u in &mut self.universes {
                    if !u.is_destroyed && u.is_dominated_by(deity_id) {
                        affected += 1;
                        if u.universe_type == UniverseType::Collapsing {
                            u.universe_type = UniverseType::Faith;
                        }
                        u.stability = (u.stability + 18.0).min(100.0);
                        u.danger_level = (u.danger_level - 15.0).max(5.0);
                        u.essence_richness = (u.essence_richness + 0.20).min(3.0);
                    }
                }
                format!(
                    "[Anında Etki: {affected} baskın evrende +18 İstikrar, +0.20x Öz Zenginliği ve her tur pasif onarım!]"
                )
            }
            PowerId::CosmicForge => {
                let mut newly_shaped = 0usize;
                for u in &mut self.universes {
                    if !u.is_destroyed && u.is_dominated_by(deity_id) {
                        u.soul_potential = (u.soul_potential + 0.20).min(3.0);
                        u.essence_richness = (u.essence_richness + 0.20).min(3.0);
                        if u.shaped_by_deity != Some(deity_id) && newly_shaped < 2 {
                            u.shaped_by_deity = Some(deity_id);
                            newly_shaped += 1;
                        }
                    }
                }
                self.deities[d_idx].shaped_universes_count += newly_shaped as u32;
                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::UniversePassive,
                    Resources::new(0, 0, 40),
                    None,
                    "Kozmik Ocak uyanış özü",
                );
                "[Anında Etki: +40 Kozmik Öz kazanıldı ve şekillendirilmiş evrenlerde her tur +4R +3N +2Ö ek gelir başladı!]"
                    .to_string()
            }
            PowerId::VoiceOfProphecy => {
                let mut affected = 0usize;
                for u in &mut self.universes {
                    if !u.is_destroyed
                        && ((deity_id == PLAYER_DEITY_ID && u.discovered_by_player)
                            || u.influence_of(deity_id) > 0.0)
                    {
                        u.add_influence(deity_id, 14.0);
                        affected += 1;
                    }
                }
                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::FaithDevotion,
                    Resources::new(0, 35, 0),
                    None,
                    "Kehanet Sesi yankısı",
                );
                format!(
                    "[Anında Etki: {affected} evrende +14 İlahi Nüfuz yayıldı ve +35 Nüfuz kazanıldı!]"
                )
            }
            PowerId::GoldenMiracle => {
                let mut affected = 0usize;
                for u in &mut self.universes {
                    if !u.is_destroyed && u.is_dominated_by(deity_id) {
                        affected += 1;
                        u.stability = (u.stability + 15.0).min(100.0);
                        for civ in &mut u.civilizations {
                            civ.in_rebellion = false;
                            civ.divine_shield_active = false;
                            civ.faith_fervor = (civ.faith_fervor + 18.0).min(100.0);
                            civ.stability = (civ.stability + 15.0).min(100.0);
                        }
                    }
                }
                format!(
                    "[Anında Etki: {affected} baskın evrende tüm isyanlar ve bilimsel kalkanlar kaldırıldı (+18 İnanç)!]"
                )
            }
            PowerId::AbsoluteDogma => {
                let mut affected = 0usize;
                for u in &mut self.universes {
                    if !u.is_destroyed && u.is_dominated_by(deity_id) {
                        affected += 1;
                        u.add_influence(deity_id, 18.0);
                        let rivals: Vec<u32> = u
                            .deity_influence
                            .keys()
                            .copied()
                            .filter(|&id| id != deity_id)
                            .collect();
                        for r_id in rivals {
                            u.add_influence(r_id, -12.0);
                        }
                    }
                }
                format!(
                    "[Anında Etki: {affected} evrende +18 Nüfuz kazanıldı, rakip etkileri -12 kırıldı ve ★ Tam Aidiyet ibadet geliri +%45 arttı!]"
                )
            }
            PowerId::SoulSiphon => {
                let mut drained = 0i64;
                for u in &mut self.universes {
                    if !u.is_destroyed && u.is_dominated_by(deity_id) {
                        let take = u.soul_reservoir.clamp(15, 35);
                        u.soul_reservoir = (u.soul_reservoir - take).max(0);
                        drained += take;
                    }
                }
                let grant = drained.max(90);
                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::DivineHarvest,
                    Resources::new(grant, 0, 0),
                    None,
                    "Ruh Sifonu uyanış çekimi",
                );
                format!(
                    "[Anında Etki: Evren havuzlarından +{grant} Ruh çekildi ve tüm ruh gelirleri +%40 arttı!]"
                )
            }
            PowerId::EssenceCondenser => {
                for u in &mut self.universes {
                    if !u.is_destroyed && u.is_dominated_by(deity_id) {
                        u.essence_richness = (u.essence_richness + 0.25).min(3.0);
                    }
                }
                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::UniversePassive,
                    Resources::new(0, 0, 35),
                    None,
                    "Öz Yoğunlaştırıcı kristalleşmesi",
                );
                "[Anında Etki: +35 Kozmik Öz kazanıldı, baskın evrenlerde +0.25x Öz Zenginliği ve her tur pasif öz üretimi başladı!]".to_string()
            }
            PowerId::ReapersToll => {
                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::DivineHarvest,
                    Resources::new(110, 0, 20),
                    None,
                    "Ölüm Çanı kozmik hasadı",
                );
                "[Anında Etki: +110 Ruh ve +20 Kozmik Öz toplandı; artık her Ruh Hasadı +12 Kozmik Öz kazandırır!]".to_string()
            }
            PowerId::AstralSight => {
                let mut revealed = 0usize;
                if deity_id == PLAYER_DEITY_ID {
                    let candidates: Vec<u32> = self
                        .universes
                        .iter()
                        .filter(|u| u.discovered_by_player)
                        .flat_map(|u| u.gateways.iter().map(|g| g.target_universe_id))
                        .collect();
                    for cid in candidates {
                        if let Some(cu) = self.universes.get_mut(cid as usize) {
                            if !cu.discovered_by_player && revealed < 5 {
                                cu.discovered_by_player = true;
                                revealed += 1;
                            }
                        }
                    }
                }
                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::UniversePassive,
                    Resources::new(0, 30, 0),
                    None,
                    "Astral Görüş ufku",
                );
                format!(
                    "[Anında Etki: {revealed} yeni komşu evren keşfedildi, +30 Nüfuz kazanıldı ve her 4 turda otomatik keşif başladı!]"
                )
            }
            PowerId::GatewayMastery => {
                let dom_ids: Vec<u32> = self
                    .universes
                    .iter()
                    .filter(|u| !u.is_destroyed && u.is_dominated_by(deity_id))
                    .map(|u| u.id)
                    .collect();
                let mut opened = 0usize;
                for uid in dom_ids {
                    let targets: Vec<u32> = self.universes[uid as usize]
                        .gateways
                        .iter()
                        .filter(|g| matches!(g.state, GatewayState::Closed))
                        .map(|g| g.target_universe_id)
                        .collect();
                    for tid in targets {
                        for g in &mut self.universes[uid as usize].gateways {
                            if g.target_universe_id == tid {
                                g.state = GatewayState::Open;
                            }
                        }
                        for g in &mut self.universes[tid as usize].gateways {
                            if g.target_universe_id == uid {
                                g.state = GatewayState::Open;
                            }
                        }
                        if deity_id == PLAYER_DEITY_ID {
                            self.universes[tid as usize].discovered_by_player = true;
                        }
                        opened += 1;
                    }
                }
                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::UniversePassive,
                    Resources::new(0, 25, 15),
                    None,
                    "Geçit Ustalığı rezonansı",
                );
                format!(
                    "[Anında Etki: {opened} kapalı geçit açıldı, +25 Nüfuz & +15 Öz kazanıldı ve her açık geçit +1 Nüfuz/tur üretmeye başladı!]"
                )
            }
            PowerId::DimensionalWard => {
                let mut warded = 0usize;
                for u in &mut self.universes {
                    if !u.is_destroyed && u.is_dominated_by(deity_id) {
                        u.stability = (u.stability + 15.0).min(100.0);
                        u.danger_level = (u.danger_level - 15.0).max(5.0);
                        warded += 1;
                    }
                }
                format!(
                    "[Anında Etki: {warded} baskın evren boyutsal kalkanla korundu (+15 İstikrar) ve istikrarsızlık/isyan kayıpları %75 azaltıldı!]"
                )
            }
            PowerId::DivineSmite => {
                let mut smitten = 0usize;
                for u in &mut self.universes {
                    if !u.is_destroyed && u.is_dominated_by(deity_id) {
                        let rivals: Vec<u32> = u
                            .deity_influence
                            .keys()
                            .copied()
                            .filter(|&id| id != deity_id)
                            .collect();
                        for r_id in rivals {
                            u.add_influence(r_id, -20.0);
                            smitten += 1;
                        }
                    }
                }
                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::DivineHarvest,
                    Resources::new(70, 0, 0),
                    None,
                    "İlahi Gazap ganimeti",
                );
                format!(
                    "[Anında Etki: Baskın evrenlerdeki {smitten} rakip izi temizlendi (-20 Nüfuz) ve +70 Ruh kazanıldı!]"
                )
            }
            PowerId::ShadowSchism => {
                let mut schisms = 0usize;
                for u in &mut self.universes {
                    if !u.is_destroyed && !u.is_dominated_by(deity_id) && schisms < 3 {
                        if let Some((dom_id, _)) = u.dominant_deity() {
                            u.add_influence(dom_id, -16.0);
                            u.add_influence(deity_id, 12.0);
                            for civ in &mut u.civilizations {
                                civ.in_rebellion = true;
                            }
                            schisms += 1;
                        }
                    }
                }
                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::UniversePassive,
                    Resources::new(0, 35, 0),
                    None,
                    "Gölge Ayrılığı entrikası",
                );
                format!(
                    "[Anında Etki: {schisms} rakip evrende mezhep isyanı patlak verdi ve +35 Nüfuz kazanıldı!]"
                )
            }
            PowerId::EternalSeal => {
                for other_idx in 0..self.deities.len() {
                    if other_idx != d_idx && !self.deities[other_idx].is_sealed {
                        self.deities[other_idx].ascension_progress =
                            (self.deities[other_idx].ascension_progress - 10.0).max(0.0);
                    }
                }
                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::UniversePassive,
                    Resources::new(80, 0, 25),
                    None,
                    "Ebedî Mühür otoritesi",
                );
                "[Anında Etki: Tüm rakiplerin Aşkınlık Ritüeli -%10 geriletildi, +80 Ruh & +25 Öz kazanıldı ve mühürlenen tanrı başına her tur haraç geliri başladı!]".to_string()
            }
        }
    }
}
