//! Deity territory borders, capital sigil sprites and player realm badges.

use super::*;
use crate::art::ArtLibrary;
use crate::plugins::GameRuntimeState;
use dominion_sim::PLAYER_DEITY_ID;

const CAPITAL_SIGIL_WORLD_SIZE: f32 = 30.0;
const OWNED_BADGE_WORLD_SIZE: f32 = 15.0;

/// Each unsealed deity's capital: its most influential dominated universe the player can see.
fn deity_capitals(sim: &dominion_sim::SimulationState) -> Vec<(u32, u32)> {
    sim.deities
        .iter()
        .filter(|d| !d.is_sealed)
        .filter_map(|d| {
            sim.universes
                .iter()
                .filter(|u| !u.is_destroyed && u.discovered_by_player && u.is_dominated_by(d.id))
                .max_by(|a, b| a.influence_of(d.id).total_cmp(&b.influence_of(d.id)))
                .map(|u| (u.id, d.id))
        })
        .collect()
}

pub(super) fn spawn_capital_sigils(
    mut commands: Commands,
    runtime: Res<GameRuntimeState>,
    art: Res<ArtLibrary>,
) {
    for deity in &runtime.sim.deities {
        let mut sprite = Sprite::from_image(art.sigil(deity.archetype));
        sprite.custom_size = Some(Vec2::splat(CAPITAL_SIGIL_WORLD_SIZE));
        commands.spawn((
            CapitalSigilSprite(deity.id),
            sprite,
            Transform::from_xyz(0.0, 0.0, 4.0),
            Visibility::Hidden,
        ));
    }
}

pub(super) fn sync_capital_sigils(
    runtime: Res<GameRuntimeState>,
    mut q: Query<(
        &CapitalSigilSprite,
        &mut Transform,
        &mut Visibility,
        &mut Sprite,
    )>,
) {
    let capitals = deity_capitals(&runtime.sim);
    let t = runtime.anim_time;
    for (sigil, mut transform, mut visibility, mut sprite) in &mut q {
        let Some(&(universe_id, _)) = capitals.iter().find(|&&(_, d)| d == sigil.0) else {
            *visibility = Visibility::Hidden;
            continue;
        };
        let Some(u) = runtime.sim.universes.get(universe_id as usize) else {
            continue;
        };
        *visibility = Visibility::Visible;
        let bob = (t * 1.6 + sigil.0 as f32).sin() * 1.5;
        transform.translation = Vec3::new(u.position[0], u.position[1] + 29.0 + bob, 4.0);
        transform.rotation = Quat::from_rotation_z((t * 0.25 + sigil.0 as f32).sin() * 0.12);
        let breathe = 1.0 + (t * 2.1 + sigil.0 as f32).sin() * 0.04;
        transform.scale = Vec3::splat(breathe);
        let selected = runtime.selected_rival_deity_id == sigil.0;
        sprite.color = Color::WHITE.with_alpha(if selected { 1.0 } else { 0.88 });
    }
}

pub(super) fn spawn_territory_layers(
    mut commands: Commands,
    runtime: Res<GameRuntimeState>,
    art: Res<ArtLibrary>,
    mut images: ResMut<Assets<Image>>,
) {
    use crate::art::territory::{TERRITORY_TEXTURE_SIZE, TERRITORY_WORLD_SIZE};
    for layer in 0..2u8 {
        let blank = crate::art::canvas::Canvas::new(TERRITORY_TEXTURE_SIZE, TERRITORY_TEXTURE_SIZE);
        let mut sprite = Sprite::from_image(images.add(crate::art::canvas_to_image(&blank)));
        sprite.custom_size = Some(Vec2::splat(TERRITORY_WORLD_SIZE));
        commands.spawn((
            TerritoryLayer(layer),
            sprite,
            Transform::from_xyz(0.0, 0.0, -60.0 + f32::from(layer)),
        ));
    }
    let player = runtime.sim.player_deity();
    for u in &runtime.sim.universes {
        let mut sprite = Sprite::from_image(art.sigil(player.archetype));
        sprite.custom_size = Some(Vec2::splat(OWNED_BADGE_WORLD_SIZE));
        commands.spawn((
            OwnedUniverseBadge(u.id),
            sprite,
            Transform::from_xyz(u.position[0] + 17.0, u.position[1] + 15.0, 3.5),
            Visibility::Hidden,
        ));
    }
}

/// Who holds each visible universe; the texture is repainted only when this changes.
fn territory_claims(runtime: &GameRuntimeState) -> Vec<crate::art::territory::Claim> {
    runtime
        .sim
        .universes
        .iter()
        .filter(|u| !u.is_destroyed)
        .filter_map(|u| {
            let (owner, _) = u.dominant_deity()?;
            // Rival realms stay hidden in the unexplored dark.
            (u.discovered_by_player || owner == PLAYER_DEITY_ID).then_some(
                crate::art::territory::Claim {
                    x: u.position[0],
                    y: u.position[1],
                    owner,
                },
            )
        })
        .collect()
}

pub(super) fn sync_territories(
    runtime: Res<GameRuntimeState>,
    mut last_claims: Local<Option<Vec<crate::art::territory::Claim>>>,
    mut images: ResMut<Assets<Image>>,
    mut q_layers: Query<(&TerritoryLayer, &mut Sprite)>,
    mut q_badges: Query<
        (
            &OwnedUniverseBadge,
            &mut Visibility,
            &mut Transform,
            &mut Sprite,
        ),
        Without<TerritoryLayer>,
    >,
) {
    let t = runtime.anim_time;
    // The player's border breathes slowly; rival borders stay still.
    for (layer, mut sprite) in &mut q_layers {
        let alpha = if layer.0 == 1 {
            0.88 + 0.12 * (t * 1.4).sin()
        } else {
            1.0
        };
        sprite.color = Color::WHITE.with_alpha(alpha);
    }

    let capitals = deity_capitals(&runtime.sim);
    let player_capital = capitals
        .iter()
        .find(|&&(_, d)| d == PLAYER_DEITY_ID)
        .map(|&(u, _)| u);
    for (badge, mut visibility, mut transform, mut sprite) in &mut q_badges {
        let Some(u) = runtime.sim.universes.get(badge.0 as usize) else {
            continue;
        };
        let owned = !u.is_destroyed && u.is_dominated_by(PLAYER_DEITY_ID);
        let want = if owned && player_capital != Some(u.id) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *visibility != want {
            *visibility = want;
        }
        if want == Visibility::Visible {
            let full = u.has_full_allegiance(PLAYER_DEITY_ID);
            let bob = (t * 1.3 + u.id as f32 * 0.7).sin() * 0.8;
            transform.translation.y = u.position[1] + 15.0 + bob;
            transform.scale = Vec3::splat(if full { 1.2 } else { 1.0 });
            sprite.color = Color::WHITE.with_alpha(if full { 1.0 } else { 0.8 });
        }
    }

    let claims = territory_claims(&runtime);
    if last_claims.as_ref() == Some(&claims) {
        return;
    }
    let colors: std::collections::BTreeMap<u32, crate::art::canvas::Rgba> = runtime
        .sim
        .deities
        .iter()
        .map(|d| (d.id, crate::art::deity_rgba(d.id)))
        .collect();
    let (rivals, mine) = crate::art::territory::paint_territories(&claims, PLAYER_DEITY_ID, |o| {
        colors
            .get(&o)
            .copied()
            .unwrap_or(crate::art::canvas::Rgba::WHITE)
    });
    for (layer, sprite) in &q_layers {
        let canvas = if layer.0 == 1 { &mine } else { &rivals };
        if let Some(mut image) = images.get_mut(&sprite.image) {
            *image = crate::art::canvas_to_image(canvas);
        }
    }
    *last_claims = Some(claims);
}
