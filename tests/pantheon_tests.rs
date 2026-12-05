//! Signature miracle rules (Faz 4.1).

use dominion_sim::{
    DeityArchetype, DivineAction, Resources, SignatureMiracle, SignatureTarget, SimulationConfig,
    SimulationState, PLAYER_DEITY_ID,
};

fn rich_state() -> SimulationState {
    let mut state = SimulationState::new(SimulationConfig::default());
    for deity in &mut state.deities {
        deity.resources = Resources::new(5_000, 5_000, 5_000);
    }
    state
}

fn deity_with(state: &SimulationState, archetype: DeityArchetype) -> u32 {
    state
        .deities
        .iter()
        .find(|d| d.archetype == archetype)
        .map(|d| d.id)
        .expect("archetype present in default pantheon")
}

/// Makes `deity_id` the dominant deity in `universe_id` and returns it.
fn give_universe(state: &mut SimulationState, deity_id: u32, universe_id: u32) -> u32 {
    let u = &mut state.universes[universe_id as usize];
    u.discovered_by_player = true;
    u.deity_influence.clear();
    u.add_influence(deity_id, 80.0);
    universe_id
}

fn invoke(
    state: &mut SimulationState,
    deity_id: u32,
    universe_id: Option<u32>,
    target_deity_id: Option<u32>,
) -> Result<String, String> {
    state.execute_action(
        deity_id,
        DivineAction::InvokeSignatureMiracle {
            universe_id,
            target_deity_id,
        },
    )
}

#[test]
fn every_deity_owns_a_distinct_signature_miracle() {
    let state = SimulationState::new(SimulationConfig::default());
    let mut seen = std::collections::BTreeSet::new();
    for deity in &state.deities {
        assert!(seen.insert(deity.signature()), "{} repeats", deity.name);
    }
    assert_eq!(seen.len(), SignatureMiracle::ALL.len());
}

#[test]
fn every_signature_miracle_succeeds_on_a_valid_target_and_pays_its_cost() {
    let mut state = rich_state();
    for (i, deity) in state.deities.clone().iter().enumerate() {
        let miracle = deity.signature();
        let own = give_universe(&mut state, deity.id, 10 + i as u32);
        state.universes[own as usize].soul_reservoir = 100;
        let (universe, target) = match miracle.target() {
            SignatureTarget::Universe | SignatureTarget::OwnUniverse => (Some(own), None),
            SignatureTarget::RivalDeity => (None, Some(if deity.id == 1 { 2 } else { 1 })),
            SignatureTarget::None => (None, None),
        };
        let before = state.deities[i].resources;
        let result = invoke(&mut state, deity.id, universe, target);
        assert!(result.is_ok(), "{:?} failed: {result:?}", miracle);
        let spent = state.ledger.totals_by_expenditure
            [&dominion_sim::ResourceExpenditure::SignatureMiracle];
        assert!(spent.souls + spent.influence + spent.cosmic_essence > 0);
        assert_ne!(
            before, state.deities[i].resources,
            "{miracle:?} changed nothing"
        );
    }
}

#[test]
fn signature_miracle_has_a_cooldown() {
    let mut state = rich_state();
    let own = give_universe(&mut state, PLAYER_DEITY_ID, 0);
    assert!(invoke(&mut state, PLAYER_DEITY_ID, Some(own), None).is_ok());
    let again = invoke(&mut state, PLAYER_DEITY_ID, Some(own), None);
    assert!(again.is_err(), "second use must wait for the cooldown");

    let cooldown = SignatureMiracle::EchoOfAwakening.cooldown_ticks();
    assert_eq!(
        state
            .player_deity()
            .signature_cooldown_remaining(state.tick),
        cooldown
    );
    state.tick += cooldown;
    assert_eq!(
        state
            .player_deity()
            .signature_cooldown_remaining(state.tick),
        0
    );
}

#[test]
fn invalid_signature_targets_are_rejected_without_spending() {
    let mut state = rich_state();
    let before = state.player_deity().resources;
    assert!(invoke(&mut state, PLAYER_DEITY_ID, None, None).is_err());
    assert_eq!(state.player_deity().resources, before);

    let sylvara = deity_with(&state, DeityArchetype::Preserver);
    // A universe Sylvara does not dominate is not a valid sanctuary.
    let foreign = give_universe(&mut state, PLAYER_DEITY_ID, 5);
    assert!(invoke(&mut state, sylvara, Some(foreign), None).is_err());

    let vespera = deity_with(&state, DeityArchetype::Schemer);
    assert!(invoke(&mut state, vespera, None, Some(vespera)).is_err());
}

#[test]
fn web_of_whispers_transfers_influence_through_the_ledger() {
    let mut state = rich_state();
    let vespera = deity_with(&state, DeityArchetype::Schemer);
    let before_player = state.player_deity().resources.influence;
    let before_transfer = state.ledger.total_transferred.influence;
    assert!(invoke(&mut state, vespera, None, Some(PLAYER_DEITY_ID)).is_ok());
    assert_eq!(state.player_deity().resources.influence, before_player - 30);
    assert_eq!(
        state.ledger.total_transferred.influence,
        before_transfer + 30
    );
}

#[test]
fn rivals_use_their_signature_miracles_over_time() {
    let mut state = SimulationState::new(SimulationConfig::default());
    for _ in 0..60 {
        state.step_tick();
    }
    let used = state
        .deities
        .iter()
        .skip(1)
        .filter(|d| d.signature_ready_tick > 0)
        .count();
    assert!(used >= 4, "only {used} rivals used their signature miracle");
}

#[test]
fn saves_without_signature_cooldown_still_load() {
    let state = SimulationState::new(SimulationConfig::default());
    let text = dominion_sim::serialize_save(&state).expect("serializes");
    let mut json: serde_json::Value = serde_json::from_str(&text).expect("save is JSON");
    let deities = json["state"]["deities"]
        .as_array_mut()
        .expect("deities array");
    for deity in deities {
        deity
            .as_object_mut()
            .expect("deity object")
            .remove("signature_ready_tick");
    }
    let stripped = json.to_string();
    assert!(!stripped.contains("signature_ready_tick"));
    let loaded = dominion_sim::deserialize_save(&stripped).expect("old save loads");
    assert!(loaded
        .state
        .deities
        .iter()
        .all(|d| d.signature_ready_tick == 0));
}
