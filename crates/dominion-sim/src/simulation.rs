use crate::civilization::{Civilization, CivilizationDoctrine};
use crate::deity::{Deity, DeityArchetype, DiplomaticStance, PowerId, PLAYER_DEITY_ID};
use crate::economy::{
    ResourceExpenditure, ResourceLedger, ResourceRemovalReason, ResourceSource, Resources,
};
use crate::events::{CosmicEvent, CosmicEventKind, EventSeverity};
use crate::rng::DeterministicRng;
use crate::universe::{
    GatewayConnection, GatewayState, HistoryCategory, Universe, UniverseEconomyBreakdown,
    UniverseType,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod actions;
mod cosmic_events;
#[path = "simulation/economy.rs"]
mod economy_phase;
#[path = "simulation/endgame.rs"]
mod endgame;
mod evolution;
mod feedback;
mod powers;
mod queries;
mod rivals;
mod setup;
mod tutorial;

pub use feedback::{Threat, TurnReport, AT_RISK_MARGIN, RIVAL_DOMINION_THREAT_MIN};

pub const DEFAULT_UNIVERSE_COUNT: usize = 60;
pub const DEFAULT_RIVAL_DEITY_COUNT: usize = 8;

// Challenging multi-pillar Victory & Endgame thresholds
pub const DOMINION_REQUIRED_DOMINATED: usize = 38;
pub const DOMINION_REQUIRED_FULL_ALLEGIANCE: usize = 18;
pub const DOMINION_REQUIRED_SEALED_RIVALS: usize = 5;

pub const TRANSCENDENCE_REQUIRED_POWERS: usize = 10;
pub const TRANSCENDENCE_REQUIRED_FULL_ALLEGIANCE: usize = 10;
pub const TRANSCENDENCE_MIN_POWERS_TO_START: usize = 4;
pub const TRANSCENDENCE_MIN_FULL_ALLEGIANCE_TO_START: usize = 3;
pub const TRANSCENDENCE_STEP_GAIN: f32 = 10.0;
/// Turns that must pass between two ascension ritual steps, so a ritual takes
/// at least `9 * TRANSCENDENCE_STEP_COOLDOWN` turns and rivals have time to react.
pub const TRANSCENDENCE_STEP_COOLDOWN: u64 = 12;

/// Turns that must pass between two soul-consecration rites (`ConsecrateSouls`),
/// keeping the soul-to-influence outlet from breaking the expansion brake.
pub const CONSECRATE_SOULS_COOLDOWN: u64 = 5;
/// Share of the deity's current souls a `ConsecrateSouls` rite offers once the
/// hoard is larger than the base price. The influence gain grows with the
/// square root of (offer / base price), so large hoards convert at a
/// diminishing rate and every rite melts a fixed share of the surplus.
pub const CONSECRATE_SOULS_STOCK_PERCENT: i64 = 40;

pub const CREATION_REQUIRED_SHAPED_UNIVERSES: usize = 27;

/// Dominated universes a deity can hold at full yield; every universe beyond
/// this dilutes the yield of all of them (see [`overextension_yield_mult`]).
pub const OVEREXTENSION_FREE_UNIVERSES: usize = 10;
/// Extra price, in percent, per dominated universe for actions aimed at a
/// universe the actor does not dominate yet (prophecy, smite, rebellion...).
pub const EXPANSION_COST_PERCENT_PER_UNIVERSE: i64 = 25;

/// Yield multiplier for a deity that dominates `dominated` universes. The first
/// [`OVEREXTENSION_FREE_UNIVERSES`] count fully; the `extra` ones beyond them
/// count as `extra / (1 + extra / 4)` universes. Total income therefore always
/// grows with territory, but never beyond about four universes past the free
/// size.
pub fn overextension_yield_mult(dominated: usize) -> f32 {
    if dominated <= OVEREXTENSION_FREE_UNIVERSES {
        return 1.0;
    }
    let extra = (dominated - OVEREXTENSION_FREE_UNIVERSES) as f32;
    let effective = OVEREXTENSION_FREE_UNIVERSES as f32 + extra / (1.0 + extra / 4.0);
    effective / dominated as f32
}
pub const CREATION_REQUIRED_STABILITY: f32 = 75.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameMode {
    /// Kozmik Yükseliş — Senaryolu mod (has victory & defeat conditions).
    ScenarioCosmicAscension,
    /// Sonsuz Havuz — Sandbox modu (endless play or optional goals).
    SandboxEndlessPool,
}

impl GameMode {
    pub fn name_tr(self) -> &'static str {
        match self {
            Self::ScenarioCosmicAscension => "Kozmik Yükseliş (Senaryo)",
            Self::SandboxEndlessPool => "Sonsuz Havuz (Sandbox)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DifficultyLevel {
    Story,
    Balanced,
    Grandmaster,
}

impl DifficultyLevel {
    /// Persistent multiplier on every rival deity's per-turn income.
    pub fn rival_income_mult(self) -> f32 {
        match self {
            Self::Story => 0.7,
            Self::Balanced => 1.0,
            Self::Grandmaster => 1.15,
        }
    }

    /// How many of every six turns a rival takes a decision on.
    pub fn rival_decisions_per_six_turns(self) -> u64 {
        match self {
            Self::Story => 2,
            Self::Balanced => 3,
            Self::Grandmaster => 4,
        }
    }

    /// Chance that a rival picks a deliberate target (defend or expand) instead of a random universe.
    pub fn rival_focus_chance(self) -> f32 {
        match self {
            Self::Story => 0.3,
            Self::Balanced => 0.55,
            Self::Grandmaster => 0.8,
        }
    }

    pub fn name_tr(self) -> &'static str {
        match self {
            Self::Story => "Gözlemci (Kolay)",
            Self::Balanced => "Kozmik Denge (Normal)",
            Self::Grandmaster => "Ebedî Kaos (Zor)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VictoryPath {
    /// Hâkimiyet: Rakip tanrıların gücünü kırıp havuzun büyük bölümünde üstünlük kurmak.
    Dominion,
    /// Aşkınlık: Yeterli ruh ve kozmik öz toplayarak tanrısal varoluş biçimini aşmak.
    Transcendence,
    /// Yaratım: Kendi düzenine bağlı yeni/onarılmış evrenlerden oluşan bir alan kurmak.
    Creation,
}

impl VictoryPath {
    pub fn name_tr(self) -> &'static str {
        match self {
            Self::Dominion => "Hâkimiyet Zaferi",
            Self::Transcendence => "Aşkınlık Zaferi",
            Self::Creation => "Yaratım Zaferi",
        }
    }

    pub fn description_tr(self) -> &'static str {
        match self {
            Self::Dominion => {
                "En az 38 evrende baskın ol, 18 evrende ★ Tam Aidiyet (%65+) kur ve 5 rakip tanrıyı mühürle."
            }
            Self::Transcendence => {
                "10 aşamalı Aşkınlık Ritüelini %100'e ulaştır, en az 10 ilahi güç aç ve 10 ★ Tam Aidiyet evrenine sahip ol."
            }
            Self::Creation => {
                "Yaratım Ağacını tamamla (3/3) ve en az 17 evrende ★ Tam Aidiyet, %75+ İstikrar ve aktif uygarlıkla düzen kur."
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TutorialStep {
    #[default]
    Step1Prophecy,
    Step2Explore,
    Step3HarvestOrEssence,
    Step4UnlockPower,
    Step5CreateOrStabilize,
    Step6RivalInteraction,
    Completed,
}

impl TutorialStep {
    pub fn step_number(self) -> u8 {
        match self {
            Self::Step1Prophecy => 1,
            Self::Step2Explore => 2,
            Self::Step3HarvestOrEssence => 3,
            Self::Step4UnlockPower => 4,
            Self::Step5CreateOrStabilize => 5,
            Self::Step6RivalInteraction => 6,
            Self::Completed => 6,
        }
    }

    pub fn title_tr(self) -> &'static str {
        match self {
            Self::Step1Prophecy => "Adım 1/6: İlk Kehanet",
            Self::Step2Explore => "Adım 2/6: Kozmik Keşif ve Geçitler",
            Self::Step3HarvestOrEssence => "Adım 3/6: Ruh Hasadı veya Öz Çıkarımı",
            Self::Step4UnlockPower => "Adım 4/6: İlahi Güç Ağacı",
            Self::Step5CreateOrStabilize => "Adım 5/6: Evren Şekillendirme",
            Self::Step6RivalInteraction => "Adım 6/6: Tanrılar Arası Mücadele ve Diplomasi",
            Self::Completed => "Başlangıç Eğitimi Tamamlandı!",
        }
    }

    pub fn instruction_tr(self) -> &'static str {
        match self {
            Self::Step1Prophecy => {
                "Seçili başlangıç evreninde 'Kehanet Yay' emrine tıklayarak ölümlüler arasında inancını güçlendir."
            }
            Self::Step2Explore => {
                "'Kozmik Keşif' veya 'Geçitleri Aç' emrini kullanarak dış halkadaki gizemli evrenleri haritada görünür kıl."
            }
            Self::Step3HarvestOrEssence => {
                "'Ruh Hasadı' veya 'Kozmik Öz Çıkar' emrini vererek tanrısal hazineni büyüt."
            }
            Self::Step4UnlockPower => {
                "Sağ paneldeki 'Güç Ağaçları' sekmesine geç ve 5 gelişim ağacından ilk ilahi gücünü aç."
            }
            Self::Step5CreateOrStabilize => {
                "Bir evrende 'Yaşam Tohumla', 'Gerçekliği Onar' veya 'Mucize Bahşet' emrini uygula."
            }
            Self::Step6RivalInteraction => {
                "Bir rakip tanrıya karşı 'Rakip Vur', 'İsyan Çıkar' veya 'Tanrılar' sekmesinden 'Ateşkes Paktı Teklif Et' uygula."
            }
            Self::Completed => {
                "Tüm temel sistemleri öğrendin! Şimdi zorlu Hâkimiyet (38 Evren), Aşkınlık (10 Aşama) veya Yaratım (17 Evren) zaferine ulaş."
            }
        }
    }

    pub fn reward(self) -> Resources {
        match self {
            Self::Step1Prophecy => Resources::new(60, 25, 0),
            Self::Step2Explore => Resources::new(80, 0, 20),
            Self::Step3HarvestOrEssence => Resources::new(0, 40, 25),
            Self::Step4UnlockPower => Resources::new(120, 35, 0),
            Self::Step5CreateOrStabilize => Resources::new(100, 0, 40),
            Self::Step6RivalInteraction => Resources::new(150, 50, 50),
            Self::Completed => Resources::ZERO,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CosmicDilemma {
    pub id: u64,
    pub universe_id: u32,
    pub title: String,
    pub description: String,
    pub choice_a_label: String,
    pub choice_b_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameOutcome {
    Ongoing,
    PlayerVictory {
        path: VictoryPath,
        tick: u64,
        summary: String,
    },
    PlayerDefeat {
        tick: u64,
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DivineAction {
    /// Kehanet Yay: Evrende nüfuz ve inanç ateşini artırır.
    SpreadProphecy { universe_id: u32 },
    /// Ruh Hasadı: Evrendeki birikmiş ruhları ve ölümlü yaşam enerjisini toplar.
    HarvestSouls { universe_id: u32 },
    /// Mucize Bahşet: İstikrarı, nüfusu ve bağlılığı güçlendirir, isyanları dindirir.
    BestowMiracle { universe_id: u32 },
    /// Yaşam ve Düzen Tohumla: İlksel evreni canlandırır veya yeni uygarlık kurar.
    SeedLifeAndOrder { universe_id: u32 },
    /// Gerçekliği Onar: Çöken veya kaos içindeki evreni istikrara kavuşturur.
    StabilizeReality { universe_id: u32 },
    /// Kozmik Öz Çıkar: İlksel, çöken veya kaos evrenlerinden Kozmik Öz damıtır.
    ExtractCosmicEssence { universe_id: u32 },
    /// Rakip Nüfuzunu Vur: Evrendeki bir rakip tanrının etkisini kırar.
    SmiteRivalInfluence {
        universe_id: u32,
        target_deity_id: u32,
    },
    /// Ayrılık ve İsyan Çıkar: Rakip tanrıya bağlı uygarlıklarda isyan başlatır.
    InciteRebellion { universe_id: u32 },
    /// Geçit Aç: İki bağlantılı evren arasındaki geçidi açar ve hedefi keşfeder.
    OpenGateway {
        from_universe_id: u32,
        to_universe_id: u32,
    },
    /// Geçit Kapat / Kilitle: Evrenler arası bağlantıyı kapatır.
    CloseGateway {
        from_universe_id: u32,
        to_universe_id: u32,
    },
    /// Kozmik Keşif: Seçili evrenin komşu evrenlerini haritada görünür kılar.
    ScoutRegion { universe_id: u32 },
    /// Tanrısal Güç Aç: 5 gelişim ağacından bir yeteneği kalıcı olarak açar.
    UnlockPower { power: PowerId },
    /// Ateşkes Paktı Teklif Et: Rakip tanrı ile geçici saldırmazlık anlaşması kurar.
    OfferDiplomaticPact { target_deity_id: u32 },
    /// Ruh Armağanı Gönder: Rakip tanrıya ruh sunarak ilişkiyi düzeltir ve diplomatik nüfuz kazanır.
    SendDivineGift { target_deity_id: u32 },
    /// Haraç Talep Et: Zayıf bir rakip tanrıdan ruh ve nüfuz talep eder.
    DemandTribute { target_deity_id: u32 },
    /// Kutsal Rekabet / Savaş İlan Et: Rakip tanrıya meydan okuyarak kendi müritlerinde şevki ateşler.
    DeclareHolyWar { target_deity_id: u32 },
    /// Zayıflamış Tanrıyı Mühürle: Evren hâkimiyetini yitirmiş bir rakibi mühürler.
    SealWeakenedDeity { target_deity_id: u32 },
    /// Rakip Aşkınlık Ritüelini Sabote Et: Rakip tanrının ritüel ilerlemesini -%20 düşürür.
    DisruptRivalAscension { target_deity_id: u32 },
    /// Aşkınlık Ritüelini İlerlet: Aşkınlık zaferi için ruh ve kozmik öz kanalize eder (+%10).
    AdvanceAscensionRitual,
    /// Evrene Odaklan: Seçili evreni ilahi odak altına alır (+%25 ibadet geliri ve istikrar desteği).
    FocusUniverse { universe_id: Option<u32> },
    /// Kozmik İkilem Kararı Ver: Aktif kozmik olaya ilahi yanıt seçer.
    ResolveDilemma { choose_first: bool },
    /// Uygarlıkları Aydınlat ve Bilimsel Kalkanı Çöz: Evrendeki uygarlıkların kalkanını çözer, isyanları dindirir ve inançlarını yükseltir.
    EnlightenCivilizations { universe_id: u32 },
    /// Evren Dokusunu Dönüştür: Evrenin uzmanlık dokusunu dönüştürür, ruh potansiyeli ve kozmik öz zenginliğini kalıcı artırır.
    ReshapeUniverseDomain { universe_id: u32 },
    /// Kozmik Rezonans Başlat: Evrenin ortam enerjisini kanalize ederek ruh üretir ve açık geçitlerden komşulara nüfuz yayar.
    ChannelAmbientEnergy { universe_id: u32 },
    /// Ruh Sunusu: Biriken ruhları kutsayarak Nüfuza dönüştürür (bekleme süreli, artan ruh bedelli).
    ConsecrateSouls,
    /// İmza Mucizesi: Tanrının arketipine özgü, bekleme süreli eşsiz yeteneği.
    InvokeSignatureMiracle {
        universe_id: Option<u32>,
        target_deity_id: Option<u32>,
    },
}

impl DivineAction {
    /// Short Turkish name of the action, as the buttons call it.
    pub fn label_tr(&self) -> &'static str {
        match self {
            Self::SpreadProphecy { .. } => "Kehanet Yay",
            Self::HarvestSouls { .. } => "Ruh Hasadı",
            Self::BestowMiracle { .. } => "Mucize Bahşet",
            Self::SeedLifeAndOrder { .. } => "Tohumla",
            Self::StabilizeReality { .. } => "Gerçeği Onar",
            Self::ExtractCosmicEssence { .. } => "Öz Çıkar",
            Self::SmiteRivalInfluence { .. } => "Rakip Vur",
            Self::InciteRebellion { .. } => "İsyan",
            Self::OpenGateway { .. } => "Geçit Aç",
            Self::CloseGateway { .. } => "Geçit Kapat",
            Self::ScoutRegion { .. } => "Keşif",
            Self::UnlockPower { .. } => "Güç Aç",
            Self::OfferDiplomaticPact { .. } => "Pakt Öner",
            Self::SendDivineGift { .. } => "Ruh Armağanı",
            Self::DemandTribute { .. } => "Haraç İste",
            Self::DeclareHolyWar { .. } => "Kutsal Savaş",
            Self::SealWeakenedDeity { .. } => "Mühürle",
            Self::DisruptRivalAscension { .. } => "Ritüeli Boz",
            Self::AdvanceAscensionRitual => "Ritüeli İlerlet",
            Self::FocusUniverse { .. } => "Odaklan",
            Self::ResolveDilemma { .. } => "İkilem Kararı",
            Self::EnlightenCivilizations { .. } => "Aydınlat",
            Self::ReshapeUniverseDomain { .. } => "Evreni Biçimlendir",
            Self::ChannelAmbientEnergy { .. } => "Rezonans",
            Self::ConsecrateSouls => "Ruh Sunusu",
            Self::InvokeSignatureMiracle { .. } => "İmza Mucizesi",
        }
    }

    /// The universe this action reaches into when it is aimed at territory the
    /// actor does not hold yet; these actions pay the expansion surcharge.
    pub fn expansion_target(&self) -> Option<u32> {
        match *self {
            Self::SpreadProphecy { universe_id }
            | Self::SmiteRivalInfluence { universe_id, .. }
            | Self::InciteRebellion { universe_id }
            | Self::EnlightenCivilizations { universe_id } => Some(universe_id),
            _ => None,
        }
    }

    /// Returns `Some(universe_id)` if this action requires the actor deity to be the dominant deity
    /// ("söz ve güç sahibi") in that universe.
    pub fn requires_dominion_in(&self) -> Option<u32> {
        match *self {
            Self::HarvestSouls { universe_id }
            | Self::BestowMiracle { universe_id }
            | Self::SeedLifeAndOrder { universe_id }
            | Self::StabilizeReality { universe_id }
            | Self::ExtractCosmicEssence { universe_id }
            | Self::ScoutRegion { universe_id }
            | Self::EnlightenCivilizations { universe_id }
            | Self::ReshapeUniverseDomain { universe_id }
            | Self::ChannelAmbientEnergy { universe_id }
            | Self::CloseGateway {
                from_universe_id: universe_id,
                ..
            } => Some(universe_id),
            Self::FocusUniverse {
                universe_id: Some(u_id),
            } => Some(u_id),
            _ => None,
        }
    }

    pub fn base_cost(&self, deity: &Deity) -> Resources {
        let gw_discount = if deity.has_power(PowerId::GatewayMastery) {
            2
        } else {
            1
        };
        let anchor_discount = if deity.has_power(PowerId::RealityAnchor) {
            2
        } else {
            1
        };
        let astral_discount = if deity.has_power(PowerId::AstralSight) {
            2
        } else {
            1
        };
        let stage = (deity.ascension_progress / TRANSCENDENCE_STEP_GAIN).floor() as i64;

        match self {
            Self::SpreadProphecy { .. } => Resources::new(20, 25, 0),
            Self::HarvestSouls { .. } => Resources::new(0, 25, 0),
            Self::BestowMiracle { .. } => Resources::new(60, 25, 0),
            Self::SeedLifeAndOrder { .. } => Resources::new(110, 40, 25),
            Self::StabilizeReality { .. } => Resources::new(
                85 / anchor_discount,
                35 / anchor_discount,
                20 / anchor_discount,
            ),
            Self::ExtractCosmicEssence { .. } => Resources::new(65, 25, 0),
            Self::SmiteRivalInfluence { .. } => Resources::new(75, 35, 10),
            Self::InciteRebellion { .. } => Resources::new(30, 40, 0),
            Self::OpenGateway { .. } => {
                Resources::new(40 / gw_discount, 20 / gw_discount, 10 / gw_discount)
            }
            Self::CloseGateway { .. } => {
                Resources::new(25 / gw_discount, 15 / gw_discount, 5 / gw_discount)
            }
            Self::ScoutRegion { .. } => {
                Resources::new(20 / astral_discount, 20 / astral_discount, 0)
            }
            Self::UnlockPower { power } => deity.power_cost(*power),
            Self::OfferDiplomaticPact { .. } => Resources::new(35, 45, 0),
            Self::SendDivineGift { .. } => Resources::new(70, 0, 5),
            Self::DemandTribute { .. } => Resources::new(20, 35, 0),
            Self::DeclareHolyWar { .. } => Resources::new(60, 40, 10),
            Self::SealWeakenedDeity { .. } => Resources::new(600, 280, 150),
            Self::DisruptRivalAscension { .. } => Resources::new(220, 110, 45),
            Self::AdvanceAscensionRitual => {
                Resources::new(450 + stage * 45, 140 + stage * 15, 60 + stage * 8)
            }
            Self::EnlightenCivilizations { .. } => Resources::new(35, 20, 0),
            Self::ReshapeUniverseDomain { .. } => Resources::new(
                55 / anchor_discount,
                25 / anchor_discount,
                20 / anchor_discount,
            ),
            Self::ChannelAmbientEnergy { .. } => Resources::new(0, 30, 10),
            // The real price depends on the domain and the hoard: see
            // `SimulationState::consecrate_souls_terms`.
            Self::ConsecrateSouls => Resources::new(500, 0, 0),
            Self::InvokeSignatureMiracle { .. } => deity.signature().cost(),
            Self::FocusUniverse { .. } | Self::ResolveDilemma { .. } => Resources::ZERO,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimulationConfig {
    pub seed: u64,
    pub universe_count: usize,
    pub rival_deity_count: usize,
    pub game_mode: GameMode,
    pub difficulty: DifficultyLevel,
    pub player_name: String,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self {
            seed: 42_026,
            universe_count: DEFAULT_UNIVERSE_COUNT,
            rival_deity_count: DEFAULT_RIVAL_DEITY_COUNT,
            game_mode: GameMode::ScenarioCosmicAscension,
            difficulty: DifficultyLevel::Balanced,
            player_name: "Aethelgard".to_string(),
        }
    }
}

/// Complete, serializable, Bevy-independent simulation state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimulationState {
    pub config: SimulationConfig,
    pub tick: u64,
    pub rng: DeterministicRng,
    pub universes: Vec<Universe>,
    pub deities: Vec<Deity>,
    pub ledger: ResourceLedger,
    pub events: Vec<CosmicEvent>,
    pub next_event_id: u64,
    pub next_civ_id: u32,
    pub outcome: GameOutcome,
    /// Enables lower-frequency background updates on distant unobserved universes while preserving consistency.
    pub enable_background_optimization: bool,
    /// Current step of the interactive in-game tutorial questline.
    #[serde(default)]
    pub tutorial_step: TutorialStep,
    /// Universe currently under the player's direct cosmic focus (+25% devotion yield & stability support).
    #[serde(default)]
    pub focused_universe_id: Option<u32>,
    /// Active interactive cosmic dilemma awaiting player choice.
    #[serde(default)]
    pub active_dilemma: Option<CosmicDilemma>,
    /// Next simulation tick at which a randomized cosmic event will trigger (interval: 2..=6 ticks).
    #[serde(default)]
    pub next_random_event_tick: u64,
    /// Universe ID of the most recent random cosmic event (used for visual map beacon & quick jump).
    #[serde(default)]
    pub last_event_universe_id: Option<u32>,
    /// What changed for the player during the last turn (for the turn summary).
    #[serde(default)]
    pub last_turn_report: TurnReport,
    /// Player universes already announced as contested, so each risk is announced once.
    #[serde(default)]
    pub at_risk_universes: BTreeSet<u32>,
    /// How often the player used each action this game (Turkish label -> count).
    /// Local only; shown on the Victory tab and kept in the save for balancing.
    #[serde(default)]
    pub player_action_counts: BTreeMap<String, u32>,
}

impl SimulationState {
    pub fn new(config: SimulationConfig) -> Self {
        let mut rng = DeterministicRng::new(config.seed);
        let mut ledger = ResourceLedger::new(250);
        let mut next_civ_id = 1u32;

        // 1. Create Player Deity + 8 Rival Deities
        let mut deities = Self::generate_deities(&config, &mut rng, &mut ledger);

        // 2. Create 60 Universes across 4 concentric cosmic rings with 6 categories
        let mut universes = Self::generate_universes(
            config.universe_count.max(12),
            &mut rng,
            &mut next_civ_id,
            &deities,
        );

        // 3. Assign starting home universes and initial influence
        Self::assign_starting_positions(&mut universes, &mut deities, &mut rng);

        // 4. Record opening cosmic event
        let mut state = Self {
            config,
            tick: 0,
            rng,
            universes,
            deities,
            ledger,
            events: Vec::new(),
            next_event_id: 1,
            next_civ_id,
            outcome: GameOutcome::Ongoing,
            enable_background_optimization: true,
            tutorial_step: TutorialStep::Step1Prophecy,
            focused_universe_id: Some(0),
            active_dilemma: None,
            next_random_event_tick: 2,
            last_event_universe_id: None,
            player_action_counts: BTreeMap::new(),
            last_turn_report: TurnReport::default(),
            at_risk_universes: BTreeSet::new(),
        };

        state.push_event(
            Some(0),
            Some(PLAYER_DEITY_ID),
            CosmicEventKind::AscensionMilestone,
            EventSeverity::Positive,
            "Kozmik Uyanış",
            "Evrenler havuzunun merkezinde bilincin uyandı. Çevrendeki geçitler ve uygarlıklar ilahi iradeni bekliyor.",
        );

        state
    }

    /// Advances the cosmic simulation by one fixed timestep tick.
    ///
    /// The phase order below is part of the simulation contract: universe/civilization
    /// evolution, economy, cosmic events, rival decisions, diplomacy, then outcomes.
    /// Keep this order stable; changing it can change deterministic save replays and
    /// gameplay results even when the RNG seed is unchanged.
    pub fn step_tick(&mut self) {
        if !matches!(self.outcome, GameOutcome::Ongoing)
            && self.config.game_mode == GameMode::ScenarioCosmicAscension
        {
            return;
        }

        self.tick += 1;
        let held_before = self.player_dominated_set();

        self.phase_1_evolve_universes_and_civilizations();
        self.phase_2_resolve_economy_and_souls();
        self.phase_3_generate_cosmic_events();
        self.phase_4_run_rival_ai_decisions();
        self.phase_5_update_diplomacy_and_seals();
        self.phase_6_evaluate_victory_and_defeat();
        // Read-only bookkeeping for the player; draws no random numbers.
        self.record_turn_feedback(&held_before);
    }
}
