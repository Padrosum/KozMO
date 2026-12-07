//! Headless balance harness for KozMO.
//!
//! Plays many seeded sessions without graphics and reports outcome distributions,
//! end-state metrics and simulation cost per turn. Use it to ground balance changes
//! in data; it never changes rules.
//!
//! Policies: `passive` (never acts), `bot` (generalist), and path-focused `dom`,
//! `trans`, `creat` (`paths` runs all three). The game has no per-turn action
//! limit, so the skilled-player reference is `--actions 6 --reserve-after 2`:
//! up to six actions a turn, saving for the next power or ritual step after two.
//!
//! ```sh
//! cargo run --release -p dominion-sim --example balance -- --seeds 100 --policy all --actions 6 --reserve-after 2
//! cargo run --release -p dominion-sim --example balance -- --policy bot --difficulty grandmaster
//! cargo run --release -p dominion-sim --example balance -- --trace 3 --policy trans --difficulty balanced
//! ```

use dominion_sim::{
    DifficultyLevel, DivineAction, GameMode, GameOutcome, PowerId, PowerTree, Resources,
    SimulationConfig, SimulationState, VictoryPath, PLAYER_DEITY_ID,
};
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Policy {
    /// The player never acts: shows how the world evolves on its own.
    Passive,
    /// Greedy heuristic player that takes up to `ACTIONS_PER_TICK` actions a turn.
    Bot,
    /// Bot that plays only for Dominion (expand, smite, seal).
    Dominion,
    /// Bot that plays only for Transcendence (powers and the ritual).
    Transcendence,
    /// Bot that plays only for Creation (creation tree, reshape, stability).
    Creation,
}

impl Policy {
    fn name(self) -> &'static str {
        match self {
            Self::Passive => "passive",
            Self::Bot => "bot",
            Self::Dominion => "dom",
            Self::Transcendence => "trans",
            Self::Creation => "creat",
        }
    }
}

struct Options {
    seeds: u64,
    ticks: u64,
    policies: Vec<Policy>,
    difficulties: Vec<DifficultyLevel>,
    /// Most actions the bot takes in one turn (the game itself has no limit).
    actions: usize,
    /// Actions per turn the bot takes freely before it starts saving for its next goal.
    reserve_after: usize,
    /// Print a per-10-turn trace of one seed instead of the summary table.
    trace: Option<u64>,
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
        trace: None,
        actions: 3,
        reserve_after: 3,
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
                    "dom" => vec![Policy::Dominion],
                    "trans" => vec![Policy::Transcendence],
                    "creat" => vec![Policy::Creation],
                    "paths" => vec![Policy::Dominion, Policy::Transcendence, Policy::Creation],
                    "all" => vec![
                        Policy::Passive,
                        Policy::Bot,
                        Policy::Dominion,
                        Policy::Transcendence,
                        Policy::Creation,
                    ],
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
            "--reserve-after" => opts.reserve_after = value()?.parse().map_err(|e| format!("--reserve-after: {e}"))?,
            "--actions" => opts.actions = value()?.parse().map_err(|e| format!("--actions: {e}"))?,
            "--trace" => opts.trace = Some(value()?.parse().map_err(|e| format!("--trace: {e}"))?),
            "-h" | "--help" => {
                return Err(
                    "usage: balance [--seeds N] [--ticks N] [--policy passive|bot|dom|trans|creat|paths|all] [--actions N] [--reserve-after N] [--trace SEED] \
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
fn bot_candidates(state: &SimulationState, policy: Policy) -> Vec<DivineAction> {
    let me = PLAYER_DEITY_ID;
    let player = &state.deities[me as usize];
    let mut out = Vec::new();
    let live = || state.universes.iter().filter(|u| !u.is_destroyed);

    if state.active_dilemma.is_some() {
        out.push(DivineAction::ResolveDilemma { choose_first: true });
    }

    // Every competent player answers a rival ritual that is getting close.
    if let Some(rival) = state
        .deities
        .iter()
        .skip(1)
        .filter(|d| !d.is_sealed && d.ascension_progress >= 40.0)
        .max_by(|a, b| a.ascension_progress.total_cmp(&b.ascension_progress))
    {
        out.push(DivineAction::DisruptRivalAscension {
            target_deity_id: rival.id,
        });
    }

    // Defend owned universes where a rival is closing in.
    let mut threatened: Vec<_> = live()
        .filter(|u| u.is_dominated_by(me))
        .filter_map(|u| {
            let mine = u.influence_of(me);
            let rival = u
                .deity_influence
                .iter()
                .filter(|(&id, _)| id != me)
                .map(|(_, &v)| v)
                .fold(0.0_f32, f32::max);
            (mine - rival < 12.0).then_some((u.id, mine - rival))
        })
        .collect();
    threatened.sort_by(|a, b| a.1.total_cmp(&b.1));
    if let Some(&(id, _)) = threatened.first() {
        out.push(DivineAction::SpreadProphecy { universe_id: id });
    }

    let wants_tree = |p: PowerId| match policy {
        Policy::Creation => matches!(p.tree(), PowerTree::Creation | PowerTree::FaithDominion),
        _ => true,
    };
    let affordable = |p: &PowerId| player.can_unlock_power(*p);
    if let Some(power) = PowerId::ALL
        .into_iter()
        .filter(affordable)
        .find(|p| wants_tree(*p))
        .or_else(|| {
            // Transcendence needs breadth; the generalist takes anything.
            matches!(
                policy,
                Policy::Bot | Policy::Transcendence | Policy::Dominion
            )
            .then(|| PowerId::ALL.into_iter().find(affordable))
            .flatten()
        })
    {
        out.push(DivineAction::UnlockPower { power });
    }
    if matches!(policy, Policy::Bot | Policy::Transcendence) {
        out.push(DivineAction::AdvanceAscensionRitual);
    }
    if matches!(policy, Policy::Bot | Policy::Dominion) {
        for rival in state.deities.iter().skip(1).filter(|d| !d.is_sealed) {
            out.push(DivineAction::SealWeakenedDeity {
                target_deity_id: rival.id,
            });
        }
    }

    let mut owned: Vec<_> = live().filter(|u| u.is_dominated_by(me)).collect();
    owned.sort_by_key(|u| std::cmp::Reverse(u.soul_reservoir));

    if policy == Policy::Creation {
        for u in owned
            .iter()
            .filter(|u| u.has_full_allegiance(me) && u.shaped_by_deity != Some(me))
            .take(1)
        {
            out.push(DivineAction::ReshapeUniverseDomain { universe_id: u.id });
        }
        for u in owned
            .iter()
            .filter(|u| u.shaped_by_deity == Some(me) && u.stability < 78.0)
            .take(1)
        {
            out.push(DivineAction::StabilizeReality { universe_id: u.id });
            out.push(DivineAction::BestowMiracle { universe_id: u.id });
        }
        for u in owned
            .iter()
            .filter(|u| u.shaped_by_deity == Some(me) && !u.has_full_allegiance(me))
            .take(1)
        {
            out.push(DivineAction::SpreadProphecy { universe_id: u.id });
        }
    }

    // Expand: the discovered universe closest to flipping (smallest gap to its leader).
    let top_rival = |u: &dominion_sim::Universe| {
        u.deity_influence
            .iter()
            .filter(|(&id, _)| id != me)
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(&id, &v)| (id, v))
    };
    let gap =
        |u: &dominion_sim::Universe| top_rival(u).map_or(0.0, |(_, v)| v) - u.influence_of(me);
    let mut frontier: Vec<_> = live()
        .filter(|u| u.discovered_by_player && !u.is_dominated_by(me))
        .collect();
    // Prefer where we already have the most influence; break ties by the gap.
    frontier.sort_by(|a, b| {
        b.influence_of(me)
            .total_cmp(&a.influence_of(me))
            .then(gap(a).total_cmp(&gap(b)))
    });
    if frontier.len() < 4 {
        if let Some(u) = owned.first() {
            out.push(DivineAction::ScoutRegion { universe_id: u.id });
        }
    }
    for u in frontier.iter().take(2) {
        out.push(DivineAction::SpreadProphecy { universe_id: u.id });
    }
    if let Some(u) = frontier.first() {
        if let Some((rival, inf)) = top_rival(u) {
            if inf >= 40.0 && policy == Policy::Bot {
                out.push(DivineAction::SmiteRivalInfluence {
                    universe_id: u.id,
                    target_deity_id: rival,
                });
            }
        }
    }
    if let Some(u) = frontier.first() {
        out.push(DivineAction::InvokeSignatureMiracle {
            universe_id: Some(u.id),
            target_deity_id: None,
        });
    }

    // Exploit: harvest the richest owned reservoir, repair unstable holdings.
    if policy != Policy::Creation {
        if let Some(u) = owned.first() {
            out.push(DivineAction::HarvestSouls { universe_id: u.id });
        }
    }
    for u in owned.iter().filter(|u| u.stability < 50.0).take(1) {
        out.push(DivineAction::StabilizeReality { universe_id: u.id });
        out.push(DivineAction::SeedLifeAndOrder { universe_id: u.id });
    }
    if policy == Policy::Bot {
        for u in owned
            .iter()
            .filter(|u| u.has_full_allegiance(me) && u.shaped_by_deity != Some(me))
            .take(1)
        {
            out.push(DivineAction::ReshapeUniverseDomain { universe_id: u.id });
        }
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

/// The next goal purchase the bot is saving for: its next wanted power, or
/// the next ritual step for ritual-playing policies.
fn savings_goal(state: &SimulationState, policy: Policy) -> Option<Resources> {
    let me = PLAYER_DEITY_ID;
    let player = &state.deities[me as usize];
    let wanted = PowerId::ALL
        .into_iter()
        .filter(|p| !player.has_power(*p))
        .filter(|p| p.prerequisite().is_none_or(|pre| player.has_power(pre)))
        .find(|p| match policy {
            Policy::Creation => matches!(p.tree(), PowerTree::Creation | PowerTree::FaithDominion),
            _ => true,
        });
    let ritual = matches!(policy, Policy::Bot | Policy::Transcendence)
        && player.unlocked_powers.len() >= dominion_sim::TRANSCENDENCE_MIN_POWERS_TO_START;
    if ritual {
        Some(state.action_cost(me, &DivineAction::AdvanceAscensionRitual))
    } else {
        wanted.map(|p| player.power_cost(p))
    }
}

fn is_goal_action(action: &DivineAction) -> bool {
    matches!(
        action,
        DivineAction::UnlockPower { .. }
            | DivineAction::AdvanceAscensionRitual
            | DivineAction::SealWeakenedDeity { .. }
            | DivineAction::DisruptRivalAscension { .. }
            | DivineAction::ResolveDilemma { .. }
    )
}

/// Takes up to `limit` actions, re-planning after each one. Like a careful
/// player it keeps a reserve for its next goal: ordinary actions may not dip
/// below it, so spending more often does not starve powers and the ritual.
fn bot_turn(state: &mut SimulationState, policy: Policy, limit: usize, free: usize) -> usize {
    let mut taken = 0;
    while taken < limit {
        let reserve = savings_goal(state, policy).unwrap_or(Resources::ZERO);
        let acted = bot_candidates(state, policy).into_iter().any(|action| {
            // The first `free` actions of a turn are unrestricted; after them
            // the bot only spends what its next goal can spare.
            if !is_goal_action(&action) && taken >= free {
                let have = state.deities[PLAYER_DEITY_ID as usize].resources;
                let cost = state.action_cost(PLAYER_DEITY_ID, &action);
                let left = Resources::new(
                    have.souls - cost.souls,
                    have.influence - cost.influence,
                    have.cosmic_essence - cost.cosmic_essence,
                );
                if !left.can_afford(&reserve) {
                    return false;
                }
            }
            state.execute_action(PLAYER_DEITY_ID, action).is_ok()
        });
        if !acted {
            break;
        }
        taken += 1;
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
    /// Defeats by cause: rival transcendence, rival dominion, player eliminated.
    defeat_causes: [u64; 3],
    victory_ticks: Vec<u64>,
    defeat_ticks: Vec<u64>,
    /// Turn the first rival started its ascension ritual (runs where it happened).
    first_rival_ritual: Vec<u64>,
    final_powers: u64,
}

fn victory_index(path: VictoryPath) -> usize {
    match path {
        VictoryPath::Dominion => 0,
        VictoryPath::Transcendence => 1,
        VictoryPath::Creation => 2,
    }
}

fn run_session(
    config: SimulationConfig,
    policy: Policy,
    max_ticks: u64,
    limit: usize,
    free: usize,
    tally: &mut Tally,
) {
    let mut state = SimulationState::new(config);
    let mut ritual_seen = false;
    for _ in 0..max_ticks {
        if policy != Policy::Passive {
            tally.actions += bot_turn(&mut state, policy, limit, free) as u64;
        }
        let start = Instant::now();
        state.step_tick();
        tally.sim_nanos += start.elapsed().as_nanos();
        tally.sim_ticks += 1;
        if !ritual_seen
            && state
                .deities
                .iter()
                .skip(1)
                .any(|d| d.ascension_progress > 0.0)
        {
            ritual_seen = true;
            tally.first_rival_ritual.push(state.tick);
        }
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
            tally.victory_ticks.push(*tick);
        }
        GameOutcome::PlayerDefeat { tick, reason } => {
            tally.defeats += 1;
            tally.outcome_ticks.push(*tick);
            tally.defeat_ticks.push(*tick);
            let cause = if reason.contains("Aşkınlık") {
                0
            } else if reason.contains("hegemonya") {
                1
            } else {
                2
            };
            tally.defeat_causes[cause] += 1;
        }
    }
    let (dominated, full) = state.all_deity_universe_counts();
    tally.final_dominated += dominated[PLAYER_DEITY_ID as usize] as u64;
    tally.final_full += full[PLAYER_DEITY_ID as usize] as u64;
    tally.final_powers += state.deities[PLAYER_DEITY_ID as usize]
        .unlocked_powers
        .len() as u64;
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

fn trace_session(
    config: SimulationConfig,
    policy: Policy,
    max_ticks: u64,
    limit: usize,
    free: usize,
) {
    let mut state = SimulationState::new(config);
    for _ in 0..max_ticks {
        if policy != Policy::Passive {
            bot_turn(&mut state, policy, limit, free);
        }
        state.step_tick();
        let done = !matches!(state.outcome, GameOutcome::Ongoing);
        if state.tick.is_multiple_of(10) || done {
            let (dom, full) = state.all_deity_universe_counts();
            println!("-- turn {}", state.tick);
            for d in &state.deities {
                let i = d.id as usize;
                let r = d.resources;
                let inc = d.last_tick_income;
                println!(
                    "  {:<12} res {:>5}/{:>4}/{:>4} inc {:>4}/{:>3}/{:>3} dom {:>2} full {:>2} pow {:>2} asc {:>3.0}{}",
                    d.name, r.souls, r.influence, r.cosmic_essence, inc.souls, inc.influence,
                    inc.cosmic_essence, dom[i], full[i], d.unlocked_powers.len(), d.ascension_progress,
                    if d.is_sealed { " SEALED" } else { "" }
                );
            }
        }
        if done {
            println!("{:?}", state.outcome);
            break;
        }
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
    if let Some(seed) = opts.trace {
        for &difficulty in &opts.difficulties {
            for &policy in &opts.policies {
                println!(
                    "== {} {} seed {seed}",
                    difficulty_name(difficulty),
                    policy.name()
                );
                let config = SimulationConfig {
                    seed: 1_000 + seed * 7_919,
                    game_mode: GameMode::ScenarioCosmicAscension,
                    difficulty,
                    ..SimulationConfig::default()
                };
                trace_session(config, policy, opts.ticks, opts.actions, opts.reserve_after);
            }
        }
        return;
    }

    println!(
        "KozMO balance: {} seeds x {} max turns, scenario mode, up to {} actions/turn for bots",
        opts.seeds, opts.ticks, opts.actions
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
                run_session(
                    config,
                    policy,
                    opts.ticks,
                    opts.actions,
                    opts.reserve_after,
                    &mut tally,
                );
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
            let m = |v: &mut Vec<u64>| median(v).map_or_else(|| "-".to_string(), |t| t.to_string());
            println!(
                "{:<21} win turn {} | loss turn {} | losses: rival ascension {} / rival dominion {} / eliminated {} | first rival ritual {} ({} runs) | powers {:.1}",
                "",
                m(&mut tally.victory_ticks),
                m(&mut tally.defeat_ticks),
                tally.defeat_causes[0],
                tally.defeat_causes[1],
                tally.defeat_causes[2],
                m(&mut tally.first_rival_ritual),
                tally.first_rival_ritual.len(),
                tally.final_powers as f64 / runs as f64,
            );
        }
    }
    println!(
        "\ndom/full = player's dominated / full-allegiance universes at the end; \
         rival = strongest rival's dominated universes; us/turn = step_tick cost only."
    );
}
