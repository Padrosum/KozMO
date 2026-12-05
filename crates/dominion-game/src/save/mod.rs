//! Save slots, platform save directory resolution and autosave.
//!
//! Save files keep the versioned `dominion_sim` envelope format; this module only
//! decides *where* they live and *when* they are written.

use crate::plugins::GameRuntimeState;
use bevy::prelude::*;
use dominion_sim::{load_from_path, save_to_path_atomic, GameOutcome};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Application directory name, shared with the installer launcher (`install.sh`).
const APP_DIR_NAME: &str = "kozmo";
/// Pre-v0.3 location, relative to the working directory. Still read as a fallback.
const LEGACY_SAVE_DIR: &str = "saves";
/// Environment override for the save directory (tests, portable installs).
const SAVE_DIR_ENV: &str = "KOZMO_SAVE_DIR";
/// Autosave cadence in simulation turns.
pub const AUTOSAVE_INTERVAL_TICKS: u64 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveSlot {
    /// Manual quick slot (`F5` / `F9`).
    Quick,
    /// Written every [`AUTOSAVE_INTERVAL_TICKS`] turns (`Shift+F9` loads it).
    Auto,
}

impl SaveSlot {
    fn file_name(self) -> &'static str {
        match self {
            // Kept from v0.2 so existing quick saves continue to load.
            Self::Quick => "eternal_dominion.sav",
            Self::Auto => "autosave.sav",
        }
    }

    fn label_tr(self) -> &'static str {
        match self {
            Self::Quick => "Hızlı kayıt",
            Self::Auto => "Otomatik kayıt",
        }
    }
}

pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AutosaveTracker>()
            .add_systems(Update, (handle_save_load_hotkeys, autosave_on_interval));
    }
}

#[derive(Resource, Default)]
struct AutosaveTracker {
    last_saved_tick: u64,
}

/// Resolves the platform save directory without extra dependencies.
///
/// Order: `KOZMO_SAVE_DIR`, then the OS data directory (`$XDG_DATA_HOME` or
/// `~/.local/share` on Linux, `%APPDATA%` on Windows, `~/Library/Application Support`
/// on macOS) joined with `kozmo/saves`, and finally the legacy relative `saves`.
fn resolve_save_dir(env: impl Fn(&str) -> Option<OsString>) -> PathBuf {
    let non_empty = |key: &str| env(key).filter(|v| !v.is_empty()).map(PathBuf::from);

    if let Some(dir) = non_empty(SAVE_DIR_ENV) {
        return dir;
    }

    let data_dir = if cfg!(target_os = "windows") {
        non_empty("APPDATA")
    } else if cfg!(target_os = "macos") {
        non_empty("HOME").map(|home| home.join("Library/Application Support"))
    } else {
        non_empty("XDG_DATA_HOME").or_else(|| non_empty("HOME").map(|h| h.join(".local/share")))
    };

    match data_dir {
        Some(dir) => dir.join(APP_DIR_NAME).join("saves"),
        None => PathBuf::from(LEGACY_SAVE_DIR),
    }
}

pub fn save_dir() -> PathBuf {
    resolve_save_dir(|key| std::env::var_os(key))
}

pub fn slot_path(slot: SaveSlot) -> PathBuf {
    save_dir().join(slot.file_name())
}

/// Path to read a slot from: the current location, or the legacy working-directory
/// file when only that one exists (saves made by v0.2 when run outside the launcher).
fn readable_slot_path(slot: SaveSlot) -> PathBuf {
    let current = slot_path(slot);
    if current.exists() {
        return current;
    }
    let legacy = Path::new(LEGACY_SAVE_DIR).join(slot.file_name());
    if legacy.exists() {
        legacy
    } else {
        current
    }
}

fn write_slot(runtime: &GameRuntimeState, slot: SaveSlot) -> Result<PathBuf, String> {
    let path = slot_path(slot);
    save_to_path_atomic(&path, &runtime.sim)
        .map(|()| path)
        .map_err(|err| err.to_string())
}

pub fn save_game_state(runtime: &mut GameRuntimeState) {
    runtime.status_message = match write_slot(runtime, SaveSlot::Quick) {
        Ok(path) => format!(
            "Oyun başarıyla kaydedildi: {} (Tur {})",
            path.display(),
            runtime.sim.tick
        ),
        Err(err) => format!("Kayıt hatası: {err}"),
    };
}

pub fn load_game_state(runtime: &mut GameRuntimeState) {
    load_slot(runtime, SaveSlot::Quick);
}

fn load_slot(runtime: &mut GameRuntimeState, slot: SaveSlot) {
    let path = readable_slot_path(slot);
    match load_from_path(&path) {
        Ok(envelope) => {
            let tick = envelope.saved_at_tick;
            runtime.sim = envelope.state;
            runtime.selected_universe_id = 0;
            runtime.tick_accumulator = 0.0;
            runtime.status_message = format!(
                "{} yüklendi (Tur {tick}, Şema v{}): {}",
                slot.label_tr(),
                envelope.schema_version,
                path.display()
            );
        }
        Err(err) => {
            runtime.status_message = format!("{} yüklenemedi: {err}", slot.label_tr());
        }
    }
}

fn should_autosave(runtime: &GameRuntimeState, last_saved_tick: u64) -> bool {
    let tick = runtime.sim.tick;
    !runtime.show_main_menu
        && tick > 0
        && tick.is_multiple_of(AUTOSAVE_INTERVAL_TICKS)
        && tick != last_saved_tick
        && matches!(runtime.sim.outcome, GameOutcome::Ongoing)
}

fn autosave_on_interval(
    mut runtime: ResMut<GameRuntimeState>,
    mut tracker: ResMut<AutosaveTracker>,
) {
    if !should_autosave(&runtime, tracker.last_saved_tick) {
        return;
    }
    // Record the attempt either way so a failing disk does not retry every frame.
    tracker.last_saved_tick = runtime.sim.tick;
    if let Err(err) = write_slot(&runtime, SaveSlot::Auto) {
        runtime.status_message = format!("Otomatik kayıt hatası: {err}");
    }
}

fn handle_save_load_hotkeys(
    keys: Res<ButtonInput<KeyCode>>,
    mut runtime: ResMut<GameRuntimeState>,
    mut tracker: ResMut<AutosaveTracker>,
) {
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    if keys.just_pressed(KeyCode::F5) {
        save_game_state(&mut runtime);
    } else if keys.just_pressed(KeyCode::F9) {
        let slot = if shift {
            SaveSlot::Auto
        } else {
            SaveSlot::Quick
        };
        load_slot(&mut runtime, slot);
        // Do not immediately overwrite the autosave with the state just loaded.
        tracker.last_saved_tick = runtime.sim.tick;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env_from(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        let map: HashMap<String, OsString> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), OsString::from(v)))
            .collect();
        move |key| map.get(key).cloned()
    }

    #[test]
    fn env_override_wins() {
        let dir = resolve_save_dir(env_from(&[
            ("KOZMO_SAVE_DIR", "/tmp/kozmo-test"),
            ("HOME", "/home/x"),
        ]));
        assert_eq!(dir, PathBuf::from("/tmp/kozmo-test"));
    }

    #[test]
    fn empty_values_fall_back_to_legacy_relative_dir() {
        let dir = resolve_save_dir(env_from(&[("KOZMO_SAVE_DIR", ""), ("HOME", "")]));
        assert_eq!(dir, PathBuf::from(LEGACY_SAVE_DIR));
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn linux_matches_installer_launcher_layout() {
        let xdg = resolve_save_dir(env_from(&[("XDG_DATA_HOME", "/d"), ("HOME", "/h")]));
        assert_eq!(xdg, PathBuf::from("/d/kozmo/saves"));
        let home = resolve_save_dir(env_from(&[("HOME", "/h")]));
        assert_eq!(home, PathBuf::from("/h/.local/share/kozmo/saves"));
    }
}
