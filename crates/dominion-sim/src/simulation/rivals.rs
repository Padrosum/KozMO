//! Phase 4: rival deity AI decisions.

use super::*;
use crate::signature::SignatureMiracle;

impl SimulationState {
    pub(super) fn phase_4_run_rival_ai_decisions(&mut self) {
        let deity_count = self.deities.len();
        let per_six = self.config.difficulty.rival_decisions_per_six_turns();
        let focus_chance = self.config.difficulty.rival_focus_chance();
        let (mut dom_counts, full_counts) = self.all_deity_universe_counts();
        let (p_dom_ratio, p_trans_ratio, p_cre_ratio) =
            self.victory_progress_ratios(PLAYER_DEITY_ID);
        let player_nearing_victory =
            p_dom_ratio >= 0.65 || p_trans_ratio >= 0.65 || p_cre_ratio >= 0.65;

        for d_idx in 1..deity_count {
            if self.deities[d_idx].is_sealed {
                continue;
            }
            let deity_id = self.deities[d_idx].id;
            let archetype = self.deities[d_idx].archetype;
            let dominion_focused = archetype.prefers_dominion();

            // Spread `per_six` decisions evenly over each six-turn window,
            // staggered by deity so rivals do not all move on the same turn.
            if ((self.tick + deity_id as u64) * per_six) % 6 >= per_six {
                continue;
            }

            // 0. Signature miracle whenever it is ready and a sensible target exists.
            self.try_rival_signature_miracle(d_idx);

            // 0b. Convert late-game soul surplus into influence when low on influence.
            self.try_rival_consecrate_souls(d_idx);

            // 0c. Strong or dominion-focused rivals absorb weakened rival deities
            // (never the player) once the midgame starts, so territorial hegemons
            // can emerge without wiping out transcendence contenders in the opening.
            let my_dom = dom_counts.get(d_idx).copied().unwrap_or(0);
            if self.tick >= 40
                && (dominion_focused && my_dom >= 8 || my_dom >= 12)
                && self.try_rival_seal_weakened(d_idx, &dom_counts)
            {
                let (next_dom, _) = self.all_deity_universe_counts();
                dom_counts = next_dom;
                continue;
            }

            // 1. Try unlocking an affordable power aligned with archetype.
            // Dominion-focused rivals stop chasing late expensive powers once their
            // core kit is online, keeping influence free for territorial conquest.
            let power_cap = if dominion_focused { 8 } else { 15 };
            if self.deities[d_idx].unlocked_powers.len() < power_cap {
                let preferred_tree = match archetype {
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
                    .find(|p| {
                        p.tree() == preferred_tree && self.deities[d_idx].can_unlock_power(*p)
                    })
                    .or_else(|| {
                        if dominion_focused {
                            PowerId::ALL.into_iter().find(|p| {
                                matches!(
                                    p.tree(),
                                    crate::deity::PowerTree::DeityWarfare
                                        | crate::deity::PowerTree::FaithDominion
                                        | crate::deity::PowerTree::CosmicTraversal
                                ) && self.deities[d_idx].can_unlock_power(*p)
                            })
                        } else {
                            PowerId::ALL
                                .into_iter()
                                .find(|p| self.deities[d_idx].can_unlock_power(*p))
                        }
                    });
                if let Some(power) = candidate_power {
                    let _ = self.execute_action(deity_id, DivineAction::UnlockPower { power });
                    continue;
                }
            }

            // 2. Rival-vs-rival ascension sabotage: on Balanced/Grandmaster the
            // Schemer occasionally disrupts an almost-complete rival ritual (>=80%).
            if archetype == DeityArchetype::Schemer
                && self.config.difficulty != DifficultyLevel::Story
                && self.try_rival_disrupt_ascension(d_idx)
            {
                continue;
            }

            // 2b. Transcendence-oriented archetypes advance the Ascension Ritual.
            if !dominion_focused {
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
            }

            // 3. Territorial actions: rising dominion archetypes on higher
            // difficulties can issue extra territorial orders per decision
            // turn (paying full action costs) instead of stalling with huge
            // idle treasuries.
            let extra_orders = if dominion_focused {
                match self.config.difficulty {
                    DifficultyLevel::Grandmaster => {
                        if my_dom >= 18 {
                            3
                        } else if my_dom >= 12 {
                            2
                        } else {
                            1
                        }
                    }
                    DifficultyLevel::Balanced if my_dom >= 14 => 2,
                    DifficultyLevel::Story if my_dom >= 18 => 2,
                    _ => 1,
                }
            } else {
                1
            };

            let u_len = self.universes.len();
            if u_len == 0 {
                continue;
            }
            for _ in 0..extra_orders {
                let target_u = if player_nearing_victory && self.rng.chance(0.55) {
                    self.universes
                        .iter()
                        .find(|u| !u.is_destroyed && u.is_dominated_by(PLAYER_DEITY_ID))
                        .map(|u| u.id)
                        .unwrap_or_else(|| self.rng.range_usize(0, u_len) as u32)
                } else if self.rng.chance(focus_chance) {
                    self.rival_focus_target(deity_id, dominion_focused)
                        .unwrap_or_else(|| self.rng.range_usize(0, u_len) as u32)
                } else {
                    self.rng.range_usize(0, u_len) as u32
                };
                if self.universes[target_u as usize].is_destroyed {
                    continue;
                }

                let action =
                    self.pick_rival_territorial_action(d_idx, deity_id, archetype, target_u);
                if self.execute_action(deity_id, action).is_err() {
                    break;
                }
            }
        }
    }

    fn pick_rival_territorial_action(
        &mut self,
        d_idx: usize,
        deity_id: u32,
        archetype: DeityArchetype,
        target_u: u32,
    ) -> DivineAction {
        let action = match archetype {
            DeityArchetype::Conqueror | DeityArchetype::Voidbringer => {
                if let Some((dom_id, dom_inf)) = self.universes[target_u as usize].dominant_deity()
                {
                    if dom_id != deity_id
                        && dom_inf >= 35.0
                        && !matches!(
                            self.deities[d_idx].stance_toward(dom_id),
                            DiplomaticStance::Pact { .. }
                        )
                        && self.deities[d_idx].resources.can_afford(&self.action_cost(
                            deity_id,
                            &DivineAction::SmiteRivalInfluence {
                                universe_id: target_u,
                                target_deity_id: dom_id,
                            },
                        ))
                    {
                        DivineAction::SmiteRivalInfluence {
                            universe_id: target_u,
                            target_deity_id: dom_id,
                        }
                    } else if dom_id != deity_id {
                        DivineAction::SpreadProphecy {
                            universe_id: target_u,
                        }
                    } else if archetype == DeityArchetype::Voidbringer && self.rng.chance(0.5) {
                        DivineAction::ExtractCosmicEssence {
                            universe_id: target_u,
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
            DeityArchetype::Harvester => {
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

        if let Some(req_u) = action.requires_dominion_in() {
            if self.universes[req_u as usize].is_dominated_by(deity_id) {
                action
            } else {
                DivineAction::SpreadProphecy {
                    universe_id: target_u,
                }
            }
        } else {
            action
        }
    }

    /// Converts excess souls into influence when the rival is influence-starved.
    fn try_rival_consecrate_souls(&mut self, d_idx: usize) {
        let deity_id = self.deities[d_idx].id;
        if self.deities[d_idx].consecrate_cooldown_remaining(self.tick) > 0 {
            return;
        }
        let (souls_cost, _) = self.consecrate_souls_terms(deity_id);
        let res = self.deities[d_idx].resources;
        if res.influence < 450 && res.souls >= souls_cost * 3 / 2 {
            let _ = self.execute_action(deity_id, DivineAction::ConsecrateSouls);
        }
    }

    /// Seals another rival deity (never the player) whose domain has collapsed
    /// to the sealable threshold.
    fn try_rival_seal_weakened(&mut self, d_idx: usize, dom_counts: &[usize]) -> bool {
        let deity_id = self.deities[d_idx].id;
        let max_allowed = if self.deities[d_idx].has_power(PowerId::EternalSeal) {
            2
        } else {
            1
        };
        let target = self
            .deities
            .iter()
            .skip(1)
            .filter(|other| {
                other.id != deity_id
                    && !other.is_sealed
                    && dom_counts.get(other.id as usize).copied().unwrap_or(0) <= max_allowed
            })
            .min_by_key(|other| {
                (
                    dom_counts.get(other.id as usize).copied().unwrap_or(0),
                    other.id,
                )
            })
            .map(|other| other.id);
        let Some(target_id) = target else {
            return false;
        };
        let action = DivineAction::SealWeakenedDeity {
            target_deity_id: target_id,
        };
        let cost = self.action_cost(deity_id, &action);
        if !self.deities[d_idx].resources.can_afford(&cost) {
            return false;
        }
        self.execute_action(deity_id, action).is_ok()
    }

    /// Disrupts another rival's Transcendence ritual when it crosses 80%.
    fn try_rival_disrupt_ascension(&mut self, d_idx: usize) -> bool {
        let deity_id = self.deities[d_idx].id;
        // Pace sabotage so rivals slow each other down without hard-locking Transcendence.
        if !(self.tick + deity_id as u64).is_multiple_of(36) {
            return false;
        }
        let target = self
            .deities
            .iter()
            .skip(1)
            .filter(|other| {
                other.id != deity_id && !other.is_sealed && other.ascension_progress >= 80.0
            })
            .max_by(|a, b| {
                a.ascension_progress
                    .total_cmp(&b.ascension_progress)
                    .then(b.id.cmp(&a.id))
            })
            .map(|other| other.id);
        let Some(target_id) = target else {
            return false;
        };
        let action = DivineAction::DisruptRivalAscension {
            target_deity_id: target_id,
        };
        let c = self.action_cost(deity_id, &action);
        let buffer = Resources::new(
            c.souls * 3 / 2,
            c.influence * 3 / 2,
            c.cosmic_essence * 3 / 2,
        );
        if !self.deities[d_idx].resources.can_afford(&buffer) {
            return false;
        }
        self.execute_action(deity_id, action).is_ok()
    }

    /// A deliberate target: first an owned universe where a challenger is within
    /// 12 influence (defend), then a non-owned universe where this deity already
    /// has a foothold (closest to flipping). Dominion-focused archetypes also
    /// step across gateways to the softest foreign neighbour so contiguous
    /// empires can grow. Deterministic, no RNG draws.
    fn rival_focus_target(&self, deity_id: u32, expand_borders: bool) -> Option<u32> {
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
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
            .map(|(id, _)| id);
        if defend.is_some() {
            return defend;
        }
        let foothold = live()
            .filter(|u| !u.is_dominated_by(deity_id) && u.influence_of(deity_id) > 0.0)
            .max_by(|a, b| {
                a.influence_of(deity_id)
                    .total_cmp(&b.influence_of(deity_id))
                    .then(b.id.cmp(&a.id))
            })
            .map(|u| u.id);
        if foothold.is_some() || !expand_borders {
            return foothold;
        }
        // Contiguous border expansion for Dominion archetypes: pick the weakest
        // foreign neighbour across any gateway.
        live()
            .filter(|u| u.is_dominated_by(deity_id))
            .flat_map(|u| u.gateways.iter().map(|g| g.target_universe_id))
            .filter_map(|tid| self.universes.get(tid as usize))
            .filter(|u| !u.is_destroyed && !u.is_dominated_by(deity_id))
            .min_by(|a, b| {
                challenger(a)
                    .total_cmp(&challenger(b))
                    .then(a.id.cmp(&b.id))
            })
            .map(|u| u.id)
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
