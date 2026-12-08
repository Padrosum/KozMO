//! Interactive 2D cosmic map plugin: camera, picking, labels, gizmos, VFX and territories.

use bevy::prelude::*;

mod camera;
mod gizmos;
mod labels;
mod territories;
mod vfx;

use camera::{control_cosmic_camera, pick_universe_node_on_click, setup_cosmic_map_camera};
use gizmos::draw_cosmic_map_gizmos;
use labels::sync_universe_map_labels;
use territories::{
    spawn_capital_sigils, spawn_territory_layers, sync_capital_sigils, sync_territories,
};
use vfx::{animate_floating_map_toasts, update_and_draw_map_vfx};

pub struct CosmicMapPlugin;

#[derive(Component)]
pub struct CosmicMapCamera;

/// Furthest zoom-out: the whole map plus a margin of sky.
pub(super) const MAX_ZOOM_OUT: f32 = 2.2;

/// Map text is rasterized at this many times its world size and scaled back down,
/// so labels stay crisp when the camera magnifies them on 2K/4K screens.
pub const MAP_TEXT_SUPERSAMPLE: f32 = 0.5;

/// True while the mouse is over a HUD panel, so the wheel scrolls the panel
/// instead of zooming the map. Maintained by the UI plugin.
#[derive(Resource, Default)]
pub struct PointerOverUi(pub bool);

#[derive(Component)]
pub struct UniverseMapLabel(pub u32);

#[derive(Component)]
pub struct GatewayHoverLabel;

#[derive(Component)]
pub struct FloatingMapToast {
    pub elapsed: f32,
    pub duration: f32,
    pub base_color: Color,
}

/// Faz 4.2: one procedural sigil sprite per deity, floating above its capital.
#[derive(Component)]
pub struct CapitalSigilSprite(pub u32);

/// Map layer showing realms: 0 = rival deities, 1 = the player (pulses gently).
#[derive(Component)]
pub struct TerritoryLayer(pub u8);

/// Small player sigil standing on every universe the player dominates.
#[derive(Component)]
pub struct OwnedUniverseBadge(pub u32);

impl Plugin for CosmicMapPlugin {
    fn build(&self, app: &mut App) {
        // Semavi Kehribar & Obsidyen Tapınak arka planı (#0A0B10)
        app.insert_resource(ClearColor(Color::srgb_u8(0x0A, 0x0B, 0x10)))
            .init_resource::<PointerOverUi>()
            .add_systems(
                Startup,
                (
                    setup_cosmic_map_camera,
                    spawn_capital_sigils,
                    spawn_territory_layers,
                ),
            )
            .add_systems(
                Update,
                (
                    control_cosmic_camera,
                    pick_universe_node_on_click,
                    draw_cosmic_map_gizmos,
                    update_and_draw_map_vfx,
                    animate_floating_map_toasts,
                    sync_universe_map_labels,
                    sync_capital_sigils,
                    sync_territories,
                ),
            );
    }
}
