//! Initial cosmos generation: deities, universes, gateways and starting positions.

use super::*;

impl SimulationState {
    pub(super) fn generate_deities(
        config: &SimulationConfig,
        rng: &mut DeterministicRng,
        ledger: &mut ResourceLedger,
    ) -> Vec<Deity> {
        let mut deities = Vec::new();

        // Player Deity (ID 0)
        let mut player_res = Resources::ZERO;
        let initial_player_grant = match config.difficulty {
            DifficultyLevel::Story => Resources::new(420, 180, 60),
            DifficultyLevel::Balanced => Resources::new(300, 130, 40),
            DifficultyLevel::Grandmaster => Resources::new(220, 95, 25),
        };
        ledger.record_source(
            0,
            &mut player_res,
            PLAYER_DEITY_ID,
            ResourceSource::InitialGrant,
            initial_player_grant,
            Some(0),
            "Yükseliş başlangıç özü",
        );

        deities.push(Deity {
            id: PLAYER_DEITY_ID,
            name: config.player_name.clone(),
            title: DeityArchetype::AscendantPlayer.title_tr().to_string(),
            archetype: DeityArchetype::AscendantPlayer,
            seal_id: 1,
            color_hex: "#D9A441".to_string(),
            resources: player_res,
            last_tick_income: Resources::ZERO,
            unlocked_powers: BTreeSet::new(),
            relations: BTreeMap::new(),
            stances: BTreeMap::new(),
            is_sealed: false,
            sealed_by: None,
            shaped_universes_count: 0,
            ascension_progress: 0.0,
            signature_ready_tick: 0,
            ascension_ready_tick: 0,
            consecrate_ready_tick: 0,
            consecrate_count: 0,
        });

        let rival_specs = [
            ("Vaelkor", DeityArchetype::Conqueror, 2, "#C8503E"),
            ("Morgeth", DeityArchetype::Harvester, 3, "#A39A88"),
            ("Sylvara", DeityArchetype::Preserver, 4, "#5FA062"),
            ("Aurelion", DeityArchetype::Architect, 5, "#5578C8"),
            ("Solinvictus", DeityArchetype::Zealot, 6, "#3FA9A0"),
            ("Nyxarion", DeityArchetype::Voidbringer, 7, "#8466C6"),
            ("Mechanon", DeityArchetype::Technocrat, 8, "#7F98A8"),
            ("Vespera", DeityArchetype::Schemer, 9, "#C86A8E"),
        ];

        let rival_count = config.rival_deity_count.min(rival_specs.len());
        let ai_mult = match config.difficulty {
            DifficultyLevel::Story => 0.85,
            DifficultyLevel::Balanced => 1.0,
            DifficultyLevel::Grandmaster => 1.35,
        };

        for (idx, &(name, archetype, seal_id, color_hex)) in
            rival_specs.iter().enumerate().take(rival_count)
        {
            let deity_id = (idx + 1) as u32;
            let mut ai_res = Resources::ZERO;
            let grant = Resources::new(
                (280.0 * ai_mult) as i64,
                (120.0 * ai_mult) as i64,
                (35.0 * ai_mult) as i64,
            );
            ledger.record_source(
                0,
                &mut ai_res,
                deity_id,
                ResourceSource::InitialGrant,
                grant,
                None,
                format!("{name} başlangıç özü"),
            );

            deities.push(Deity {
                id: deity_id,
                name: name.to_string(),
                title: archetype.title_tr().to_string(),
                archetype,
                seal_id,
                color_hex: color_hex.to_string(),
                resources: ai_res,
                last_tick_income: Resources::ZERO,
                unlocked_powers: BTreeSet::new(),
                relations: BTreeMap::new(),
                stances: BTreeMap::new(),
                is_sealed: false,
                sealed_by: None,
                shaped_universes_count: 0,
                ascension_progress: 0.0,
                signature_ready_tick: 0,
                ascension_ready_tick: 0,
                consecrate_ready_tick: 0,
                consecrate_count: 0,
            });
        }

        // Initialize diplomatic relations between all deities
        let n = deities.len();
        for i in 0..n {
            for j in 0..n {
                if i == j {
                    continue;
                }
                let other_id = deities[j].id;
                let base_rel = rng.range_u32(0, 50) as i32 - 30;
                deities[i].relations.insert(other_id, base_rel);
                let stance = if base_rel <= -20 {
                    DiplomaticStance::Hostile
                } else if base_rel >= 10 {
                    DiplomaticStance::Neutral
                } else {
                    DiplomaticStance::Rival
                };
                deities[i].stances.insert(other_id, stance);
            }
        }

        deities
    }

    pub(super) fn generate_universes(
        count: usize,
        rng: &mut DeterministicRng,
        next_civ_id: &mut u32,
        deities: &[Deity],
    ) -> Vec<Universe> {
        let prefixes = [
            "Aethel", "Vora", "Kael", "Nyx", "Sola", "Thal", "Oron", "Zeph", "Kryo", "Myr",
            "Vesper", "Chron", "Astra", "Pyra", "Lyra", "Ereb", "Xeno", "Val", "Drak", "Seraph",
        ];
        let suffixes = [
            "Prime", "Nexus", "Sanctum", "Vortex", "Reach", "Abyss", "Cradle", "Spire", "Veil",
            "Echo", "Forge", "Shard", "Crown", "Hollow", "Horizon",
        ];

        // Distribute universe types evenly across the 6 categories, then shuffle
        let mut u_types = Vec::with_capacity(count);
        for i in 0..count {
            u_types.push(UniverseType::ALL[i % UniverseType::ALL.len()]);
        }
        rng.shuffle(&mut u_types);
        // Ensure universe 0 (player starting universe) is a Life or Faith universe
        u_types[0] = UniverseType::Life;

        // Ring definitions: (ring_tier, count_in_ring, radius)
        let mut universes = Vec::with_capacity(count);

        for (i, &u_type) in u_types.iter().enumerate().take(count) {
            let (region_tier, ring_idx, ring_total, base_radius) = if i < 8 {
                (0u8, i, 8usize, 130.0f32)
            } else if i < 22 {
                (1u8, i - 8, 14usize, 265.0f32)
            } else if i < 40 {
                (2u8, i - 22, 18usize, 405.0f32)
            } else {
                (3u8, i - 40, count.saturating_sub(40).max(1), 545.0f32)
            };

            let angle_step = std::f32::consts::TAU / (ring_total as f32);
            let angle_offset = (region_tier as f32) * 0.37 + rng.range_f32(-0.14, 0.14);
            let angle = (ring_idx as f32) * angle_step + angle_offset;
            let radius = base_radius + rng.range_f32(-22.0, 22.0);
            let x = angle.cos() * radius;
            let y = angle.sin() * radius;

            let p_idx = (i * 7 + rng.range_usize(0, prefixes.len())) % prefixes.len();
            let s_idx = (i * 11 + rng.range_usize(0, suffixes.len())) % suffixes.len();
            let name = format!("{}-{} #{}", prefixes[p_idx], suffixes[s_idx], i + 1);

            let (stability, danger_level, soul_potential, essence_richness, civ_count) =
                match u_type {
                    UniverseType::Life => (
                        rng.range_f32(68.0, 92.0),
                        rng.range_f32(10.0, 35.0),
                        rng.range_f32(1.4, 2.2),
                        rng.range_f32(0.5, 1.2),
                        rng.range_usize(1, 3),
                    ),
                    UniverseType::Chaos => (
                        rng.range_f32(28.0, 55.0),
                        rng.range_f32(60.0, 90.0),
                        rng.range_f32(1.3, 2.5),
                        rng.range_f32(1.2, 2.4),
                        rng.range_usize(1, 2),
                    ),
                    UniverseType::Faith => (
                        rng.range_f32(60.0, 88.0),
                        rng.range_f32(15.0, 45.0),
                        rng.range_f32(1.8, 2.8),
                        rng.range_f32(0.7, 1.5),
                        rng.range_usize(1, 2),
                    ),
                    UniverseType::Tech => (
                        rng.range_f32(65.0, 95.0),
                        rng.range_f32(25.0, 55.0),
                        rng.range_f32(1.0, 1.7),
                        rng.range_f32(0.8, 1.8),
                        rng.range_usize(1, 2),
                    ),
                    UniverseType::Primordial => (
                        rng.range_f32(50.0, 80.0),
                        rng.range_f32(20.0, 50.0),
                        rng.range_f32(0.8, 1.5),
                        rng.range_f32(1.8, 3.0),
                        if rng.chance(0.25) { 1 } else { 0 },
                    ),
                    UniverseType::Collapsing => (
                        rng.range_f32(15.0, 38.0),
                        rng.range_f32(72.0, 96.0),
                        rng.range_f32(1.1, 2.1),
                        rng.range_f32(1.5, 2.8),
                        if rng.chance(0.55) { 1 } else { 0 },
                    ),
                };

            let mut civilizations = Vec::new();
            for c_i in 0..civ_count {
                let civ_id = *next_civ_id;
                *next_civ_id += 1;

                let tech_base = match u_type {
                    UniverseType::Tech => rng.range_f32(55.0, 85.0),
                    UniverseType::Primordial => rng.range_f32(5.0, 20.0),
                    _ => rng.range_f32(18.0, 58.0),
                };
                let faith_base = match u_type {
                    UniverseType::Faith => rng.range_f32(65.0, 95.0),
                    UniverseType::Tech => rng.range_f32(20.0, 55.0),
                    _ => rng.range_f32(35.0, 75.0),
                };

                let doctrine = CivilizationDoctrine::from_seed(i as u32, civ_id);
                civilizations.push(Civilization {
                    id: civ_id,
                    name: format!(
                        "{} Uygarlığı {}",
                        prefixes[(p_idx + c_i) % prefixes.len()],
                        c_i + 1
                    ),
                    universe_id: i as u32,
                    doctrine,
                    population: rng.range_u32(90, 650) as u64,
                    tech_level: tech_base,
                    faith_fervor: faith_base,
                    stability: stability.clamp(25.0, 90.0),
                    militarism: if u_type == UniverseType::Chaos {
                        rng.range_f32(55.0, 90.0)
                    } else {
                        rng.range_f32(15.0, 60.0)
                    },
                    deity_awareness: if tech_base > 60.0 {
                        rng.range_f32(15.0, 45.0)
                    } else {
                        rng.range_f32(0.0, 15.0)
                    },
                    patron_deity: None,
                    religion_name: format!("{} İnanışı", doctrine.name_tr()),
                    in_rebellion: false,
                    divine_shield_active: false,
                });
            }

            // Generate rich initial lore/history per GDD section 3 ("Her evrenin kendine ait tarihi olacak")
            let mut u = Universe {
                id: i as u32,
                name,
                universe_type: u_type,
                position: [x, y],
                region_tier,
                // Initially only Core ring (tier 0) is discovered by the player!
                discovered_by_player: region_tier == 0,
                stability,
                danger_level,
                soul_potential,
                essence_richness,
                soul_reservoir: rng.range_u32(40, 220) as i64,
                deity_influence: BTreeMap::new(),
                civilizations,
                gateways: Vec::new(),
                history: Vec::new(),
                shaped_by_deity: None,
                is_destroyed: false,
            };

            let origin_lore = match u_type {
                UniverseType::Life => "Kadim çağlarda bereketli yıldız tozuyla yoğruldu; çok sayıda ölümlü uygarlığa beşiklik ediyor.",
                UniverseType::Chaos => "İki rakip ilahın kadim savaşı gerçeklik dokusunu parçaladı; savaşlar hiç dinmiyor.",
                UniverseType::Faith => "Gökyüzündeki altın mühürler ölümlüleri yüzyıllardır kehanetlere ve tapınaklara yönlendiriyor.",
                UniverseType::Tech => "Ölümlü bilginler doğaüstü olayları analiz eden sismik ve astral gözlemevleri inşa etti.",
                UniverseType::Primordial => "Henüz genç ve biçimlenmemiş bir gerçeklik; kozmik öz nehirleri ilahi bir mimar bekliyor.",
                UniverseType::Collapsing => "Eski koruyucu tanrısı tarafından terk edildi; gerçeklik halkaları çatlıyor ve ruhlar boşluğa sızıyor.",
            };
            u.record_history(0, HistoryCategory::AncientOrigin, None, origin_lore);

            let arch_lore = match i % 5 {
                0 => "[Kadim Çağ] Yörüngede unutulmuş bir yıldız tapınağının kalıntıları hâlâ zayıf ilahi yankılar yayıyor.",
                1 => "[Kadim Çağ] Ölümlüler ilk yazıtlarında gökyüzünü bölen devasa bir kozmik geçitten söz ediyor.",
                2 => "[Kadim Çağ] Gezegen çekirdeklerinde kristalize olmuş saf kozmik öz damarları keşfedildi.",
                3 => "[Kadim Çağ] Yok olmuş öncül bir uygarlığın bıraktığı dikilitaşlar tanrıların dönüşünü müjdeliyor.",
                _ => "[Kadim Çağ] Boşlukta süzülen dev usturlap halkaları, evrenin bir zamanlar büyük bir mimar tarafından ölçüldüğünü gösteriyor.",
            };
            u.record_history(0, HistoryCategory::AncientOrigin, None, arch_lore);

            if !deities.is_empty() && rng.chance(0.45) {
                let past_deity = &deities[rng.range_usize(1, deities.len())];
                u.record_history(
                    0,
                    HistoryCategory::DivineIntervention,
                    Some(past_deity.id),
                    format!(
                        "Geçmiş çağda {} ({}) bu evrende iz bıraktı.",
                        past_deity.name, past_deity.title
                    ),
                );
            }

            universes.push(u);
        }

        // Build cosmic gateway connections based on spatial proximity so the graph is connected
        let n = universes.len();
        for i in 0..n {
            // Connect to 2..=3 nearest neighbors that aren't already connected
            let mut dists: Vec<(usize, f32)> = (0..n)
                .filter(|&j| j != i)
                .map(|j| {
                    let dx = universes[i].position[0] - universes[j].position[0];
                    let dy = universes[i].position[1] - universes[j].position[1];
                    (j, (dx * dx + dy * dy).sqrt())
                })
                .collect();
            dists.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

            let target_links = 3;
            for &(neighbor, _) in dists.iter().take(target_links) {
                let is_core = universes[i].region_tier == 0 && universes[neighbor].region_tier <= 1;
                let state = if is_core || rng.chance(0.55) {
                    GatewayState::Open
                } else {
                    GatewayState::Closed
                };
                Self::ensure_bidirectional_gateway(
                    &mut universes,
                    i as u32,
                    neighbor as u32,
                    state,
                );
            }
        }

        universes
    }

    pub(super) fn ensure_bidirectional_gateway(
        universes: &mut [Universe],
        a: u32,
        b: u32,
        state: GatewayState,
    ) {
        let ua = &mut universes[a as usize];
        if !ua.gateways.iter().any(|g| g.target_universe_id == b) {
            ua.gateways.push(GatewayConnection {
                target_universe_id: b,
                state,
            });
        }
        let ub = &mut universes[b as usize];
        if !ub.gateways.iter().any(|g| g.target_universe_id == a) {
            ub.gateways.push(GatewayConnection {
                target_universe_id: a,
                state,
            });
        }
    }

    pub(super) fn assign_starting_positions(
        universes: &mut [Universe],
        deities: &mut [Deity],
        rng: &mut DeterministicRng,
    ) {
        if universes.is_empty() || deities.is_empty() {
            return;
        }

        // Player starts with strong influence in Universe 0 and mild influence in Universe 1
        universes[0].discovered_by_player = true;
        universes[0].add_influence(PLAYER_DEITY_ID, 65.0);
        for civ in &mut universes[0].civilizations {
            civ.patron_deity = Some(PLAYER_DEITY_ID);
            civ.religion_name = format!("{} Yolu", deities[0].name);
        }
        universes[0].record_history(
            0,
            HistoryCategory::DivineIntervention,
            Some(PLAYER_DEITY_ID),
            format!(
                "{} bu evreni ilk kozmik tahtı olarak seçti.",
                deities[0].name
            ),
        );

        if universes.len() > 1 {
            universes[1].discovered_by_player = true;
            universes[1].add_influence(PLAYER_DEITY_ID, 30.0);
        }

        // Assign each rival deity 2 starting universes spread across the pool
        let u_len = universes.len();
        for d_idx in 1..deities.len() {
            let deity_id = deities[d_idx].id;
            let deity_name = deities[d_idx].name.clone();
            let primary_u =
                (d_idx * (u_len / deities.len().max(2))).clamp(2, u_len.saturating_sub(1));
            let secondary_u = (primary_u + rng.range_usize(2, 6)) % u_len;

            for &u_idx in &[primary_u, secondary_u] {
                if u_idx == 0 {
                    continue;
                }
                universes[u_idx].add_influence(deity_id, 62.0);
                for civ in &mut universes[u_idx].civilizations {
                    civ.patron_deity = Some(deity_id);
                    civ.religion_name = format!("{deity_name} Kültü");
                }
                universes[u_idx].record_history(
                    0,
                    HistoryCategory::DivineIntervention,
                    Some(deity_id),
                    format!("{deity_name} bu evrende erken hâkimiyet kurdu."),
                );
            }
        }
    }
}
