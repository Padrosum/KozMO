//! Hostile actions against rival deities and their followers.

use super::*;

impl SimulationState {
    pub(super) fn act_smite_rival_influence(
        &mut self,
        actor: &ActionActor,
        universe_id: u32,
        target_deity_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            d_idx,
            cost,
            ref deity_name,
            has_smite_power,
            ..
        } = *actor;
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

    pub(super) fn act_incite_rebellion(
        &mut self,
        actor: &ActionActor,
        universe_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            cost,
            ref deity_name,
            has_schism_power,
            ..
        } = *actor;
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
            format!("{deity_name} fısıltılarıyla evrende mezhep ayrılığı ve isyan başlattı."),
        );
        Ok(format!(
            "{u_name} evrenindeki rakip uygarlıklarda isyan çıktı! ({rival_loss:.0} Rakip, +{own_gain:.0} Nüfuz)"
        ))
    }

    pub(super) fn act_declare_holy_war(
        &mut self,
        actor: &ActionActor,
        target_deity_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            d_idx,
            cost,
            ..
        } = *actor;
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

    pub(super) fn act_seal_weakened_deity(
        &mut self,
        actor: &ActionActor,
        target_deity_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            d_idx,
            cost,
            has_seal_power,
            ..
        } = *actor;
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

        let msg = format!("{target_name} ebedî boşluğa mühürlendi ve tüm kozmik gücü soğuruldu!");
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

    pub(super) fn act_disrupt_rival_ascension(
        &mut self,
        actor: &ActionActor,
        target_deity_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            cost,
            has_seal_power,
            ..
        } = *actor;
        if target_deity_id == deity_id || target_deity_id as usize >= self.deities.len() {
            return Err("Geçersiz hedef tanrı.".to_string());
        }
        let target_idx = target_deity_id as usize;
        if self.deities[target_idx].is_sealed {
            return Err("Bu tanrı zaten mühürlenmiş.".to_string());
        }
        if self.deities[target_idx].ascension_progress <= 0.0 {
            return Err("Hedef tanrının aktif bir Aşkınlık Ritüeli ilerlemesi yok.".to_string());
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

        let msg =
            format!("{target_name} Aşkınlık Ritüeli sabote edildi (%{before:.0} -> %{after:.0})!");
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
}
