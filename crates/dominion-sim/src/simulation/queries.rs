//! Read-only state queries, victory progress and small bookkeeping helpers.

use super::*;

impl SimulationState {
    pub fn player_deity(&self) -> &Deity {
        &self.deities[PLAYER_DEITY_ID as usize]
    }

    pub fn player_deity_mut(&mut self) -> &mut Deity {
        &mut self.deities[PLAYER_DEITY_ID as usize]
    }

    pub fn dominated_universe_count(&self, deity_id: u32) -> usize {
        self.universes
            .iter()
            .filter(|u| !u.is_destroyed && u.dominant_deity().map(|(id, _)| id) == Some(deity_id))
            .count()
    }

    pub fn full_allegiance_universe_count(&self, deity_id: u32) -> usize {
        self.universes
            .iter()
            .filter(|u| !u.is_destroyed && u.has_full_allegiance(deity_id))
            .count()
    }

    /// Computes `(dominated_counts, full_allegiance_counts)` for all deities in a single `O(U)` pass.
    pub fn all_deity_universe_counts(&self) -> (Vec<usize>, Vec<usize>) {
        let len = self.deities.len();
        let mut dom = vec![0usize; len];
        let mut full = vec![0usize; len];
        for u in &self.universes {
            if u.is_destroyed {
                continue;
            }
            if let Some((d_id, inf)) = u.dominant_deity() {
                let idx = d_id as usize;
                if idx < len {
                    dom[idx] += 1;
                    if inf >= 65.0 {
                        full[idx] += 1;
                    }
                }
            }
        }
        (dom, full)
    }

    /// Returns the exact per-turn economic breakdown of `universe_id` for its dominant deity.
    pub fn universe_economy_breakdown(
        &self,
        universe_id: u32,
    ) -> Option<(u32, UniverseEconomyBreakdown)> {
        let u = self.universes.get(universe_id as usize)?;
        let (dom_id, _) = u.dominant_deity()?;
        let d = self.deities.get(dom_id as usize)?;
        if d.is_sealed {
            return None;
        }
        let is_focused = dom_id == PLAYER_DEITY_ID && self.focused_universe_id == Some(u.id);
        let (_, _, breakdown) = u.estimate_economy_breakdown(self.tick, is_focused, d)?;
        Some((dom_id, breakdown))
    }

    pub fn sealed_rival_count(&self) -> usize {
        self.deities
            .iter()
            .filter(|d| d.id != PLAYER_DEITY_ID && d.is_sealed)
            .count()
    }

    pub fn has_full_creation_tree(&self, deity_id: u32) -> bool {
        self.deities.get(deity_id as usize).is_some_and(|d| {
            d.has_power(PowerId::GenesisSpark)
                && d.has_power(PowerId::RealityAnchor)
                && d.has_power(PowerId::CosmicForge)
        })
    }

    pub fn harmonious_shaped_universe_count(&self, deity_id: u32) -> usize {
        self.universes
            .iter()
            .filter(|u| {
                !u.is_destroyed
                    && u.shaped_by_deity == Some(deity_id)
                    && u.stability >= CREATION_REQUIRED_STABILITY
                    && u.has_full_allegiance(deity_id)
                    && u.civilizations.iter().any(|c| !c.in_rebellion)
            })
            .count()
    }

    /// Returns `(dominion_ratio, transcendence_ratio, creation_ratio)` in `0.0..=1.0` for UI progress bars.
    pub fn victory_progress_ratios(&self, deity_id: u32) -> (f32, f32, f32) {
        let dom_u = self.dominated_universe_count(deity_id) as f32;
        let full_u = self.full_allegiance_universe_count(deity_id) as f32;
        let sealed = self.sealed_rival_count() as f32;
        let dom_ratio = ((dom_u / DOMINION_REQUIRED_DOMINATED as f32).min(1.0)
            + (full_u / DOMINION_REQUIRED_FULL_ALLEGIANCE as f32).min(1.0)
            + (sealed / DOMINION_REQUIRED_SEALED_RIVALS as f32).min(1.0))
            / 3.0;

        let deity = &self.deities[deity_id as usize];
        let powers = deity.unlocked_powers.len() as f32;
        let trans_ratio = ((deity.ascension_progress / 100.0).min(1.0)
            + (powers / TRANSCENDENCE_REQUIRED_POWERS as f32).min(1.0)
            + (full_u / TRANSCENDENCE_REQUIRED_FULL_ALLEGIANCE as f32).min(1.0))
            / 3.0;

        let shaped = self.harmonious_shaped_universe_count(deity_id) as f32;
        let creation_tree_count = [
            PowerId::GenesisSpark,
            PowerId::RealityAnchor,
            PowerId::CosmicForge,
        ]
        .into_iter()
        .filter(|p| deity.has_power(*p))
        .count() as f32;
        let creation_ratio = ((shaped / CREATION_REQUIRED_SHAPED_UNIVERSES as f32).min(1.0) * 0.7
            + (creation_tree_count / 3.0) * 0.3)
            .clamp(0.0, 1.0);

        (dom_ratio, trans_ratio, creation_ratio)
    }

    /// Switches an ended Scenario game into Endless Sandbox Mode so the player can keep playing.
    pub fn continue_in_sandbox_mode(&mut self) {
        self.config.game_mode = GameMode::SandboxEndlessPool;
        self.outcome = GameOutcome::Ongoing;
        self.push_event(
            None,
            Some(PLAYER_DEITY_ID),
            CosmicEventKind::AscensionMilestone,
            EventSeverity::Positive,
            "Sonsuz Havuz Moduna Geçildi",
            "Kozmik tarih bitiş koşulu olmadan sonsuz sandbox modunda akmaya devam ediyor.",
        );
    }

    /// Updates the player's divine name in config, deity record, and patronized civilizations.
    pub fn rename_player_deity(&mut self, new_name: impl Into<String>) {
        let trimmed = new_name.into().trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        self.config.player_name = trimmed.clone();
        if let Some(player) = self.deities.get_mut(PLAYER_DEITY_ID as usize) {
            player.name = trimmed.clone();
        }
        for u in &mut self.universes {
            for civ in &mut u.civilizations {
                if civ.patron_deity == Some(PLAYER_DEITY_ID) {
                    civ.religion_name = format!("{trimmed} Yolu");
                }
            }
        }
    }

    pub fn push_event(
        &mut self,
        universe_id: Option<u32>,
        deity_id: Option<u32>,
        kind: CosmicEventKind,
        severity: EventSeverity,
        title: impl Into<String>,
        description: impl Into<String>,
    ) {
        let id = self.next_event_id;
        self.next_event_id += 1;
        self.events.push(CosmicEvent {
            id,
            tick: self.tick,
            universe_id,
            deity_id,
            kind,
            severity,
            title: title.into(),
            description: description.into(),
        });
        if self.events.len() > 160 {
            let overflow = self.events.len() - 160;
            self.events.drain(0..overflow);
        }
    }
}
