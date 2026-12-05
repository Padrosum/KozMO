//! Phase 4: rival deity AI decisions.

use super::*;

impl SimulationState {
    pub(super) fn phase_4_run_rival_ai_decisions(&mut self) {
        // Each rival deity acts according to its archetype every 2 ticks
        let deity_count = self.deities.len();
        let (_, full_counts) = self.all_deity_universe_counts();
        let (p_dom_ratio, p_trans_ratio, p_cre_ratio) =
            self.victory_progress_ratios(PLAYER_DEITY_ID);
        let player_nearing_victory =
            p_dom_ratio >= 0.65 || p_trans_ratio >= 0.65 || p_cre_ratio >= 0.65;

        for d_idx in 1..deity_count {
            if self.deities[d_idx].is_sealed {
                continue;
            }
            let deity_id = self.deities[d_idx].id;
            if !(self.tick + deity_id as u64).is_multiple_of(2) {
                continue;
            }

            // 1. Try unlocking an affordable power aligned with archetype
            let preferred_tree = match self.deities[d_idx].archetype {
                DeityArchetype::Conqueror | DeityArchetype::Voidbringer => {
                    crate::deity::PowerTree::DeityWarfare
                }
                DeityArchetype::Harvester => crate::deity::PowerTree::SoulHarvest,
                DeityArchetype::Preserver | DeityArchetype::Architect => {
                    crate::deity::PowerTree::Creation
                }
                DeityArchetype::Zealot => crate::deity::PowerTree::FaithDominion,
                DeityArchetype::Technocrat | DeityArchetype::Schemer => {
                    crate::deity::PowerTree::CosmicTraversal
                }
                DeityArchetype::AscendantPlayer => crate::deity::PowerTree::FaithDominion,
            };

            let candidate_power = PowerId::ALL
                .into_iter()
                .find(|p| p.tree() == preferred_tree && self.deities[d_idx].can_unlock_power(*p))
                .or_else(|| {
                    PowerId::ALL
                        .into_iter()
                        .find(|p| self.deities[d_idx].can_unlock_power(*p))
                });
            if let Some(power) = candidate_power {
                let _ = self.execute_action(deity_id, DivineAction::UnlockPower { power });
                continue;
            }

            // 2. If rich enough and prerequisites met, advance Ascension Ritual
            let ai_full_allegiance = full_counts.get(d_idx).copied().unwrap_or(0);
            if self.deities[d_idx].unlocked_powers.len() >= TRANSCENDENCE_MIN_POWERS_TO_START
                && ai_full_allegiance >= TRANSCENDENCE_MIN_FULL_ALLEGIANCE_TO_START
                && self.deities[d_idx]
                    .resources
                    .can_afford(&Resources::new(720, 260, 190))
            {
                let _ = self.execute_action(deity_id, DivineAction::AdvanceAscensionRitual);
                continue;
            }

            // 3. Endgame Escalation: if Player is nearing victory, hostile rivals target player universes!
            let u_len = self.universes.len();
            if u_len == 0 {
                continue;
            }
            let target_u = if player_nearing_victory && self.rng.chance(0.55) {
                self.universes
                    .iter()
                    .find(|u| !u.is_destroyed && u.is_dominated_by(PLAYER_DEITY_ID))
                    .map(|u| u.id)
                    .unwrap_or_else(|| self.rng.range_usize(0, u_len) as u32)
            } else {
                self.rng.range_usize(0, u_len) as u32
            };
            if self.universes[target_u as usize].is_destroyed {
                continue;
            }

            let archetype = self.deities[d_idx].archetype;
            let action = match archetype {
                DeityArchetype::Conqueror => {
                    if let Some((dom_id, _)) = self.universes[target_u as usize].dominant_deity() {
                        if dom_id != deity_id
                            && !matches!(
                                self.deities[d_idx].stance_toward(dom_id),
                                DiplomaticStance::Pact { .. }
                            )
                        {
                            DivineAction::SmiteRivalInfluence {
                                universe_id: target_u,
                                target_deity_id: dom_id,
                            }
                        } else {
                            DivineAction::SpreadProphecy {
                                universe_id: target_u,
                            }
                        }
                    } else {
                        DivineAction::SpreadProphecy {
                            universe_id: target_u,
                        }
                    }
                }
                DeityArchetype::Harvester | DeityArchetype::Voidbringer => {
                    if self.rng.chance(0.5) {
                        DivineAction::HarvestSouls {
                            universe_id: target_u,
                        }
                    } else {
                        DivineAction::ExtractCosmicEssence {
                            universe_id: target_u,
                        }
                    }
                }
                DeityArchetype::Preserver => DivineAction::BestowMiracle {
                    universe_id: target_u,
                },
                DeityArchetype::Architect => {
                    if self.universes[target_u as usize].stability < 50.0 {
                        DivineAction::StabilizeReality {
                            universe_id: target_u,
                        }
                    } else {
                        DivineAction::SeedLifeAndOrder {
                            universe_id: target_u,
                        }
                    }
                }
                DeityArchetype::Zealot => DivineAction::SpreadProphecy {
                    universe_id: target_u,
                },
                DeityArchetype::Technocrat => {
                    if let Some(gw) = self.universes[target_u as usize].gateways.first() {
                        DivineAction::OpenGateway {
                            from_universe_id: target_u,
                            to_universe_id: gw.target_universe_id,
                        }
                    } else {
                        DivineAction::SpreadProphecy {
                            universe_id: target_u,
                        }
                    }
                }
                DeityArchetype::Schemer => DivineAction::InciteRebellion {
                    universe_id: target_u,
                },
                DeityArchetype::AscendantPlayer => DivineAction::SpreadProphecy {
                    universe_id: target_u,
                },
            };

            let action = if let Some(req_u) = action.requires_dominion_in() {
                if self.universes[req_u as usize].is_dominated_by(deity_id) {
                    action
                } else {
                    DivineAction::SpreadProphecy {
                        universe_id: target_u,
                    }
                }
            } else {
                action
            };

            let _ = self.execute_action(deity_id, action);
        }
    }
}
