//! Golden replay and invariant tests.
//!
//! These tests lock the exact simulation outcome of scripted play sessions so that
//! refactors (module extraction, cleanup) can prove they preserve behavior. If a
//! golden fingerprint changes, the change altered gameplay or save output; that is
//! only acceptable for an intentional, documented rule change. Regenerate with:
//!
//! ```sh
//! KOZMO_PRINT_GOLDEN=1 cargo test -p dominion-sim --test golden_replay_tests -- --nocapture
//! ```

use dominion_sim::{
    DifficultyLevel, DivineAction, GameMode, GameOutcome, PowerId, SimulationConfig,
    SimulationState, PLAYER_DEITY_ID,
};

/// 64-bit FNV-1a: tiny, dependency-free and stable across platforms and Rust versions.
struct Fnv1a(u64);

impl Fnv1a {
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 ^= u64::from(*byte);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
}

fn first_universe_where(
    state: &SimulationState,
    predicate: impl Fn(&dominion_sim::Universe) -> bool,
) -> u32 {
    state
        .universes
        .iter()
        .find(|u| predicate(u))
        .map_or(0, |u| u.id)
}

/// Deterministic scripted player: cycles through every action family so that
/// success and error paths of `execute_action` both contribute to the fingerprint.
fn scripted_player_action(state: &SimulationState, step: u64) -> DivineAction {
    let own = first_universe_where(state, |u| u.is_dominated_by(PLAYER_DEITY_ID));
    let frontier = first_universe_where(state, |u| {
        u.discovered_by_player && !u.is_dominated_by(PLAYER_DEITY_ID)
    });
    let rival = 1 + (step as u32 % (state.deities.len() as u32 - 1));
    let gateway_target = state.universes[own as usize]
        .gateways
        .first()
        .map_or(frontier, |g| g.target_universe_id);
    let power = PowerId::ALL[(step as usize / 3) % PowerId::ALL.len()];

    match step % 26 {
        0 => DivineAction::SpreadProphecy {
            universe_id: frontier,
        },
        1 => DivineAction::HarvestSouls { universe_id: own },
        2 => DivineAction::BestowMiracle { universe_id: own },
        3 => DivineAction::SeedLifeAndOrder { universe_id: own },
        4 => DivineAction::StabilizeReality { universe_id: own },
        5 => DivineAction::ExtractCosmicEssence {
            universe_id: frontier,
        },
        6 => DivineAction::SmiteRivalInfluence {
            universe_id: frontier,
            target_deity_id: rival,
        },
        7 => DivineAction::InciteRebellion {
            universe_id: frontier,
        },
        8 => DivineAction::OpenGateway {
            from_universe_id: own,
            to_universe_id: gateway_target,
        },
        9 => DivineAction::ScoutRegion { universe_id: own },
        10 => DivineAction::UnlockPower { power },
        11 => DivineAction::OfferDiplomaticPact {
            target_deity_id: rival,
        },
        12 => DivineAction::SendDivineGift {
            target_deity_id: rival,
        },
        13 => DivineAction::DemandTribute {
            target_deity_id: rival,
        },
        14 => DivineAction::DeclareHolyWar {
            target_deity_id: rival,
        },
        15 => DivineAction::SealWeakenedDeity {
            target_deity_id: rival,
        },
        16 => DivineAction::DisruptRivalAscension {
            target_deity_id: rival,
        },
        17 => DivineAction::AdvanceAscensionRitual,
        18 => DivineAction::FocusUniverse {
            universe_id: Some(own),
        },
        19 => DivineAction::ResolveDilemma {
            choose_first: step % 48 < 24,
        },
        20 => DivineAction::EnlightenCivilizations {
            universe_id: frontier,
        },
        21 => DivineAction::ReshapeUniverseDomain { universe_id: own },
        22 => DivineAction::ChannelAmbientEnergy { universe_id: own },
        23 => DivineAction::InvokeSignatureMiracle {
            universe_id: Some(own),
            target_deity_id: None,
        },
        24 => DivineAction::ConsecrateSouls,
        _ => DivineAction::CloseGateway {
            from_universe_id: own,
            to_universe_id: gateway_target,
        },
    }
}

/// Plays `ticks` turns with two scripted actions per turn and returns a fingerprint
/// of every action result plus the final serialized state.
fn scripted_session_fingerprint(config: SimulationConfig, ticks: u64) -> (u64, SimulationState) {
    let mut state = SimulationState::new(config);
    let mut hasher = Fnv1a::new();
    for tick in 0..ticks {
        for sub in 0..2 {
            let action = scripted_player_action(&state, tick * 2 + sub);
            let result = state.execute_action(PLAYER_DEITY_ID, action);
            if std::env::var_os("KOZMO_PRINT_GOLDEN").is_some() && result.is_ok() {
                println!("ok tick {tick}: {}", result.as_deref().unwrap_or_default());
            }
            hasher.write(format!("{result:?}").as_bytes());
        }
        state.step_tick();
    }
    let json = serde_json::to_string(&state).expect("simulation state serializes");
    hasher.write(json.as_bytes());
    (hasher.0, state)
}

fn golden_configs() -> Vec<(&'static str, SimulationConfig)> {
    vec![
        ("default", SimulationConfig::default()),
        (
            "story-sandbox",
            SimulationConfig {
                seed: 7,
                game_mode: GameMode::SandboxEndlessPool,
                difficulty: DifficultyLevel::Story,
                ..SimulationConfig::default()
            },
        ),
        (
            "grandmaster",
            SimulationConfig {
                seed: 9_001_337,
                difficulty: DifficultyLevel::Grandmaster,
                ..SimulationConfig::default()
            },
        ),
    ]
}

const GOLDEN_TICKS: u64 = 150;

/// Fingerprints re-recorded for Faz 4.1 (signature miracles: an intentional rule change).
/// See module docs before editing.
/// Re-recorded for Faz 9 (balance): escalating power prices, ritual cooldown,
/// expansion surcharge, overextension, persistent difficulty, focused rival
/// targeting and the new turn report / at-risk fields in the save.
/// Re-recorded for Faz 10 (balance): ConsecrateSouls (soul-to-influence rite),
/// dominion-focused rival archetypes (border expansion, rival-vs-rival sealing,
/// rising hegemon tempo) and RivalDominion threats.
/// Re-recorded for ledger labels (no rule change): Soul Offering influence gets
/// its own source, scouting its own expenditure, and the ledger keeps
/// player-only totals. The 100-seed balance table was identical before/after.
/// Re-recorded for Faz 11 (rule change): the Soul Offering offers a share of
/// the hoard instead of growing with each use. Grandmaster re-recorded again
/// for its rival income multiplier (1.3 -> 1.15).
/// Re-recorded for the player action counter in the save (no rule change; the
/// 50-seed balance table was identical before/after).
const GOLDEN_FINGERPRINTS: [(&str, u64); 3] = [
    ("default", 0x0e832a1f7fa390b0),
    ("story-sandbox", 0x2e8e30c55a11e352),
    ("grandmaster", 0x6b2356f42d210474),
];

#[test]
fn test_scripted_sessions_match_golden_fingerprints() {
    let print = std::env::var_os("KOZMO_PRINT_GOLDEN").is_some();
    let mut mismatches = Vec::new();
    for ((name, config), (golden_name, expected)) in
        golden_configs().into_iter().zip(GOLDEN_FINGERPRINTS)
    {
        assert_eq!(name, golden_name);
        let (actual, _) = scripted_session_fingerprint(config, GOLDEN_TICKS);
        if print {
            println!("    (\"{name}\", 0x{actual:016x}),");
        }
        if actual != expected {
            mismatches.push(format!(
                "{name}: expected 0x{expected:016x}, got 0x{actual:016x}"
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "Simulation behavior changed:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn test_scripted_sessions_are_repeatable() {
    for (_, config) in golden_configs() {
        let (a, _) = scripted_session_fingerprint(config.clone(), 40);
        let (b, _) = scripted_session_fingerprint(config, 40);
        assert_eq!(a, b);
    }
}

#[test]
fn test_save_roundtrip_mid_session_preserves_future_replay() {
    let config = SimulationConfig {
        seed: 55_555,
        ..SimulationConfig::default()
    };
    let (_, mut original) = scripted_session_fingerprint(config, 30);
    let text = dominion_sim::serialize_save(&original).expect("save serializes");
    let mut restored = dominion_sim::deserialize_save(&text)
        .expect("save deserializes")
        .state;

    for _ in 0..40 {
        original.step_tick();
        restored.step_tick();
    }
    assert_eq!(original, restored);
}

#[test]
fn test_invariants_hold_across_scripted_sessions() {
    for (name, config) in golden_configs() {
        let mut state = SimulationState::new(config);
        for tick in 0..GOLDEN_TICKS {
            for sub in 0..2 {
                let action = scripted_player_action(&state, tick * 2 + sub);
                let _ = state.execute_action(PLAYER_DEITY_ID, action);
            }
            state.step_tick();

            for deity in &state.deities {
                let r = deity.resources;
                assert!(
                    r.souls >= 0 && r.influence >= 0 && r.cosmic_essence >= 0,
                    "{name} tick {}: deity {} has negative resources {r:?}",
                    state.tick,
                    deity.id
                );
            }
            for universe in &state.universes {
                assert!(
                    (0.0..=100.0).contains(&universe.stability),
                    "{name} tick {}: universe {} stability {} out of range",
                    state.tick,
                    universe.id,
                    universe.stability
                );
                assert!(universe.soul_reservoir >= 0);
                for gateway in &universe.gateways {
                    assert!((gateway.target_universe_id as usize) < state.universes.len());
                }
            }
            if !matches!(state.outcome, GameOutcome::Ongoing)
                && state.config.game_mode == GameMode::ScenarioCosmicAscension
            {
                break;
            }
        }
    }
}
