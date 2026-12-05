//! Headless balance harness for KozMO.
//!
//! Plays many seeded sessions without graphics and reports outcome distributions,
//! end-state metrics and simulation cost per turn. Use it to ground balance changes
//! in data; it never changes rules.
//!
//! ```sh
//! cargo run --release -p dominion-sim --example balance -- --seeds 100 --ticks 600
//! cargo run --release -p dominion-sim --example balance -- --policy bot --difficulty grandmaster
//! ```

use dominion_sim::{
    DifficultyLevel, DivineAction, GameMode, GameOutcome, PowerId, SimulationConfig,
    SimulationState, VictoryPath, PLAYER_DEITY_ID,
};
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Policy {
    /// The player never acts: shows how the world evolves on its own.
    Passive,
    /// Greedy heuristic player that takes up to `ACTIONS_PER_TICK` actions a turn.
    Bot,
}

impl Policy {
    fn name(self) -> &'static str {
        match self {
            Self::Passive => "passive",
            Self::Bot => "bot",
        }
    }
}

const ACTIONS_PER_TICK: usize = 3;

struct Options {
    seeds: u64,
    ticks: u64,
    policies: Vec<Policy>,
    difficulties: Vec<DifficultyLevel>,
}

fn parse_args() -> Result<Options, String> {
    let mut opts = Options {
        seeds: 50,
        ticks: 600,
        policies: vec![Policy::Passive, Policy::Bot],
        difficulties: vec![
            DifficultyLevel::Story,
            DifficultyLevel::Balanced,
            DifficultyLevel::Grandmaster,
        ],
    };
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or(format!("{flag} needs a value"));
        match flag.as_str() {
            "--seeds" => opts.seeds = value()?.parse().map_err(|e| format!("--seeds: {e}"))?,
            "--ticks" => opts.ticks = value()?.parse().map_err(|e| format!("--ticks: {e}"))?,
            "--policy" => {
                opts.policies = match value()?.as_str() {
                    "passive" => vec![Policy::Passive],
                    "bot" => vec![Policy::Bot],
                    "all" => vec![Policy::Passive, Policy::Bot],
                    other => return Err(format!("unknown policy {other}")),
                }
            }
            "--difficulty" => {
                opts.difficulties = match value()?.as_str() {
                    "story" => vec![DifficultyLevel::Story],
                    "balanced" => vec![DifficultyLevel::Balanced],
                    "grandmaster" => vec![DifficultyLevel::Grandmaster],
                    "all" => opts.difficulties.clone(),
                    other => return Err(format!("unknown difficulty {other}")),
                }
            }
            "-h" | "--help" => {
                return Err(
                    "usage: balance [--seeds N] [--ticks N] [--policy passive|bot|all] \
                     [--difficulty story|balanced|grandmaster|all]"
                        .to_string(),
                )
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(opts)
}

/// Candidate actions in priority order; the bot executes the first ones that succeed.
fn bot_candidates(state: &SimulationState) -> Vec<DivineAction> {
    let me = PLAYER_DEITY_ID;
    let player = &state.deities[me as usize];
    let mut out = Vec::new();

    if state.active_dilemma.is_some() {
        out.push(DivineAction::ResolveDilemma { choose_first: true });
    }
    if let Some(power) = PowerId::ALL
        .into_iter()
        .find(|p| player.can_unlock_power(*p) && player.resources.can_afford(&p.unlock_cost()))
    {
        out.push(DivineAction::UnlockPower { power });
    }
    out.push(DivineAction::AdvanceAscensionRitual);
    for rival in state.deities.iter().skip(1).filter(|d| !d.is_sealed) {
        out.push(DivineAction::SealWeakenedDeity {
            target_deity_id: rival.id,
        });
    }

    let live = || state.universes.iter().filter(|u| !u.is_destroyed);

    // Expand: the discovered universe where we are closest to becoming dominant.
    let mut frontier: Vec<_> = live()
        .filter(|u| u.discovered_by_player && !u.is_dominated_by(me))
        .collect();
    frontier.sort_by(|a, b| b.influence_of(me).total_cmp(&a.influence_of(me)));
    for u in frontier.iter().take(2) {
        out.push(DivineAction::SpreadProphecy { universe_id: u.id });
    }
    if let Some(u) = frontier.first() {
        out.push(DivineAction::InvokeSignatureMiracle {
            universe_id: Some(u.id),
            target_deity_id: None,
        });
    }

    // Exploit: harvest the richest owned reservoir, repair unstable holdings.
    let mut owned: Vec<_> = live().filter(|u| u.is_dominated_by(me)).collect();
    owned.sort_by_key(|u| std::cmp::Reverse(u.soul_reservoir));
    if let Some(u) = owned.first() {
        out.push(DivineAction::HarvestSouls { universe_id: u.id });
    }
    for u in owned.iter().filter(|u| u.stability < 50.0).take(1) {
        out.push(DivineAction::StabilizeReality { universe_id: u.id });
        out.push(DivineAction::SeedLifeAndOrder { universe_id: u.id });
    }
    for u in owned
        .iter()
        .filter(|u| u.has_full_allegiance(me) && u.shaped_by_deity != Some(me))
        .take(1)
    {
        out.push(DivineAction::ReshapeUniverseDomain { universe_id: u.id });
    }
    if let Some(u) = frontier.first() {
        out.push(DivineAction::EnlightenCivilizations { universe_id: u.id });
    }

    // Explore: open the first closed gateway leading out of our territory.
    for u in &owned {
        if let Some(g) = u
            .gateways
            .iter()
            .find(|g| !u.has_open_gateway_to(g.target_universe_id))
        {
            out.push(DivineAction::OpenGateway {
                from_universe_id: u.id,
                to_universe_id: g.target_universe_id,
            });
            break;
        }
    }
    if let Some(u) = owned.first() {
        out.push(DivineAction::ScoutRegion { universe_id: u.id });
    }
    out
}

fn bot_turn(state: &mut SimulationState) -> usize {
    let mut taken = 0;
    for action in bot_candidates(state) {
        if taken == ACTIONS_PER_TICK {
            break;
        }
        if state.execute_action(PLAYER_DEITY_ID, action).is_ok() {
            taken += 1;
        }
    }
    taken
}

#[derive(Default)]
struct Tally {
    runs: u64,
    victories: [u64; 3],
    defeats: u64,
    ongoing: u64,
    outcome_ticks: Vec<u64>,
    actions: u64,
    final_dominated: u64,
    final_full: u64,
    best_rival_dominated: u64,
    sim_ticks: u64,
    sim_nanos: u128,
}

fn victory_index(path: VictoryPath) -> usize {
    match path {
        VictoryPath::Dominion => 0,
        VictoryPath::Transcendence => 1,
        VictoryPath::Creation => 2,
    }
}

fn run_session(config: SimulationConfig, policy: Policy, max_ticks: u64, tally: &mut Tally) {
    let mut state = SimulationState::new(config);
    for _ in 0..max_ticks {
        if policy == Policy::Bot {
            tally.actions += bot_turn(&mut state) as u64;
        }
        let start = Instant::now();
        state.step_tick();
        tally.sim_nanos += start.elapsed().as_nanos();
        tally.sim_ticks += 1;
        if !matches!(state.outcome, GameOutcome::Ongoing) {
            break;
        }
    }

    tally.runs += 1;
    match &state.outcome {
        GameOutcome::Ongoing => tally.ongoing += 1,
        GameOutcome::PlayerVictory { path, tick, .. } => {
            tally.victories[victory_index(*path)] += 1;
            tally.outcome_ticks.push(*tick);
        }
        GameOutcome::PlayerDefeat { tick, .. } => {
            tally.defeats += 1;
            tally.outcome_ticks.push(*tick);
        }
    }
    let (dominated, full) = state.all_deity_universe_counts();
    tally.final_dominated += dominated[PLAYER_DEITY_ID as usize] as u64;
    tally.final_full += full[PLAYER_DEITY_ID as usize] as u64;
    tally.best_rival_dominated += dominated.iter().skip(1).copied().max().unwrap_or(0) as u64;
}

fn pct(n: u64, d: u64) -> f64 {
    if d == 0 {
        0.0
    } else {
        100.0 * n as f64 / d as f64
    }
}

fn median(values: &mut [u64]) -> Option<u64> {
    values.sort_unstable();
    values.get(values.len() / 2).copied()
}

fn difficulty_name(d: DifficultyLevel) -> &'static str {
    match d {
        DifficultyLevel::Story => "story",
        DifficultyLevel::Balanced => "balanced",
        DifficultyLevel::Grandmaster => "grandmaster",
    }
}

fn main() {
    let opts = match parse_args() {
        Ok(opts) => opts,
        Err(msg) => {
            eprintln!("{msg}");
            std::process::exit(2);
        }
    };

    println!(
        "KozMO balance: {} seeds x {} max turns, scenario mode, {} actions/turn for bot",
        opts.seeds, opts.ticks, ACTIONS_PER_TICK
    );
    println!(
        "{:<12} {:<8} {:>6} {:>6} {:>6} {:>7} {:>8} {:>8} {:>7} {:>6} {:>6} {:>6} {:>8} {:>8}",
        "difficulty",
        "policy",
        "dom%",
        "trans%",
        "creat%",
        "defeat%",
        "ongoing%",
        "med.turn",
        "act/t",
        "dom",
        "full",
        "rival",
        "us/turn",
        "runs"
    );

    for &difficulty in &opts.difficulties {
        for &policy in &opts.policies {
            let mut tally = Tally::default();
            for seed in 0..opts.seeds {
                let config = SimulationConfig {
                    seed: 1_000 + seed * 7_919,
                    game_mode: GameMode::ScenarioCosmicAscension,
                    difficulty,
                    ..SimulationConfig::default()
                };
                run_session(config, policy, opts.ticks, &mut tally);
            }
            let runs = tally.runs.max(1);
            let med =
                median(&mut tally.outcome_ticks).map_or_else(|| "-".to_string(), |t| t.to_string());
            println!(
                "{:<12} {:<8} {:>6.1} {:>6.1} {:>6.1} {:>7.1} {:>8.1} {:>8} {:>7.2} {:>6.1} {:>6.1} {:>6.1} {:>8.1} {:>8}",
                difficulty_name(difficulty),
                policy.name(),
                pct(tally.victories[0], runs),
                pct(tally.victories[1], runs),
                pct(tally.victories[2], runs),
                pct(tally.defeats, runs),
                pct(tally.ongoing, runs),
                med,
                tally.actions as f64 / tally.sim_ticks.max(1) as f64,
                tally.final_dominated as f64 / runs as f64,
                tally.final_full as f64 / runs as f64,
                tally.best_rival_dominated as f64 / runs as f64,
                tally.sim_nanos as f64 / 1_000.0 / tally.sim_ticks.max(1) as f64,
                tally.runs,
            );
        }
    }
    println!(
        "\ndom/full = player's dominated / full-allegiance universes at the end; \
         rival = strongest rival's dominated universes; us/turn = step_tick cost only."
    );
}
