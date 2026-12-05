//! Gateway control and scouting actions.

use super::*;

impl SimulationState {
    pub(super) fn act_open_gateway(
        &mut self,
        actor: &ActionActor,
        from_universe_id: u32,
        to_universe_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            cost,
            ref deity_name,
            has_astral_power,
            ..
        } = *actor;
        let from_idx = self.validate_universe(from_universe_id, deity_id == PLAYER_DEITY_ID)?;
        if to_universe_id as usize >= self.universes.len() {
            return Err("Hedef evren bulunamadı.".to_string());
        }
        self.spend_for_action(
            deity_id,
            ResourceExpenditure::GatewayOperation,
            cost,
            Some(from_universe_id),
            "Geçit açma",
        );

        for g in &mut self.universes[from_idx].gateways {
            if g.target_universe_id == to_universe_id {
                g.state = GatewayState::Open;
            }
        }
        for g in &mut self.universes[to_universe_id as usize].gateways {
            if g.target_universe_id == from_universe_id {
                g.state = GatewayState::Open;
            }
        }
        if deity_id == PLAYER_DEITY_ID {
            self.universes[to_universe_id as usize].discovered_by_player = true;
            // If AstralSight is unlocked, also reveal neighbors of `to_universe_id`
            if has_astral_power {
                let neighbors: Vec<u32> = self.universes[to_universe_id as usize]
                    .gateways
                    .iter()
                    .map(|g| g.target_universe_id)
                    .collect();
                for n_id in neighbors {
                    self.universes[n_id as usize].discovered_by_player = true;
                }
            }
        }

        let to_name = self.universes[to_universe_id as usize].name.clone();
        self.universes[from_idx].record_history(
            self.tick,
            HistoryCategory::GatewayChange,
            Some(deity_id),
            format!("{deity_name}, {to_name} evrenine giden kozmik geçidi açtı."),
        );

        let msg = format!("{to_name} evrenine giden kozmik geçit açıldı ve bölge keşfedildi.");
        if deity_id == PLAYER_DEITY_ID {
            self.push_event(
                Some(to_universe_id),
                Some(deity_id),
                CosmicEventKind::GatewayOpened,
                EventSeverity::Positive,
                "Kozmik Geçit Açıldı",
                &msg,
            );
        }
        Ok(msg)
    }

    pub(super) fn act_close_gateway(
        &mut self,
        actor: &ActionActor,
        from_universe_id: u32,
        to_universe_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            d_idx,
            cost,
            ..
        } = *actor;
        let from_idx = self.validate_dominated_universe(from_universe_id, deity_id)?;
        if to_universe_id as usize >= self.universes.len() {
            return Err("Hedef evren bulunamadı.".to_string());
        }
        self.spend_for_action(
            deity_id,
            ResourceExpenditure::GatewayOperation,
            cost,
            Some(from_universe_id),
            "Geçit kapatma",
        );

        let new_state = if self.deities[d_idx].has_power(PowerId::DimensionalWard) {
            GatewayState::Locked {
                owner_deity: deity_id,
            }
        } else {
            GatewayState::Closed
        };

        for g in &mut self.universes[from_idx].gateways {
            if g.target_universe_id == to_universe_id {
                g.state = new_state;
            }
        }
        for g in &mut self.universes[to_universe_id as usize].gateways {
            if g.target_universe_id == from_universe_id {
                g.state = new_state;
            }
        }

        let to_name = self.universes[to_universe_id as usize].name.clone();
        Ok(format!("{to_name} evrenine giden geçit mühürlendi."))
    }

    pub(super) fn act_scout_region(
        &mut self,
        actor: &ActionActor,
        universe_id: u32,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            cost,
            has_astral_power,
            ..
        } = *actor;
        let u_idx = self.validate_dominated_universe(universe_id, deity_id)?;
        self.spend_for_action(
            deity_id,
            ResourceExpenditure::GatewayOperation,
            cost,
            Some(universe_id),
            "Kozmik keşif",
        );

        let neighbors: Vec<u32> = self.universes[u_idx]
            .gateways
            .iter()
            .map(|g| g.target_universe_id)
            .collect();

        let mut newly_discovered = 0usize;
        for &n_id in &neighbors {
            let nu = &mut self.universes[n_id as usize];
            if !nu.discovered_by_player {
                nu.discovered_by_player = true;
                newly_discovered += 1;
            }
            if has_astral_power {
                let second_hop: Vec<u32> =
                    nu.gateways.iter().map(|g| g.target_universe_id).collect();
                for s_id in second_hop {
                    if !self.universes[s_id as usize].discovered_by_player {
                        self.universes[s_id as usize].discovered_by_player = true;
                        newly_discovered += 1;
                    }
                }
            }
        }
        self.universes[u_idx].add_influence(deity_id, 8.0);
        Ok(format!(
            "Kozmik keşif tamamlandı: {newly_discovered} yeni evren haritada belirdi."
        ))
    }
}
