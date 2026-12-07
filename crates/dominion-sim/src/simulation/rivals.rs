//! Phase 4: rival deity AI decisions.

use super::*;
use crate::signature::SignatureMiracle;

impl SimulationState {
    pub(super) fn phase_4_run_rival_ai_decisions(&mut self) {
        // Each rival deity acts according to its archetype every 2 ticks
        let deity_count = self.deities.len();
        let per_six = self.config.difficulty.rival_decisions_per_six_turns();
        let focus_chance = self.config.difficulty.rival_focus_chance();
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
            // Spread `per_six` decisions evenly over each six-turn window,
            // staggered by deity so rivals do not all move on the same turn.
            if ((self.tick + deity_id as u64) * per_six) % 6 >= per_six {
                continue;
            }

            // 0. Signature miracle whenever it is ready and a sensible target exists.
            self.try_rival_signature_miracle(d_idx);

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
                && self.deities[d_idx].ascension_cooldown_remaining(self.tick) == 0
                && self.deities[d_idx].resources.can_afford(&{
                    // Keep a buffer so a ritual step never leaves a rival defenceless.
                    let c = self.action_cost(deity_id, &DivineAction::AdvanceAscensionRitual);
                    Resources::new(
                        c.souls * 3 / 2,
                        c.influence * 3 / 2,
                        c.cosmic_essence * 3 / 2,
                    )
                })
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
            } else if self.rng.chance(focus_chance) {
                self.rival_focus_target(deity_id)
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

    /// A deliberate target: first an owned universe where a challenger is within
    /// 12 influence (defend), otherwise the non-owned universe where this deity
    /// already has the most influence (expand). Deterministic, no RNG draws.
    fn rival_focus_target(&self, deity_id: u32) -> Option<u32> {
        let live = || self.universes.iter().filter(|u| !u.is_destroyed);
        let challenger = |u: &Universe| {
            u.deity_influence
                .iter()
                .filter(|(&id, _)| id != deity_id)
                .map(|(_, &v)| v)
                .fold(0.0_f32, f32::max)
        };
        let defend = live()
            .filter(|u| u.is_dominated_by(deity_id))
            .map(|u| (u.id, u.influence_of(deity_id) - challenger(u)))
            .filter(|&(_, margin)| margin < 12.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id);
        defend.or_else(|| {
            live()
                .filter(|u| !u.is_dominated_by(deity_id) && u.influence_of(deity_id) > 0.0)
                .max_by(|a, b| {
                    a.influence_of(deity_id)
                        .total_cmp(&b.influence_of(deity_id))
                })
                .map(|u| u.id)
        })
    }

    /// Rival use of the deity's signature miracle with archetype-aware targeting.
    /// Fails silently (no resources spent) when unaffordable, on cooldown or targetless.
    fn try_rival_signature_miracle(&mut self, d_idx: usize) {
        let deity = &self.deities[d_idx];
        let deity_id = deity.id;
        let miracle = deity.signature();
        if deity.signature_cooldown_remaining(self.tick) > 0
            || !deity.resources.can_afford(&miracle.cost())
        {
            return;
        }
        let live = self.universes.iter().filter(|u| !u.is_destroyed);
        let pick = |best: Option<&Universe>| best.map(|u| u.id);
        let (universe_id, target_deity_id) = match miracle {
            // Contest universes where the caster has a foothold but is not dominant yet.
            SignatureMiracle::IronCrownCampaign | SignatureMiracle::EdictOfTheSun => (
                pick(
                    live.filter(|u| u.influence_of(deity_id) > 0.0 && !u.is_dominated_by(deity_id))
                        .max_by(|a, b| {
                            a.influence_of(deity_id)
                                .total_cmp(&b.influence_of(deity_id))
                        }),
                ),
                None,
            ),
            // Drain the richest reservoir within reach.
            SignatureMiracle::BlackScythe | SignatureMiracle::VoidRift => (
                pick(
                    live.filter(|u| u.influence_of(deity_id) > 0.0 && u.soul_reservoir >= 20)
                        .max_by_key(|u| u.soul_reservoir),
                ),
                None,
            ),
            // Shore up the shakiest owned universe.
            SignatureMiracle::VerdantSanctuary | SignatureMiracle::GoldenCompass => (
                pick(
                    live.filter(|u| u.is_dominated_by(deity_id))
                        .min_by(|a, b| a.stability.total_cmp(&b.stability)),
                ),
                None,
            ),
            SignatureMiracle::Clockwork => (None, None),
            // Whisper against whoever holds the most influence.
            SignatureMiracle::WebOfWhispers => (
                None,
                self.deities
                    .iter()
                    .filter(|d| d.id != deity_id && !d.is_sealed && d.resources.influence > 0)
                    .max_by_key(|d| d.resources.influence)
                    .map(|d| d.id),
            ),
            SignatureMiracle::EchoOfAwakening => (
                pick(live.into_iter().find(|u| u.is_dominated_by(deity_id))),
                None,
            ),
        };
        let needs_target = !matches!(miracle, SignatureMiracle::Clockwork);
        if needs_target && universe_id.is_none() && target_deity_id.is_none() {
            return;
        }
        let _ = self.execute_action(
            deity_id,
            DivineAction::InvokeSignatureMiracle {
                universe_id,
                target_deity_id,
            },
        );
    }
}
