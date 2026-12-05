//! Signature miracles: one unique, cooldown-gated ability per deity archetype.
//!
//! Every deity in the pantheon (the player and the eight rivals) owns exactly one
//! signature miracle derived from its archetype. Effects are applied in
//! `simulation/actions/signature.rs`; this module only describes them.

use crate::deity::DeityArchetype;
use crate::economy::Resources;
use serde::{Deserialize, Serialize};

/// What a signature miracle must be aimed at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SignatureTarget {
    /// Any living universe (the player may only target discovered ones).
    Universe,
    /// A universe the caster currently dominates.
    OwnUniverse,
    /// Another, unsealed deity.
    RivalDeity,
    /// No target: affects the caster's whole domain.
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SignatureMiracle {
    /// Yükselen İlah — spreads the player's newly woken will through open gateways.
    EchoOfAwakening,
    /// Vaelkor — breaks the leading rival's hold on a universe.
    IronCrownCampaign,
    /// Morgeth — reaps a large share of a universe's soul reservoir.
    BlackScythe,
    /// Sylvara — shelters a universe: stability up, danger down.
    VerdantSanctuary,
    /// Aurelion — redraws a universe's essence lattice.
    GoldenCompass,
    /// Solinvictus — converts every civilization in a universe to the caster.
    EdictOfTheSun,
    /// Nyxarion — tears a universe open and drinks the leaking essence.
    VoidRift,
    /// Mechanon — tunes every dominated universe like a clockwork.
    Clockwork,
    /// Vespera — siphons influence from a rival deity through whispers.
    WebOfWhispers,
}

impl SignatureMiracle {
    pub const ALL: [Self; 9] = [
        Self::EchoOfAwakening,
        Self::IronCrownCampaign,
        Self::BlackScythe,
        Self::VerdantSanctuary,
        Self::GoldenCompass,
        Self::EdictOfTheSun,
        Self::VoidRift,
        Self::Clockwork,
        Self::WebOfWhispers,
    ];

    pub fn for_archetype(archetype: DeityArchetype) -> Self {
        match archetype {
            DeityArchetype::AscendantPlayer => Self::EchoOfAwakening,
            DeityArchetype::Conqueror => Self::IronCrownCampaign,
            DeityArchetype::Harvester => Self::BlackScythe,
            DeityArchetype::Preserver => Self::VerdantSanctuary,
            DeityArchetype::Architect => Self::GoldenCompass,
            DeityArchetype::Zealot => Self::EdictOfTheSun,
            DeityArchetype::Voidbringer => Self::VoidRift,
            DeityArchetype::Technocrat => Self::Clockwork,
            DeityArchetype::Schemer => Self::WebOfWhispers,
        }
    }

    pub fn name_tr(self) -> &'static str {
        match self {
            Self::EchoOfAwakening => "Uyanış Yankısı",
            Self::IronCrownCampaign => "Demir Taç Seferi",
            Self::BlackScythe => "Kara Orak",
            Self::VerdantSanctuary => "Yeşil Sığınak",
            Self::GoldenCompass => "Altın Pergel",
            Self::EdictOfTheSun => "Güneş Fermanı",
            Self::VoidRift => "Hiçlik Yarığı",
            Self::Clockwork => "Saat Mekanizması",
            Self::WebOfWhispers => "Fısıltı Ağı",
        }
    }

    /// One-line rules text shown in the pantheon panel and tooltips.
    pub fn effect_tr(self) -> &'static str {
        match self {
            Self::EchoOfAwakening => {
                "Keşfedilmiş bir evrende +14 Nüfuz ve +8 İstikrar; açık geçitle bağlı her komşuya +6 Nüfuz."
            }
            Self::IronCrownCampaign => {
                "Hedef evrende en güçlü rakibin nüfuzunu 20 kırar, kendine +12 Nüfuz kazandırır."
            }
            Self::BlackScythe => {
                "Evrenin Ruh Havuzunun %40'ını hasat eder; evren 8 İstikrar kaybeder."
            }
            Self::VerdantSanctuary => {
                "Hâkim olunan evrende +20 İstikrar, -15 Tehlike; uygarlıklara +10 İstikrar."
            }
            Self::GoldenCompass => {
                "Hâkim olunan evrende Öz Zenginliği +0,15 ve +10 İstikrar; +20 Kozmik Öz kazandırır."
            }
            Self::EdictOfTheSun => {
                "Hedef evrendeki tüm uygarlıkları kendi kültüne çevirir ve +12 Nüfuz verir."
            }
            Self::VoidRift => {
                "Evrende -18 İstikrar, +12 Tehlike; +25 Kozmik Öz ve havuzdan 30 Ruha kadar emer."
            }
            Self::Clockwork => {
                "Hâkim olunan her evrene +3 İstikrar ve +25 Nüfuz akışı sağlar."
            }
            Self::WebOfWhispers => {
                "Hedef tanrıdan 30 Nüfuza kadar çalar; hedefin sana bakışı 10 kötüleşir."
            }
        }
    }

    pub fn target(self) -> SignatureTarget {
        match self {
            Self::EchoOfAwakening
            | Self::IronCrownCampaign
            | Self::BlackScythe
            | Self::EdictOfTheSun
            | Self::VoidRift => SignatureTarget::Universe,
            Self::VerdantSanctuary | Self::GoldenCompass => SignatureTarget::OwnUniverse,
            Self::Clockwork => SignatureTarget::None,
            Self::WebOfWhispers => SignatureTarget::RivalDeity,
        }
    }

    pub fn cost(self) -> Resources {
        match self {
            Self::EchoOfAwakening => Resources::new(0, 20, 10),
            Self::IronCrownCampaign => Resources::new(30, 15, 0),
            Self::BlackScythe => Resources::new(0, 15, 0),
            Self::VerdantSanctuary => Resources::new(25, 10, 0),
            Self::GoldenCompass => Resources::new(0, 30, 0),
            Self::EdictOfTheSun => Resources::new(30, 20, 0),
            Self::VoidRift => Resources::new(0, 15, 0),
            Self::Clockwork => Resources::new(0, 0, 20),
            Self::WebOfWhispers => Resources::new(20, 0, 0),
        }
    }

    /// Turns between two invocations.
    pub fn cooldown_ticks(self) -> u64 {
        match self {
            Self::EchoOfAwakening | Self::BlackScythe | Self::VerdantSanctuary => 10,
            Self::IronCrownCampaign | Self::VoidRift => 12,
            Self::GoldenCompass | Self::EdictOfTheSun | Self::Clockwork | Self::WebOfWhispers => 14,
        }
    }
}
