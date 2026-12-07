//! Faz 9 balance rules: escalating power prices, the ritual cooldown, expansion
//! surcharge, overextension, persistent difficulty and player feedback.

use dominion_sim::{
    overextension_yield_mult, DifficultyLevel, DivineAction, EventSeverity, GameMode, PowerId,
    SimulationConfig, SimulationState, Threat, EXPANSION_COST_PERCENT_PER_UNIVERSE,
    OVEREXTENSION_FREE_UNIVERSES, PLAYER_DEITY_ID, POWER_COST_GROWTH_PERCENT,
    TRANSCENDENCE_STEP_COOLDOWN,
};

fn rich_sim() -> SimulationState {
    let mut sim = SimulationState::new(SimulationConfig::default());
    let res = &mut sim.player_deity_mut().resources;
    res.souls = 100_000;
    res.influence = 100_000;
    res.cosmic_essence = 100_000;
    sim
}

#[test]
fn power_price_grows_with_every_unlocked_power() {
    let mut sim = rich_sim();
    let base = PowerId::VoiceOfProphecy.unlock_cost();
    assert_eq!(
        sim.player_deity().power_cost(PowerId::VoiceOfProphecy),
        base
    );

    sim.execute_action(
        PLAYER_DEITY_ID,
        DivineAction::UnlockPower {
            power: PowerId::GenesisSpark,
        },
    )
    .unwrap();
    let grown = sim.player_deity().power_cost(PowerId::VoiceOfProphecy);
    assert_eq!(
        grown.influence,
        base.influence * (100 + POWER_COST_GROWTH_PERCENT) / 100
    );
    assert_eq!(
        DivineAction::UnlockPower {
            power: PowerId::VoiceOfProphecy
        }
        .base_cost(sim.player_deity()),
        grown,
        "the action price and the shown price must agree"
    );
}

#[test]
fn ritual_steps_wait_for_the_cooldown() {
    let mut sim = rich_sim();
    for p in [
        PowerId::GenesisSpark,
        PowerId::VoiceOfProphecy,
        PowerId::SoulSiphon,
        PowerId::AstralSight,
    ] {
        sim.execute_action(PLAYER_DEITY_ID, DivineAction::UnlockPower { power: p })
            .unwrap();
    }
    for u in sim.universes.iter_mut().take(3) {
        u.deity_influence.clear();
        u.add_influence(PLAYER_DEITY_ID, 80.0);
    }
    let step = DivineAction::AdvanceAscensionRitual;
    sim.execute_action(PLAYER_DEITY_ID, step.clone()).unwrap();
    assert!(sim.execute_action(PLAYER_DEITY_ID, step.clone()).is_err());
    assert_eq!(
        sim.player_deity().ascension_cooldown_remaining(sim.tick),
        TRANSCENDENCE_STEP_COOLDOWN
    );
    sim.tick += TRANSCENDENCE_STEP_COOLDOWN;
    sim.execute_action(PLAYER_DEITY_ID, step).unwrap();
    assert_eq!(sim.player_deity().ascension_progress, 20.0);
}

#[test]
fn reaching_into_foreign_universes_costs_more_for_large_domains() {
    let sim = rich_sim();
    let target = sim
        .universes
        .iter()
        .find(|u| !u.is_dominated_by(PLAYER_DEITY_ID) && !u.is_destroyed)
        .map(|u| u.id)
        .unwrap();
    let prophecy = DivineAction::SpreadProphecy {
        universe_id: target,
    };
    let base = prophecy.base_cost(sim.player_deity());
    let held = sim.dominated_universe_count(PLAYER_DEITY_ID) as i64;
    let expected = base.influence * (100 + EXPANSION_COST_PERCENT_PER_UNIVERSE * held) / 100;
    assert_eq!(
        sim.action_cost(PLAYER_DEITY_ID, &prophecy).influence,
        expected
    );

    // Prophecy inside your own universe pays no surcharge.
    let home = sim
        .universes
        .iter()
        .find(|u| u.is_dominated_by(PLAYER_DEITY_ID))
        .map(|u| u.id)
        .unwrap();
    let at_home = DivineAction::SpreadProphecy { universe_id: home };
    assert_eq!(
        sim.action_cost(PLAYER_DEITY_ID, &at_home),
        at_home.base_cost(sim.player_deity())
    );
}

#[test]
fn overextension_only_dilutes_past_the_free_size() {
    assert_eq!(overextension_yield_mult(0), 1.0);
    assert_eq!(overextension_yield_mult(OVEREXTENSION_FREE_UNIVERSES), 1.0);
    let mut last = 1.0;
    let mut total_last = 0.0;
    for held in OVEREXTENSION_FREE_UNIVERSES + 1..60 {
        let m = overextension_yield_mult(held);
        assert!(m < last, "yield multiplier must keep falling");
        let total = m * held as f32;
        assert!(
            total > total_last,
            "more territory must still mean more total income"
        );
        last = m;
        total_last = total;
    }
}

#[test]
fn difficulty_is_persistent_and_ordered() {
    use DifficultyLevel::*;
    assert!(Story.rival_income_mult() < Balanced.rival_income_mult());
    assert!(Balanced.rival_income_mult() < Grandmaster.rival_income_mult());
    assert!(Story.rival_decisions_per_six_turns() < Balanced.rival_decisions_per_six_turns());
    assert!(Balanced.rival_decisions_per_six_turns() < Grandmaster.rival_decisions_per_six_turns());
    assert!(Story.rival_focus_chance() < Grandmaster.rival_focus_chance());

    // Same cosmos, same turn: only the difficulty differs, and rival income follows it.
    let mut base = SimulationState::new(SimulationConfig {
        game_mode: GameMode::SandboxEndlessPool,
        ..SimulationConfig::default()
    });
    for _ in 0..10 {
        base.step_tick();
    }
    let rival_income = |difficulty| {
        let mut sim = base.clone();
        sim.config.difficulty = difficulty;
        sim.step_tick();
        sim.deities
            .iter()
            .skip(1)
            .map(|d| d.last_tick_income.souls)
            .sum::<i64>()
    };
    let (story, normal, hard) = (
        rival_income(Story),
        rival_income(Balanced),
        rival_income(Grandmaster),
    );
    assert!(story < normal && normal < hard, "{story} {normal} {hard}");
}

#[test]
fn turn_report_and_threats_describe_losses() {
    let mut sim = SimulationState::new(SimulationConfig::default());
    let home = sim
        .universes
        .iter()
        .find(|u| u.is_dominated_by(PLAYER_DEITY_ID))
        .map(|u| u.id)
        .unwrap();

    // A rival draws level: the universe is reported as at risk.
    let mine = sim.universes[home as usize].influence_of(PLAYER_DEITY_ID);
    sim.universes[home as usize]
        .deity_influence
        .insert(2, mine - 3.0);
    assert!(sim.player_threats().iter().any(|t| matches!(
        t,
        Threat::UniverseAtRisk { universe_id, rival_id: 2, .. } if *universe_id == home
    )));

    // Over a passive game every change of the player's domain is reported
    // exactly, and every loss raises an event.
    let mut sim = SimulationState::new(SimulationConfig::default());
    let held = |sim: &SimulationState| -> std::collections::BTreeSet<u32> {
        sim.universes
            .iter()
            .filter(|u| !u.is_destroyed && u.is_dominated_by(PLAYER_DEITY_ID))
            .map(|u| u.id)
            .collect()
    };
    let mut losses_seen = 0;
    for _ in 0..150 {
        let before = held(&sim);
        let events_before = sim.events.len();
        sim.step_tick();
        let after = held(&sim);
        let report = &sim.last_turn_report;
        assert_eq!(report.tick, sim.tick);
        let gained: Vec<u32> = after.difference(&before).copied().collect();
        let lost: Vec<u32> = before.difference(&after).copied().collect();
        assert_eq!(report.gained, gained);
        assert_eq!(
            report.lost.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            lost
        );
        for (id, owner) in &report.lost {
            assert_eq!(
                *owner,
                sim.universes[*id as usize].dominant_deity().map(|(d, _)| d)
            );
            assert!(sim.events[events_before..]
                .iter()
                .any(|e| e.universe_id == Some(*id) && e.severity == EventSeverity::Critical));
        }
        losses_seen += lost.len();
        if !matches!(sim.outcome, dominion_sim::GameOutcome::Ongoing) {
            break;
        }
    }
    assert!(losses_seen > 0, "a passive player should lose ground");
}
