use crate::{
    art::ArtLibrary,
    audio::CosmicSfxKind,
    display::{DisplaySettings, ResolutionScale},
    map::PointerOverUi,
    plugins::{
        GameRuntimeState, InspectorTab, MapVfxKind, OwnershipFilter, SimSpeed, UiFonts,
        UniverseSortMode,
    },
    save::{load_game_state, save_game_state},
};
use bevy::{
    app::AppExit,
    picking::hover::Hovered,
    prelude::*,
    text::LineHeight,
    ui::Pressed,
    ui_widgets::{Activate, Button},
};
use dominion_content::{
    built_in_guide_chapters, built_in_scenarios, powers_for_tree, universe_type_profile,
};
use dominion_sim::{
    DivineAction, GameOutcome, GatewayState, PowerId, PowerTree, ResourceExpenditure,
    ResourceRemovalReason, ResourceSource, Threat, TutorialStep, UniverseType,
    CONSECRATE_SOULS_COOLDOWN, CONSECRATE_SOULS_COST_GROWTH_PERCENT,
    CREATION_REQUIRED_SHAPED_UNIVERSES, DOMINION_REQUIRED_DOMINATED,
    DOMINION_REQUIRED_FULL_ALLEGIANCE, DOMINION_REQUIRED_SEALED_RIVALS,
    EXPANSION_COST_PERCENT_PER_UNIVERSE, OVEREXTENSION_FREE_UNIVERSES, PLAYER_DEITY_ID,
    POWER_COST_GROWTH_PERCENT, TRANSCENDENCE_REQUIRED_FULL_ALLEGIANCE,
    TRANSCENDENCE_REQUIRED_POWERS, TRANSCENDENCE_STEP_COOLDOWN,
};

mod actions;
mod components;
mod demo;
mod hud;
mod inspector;
mod layout;
mod overlays;
mod pantheon;
mod theme;
mod tooltips;

use actions::*;
use components::*;
use hud::*;
use inspector::*;
use layout::*;
use overlays::*;
use pantheon::*;
use theme::*;
use tooltips::*;

pub const POOL_SLOTS_PER_PAGE: usize = 10;

pub struct CosmicUiPlugin;

impl Plugin for CosmicUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(demo::DemoPlugin)
            .add_systems(Startup, setup_cosmic_ui)
            .add_observer(on_ui_button_activate)
            .add_systems(
                Update,
                (
                    apply_custom_font_to_added_texts,
                    update_button_visuals,
                    refresh_button_hover_tooltip,
                    refresh_top_bar_cards,
                    refresh_left_panel_text,
                    refresh_right_inspector_text,
                    refresh_bottom_event_log_text,
                    refresh_turn_summary_text,
                    refresh_endgame_modal,
                    refresh_main_menu_overlay,
                    refresh_gameplay_hud_visibility,
                    animate_main_menu_entry,
                    refresh_pantheon_card,
                    handle_ui_pointer_and_scroll,
                ),
            );
    }
}
