//! Divine action dispatch (player and AI) plus target validation and cost payment.

use super::*;

mod ascension;
mod conflict;
mod diplomacy;
mod gateways;
mod signature;
mod universe;

/// Actor data computed once per action and shared by every action handler.
pub(super) struct ActionActor {
    pub(super) deity_id: u32,
    pub(super) d_idx: usize,
    pub(super) cost: Resources,
    pub(super) deity_name: String,
    pub(super) has_prophecy_power: bool,
    pub(super) has_miracle_power: bool,
    pub(super) has_siphon_power: bool,
    pub(super) has_condenser_power: bool,
    pub(super) has_reaper_power: bool,
    pub(super) has_genesis_power: bool,
    pub(super) has_forge_power: bool,
    pub(super) has_smite_power: bool,
    pub(super) has_schism_power: bool,
    pub(super) has_seal_power: bool,
    pub(super) has_astral_power: bool,
    pub(super) has_gateway_power: bool,
}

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

        let cost = self.action_cost(deity_id, &action);
        if !self.deities[d_idx].resources.can_afford(&cost) {
            return Err(format!(
                "Yetersiz kaynak! Gereken: {} Ruh, {} Nüfuz, {} Öz",
                cost.souls, cost.influence, cost.cosmic_essence
            ));
        }

        let actor = ActionActor {
            deity_id,
            d_idx,
            cost,
            deity_name: self.deities[d_idx].name.clone(),
            has_prophecy_power: self.deities[d_idx].has_power(PowerId::VoiceOfProphecy),
            has_miracle_power: self.deities[d_idx].has_power(PowerId::GoldenMiracle),
            has_siphon_power: self.deities[d_idx].has_power(PowerId::SoulSiphon),
            has_condenser_power: self.deities[d_idx].has_power(PowerId::EssenceCondenser),
            has_reaper_power: self.deities[d_idx].has_power(PowerId::ReapersToll),
            has_genesis_power: self.deities[d_idx].has_power(PowerId::GenesisSpark),
            has_forge_power: self.deities[d_idx].has_power(PowerId::CosmicForge),
            has_smite_power: self.deities[d_idx].has_power(PowerId::DivineSmite),
            has_schism_power: self.deities[d_idx].has_power(PowerId::ShadowSchism),
            has_seal_power: self.deities[d_idx].has_power(PowerId::EternalSeal),
            has_astral_power: self.deities[d_idx].has_power(PowerId::AstralSight),
            has_gateway_power: self.deities[d_idx].has_power(PowerId::GatewayMastery),
        };
        let action_for_tutorial = action.clone();

        let action_result = match action {
            DivineAction::SpreadProphecy { universe_id } => {
                self.act_spread_prophecy(&actor, universe_id)
            }
            DivineAction::HarvestSouls { universe_id } => {
                self.act_harvest_souls(&actor, universe_id)
            }
            DivineAction::BestowMiracle { universe_id } => {
                self.act_bestow_miracle(&actor, universe_id)
            }
            DivineAction::SeedLifeAndOrder { universe_id } => {
                self.act_seed_life_and_order(&actor, universe_id)
            }
            DivineAction::StabilizeReality { universe_id } => {
                self.act_stabilize_reality(&actor, universe_id)
            }
            DivineAction::ExtractCosmicEssence { universe_id } => {
                self.act_extract_cosmic_essence(&actor, universe_id)
            }
            DivineAction::SmiteRivalInfluence {
                universe_id,
                target_deity_id,
            } => self.act_smite_rival_influence(&actor, universe_id, target_deity_id),
            DivineAction::InciteRebellion { universe_id } => {
                self.act_incite_rebellion(&actor, universe_id)
            }
            DivineAction::OpenGateway {
                from_universe_id,
                to_universe_id,
            } => self.act_open_gateway(&actor, from_universe_id, to_universe_id),
            DivineAction::CloseGateway {
                from_universe_id,
                to_universe_id,
            } => self.act_close_gateway(&actor, from_universe_id, to_universe_id),
            DivineAction::ScoutRegion { universe_id } => self.act_scout_region(&actor, universe_id),
            DivineAction::UnlockPower { power } => self.act_unlock_power(&actor, power),
            DivineAction::OfferDiplomaticPact { target_deity_id } => {
                self.act_offer_diplomatic_pact(&actor, target_deity_id)
            }
            DivineAction::SendDivineGift { target_deity_id } => {
                self.act_send_divine_gift(&actor, target_deity_id)
            }
            DivineAction::DeclareHolyWar { target_deity_id } => {
                self.act_declare_holy_war(&actor, target_deity_id)
            }
            DivineAction::DemandTribute { target_deity_id } => {
                self.act_demand_tribute(&actor, target_deity_id)
            }
            DivineAction::SealWeakenedDeity { target_deity_id } => {
                self.act_seal_weakened_deity(&actor, target_deity_id)
            }
            DivineAction::DisruptRivalAscension { target_deity_id } => {
                self.act_disrupt_rival_ascension(&actor, target_deity_id)
            }
            DivineAction::AdvanceAscensionRitual => self.act_advance_ascension_ritual(&actor),
            DivineAction::FocusUniverse { universe_id } => {
                self.act_focus_universe(&actor, universe_id)
            }
            DivineAction::ResolveDilemma { choose_first } => {
                self.act_resolve_dilemma(&actor, choose_first)
            }
            DivineAction::EnlightenCivilizations { universe_id } => {
                self.act_enlighten_civilizations(&actor, universe_id)
            }
            DivineAction::ReshapeUniverseDomain { universe_id } => {
                self.act_reshape_universe_domain(&actor, universe_id)
            }
            DivineAction::ChannelAmbientEnergy { universe_id } => {
                self.act_channel_ambient_energy(&actor, universe_id)
            }
            DivineAction::ConsecrateSouls => self.act_consecrate_souls(&actor),
            DivineAction::InvokeSignatureMiracle {
                universe_id,
                target_deity_id,
            } => self.act_invoke_signature_miracle(&actor, universe_id, target_deity_id),
        };

        if let Ok(mut msg) = action_result {
            if deity_id == PLAYER_DEITY_ID {
                *self
                    .player_action_counts
                    .entry(action_for_tutorial.label_tr().to_string())
                    .or_insert(0) += 1;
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

    /// Returns `(souls_cost, influence_gain)` for `DivineAction::ConsecrateSouls`.
    /// Scales with domain size and prior uses so late-game soul surpluses stay
    /// meaningful without bypassing the expansion brake.
    pub fn consecrate_souls_terms(&self, deity_id: u32) -> (i64, i64) {
        let Some(deity) = self.deities.get(deity_id as usize) else {
            return (500, 45);
        };
        let held = self.dominated_universe_count(deity_id) as i64;
        let base_souls = 500 + 150 * held;
        let souls_cost =
            base_souls.max(deity.resources.souls * CONSECRATE_SOULS_STOCK_PERCENT / 100);
        let free = OVEREXTENSION_FREE_UNIVERSES as i64;
        let base_gain = 45 + 6 * held.min(free) + 3 * (held - free).max(0);
        let scale = (souls_cost as f64 / base_souls as f64).sqrt();
        let influence_gain = (base_gain as f64 * scale).round() as i64;
        (souls_cost, influence_gain)
    }

    /// What `deity_id` pays for `action` right now: the base price plus, for
    /// actions reaching into a universe the deity does not dominate, the
    /// expansion surcharge that grows with the size of its domain.
    pub fn action_cost(&self, deity_id: u32, action: &DivineAction) -> Resources {
        let Some(deity) = self.deities.get(deity_id as usize) else {
            return Resources::ZERO;
        };
        if matches!(action, DivineAction::ConsecrateSouls) {
            let (souls_cost, _) = self.consecrate_souls_terms(deity_id);
            return Resources::new(souls_cost, 0, 0);
        }
        let base = action.base_cost(deity);
        let reaching_out = action.expansion_target().is_some_and(|u_id| {
            self.universes
                .get(u_id as usize)
                .is_some_and(|u| !u.is_dominated_by(deity_id))
        });
        if !reaching_out {
            return base;
        }
        let pct = 100
            + EXPANSION_COST_PERCENT_PER_UNIVERSE * self.dominated_universe_count(deity_id) as i64;
        Resources::new(
            base.souls * pct / 100,
            base.influence * pct / 100,
            base.cosmic_essence * pct / 100,
        )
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
