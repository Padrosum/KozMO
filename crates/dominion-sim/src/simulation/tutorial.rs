//! Interactive tutorial questline progression.

use super::*;

impl SimulationState {
    pub(super) fn advance_tutorial_if_matched(&mut self, action: &DivineAction) -> Option<String> {
        let matched_next = match (self.tutorial_step, action) {
            (TutorialStep::Step1Prophecy, DivineAction::SpreadProphecy { .. }) => {
                Some(TutorialStep::Step2Explore)
            }
            (
                TutorialStep::Step2Explore,
                DivineAction::ScoutRegion { .. } | DivineAction::OpenGateway { .. },
            ) => Some(TutorialStep::Step3HarvestOrEssence),
            (
                TutorialStep::Step3HarvestOrEssence,
                DivineAction::HarvestSouls { .. }
                | DivineAction::ExtractCosmicEssence { .. }
                | DivineAction::ChannelAmbientEnergy { .. },
            ) => Some(TutorialStep::Step4UnlockPower),
            (TutorialStep::Step4UnlockPower, DivineAction::UnlockPower { .. }) => {
                Some(TutorialStep::Step5CreateOrStabilize)
            }
            (
                TutorialStep::Step5CreateOrStabilize,
                DivineAction::SeedLifeAndOrder { .. }
                | DivineAction::StabilizeReality { .. }
                | DivineAction::BestowMiracle { .. }
                | DivineAction::EnlightenCivilizations { .. }
                | DivineAction::ReshapeUniverseDomain { .. },
            ) => Some(TutorialStep::Step6RivalInteraction),
            (
                TutorialStep::Step6RivalInteraction,
                DivineAction::SmiteRivalInfluence { .. }
                | DivineAction::InciteRebellion { .. }
                | DivineAction::OfferDiplomaticPact { .. }
                | DivineAction::SendDivineGift { .. }
                | DivineAction::DeclareHolyWar { .. }
                | DivineAction::DemandTribute { .. },
            ) => Some(TutorialStep::Completed),
            _ => None,
        }?;

        let completed_step = self.tutorial_step;
        let reward = completed_step.reward();
        self.tutorial_step = matched_next;

        if reward != Resources::ZERO {
            self.ledger.record_source(
                self.tick,
                &mut self.deities[PLAYER_DEITY_ID as usize].resources,
                PLAYER_DEITY_ID,
                ResourceSource::InitialGrant,
                reward,
                None,
                format!("Eğitici görev ödülü: {}", completed_step.title_tr()),
            );
        }

        let note = format!(
            "EĞİTİCİ GÖREV TAMAMLANDI ({})! Ödül: +{} Ruh, +{} Nüfuz, +{} Öz",
            completed_step.title_tr(),
            reward.souls,
            reward.influence,
            reward.cosmic_essence
        );
        self.push_event(
            None,
            Some(PLAYER_DEITY_ID),
            CosmicEventKind::AscensionMilestone,
            EventSeverity::Positive,
            "Eğitici Görev Tamamlandı",
            &note,
        );
        Some(note)
    }
}
