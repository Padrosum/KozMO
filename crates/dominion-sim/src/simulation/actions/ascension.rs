//! Power unlocks, ascension ritual, cosmic focus and dilemma resolution.

use super::*;

impl SimulationState {
    pub(super) fn act_unlock_power(
        &mut self,
        actor: &ActionActor,
        power: PowerId,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            d_idx,
            cost,
            ..
        } = *actor;
        if !self.deities[d_idx].can_unlock_power(power) {
            return Err(
                "Bu ilahi güç zaten açık, ön koşulu eksik veya kaynak yetersiz.".to_string(),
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

    pub(super) fn act_advance_ascension_ritual(
        &mut self,
        actor: &ActionActor,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            d_idx,
            cost,
            ref deity_name,
            ..
        } = *actor;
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

        let wait = self.deities[d_idx].ascension_cooldown_remaining(self.tick);
        if wait > 0 {
            return Err(format!(
                "Ritüelin bir sonraki aşaması için kozmosun yeniden hizalanması gerekiyor: {wait} tur bekle."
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
        self.deities[d_idx].ascension_ready_tick = self.tick + TRANSCENDENCE_STEP_COOLDOWN;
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

    pub(super) fn act_consecrate_souls(&mut self, actor: &ActionActor) -> Result<String, String> {
        let ActionActor {
            deity_id,
            d_idx,
            cost,
            ref deity_name,
            ..
        } = *actor;
        let wait = self.deities[d_idx].consecrate_cooldown_remaining(self.tick);
        if wait > 0 {
            return Err(format!("Ruh sunusu henüz hazır değil: {wait} tur bekle."));
        }

        let (_, influence_gain) = self.consecrate_souls_terms(deity_id);
        self.spend_for_action(
            deity_id,
            ResourceExpenditure::DivineAction,
            cost,
            None,
            "Ruh sunusu",
        );
        self.ledger.record_source_ext(
            self.tick,
            &mut self.deities[d_idx].resources,
            deity_id,
            ResourceSource::SoulConsecration,
            Resources::new(0, influence_gain, 0),
            None,
            deity_id == PLAYER_DEITY_ID,
            "Ruh sunusu nüfuzu",
        );
        self.deities[d_idx].consecrate_ready_tick = self.tick + CONSECRATE_SOULS_COOLDOWN;
        self.deities[d_idx].consecrate_count =
            self.deities[d_idx].consecrate_count.saturating_add(1);

        let msg = format!(
            "{deity_name} ruh sunusu gerçekleştirdi: {} Ruh -> +{influence_gain} Nüfuz (bekleme: {CONSECRATE_SOULS_COOLDOWN} tur).",
            cost.souls
        );
        if deity_id == PLAYER_DEITY_ID {
            self.push_event(
                None,
                Some(deity_id),
                CosmicEventKind::DivineIntervention,
                EventSeverity::Positive,
                "Ruh Sunusu",
                &msg,
            );
        }
        Ok(msg)
    }

    pub(super) fn act_focus_universe(
        &mut self,
        actor: &ActionActor,
        universe_id: Option<u32>,
    ) -> Result<String, String> {
        let ActionActor { deity_id, .. } = *actor;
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

    pub(super) fn act_resolve_dilemma(
        &mut self,
        actor: &ActionActor,
        choose_first: bool,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id, d_idx, ..
        } = *actor;
        let Some(dilemma) = self.active_dilemma.take() else {
            return Err("Şu anda yanıt bekleyen aktif bir kozmik ikilem yok.".to_string());
        };
        let u_idx = (dilemma.universe_id as usize).min(self.universes.len().saturating_sub(1));
        let u_name = self.universes[u_idx].name.clone();

        let summary = if choose_first {
            self.universes[u_idx].stability = (self.universes[u_idx].stability + 16.0).min(100.0);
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
            self.universes[u_idx].stability = (self.universes[u_idx].stability - 5.0).max(10.0);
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
}
