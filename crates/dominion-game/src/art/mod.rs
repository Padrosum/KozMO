//! Procedural art: every deity seal, signature icon and the nebula backdrop are
//! generated in code at startup. No image files are involved.

pub mod canvas;
pub mod nebula;
pub mod sigils;
pub mod territory;

use crate::plugins::GameRuntimeState;
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use canvas::{Canvas, Rgba};
use dominion_content::deity_lore;
use dominion_sim::{DeityArchetype, SignatureMiracle};
use std::collections::BTreeMap;

pub const SIGIL_SIZE: usize = 256;
pub const ICON_SIZE: usize = 128;
pub const NEBULA_SIZE: usize = 1024;
/// World-space size the nebula sprite is stretched to.
pub const NEBULA_WORLD_SIZE: f32 = 3200.0;
pub const FAR_SKY_SIZE: usize = 384;
/// The far sky is large enough that the fully zoomed-out view never reaches it edge.
pub const FAR_SKY_WORLD_SIZE: f32 = 14000.0;

/// Night-sky pigments for the backdrop: indigo, ochre dust, sea-green haze.
pub const SKY_PALETTE: [&str; 3] = ["#2B3F73", "#7A4A22", "#24585A"];

/// Deity colours, indexed by deity id (0 = the player, 1..=8 the rivals in setup
/// order). Mineral pigments of equal weight spread around the hue circle, so
/// neighbouring realms stay distinguishable (see DESIGN.md).
pub const DEITY_PALETTE: [&str; 9] = [
    "#D9A441", // player: ochre gold
    "#C8503E", // Vaelkor: cinnabar
    "#A39A88", // Morgeth: bone ash
    "#5FA062", // Sylvara: malachite
    "#5578C8", // Aurelion: lapis lazuli
    "#3FA9A0", // Solinvictus: turquoise
    "#8466C6", // Nyxarion: amethyst
    "#7F98A8", // Mechanon: verdigris
    "#C86A8E", // Vespera: madder rose
];

/// Canonical colour of a deity (older saves may still store their old hex).
pub fn deity_rgba(deity_id: u32) -> Rgba {
    Rgba::from_hex(DEITY_PALETTE[(deity_id as usize).min(DEITY_PALETTE.len() - 1)])
}

/// Handles to every generated image, keyed by what they depict.
#[derive(Resource, Default)]
pub struct ArtLibrary {
    pub sigils: BTreeMap<DeityArchetype, Handle<Image>>,
    pub signature_icons: BTreeMap<SignatureMiracle, Handle<Image>>,
    pub nebula: Handle<Image>,
    pub far_sky: Handle<Image>,
}

impl ArtLibrary {
    pub fn sigil(&self, archetype: DeityArchetype) -> Handle<Image> {
        self.sigils.get(&archetype).cloned().unwrap_or_default()
    }

    pub fn signature_icon(&self, miracle: SignatureMiracle) -> Handle<Image> {
        self.signature_icons
            .get(&miracle)
            .cloned()
            .unwrap_or_default()
    }
}

pub struct ProceduralArtPlugin;

impl Plugin for ProceduralArtPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ArtLibrary>()
            .add_systems(PreStartup, generate_procedural_art);
    }
}

pub fn canvas_to_image(canvas: &Canvas) -> Image {
    Image::new(
        Extent3d {
            width: canvas.width as u32,
            height: canvas.height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        canvas.to_rgba8(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

fn generate_procedural_art(
    runtime: Res<GameRuntimeState>,
    mut images: ResMut<Assets<Image>>,
    mut library: ResMut<ArtLibrary>,
) {
    for deity in &runtime.sim.deities {
        let color = deity_rgba(deity.id);
        let lore = deity_lore(deity.archetype);
        let sigil = sigils::draw_sigil(&lore.sigil, color, SIGIL_SIZE);
        let icon = sigils::draw_signature_icon(lore.signature, color, ICON_SIZE);
        library
            .sigils
            .insert(deity.archetype, images.add(canvas_to_image(&sigil)));
        library
            .signature_icons
            .insert(lore.signature, images.add(canvas_to_image(&icon)));
    }
    let sky = SKY_PALETTE.map(Rgba::from_hex);
    let seed = runtime.sim.config.seed as u32;
    let nebula = nebula::draw_nebula(NEBULA_SIZE, seed, sky);
    library.nebula = images.add(canvas_to_image(&nebula));
    let far = nebula::draw_far_sky(FAR_SKY_SIZE, seed.wrapping_add(77), sky);
    library.far_sky = images.add(canvas_to_image(&far));
}

#[cfg(test)]
mod preview {
    //! `KOZMO_ART_PREVIEW=/some/dir cargo test -p dominion-game art_preview -- --nocapture`
    //! writes every generated image as PNG for visual review.
    use super::*;
    use dominion_content::PANTHEON_ARCHETYPES;

    fn crc32(data: &[u8]) -> u32 {
        let mut crc = !0u32;
        for &b in data {
            crc ^= u32::from(b);
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }

    /// Minimal uncompressed (stored-deflate) RGBA PNG encoder.
    fn png(width: usize, height: usize, rgba: &[u8]) -> Vec<u8> {
        let mut raw = Vec::new();
        for row in rgba.chunks(width * 4) {
            raw.push(0);
            raw.extend_from_slice(row);
        }
        let mut z = vec![0x78, 0x01];
        let chunks: Vec<&[u8]> = raw.chunks(65_535).collect();
        for (i, block) in chunks.iter().enumerate() {
            z.push(u8::from(i + 1 == chunks.len()));
            let len = block.len() as u16;
            z.extend_from_slice(&len.to_le_bytes());
            z.extend_from_slice(&(!len).to_le_bytes());
            z.extend_from_slice(block);
        }
        let (mut a, mut b) = (1u32, 0u32);
        for &byte in &raw {
            a = (a + u32::from(byte)) % 65_521;
            b = (b + a) % 65_521;
        }
        z.extend_from_slice(&((b << 16) | a).to_be_bytes());

        let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        let mut chunk = |kind: &[u8], data: &[u8]| {
            out.extend_from_slice(&(data.len() as u32).to_be_bytes());
            let mut body = kind.to_vec();
            body.extend_from_slice(data);
            out.extend_from_slice(&body);
            out.extend_from_slice(&crc32(&body).to_be_bytes());
        };
        let mut ihdr = Vec::new();
        ihdr.extend_from_slice(&(width as u32).to_be_bytes());
        ihdr.extend_from_slice(&(height as u32).to_be_bytes());
        ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
        chunk(b"IHDR", &ihdr);
        chunk(b"IDAT", &z);
        chunk(b"IEND", &[]);
        out
    }

    #[test]
    fn art_preview() {
        let Some(dir) = std::env::var_os("KOZMO_ART_PREVIEW") else {
            return;
        };
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).expect("preview dir");
        let state = dominion_sim::SimulationState::new(dominion_sim::SimulationConfig::default());
        // Contact sheet: one row per deity, sigil then icon, on a dark backdrop.
        let (cell, rows) = (SIGIL_SIZE, PANTHEON_ARCHETYPES.len());
        let mut sheet = Canvas::new(cell * 2, cell * rows);
        sheet.polygon(
            &[
                canvas::p(0.0, 0.0),
                canvas::p((cell * 2) as f32, 0.0),
                canvas::p((cell * 2) as f32, (cell * rows) as f32),
                canvas::p(0.0, (cell * rows) as f32),
            ],
            Rgba::from_hex("#0B0A14"),
        );
        let mut sheet_bytes = sheet.to_rgba8();
        let mut paste = |img: &Canvas, ox: usize, oy: usize| {
            let src = img.to_rgba8();
            for y in 0..img.height {
                for x in 0..img.width {
                    let s = (y * img.width + x) * 4;
                    let d = ((oy + y) * cell * 2 + ox + x) * 4;
                    let a = f32::from(src[s + 3]) / 255.0;
                    for k in 0..3 {
                        let v =
                            f32::from(src[s + k]) * a + f32::from(sheet_bytes[d + k]) * (1.0 - a);
                        sheet_bytes[d + k] = v as u8;
                    }
                }
            }
        };
        for (row, deity) in state.deities.iter().enumerate() {
            let color = deity_rgba(deity.id);
            let lore = deity_lore(deity.archetype);
            paste(
                &sigils::draw_sigil(&lore.sigil, color, SIGIL_SIZE),
                0,
                row * cell,
            );
            let icon = sigils::draw_signature_icon(lore.signature, color, ICON_SIZE);
            let off = (cell - ICON_SIZE) / 2;
            paste(&icon, cell + off, row * cell + off);
        }
        std::fs::write(
            dir.join("pantheon.png"),
            png(cell * 2, cell * rows, &sheet_bytes),
        )
        .expect("write sheet");
        let neb = nebula::draw_nebula(NEBULA_SIZE, 42_026, SKY_PALETTE.map(Rgba::from_hex));
        // Composite over the default clear colour so the preview shows the in-game look.
        let mut flat = neb.to_rgba8();
        for px in flat.chunks_mut(4) {
            let a = f32::from(px[3]) / 255.0;
            for (k, bg) in [7.0, 5.0, 15.0].into_iter().enumerate() {
                px[k] = (f32::from(px[k]) * a + bg * (1.0 - a)) as u8;
            }
            px[3] = 255;
        }
        std::fs::write(dir.join("nebula.png"), png(neb.width, neb.height, &flat))
            .expect("write nebula");
        println!("art preview written to {}", dir.display());
    }
}
