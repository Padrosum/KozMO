use super::*;
use crate::deity::{Deity, DiplomaticStance, PowerId};
use crate::economy::Resources;

/// Computes per-deity income from active diplomatic pacts and EternalSeal tribute.
/// Kept pure so this part of the economy can be tested independently from tick mutation.
pub(super) fn diplomacy_income(deities: &[Deity]) -> Vec<Resources> {
    let mut income = vec![Resources::ZERO; deities.len()];

    for (deity_index, deity) in deities.iter().enumerate() {
        if deity.is_sealed {
            continue;
        }

        let deity_id = deity.id;
        let active_pacts = deity
            .stances
            .iter()
            .filter(|(&other_id, stance)| {
                matches!(stance, DiplomaticStance::Pact { .. })
                    && deities
                        .get(other_id as usize)
                        .is_some_and(|other| !other.is_sealed)
            })
            .count() as i64;
        income[deity_index].souls += active_pacts * 4;
        income[deity_index].influence += active_pacts * 3;

        if deity.has_power(PowerId::EternalSeal) {
            let sealed_tribute_count = deities
                .iter()
                .filter(|other| {
                    other.is_sealed
                        && (other.sealed_by == Some(deity_id) || deity_id == PLAYER_DEITY_ID)
                })
                .count() as i64;
            income[deity_index].souls += sealed_tribute_count * 8;
            income[deity_index].influence += sealed_tribute_count * 5;
            income[deity_index].cosmic_essence += sealed_tribute_count * 2;
        }
    }

    income
}

fn scale_resources(r: Resources, mult: f32) -> Resources {
    let s = |v: i64| (v as f32 * mult).round() as i64;
    Resources::new(s(r.souls), s(r.influence), s(r.cosmic_essence))
}

impl SimulationState {
    pub(super) fn phase_2_resolve_economy_and_souls(&mut self) {
        let tick = self.tick;
        let deity_count = self.deities.len();
        let mut death_income = vec![Resources::ZERO; deity_count];
        let mut devotion_income = vec![Resources::ZERO; deity_count];
        let mut passive_income = vec![Resources::ZERO; deity_count];
        let diplomacy_income = economy_phase::diplomacy_income(&self.deities);
        let mut collapse_loss = vec![Resources::ZERO; deity_count];
        let mut rebellion_loss = vec![Resources::ZERO; deity_count];
        let mut upkeep_loss = vec![Resources::ZERO; deity_count];
        let mut dom_counts = vec![0usize; deity_count];

        let focused_id = self.focused_universe_id;

        for u in &mut self.universes {
            if u.is_destroyed {
                continue;
            }

            if let Some((dom_id, _)) = u.dominant_deity() {
                let d_idx = dom_id as usize;
                if d_idx < deity_count && !self.deities[d_idx].is_sealed {
                    dom_counts[d_idx] += 1;
                    let is_focused = dom_id == PLAYER_DEITY_ID && focused_id == Some(u.id);

                    if let Some((_, reservoir_take, breakdown)) =
                        u.estimate_economy_breakdown(tick, is_focused, &self.deities[d_idx])
                    {
                        u.soul_reservoir = (u.soul_reservoir - reservoir_take).max(0);
                        death_income[d_idx].souls += breakdown.reservoir_souls;
                        devotion_income[d_idx].add_assign(&breakdown.devotion_income);
                        passive_income[d_idx].add_assign(&breakdown.passive_income);
                        collapse_loss[d_idx].add_assign(&breakdown.collapse_loss);
                        rebellion_loss[d_idx].add_assign(&breakdown.rebellion_loss);
                        upkeep_loss[d_idx].add_assign(&breakdown.upkeep_loss);

                        // Imperial overextension upkeep: beyond 8 dominated universes, unstable nodes (< 55% stability) add extra upkeep
                        if dom_counts[d_idx] > 8 && u.stability < 55.0 {
                            upkeep_loss[d_idx].souls += 1;
                            upkeep_loss[d_idx].influence += 1;
                        }
                    }
                }
            }
        }

        let rival_mult = self.config.difficulty.rival_income_mult();
        let (held_counts, _) = self.all_deity_universe_counts();
        for d_idx in 0..deity_count {
            if self.deities[d_idx].is_sealed {
                self.deities[d_idx].last_tick_income = Resources::ZERO;
                continue;
            }
            let d_id = self.deities[d_idx].id;
            let is_player = d_id == PLAYER_DEITY_ID;
            // Difficulty acts for the whole game, not only on the opening grant;
            // overextension dilutes the yield of a domain past its free size.
            let held = held_counts.get(d_idx).copied().unwrap_or(0);
            let mult = overextension_yield_mult(held) * if is_player { 1.0 } else { rival_mult };
            if mult != 1.0 {
                for income in [
                    &mut death_income[d_idx],
                    &mut devotion_income[d_idx],
                    &mut passive_income[d_idx],
                ] {
                    *income = scale_resources(*income, mult);
                }
            }

            // Base divine spark so no active deity ever permanently stalls at 0
            passive_income[d_idx].souls += 6;
            passive_income[d_idx].influence += 3;
            if tick.is_multiple_of(2) {
                passive_income[d_idx].cosmic_essence += 1;
            }

            let mut net = Resources::ZERO;
            net.add_assign(&death_income[d_idx]);
            net.add_assign(&devotion_income[d_idx]);
            net.add_assign(&passive_income[d_idx]);
            net.add_assign(&diplomacy_income[d_idx]);

            self.ledger.record_source_ext(
                tick,
                &mut self.deities[d_idx].resources,
                d_id,
                ResourceSource::MortalDeaths,
                death_income[d_idx],
                None,
                is_player,
                "Ölümlü ruh akışı",
            );
            self.ledger.record_source_ext(
                tick,
                &mut self.deities[d_idx].resources,
                d_id,
                ResourceSource::FaithDevotion,
                devotion_income[d_idx],
                None,
                is_player,
                "İnanç ve tapınak akışı",
            );
            self.ledger.record_source_ext(
                tick,
                &mut self.deities[d_idx].resources,
                d_id,
                ResourceSource::UniversePassive,
                passive_income[d_idx],
                None,
                is_player,
                "Kozmik öz ve nüfuz akışı",
            );
            if diplomacy_income[d_idx] != Resources::ZERO {
                self.ledger.record_source_ext(
                    tick,
                    &mut self.deities[d_idx].resources,
                    d_id,
                    ResourceSource::DiplomacyTribute,
                    diplomacy_income[d_idx],
                    None,
                    is_player,
                    "Diplomatik pakt ticaret akışı",
                );
            }

            if collapse_loss[d_idx] != Resources::ZERO {
                let removed = self.ledger.record_removal_ext(
                    tick,
                    &mut self.deities[d_idx].resources,
                    d_id,
                    ResourceRemovalReason::UniverseCollapse,
                    collapse_loss[d_idx],
                    None,
                    is_player,
                    "Çöken evren ruh sızıntısı",
                );
                net.souls -= removed.souls;
                net.influence -= removed.influence;
            }
            if rebellion_loss[d_idx] != Resources::ZERO {
                let removed = self.ledger.record_removal_ext(
                    tick,
                    &mut self.deities[d_idx].resources,
                    d_id,
                    ResourceRemovalReason::RebellionSchism,
                    rebellion_loss[d_idx],
                    None,
                    is_player,
                    "İsyancı uygarlık mezhep kaybı",
                );
                net.souls -= removed.souls;
                net.influence -= removed.influence;
            }
            if upkeep_loss[d_idx] != Resources::ZERO {
                let removed = self.ledger.record_removal_ext(
                    tick,
                    &mut self.deities[d_idx].resources,
                    d_id,
                    ResourceRemovalReason::UpkeepDecay,
                    upkeep_loss[d_idx],
                    None,
                    is_player,
                    "İstikrarsız evren kozmik aşınma gideri",
                );
                net.souls -= removed.souls;
                net.influence -= removed.influence;
            }

            self.deities[d_idx].last_tick_income = net;
        }
    }
}
