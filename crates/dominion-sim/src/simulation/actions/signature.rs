//! Signature miracles: archetype-specific, cooldown-gated abilities.

use super::*;
use crate::signature::{SignatureMiracle, SignatureTarget};

/// Validated target of a signature miracle.
enum ResolvedTarget {
    Universe(usize),
    Deity(usize),
    None,
}

impl SimulationState {
    pub(super) fn act_invoke_signature_miracle(
        &mut self,
        actor: &ActionActor,
        universe_id: Option<u32>,
        target_deity_id: Option<u32>,
    ) -> Result<String, String> {
        let ActionActor {
            deity_id,
            d_idx,
            cost,
            ref deity_name,
            ..
        } = *actor;
        let miracle = self.deities[d_idx].signature();
        let remaining = self.deities[d_idx].signature_cooldown_remaining(self.tick);
        if remaining > 0 {
            return Err(format!(
                "{} henüz yeniden toplanıyor ({remaining} tur kaldı).",
                miracle.name_tr()
            ));
        }
        let target =
            self.resolve_signature_target(miracle, deity_id, universe_id, target_deity_id)?;

        self.spend_for_action(
            deity_id,
            ResourceExpenditure::SignatureMiracle,
            cost,
            universe_id,
            miracle.name_tr(),
        );
        self.deities[d_idx].signature_ready_tick = self.tick + miracle.cooldown_ticks();

        let msg = match target {
            ResolvedTarget::Universe(u_idx) => {
                self.apply_universe_signature(miracle, d_idx, u_idx, deity_name)
            }
            ResolvedTarget::Deity(t_idx) => self.apply_deity_signature(miracle, d_idx, t_idx),
            ResolvedTarget::None => self.apply_domain_signature(miracle, d_idx),
        };
        let msg = format!("{} — {msg}", miracle.name_tr());

        let touches_player = deity_id == PLAYER_DEITY_ID
            || matches!(target, ResolvedTarget::Deity(t) if t == PLAYER_DEITY_ID as usize)
            || matches!(target, ResolvedTarget::Universe(u) if self.universes[u].discovered_by_player);
        if touches_player {
            let severity = if deity_id == PLAYER_DEITY_ID {
                EventSeverity::Positive
            } else {
                EventSeverity::Warning
            };
            let event_universe = match target {
                ResolvedTarget::Universe(u) => Some(u as u32),
                _ => None,
            };
            self.push_event(
                event_universe,
                Some(deity_id),
                CosmicEventKind::DivineIntervention,
                severity,
                format!("{deity_name}: İmza Mucizesi"),
                &msg,
            );
        }
        Ok(msg)
    }

    fn resolve_signature_target(
        &self,
        miracle: SignatureMiracle,
        deity_id: u32,
        universe_id: Option<u32>,
        target_deity_id: Option<u32>,
    ) -> Result<ResolvedTarget, String> {
        match miracle.target() {
            SignatureTarget::Universe => {
                let id = universe_id.ok_or("Bu mucize bir hedef evren ister.")?;
                let idx = self.validate_universe(id, deity_id == PLAYER_DEITY_ID)?;
                Ok(ResolvedTarget::Universe(idx))
            }
            SignatureTarget::OwnUniverse => {
                let id = universe_id.ok_or("Bu mucize hâkim olduğun bir evren ister.")?;
                let idx = self.validate_dominated_universe(id, deity_id)?;
                Ok(ResolvedTarget::Universe(idx))
            }
            SignatureTarget::RivalDeity => {
                let id = target_deity_id.ok_or("Bu mucize hedef bir tanrı ister.")?;
                let idx = id as usize;
                if id == deity_id || idx >= self.deities.len() {
                    return Err("Geçersiz hedef tanrı.".to_string());
                }
                if self.deities[idx].is_sealed {
                    return Err("Mühürlenmiş bir tanrı hedef alınamaz.".to_string());
                }
                Ok(ResolvedTarget::Deity(idx))
            }
            SignatureTarget::None => Ok(ResolvedTarget::None),
        }
    }

    fn apply_universe_signature(
        &mut self,
        miracle: SignatureMiracle,
        d_idx: usize,
        u_idx: usize,
        deity_name: &str,
    ) -> String {
        let deity_id = d_idx as u32;
        let tick = self.tick;
        let u_name = self.universes[u_idx].name.clone();
        let msg = match miracle {
            SignatureMiracle::EchoOfAwakening => {
                let neighbors: Vec<u32> = self.universes[u_idx]
                    .gateways
                    .iter()
                    .filter(|g| g.state == GatewayState::Open)
                    .map(|g| g.target_universe_id)
                    .collect();
                let u = &mut self.universes[u_idx];
                u.add_influence(deity_id, 14.0);
                u.stability = (u.stability + 8.0).min(100.0);
                let mut echoed = 0;
                for n in &neighbors {
                    if let Some(nu) = self.universes.get_mut(*n as usize) {
                        if !nu.is_destroyed {
                            nu.add_influence(deity_id, 6.0);
                            echoed += 1;
                        }
                    }
                }
                format!("{u_name} uyanışınla titredi: +14 Nüfuz, +8 İstikrar; {echoed} komşu evrene yankı.")
            }
            SignatureMiracle::IronCrownCampaign => {
                let strongest = self.universes[u_idx]
                    .deity_influence
                    .iter()
                    .filter(|(&id, _)| id != deity_id)
                    .max_by(|a, b| a.1.total_cmp(b.1))
                    .map(|(&id, &inf)| (id, inf));
                let u = &mut self.universes[u_idx];
                u.add_influence(deity_id, 12.0);
                match strongest {
                    Some((rival, inf)) if inf > 0.0 => {
                        let cut = inf.min(20.0);
                        u.add_influence(rival, -cut);
                        let rival_name = self.deities[rival as usize].name.clone();
                        format!(
                            "{u_name} evreninde {rival_name} nüfuzu {cut:.0} kırıldı; +12 Nüfuz."
                        )
                    }
                    _ => format!("{u_name} evreninde direniş yok; +12 Nüfuz."),
                }
            }
            SignatureMiracle::BlackScythe => {
                let u = &mut self.universes[u_idx];
                let take = (u.soul_reservoir * 40) / 100;
                u.soul_reservoir -= take;
                u.stability = (u.stability - 8.0).max(5.0);
                self.ledger.record_source(
                    tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::SignatureMiracle,
                    Resources::new(take, 0, 0),
                    Some(u_idx as u32),
                    format!("{u_name} kara orak hasadı"),
                );
                format!("{u_name} ruh havuzundan {take} Ruh biçildi.")
            }
            SignatureMiracle::VerdantSanctuary => {
                let u = &mut self.universes[u_idx];
                u.stability = (u.stability + 20.0).min(100.0);
                u.danger_level = (u.danger_level - 15.0).max(0.0);
                for civ in &mut u.civilizations {
                    civ.stability = (civ.stability + 10.0).min(100.0);
                }
                format!("{u_name} yeşil bir sığınağa dönüştü: +20 İstikrar, -15 Tehlike.")
            }
            SignatureMiracle::GoldenCompass => {
                let u = &mut self.universes[u_idx];
                u.essence_richness = (u.essence_richness + 0.15).min(3.0);
                u.stability = (u.stability + 10.0).min(100.0);
                self.ledger.record_source(
                    tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::SignatureMiracle,
                    Resources::new(0, 0, 20),
                    Some(u_idx as u32),
                    format!("{u_name} altın pergel ölçümü"),
                );
                format!("{u_name} öz örgüsü yeniden çizildi: Öz Zenginliği +0,15, +20 Öz.")
            }
            SignatureMiracle::EdictOfTheSun => {
                let religion = format!("{deity_name} Kültü");
                let u = &mut self.universes[u_idx];
                let converted = u.civilizations.len();
                for civ in &mut u.civilizations {
                    civ.patron_deity = Some(deity_id);
                    civ.religion_name = religion.clone();
                }
                u.add_influence(deity_id, 12.0);
                format!("{u_name} evreninde {converted} uygarlık güneş fermanına boyun eğdi; +12 Nüfuz.")
            }
            SignatureMiracle::VoidRift => {
                let u = &mut self.universes[u_idx];
                u.stability = (u.stability - 18.0).max(5.0);
                u.danger_level = (u.danger_level + 12.0).min(100.0);
                let souls = u.soul_reservoir.min(30);
                u.soul_reservoir -= souls;
                self.ledger.record_source(
                    tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::SignatureMiracle,
                    Resources::new(souls, 0, 25),
                    Some(u_idx as u32),
                    format!("{u_name} hiçlik yarığı sızıntısı"),
                );
                format!("{u_name} yarıldı: -18 İstikrar; +25 Öz ve {souls} Ruh emildi.")
            }
            SignatureMiracle::Clockwork | SignatureMiracle::WebOfWhispers => {
                unreachable_signature_target(miracle)
            }
        };
        self.universes[u_idx].record_history(
            tick,
            HistoryCategory::DivineIntervention,
            Some(deity_id),
            format!(
                "{deity_name} burada İmza Mucizesi gerçekleştirdi: {}.",
                miracle.name_tr()
            ),
        );
        msg
    }

    fn apply_deity_signature(
        &mut self,
        miracle: SignatureMiracle,
        d_idx: usize,
        t_idx: usize,
    ) -> String {
        match miracle {
            SignatureMiracle::WebOfWhispers => {
                let tick = self.tick;
                let target_name = self.deities[t_idx].name.clone();
                let (from, to) = pair_mut(&mut self.deities, t_idx, d_idx);
                let stolen = self.ledger.record_transfer(
                    tick,
                    &mut from.resources,
                    from.id,
                    &mut to.resources,
                    to.id,
                    Resources::new(0, 30, 0),
                    format!("{} fısıltı ağı", to.name),
                );
                from.adjust_relation(to.id, -10);
                format!(
                    "{target_name} tanrısından {} Nüfuz sızdırıldı.",
                    stolen.influence
                )
            }
            _ => unreachable_signature_target(miracle),
        }
    }

    fn apply_domain_signature(&mut self, miracle: SignatureMiracle, d_idx: usize) -> String {
        match miracle {
            SignatureMiracle::Clockwork => {
                let deity_id = d_idx as u32;
                let mut tuned = 0;
                for u in self
                    .universes
                    .iter_mut()
                    .filter(|u| !u.is_destroyed && u.is_dominated_by(deity_id))
                {
                    u.stability = (u.stability + 3.0).min(100.0);
                    tuned += 1;
                }
                self.ledger.record_source(
                    self.tick,
                    &mut self.deities[d_idx].resources,
                    deity_id,
                    ResourceSource::SignatureMiracle,
                    Resources::new(0, 25, 0),
                    None,
                    "Saat mekanizması akışı",
                );
                format!("{tuned} evren saat gibi ayarlandı (+3 İstikrar); +25 Nüfuz.")
            }
            _ => unreachable_signature_target(miracle),
        }
    }
}

/// `resolve_signature_target` guarantees each miracle reaches only its own
/// target kind; this keeps the fallback explicit without panicking.
fn unreachable_signature_target(miracle: SignatureMiracle) -> String {
    format!("{} hedefsiz kaldı.", miracle.name_tr())
}

/// Two distinct mutable elements of a slice.
fn pair_mut<T>(items: &mut [T], a: usize, b: usize) -> (&mut T, &mut T) {
    debug_assert_ne!(a, b);
    if a < b {
        let (left, right) = items.split_at_mut(b);
        (&mut left[a], &mut right[0])
    } else {
        let (left, right) = items.split_at_mut(a);
        (&mut right[0], &mut left[b])
    }
}
