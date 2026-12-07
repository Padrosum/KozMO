//! Resolution independence and display settings.
//!
//! The HUD is laid out for a 1080p design canvas. [`resolution_scale`] maps the
//! window's logical size onto that canvas, so 1080p, 1440p (2K) and 2160p (4K)
//! screens all show the same layout at their native sharpness; the map camera uses
//! the same rule, so the map and the HUD always grow together. Players can add a
//! text-size preference on top. Settings live in `settings.json` next to the saves.

use crate::map::CosmicMapCamera;
use crate::plugins::GameRuntimeState;
use bevy::camera::Hdr;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::window::{MonitorSelection, PrimaryWindow, VideoModeSelection, WindowMode};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Logical canvas the HUD is designed for.
pub const DESIGN_WIDTH: f32 = 1600.0;
pub const DESIGN_HEIGHT: f32 = 1080.0;

/// Text-size presets offered in the settings menu.
pub const TEXT_SCALE_STEPS: [f32; 5] = [0.9, 1.0, 1.15, 1.3, 1.5];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayMode {
    Windowed,
    /// Borderless window covering the monitor at its native resolution.
    #[default]
    Borderless,
    /// Exclusive fullscreen at the monitor's current video mode.
    Fullscreen,
}

impl DisplayMode {
    pub fn label_tr(self) -> &'static str {
        match self {
            Self::Windowed => "Pencere",
            Self::Borderless => "Kenarsız Tam Ekran (yerel çözünürlük)",
            Self::Fullscreen => "Özel Tam Ekran",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Windowed => Self::Borderless,
            Self::Borderless => Self::Fullscreen,
            Self::Fullscreen => Self::Windowed,
        }
    }

    pub fn window_mode(self) -> WindowMode {
        match self {
            Self::Windowed => WindowMode::Windowed,
            Self::Borderless => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            Self::Fullscreen => {
                WindowMode::Fullscreen(MonitorSelection::Current, VideoModeSelection::Current)
            }
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DisplaySettings {
    pub mode: DisplayMode,
    /// Player preference multiplied onto the automatic resolution scale.
    pub text_scale: f32,
    /// Soft glow on the cosmic map.
    pub bloom: bool,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            mode: DisplayMode::Borderless,
            text_scale: 1.0,
            bloom: false,
        }
    }
}

impl DisplaySettings {
    fn path() -> PathBuf {
        crate::save::save_dir().join("settings.json")
    }

    /// Reads saved settings, then applies `KOZMO_WINDOW` (windowed|borderless|fullscreen)
    /// and `KOZMO_UI_SCALE` overrides for development.
    pub fn load() -> Self {
        let mut settings: Self = std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        match std::env::var("KOZMO_WINDOW").ok().as_deref() {
            Some("windowed") => settings.mode = DisplayMode::Windowed,
            Some("borderless") => settings.mode = DisplayMode::Borderless,
            Some("fullscreen") => settings.mode = DisplayMode::Fullscreen,
            _ => {}
        }
        if let Some(scale) = std::env::var("KOZMO_UI_SCALE")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
        {
            settings.text_scale = scale;
        }
        settings.text_scale = settings.text_scale.clamp(0.6, 2.0);
        settings
    }

    fn save(&self) {
        let path = Self::path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }

    pub fn next_text_scale(&self) -> f32 {
        TEXT_SCALE_STEPS
            .iter()
            .copied()
            .find(|&s| s > self.text_scale + 0.01)
            .unwrap_or(TEXT_SCALE_STEPS[0])
    }
}

/// How much the 1080p design canvas is magnified on the current window.
pub fn resolution_scale(logical_width: f32, logical_height: f32) -> f32 {
    if logical_width <= 0.0 || logical_height <= 0.0 {
        return 1.0;
    }
    (logical_height / DESIGN_HEIGHT)
        .min(logical_width / DESIGN_WIDTH)
        .clamp(0.6, 4.0)
}

/// Current automatic scale (without the text preference), for other systems.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct ResolutionScale(pub f32);

impl Default for ResolutionScale {
    fn default() -> Self {
        Self(1.0)
    }
}

pub struct DisplayPlugin;

impl Plugin for DisplayPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<DisplaySettings>() {
            app.insert_resource(DisplaySettings::load());
        }
        app.init_resource::<ResolutionScale>().add_systems(
            Update,
            (
                display_hotkeys,
                apply_display_settings,
                update_resolution_scale,
            )
                .chain(),
        );
    }
}

fn display_hotkeys(keys: Res<ButtonInput<KeyCode>>, mut settings: ResMut<DisplaySettings>) {
    if keys.just_pressed(KeyCode::F11) {
        settings.mode = if settings.mode == DisplayMode::Windowed {
            DisplayMode::Borderless
        } else {
            DisplayMode::Windowed
        };
    }
}

fn apply_display_settings(
    mut commands: Commands,
    settings: Res<DisplaySettings>,
    mut first_run: Local<bool>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    q_camera: Query<(Entity, Has<Bloom>), With<CosmicMapCamera>>,
) {
    for (camera, has_bloom) in &q_camera {
        if settings.bloom && !has_bloom {
            commands.entity(camera).insert((
                Hdr,
                Bloom {
                    intensity: 0.16,
                    ..Bloom::NATURAL
                },
            ));
        } else if !settings.bloom && has_bloom {
            commands.entity(camera).remove::<(Bloom, Hdr)>();
        }
    }
    if !settings.is_changed() {
        return;
    }
    let mode = settings.mode.window_mode();
    if window.mode != mode {
        window.mode = mode;
    }
    // The first change is the initial insert; only persist real edits.
    if *first_run {
        settings.save();
    }
    *first_run = true;
}

fn update_resolution_scale(
    settings: Res<DisplaySettings>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut ui_scale: ResMut<UiScale>,
    mut resolution: ResMut<ResolutionScale>,
    mut gizmo_store: ResMut<GizmoConfigStore>,
    runtime: Res<GameRuntimeState>,
) {
    let base = resolution_scale(window.width(), window.height());
    if (resolution.0 - base).abs() > 1e-3 {
        resolution.0 = base;
    }
    let target = base * settings.text_scale;
    if (ui_scale.0 - target).abs() > 1e-3 {
        ui_scale.0 = target;
    }
    // Gizmo line widths are in screen pixels: grow them with the map.
    let (config, _) = gizmo_store.config_mut::<DefaultGizmoConfigGroup>();
    let width = 1.8 * base * if runtime.show_main_menu { 0.8 } else { 1.0 };
    if (config.line.width - width).abs() > 1e-3 {
        config.line.width = width;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_resolutions_scale_from_the_1080p_canvas() {
        assert_eq!(resolution_scale(1920.0, 1080.0), 1.0);
        assert!((resolution_scale(2560.0, 1440.0) - 1.3333).abs() < 1e-3);
        assert_eq!(resolution_scale(3840.0, 2160.0), 2.0);
        // Narrow tiled windows are limited by width so both side panels still fit.
        assert!((resolution_scale(1240.0, 1304.0) - 0.775).abs() < 1e-3);
        assert_eq!(resolution_scale(0.0, 0.0), 1.0);
    }

    #[test]
    fn text_scale_cycles_through_presets() {
        let mut s = DisplaySettings::default();
        let mut seen = Vec::new();
        for _ in 0..TEXT_SCALE_STEPS.len() {
            s.text_scale = s.next_text_scale();
            seen.push(s.text_scale);
        }
        assert_eq!(seen, vec![1.15, 1.3, 1.5, 0.9, 1.0]);
    }

    #[test]
    fn settings_round_trip_and_tolerate_missing_fields() {
        let s = DisplaySettings {
            mode: DisplayMode::Windowed,
            text_scale: 1.3,
            bloom: false,
        };
        let back: DisplaySettings =
            serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back, s);
        let partial: DisplaySettings = serde_json::from_str(r#"{"bloom":false}"#).unwrap();
        assert_eq!(partial.mode, DisplayMode::Borderless);
        assert_eq!(partial.text_scale, 1.0);
    }
}
