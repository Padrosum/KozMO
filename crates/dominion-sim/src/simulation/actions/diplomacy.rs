//! Diplomatic pacts, gifts and tribute demands.

use super::*;

impl SimulationState {
    pub(super) fn act_offer_diplomatic_pact(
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

    pub(super) fn act_send_divine_gift(
        &mut self,
        actor: &ActionActor,
        target_deity_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id, d_idx, ..
        } = *actor;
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

    pub(super) fn act_demand_tribute(
        &mut self,
        actor: &ActionActor,
        target_deity_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            d_idx,
            cost,
            has_schism_power,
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
}
