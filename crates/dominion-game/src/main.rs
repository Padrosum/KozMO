// Release builds on Windows open no console window next to the game.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod art;
mod audio;
mod display;
mod map;
mod plugins;
mod save;
mod ui;

use art::ProceduralArtPlugin;
use audio::CosmicAudioPlugin;
use bevy::{asset::AssetId, prelude::*, window::WindowResolution};
use map::CosmicMapPlugin;
use plugins::SimulationBridgePlugin;
use save::SavePlugin;
use std::path::Path;
use ui::CosmicUiPlugin;

/// Embedded full-Unicode font (DejaVu Sans) with complete Turkish glyph coverage
/// (ğ, Ğ, ş, Ş, ı, İ, ö, Ö, ü, Ü, ç, Ç, â, î, û) and geometric symbols.
const TURKISH_UNICODE_FONT_BYTES: &[u8] = include_bytes!("../../../assets/fonts/DejaVuSans.ttf");

fn resolve_assets_path() -> String {
    // Bevy resolves relative asset paths from the crate's manifest directory, while
    // launchers may start the game from the user's data directory. Canonicalize the
    // working-directory assets first (including install-time symlinks), then fall
    // back to the repository assets relative to this crate.
    // Release bundles keep `assets/` next to the executable, so a game started
    // from another directory (desktop shortcut, file manager) still finds it.
    let exe_assets = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("assets")));
    let candidates = [
        Some(Path::new("assets").to_path_buf()),
        exe_assets,
        Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")),
    ];
    for candidate in candidates.into_iter().flatten() {
        if let Ok(path) = candidate.canonicalize() {
            if path.is_dir() {
                // Windows canonical paths are verbatim (`\\?\C:\...`), where `/`
                // is not a separator; Bevy joins `fonts/x.ttf` style paths onto it.
                let path = path.to_string_lossy();
                return path.strip_prefix(r"\\?\").unwrap_or(&path).to_string();
            }
        }
    }

    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets")
        .to_string_lossy()
        .into_owned()
}

fn main() {
    let mut app = App::new();
    let display_settings = display::DisplaySettings::load();

    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    // WM_CLASS / Wayland app_id → .desktop dosyası ve görev çubuğu ikonu eşleşmesi
                    name: Some("kozmo".to_string()),
                    title: format!(
                        "KozMO: Kozmik Sandbox Strateji (v{})",
                        env!("CARGO_PKG_VERSION")
                    ),
                    resolution: WindowResolution::new(1600, 900),
                    mode: display_settings.mode.window_mode(),
                    // Headless screenshot runs (KOZMO_SCREENSHOT) must not wait for vsync:
                    // an offscreen compositor may never deliver a frame callback.
                    present_mode: if std::env::var_os("KOZMO_SCREENSHOT").is_some() {
                        bevy::window::PresentMode::AutoNoVsync
                    } else {
                        bevy::window::PresentMode::default()
                    },
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                file_path: resolve_assets_path(),
                ..default()
            }),
    );

    // Replace Bevy's ASCII-subset default font with full Turkish Unicode font
    // so every Text and Text2d renders Turkish characters without missing glyphs.
    {
        let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
        let turkish_font = Font::from_bytes(TURKISH_UNICODE_FONT_BYTES.to_vec());
        let _ = fonts.insert(AssetId::<Font>::default(), turkish_font);
    }

    app.insert_resource(display_settings);
    app.add_plugins((
        display::DisplayPlugin,
        SimulationBridgePlugin,
        ProceduralArtPlugin,
        CosmicAudioPlugin,
        SavePlugin,
        CosmicMapPlugin,
        CosmicUiPlugin,
    ))
    .run();
}
