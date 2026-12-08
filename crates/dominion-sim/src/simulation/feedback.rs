//! Player feedback: what changed this turn and what is about to go wrong.
//!
//! Everything here is read-only bookkeeping over the simulation state. It draws
//! no random numbers, so it never changes how the cosmos evolves; it only
//! records a turn report and raises warning events the player can act on.

use super::*;

/// A rival is "closing in" on a universe the player dominates when its
/// influence is within this many points of the player's.
pub const AT_RISK_MARGIN: f32 = 10.0;

/// Once a rival dominates this many universes, it appears in the player's
/// threat list as a Dominion contender.
pub const RIVAL_DOMINION_THREAT_MIN: usize = 18;

/// What changed for the player during the last simulated turn.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TurnReport {
    pub tick: u64,
    /// Universes the player dominates now but did not at the start of the turn.
    pub gained: Vec<u32>,
    /// Universes the player lost this turn, with the deity that holds them now (if any).
    pub lost: Vec<(u32, Option<u32>)>,
    /// Net resource change of the turn (same as the player's `last_tick_income`).
    pub income: Resources,
    pub dominated: usize,
    /// Yield multiplier from overextension (1.0 while within the free size).
    pub yield_mult: f32,
}

/// One concrete danger the player can respond to.
#[derive(Debug, Clone, PartialEq)]
pub enum Threat {
    /// A rival's Transcendence ritual is running; at 100% it ends the game.
    RivalRitual {
        deity_id: u32,
        progress: f32,
        /// Lower bound on turns until the ritual can complete.
        min_turns_left: u64,
    },
    /// A rival is expanding toward territorial Dominion (`DOMINION_REQUIRED_DOMINATED`).
    RivalDominion {
        deity_id: u32,
        dominated: usize,
        required: usize,
    },
    /// A rival is within [`AT_RISK_MARGIN`] influence of a universe the player holds.
    UniverseAtRisk {
        universe_id: u32,
        rival_id: u32,
        mine: f32,
        rival: f32,
    },
}

impl SimulationState {
    /// Universes the player dominates right now.
    pub(super) fn player_dominated_set(&self) -> BTreeSet<u32> {
        self.universes
            .iter()
            .filter(|u| !u.is_destroyed && u.is_dominated_by(PLAYER_DEITY_ID))
            .map(|u| u.id)
            .collect()
    }

    /// Compares the player's domain with the snapshot taken at the start of the
    /// turn, stores the report and raises events for losses and new risks.
    pub(super) fn record_turn_feedback(&mut self, before: &BTreeSet<u32>) {
        let after = self.player_dominated_set();
        let gained: Vec<u32> = after.difference(before).copied().collect();
        let lost: Vec<(u32, Option<u32>)> = before
            .difference(&after)
            .map(|&id| {
                let owner = self.universes[id as usize].dominant_deity().map(|(d, _)| d);
                (id, owner)
            })
            .collect();

        for &(id, owner) in &lost {
            let u_name = self.universes[id as usize].name.clone();
            let (title, desc) = match owner {
                Some(d) => {
                    let d_name = self.deities[d as usize].name.clone();
                    (
                        "Evren Kaybedildi",
                        format!("{u_name} artık {d_name} hâkimiyetinde. Kehanet Yay veya Rakip Vur ile geri alabilirsin."),
                    )
                }
                None => (
                    "Evren Elden Çıktı",
                    format!(
                        "{u_name} üzerindeki hâkimiyetin dağıldı; evrende baskın bir tanrı yok."
                    ),
                ),
            };
            self.push_event(
                Some(id),
                owner,
                CosmicEventKind::ReligiousSchism,
                EventSeverity::Critical,
                title,
                desc,
            );
        }

        // Warn once when a held universe becomes contested; forget it once safe.
        let mut now_at_risk = BTreeSet::new();
        for threat in self.player_threats() {
            if let Threat::UniverseAtRisk {
                universe_id,
                rival_id,
                mine,
                rival,
            } = threat
            {
                now_at_risk.insert(universe_id);
                if !self.at_risk_universes.contains(&universe_id) {
                    let u_name = self.universes[universe_id as usize].name.clone();
                    let r_name = self.deities[rival_id as usize].name.clone();
                    self.push_event(
                        Some(universe_id),
                        Some(rival_id),
                        CosmicEventKind::ReligiousSchism,
                        EventSeverity::Warning,
                        "Evren Tehlikede",
                        format!(
                            "{u_name} elden gidebilir: {r_name} %{rival:.0}, sen %{mine:.0}. Kehanet Yay ile farkı aç."
                        ),
                    );
                }
            }
        }
        self.at_risk_universes = now_at_risk;

        let player = &self.deities[PLAYER_DEITY_ID as usize];
        self.last_turn_report = TurnReport {
            tick: self.tick,
            gained,
            lost,
            income: player.last_tick_income,
            dominated: after.len(),
            yield_mult: overextension_yield_mult(after.len()),
        };
    }

    /// Current dangers for the player, most urgent first: running rival
    /// rituals (closest to completion first), rising rival hegemonies
    /// (most dominated universes first), then contested universes
    /// (smallest margin first).
    pub fn player_threats(&self) -> Vec<Threat> {
        let (dom_counts, _) = self.all_deity_universe_counts();
        let mut threats: Vec<Threat> = self
            .deities
            .iter()
            .skip(1)
            .filter(|d| !d.is_sealed && d.ascension_progress > 0.0)
            .map(|d| {
                let steps_left =
                    ((100.0 - d.ascension_progress) / TRANSCENDENCE_STEP_GAIN).ceil() as u64;
                let min_turns_left = d.ascension_cooldown_remaining(self.tick)
                    + steps_left.saturating_sub(1) * TRANSCENDENCE_STEP_COOLDOWN;
                Threat::RivalRitual {
                    deity_id: d.id,
                    progress: d.ascension_progress,
                    min_turns_left,
                }
            })
            .collect();
        threats.sort_by(|a, b| match (a, b) {
            (
                Threat::RivalRitual { progress: pa, .. },
                Threat::RivalRitual { progress: pb, .. },
            ) => pb.total_cmp(pa),
            _ => std::cmp::Ordering::Equal,
        });

        let mut dominions: Vec<Threat> = self
            .deities
            .iter()
            .skip(1)
            .filter(|d| !d.is_sealed)
            .filter_map(|d| {
                let dominated = dom_counts.get(d.id as usize).copied().unwrap_or(0);
                (dominated >= RIVAL_DOMINION_THREAT_MIN).then_some(Threat::RivalDominion {
                    deity_id: d.id,
                    dominated,
                    required: DOMINION_REQUIRED_DOMINATED,
                })
            })
            .collect();
        dominions.sort_by(|a, b| match (a, b) {
            (
                Threat::RivalDominion { dominated: da, .. },
                Threat::RivalDominion { dominated: db, .. },
            ) => db.cmp(da),
            _ => std::cmp::Ordering::Equal,
        });
        threats.extend(dominions);

        let mut risks: Vec<(f32, Threat)> = self
            .universes
            .iter()
            .filter(|u| !u.is_destroyed && u.is_dominated_by(PLAYER_DEITY_ID))
            .filter_map(|u| {
                let mine = u.influence_of(PLAYER_DEITY_ID);
                let (rival_id, rival) = u
                    .deity_influence
                    .iter()
                    .filter(|(&id, _)| id != PLAYER_DEITY_ID)
                    .max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(a.0)))
                    .map(|(&id, &v)| (id, v))?;
                (mine - rival < AT_RISK_MARGIN).then_some((
                    mine - rival,
                    Threat::UniverseAtRisk {
                        universe_id: u.id,
                        rival_id,
                        mine,
                        rival,
                    },
                ))
            })
            .collect();
        risks.sort_by(|a, b| a.0.total_cmp(&b.0));
        threats.extend(risks.into_iter().map(|(_, t)| t));
        threats
    }
}
