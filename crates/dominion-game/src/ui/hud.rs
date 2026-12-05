//! Per-frame refresh of buttons, top bar and left pool panel.

use super::*;

#[derive(Default, PartialEq, Eq, Clone, Copy)]
pub(super) struct FilteredPoolCacheKey {
    pub(super) initialized: bool,
    pub(super) tick: u64,
    pub(super) ledger_len: usize,
    pub(super) next_event_id: u64,
    pub(super) type_filter: Option<UniverseType>,
    pub(super) ownership_filter: OwnershipFilter,
    pub(super) sort_mode: UniverseSortMode,
}

#[derive(Default)]
pub(super) struct FilteredPoolCache {
    pub(super) key: FilteredPoolCacheKey,
    pub(super) ids: Vec<u32>,
}

impl FilteredPoolCache {
    pub(super) fn current_key(runtime: &GameRuntimeState) -> FilteredPoolCacheKey {
        FilteredPoolCacheKey {
            initialized: true,
            tick: runtime.sim.tick,
            ledger_len: runtime.sim.ledger.recent_entries.len(),
            next_event_id: runtime.sim.next_event_id,
            type_filter: runtime.type_filter,
            ownership_filter: runtime.ownership_filter,
            sort_mode: runtime.sort_mode,
        }
    }

    pub(super) fn get<'a>(&'a mut self, runtime: &GameRuntimeState) -> &'a [u32] {
        let cur_key = Self::current_key(runtime);
        if self.key != cur_key {
            self.key = cur_key;
            self.ids = runtime.filtered_sorted_universes();
        }
        &self.ids
    }
}

#[derive(Default, PartialEq, Eq, Clone, Copy)]
pub(super) struct RightInspectorCacheKey {
    pub(super) initialized: bool,
    pub(super) tick: u64,
    pub(super) ledger_len: usize,
    pub(super) next_event_id: u64,
    pub(super) selected_universe_id: u32,
    pub(super) inspected_gateway: Option<(u32, u32)>,
    pub(super) selected_rival_deity_id: u32,
    pub(super) active_tab: InspectorTab,
    pub(super) guide_chapter_index: usize,
    pub(super) tutorial_step: TutorialStep,
    pub(super) tutorial_collapsed: bool,
    pub(super) active_scenario_index: usize,
    pub(super) focused_universe_id: Option<u32>,
    pub(super) ui_theme_index: usize,
}

#[derive(Default, PartialEq, Eq, Clone)]
pub(super) struct BottomLogCacheKey {
    pub(super) initialized: bool,
    pub(super) tick: u64,
    pub(super) next_event_id: u64,
    pub(super) status_message: String,
}

pub(super) type ButtonVisualQuery<'a> = (
    &'a Hovered,
    Has<Pressed>,
    Option<&'a UiAction>,
    Option<&'a LeftQuickSlotButton>,
    Option<&'a MainMenuActionButton>,
    &'a mut BackgroundColor,
    &'a mut BorderColor,
);

pub(super) fn update_button_visuals(
    time: Res<Time>,
    runtime: Res<GameRuntimeState>,
    mut pool_cache: Local<FilteredPoolCache>,
    mut q_buttons: Query<ButtonVisualQuery, With<Button>>,
) {
    let dt = time.delta_secs();
    let blend = (dt * 14.0).min(1.0);
    let (theme_normal_bg, theme_active_bg, theme_normal_border) =
        theme_btn_palette(runtime.ui_theme_index);
    let filtered = pool_cache.get(&runtime);

    for (hovered, pressed, action_opt, slot_opt, menu_action_opt, mut bg, mut border) in
        &mut q_buttons
    {
        let is_active_toggle =
            action_opt.is_some_and(|act| is_action_currently_selected(act, &runtime));
        let is_sovereign_locked =
            action_opt.is_some_and(|act| is_ui_action_sovereign_locked(act, &runtime));
        let is_affordable = action_opt.is_none_or(|act| can_afford_ui_action(act, &runtime));

        // Check if this button is a universe quick-slot button
        let slot_highlight = slot_opt.and_then(|s| {
            let abs_idx = runtime.pool_page * POOL_SLOTS_PER_PAGE + s.0;
            filtered.get(abs_idx).copied()
        });

        let is_main_menu_action = menu_action_opt.is_some();

        let (target_bg, target_border) = if is_sovereign_locked {
            (
                COL_BTN_LOCKED,
                COL_ACCENT_CRIMSON.with_alpha(if hovered.get() { 0.55 } else { 0.25 }),
            )
        } else if pressed {
            (COL_BTN_PRESSED, COL_ACCENT_GOLD)
        } else if hovered.get() {
            if is_main_menu_action {
                let hover_border = match action_opt {
                    Some(UiAction::MainMenuStartNewGame) => COL_ACCENT_GOLD,
                    Some(UiAction::ExitGame) => COL_ACCENT_CRIMSON,
                    _ => COL_ACCENT_TURQUOISE,
                };
                (COL_BG_PANEL.with_alpha(0.68), hover_border)
            } else {
                (COL_BTN_HOVER, COL_ACCENT_TURQUOISE)
            }
        } else if is_main_menu_action {
            let hero_background = match action_opt {
                Some(UiAction::MainMenuStartNewGame) => COL_ACCENT_GOLD.with_alpha(0.12),
                Some(UiAction::ToggleMainMenuSettings) if runtime.main_menu_settings_open => {
                    COL_BG_PANEL.with_alpha(0.58)
                }
                _ => COL_BG_PANEL.with_alpha(0.14),
            };
            let hero_border = match action_opt {
                Some(UiAction::MainMenuStartNewGame) => COL_ACCENT_GOLD.with_alpha(0.68),
                Some(UiAction::ToggleMainMenu) => COL_ACCENT_TURQUOISE.with_alpha(0.48),
                Some(UiAction::ToggleMainMenuSettings) if runtime.main_menu_settings_open => {
                    COL_ACCENT_GOLD.with_alpha(0.62)
                }
                Some(UiAction::ExitGame) => COL_ACCENT_CRIMSON.with_alpha(0.26),
                _ => COL_TEXT_SECONDARY.with_alpha(0.18),
            };
            (hero_background, hero_border)
        } else if let Some(u_id) = slot_highlight {
            let u = &runtime.sim.universes[u_id as usize];
            let is_sel = u_id == runtime.selected_universe_id;
            let border_col = if is_sel {
                COL_ACCENT_GOLD
            } else if u.discovered_by_player && u.has_full_allegiance(PLAYER_DEITY_ID) {
                COL_ACCENT_GOLD.with_alpha(0.75)
            } else if u.discovered_by_player && u.is_dominated_by(PLAYER_DEITY_ID) {
                COL_ACCENT_PURPLE.with_alpha(0.70)
            } else if u.discovered_by_player && (u.danger_level >= 65.0 || u.stability <= 30.0) {
                COL_ACCENT_CRIMSON.with_alpha(0.75)
            } else {
                COL_ACCENT_TURQUOISE.with_alpha(0.30)
            };
            (
                if is_sel {
                    theme_active_bg
                } else {
                    theme_normal_bg
                },
                border_col,
            )
        } else if is_active_toggle {
            (theme_active_bg, COL_ACCENT_GOLD.with_alpha(0.92))
        } else if !is_affordable {
            (
                Color::srgb_u8(0x14, 0x10, 0x22),
                COL_TEXT_SECONDARY.with_alpha(0.22),
            )
        } else {
            (theme_normal_bg, theme_normal_border)
        };

        let next_bg = lerp_color(bg.0, target_bg, blend);
        if color_differs(bg.0, next_bg) {
            bg.0 = next_bg;
        }
        let cur_border = border.top;
        let next_border = lerp_color(cur_border, target_border, blend);
        if color_differs(cur_border, next_border) {
            border.set_all(next_border);
        }
    }
}

pub(super) fn refresh_top_bar_cards(
    time: Res<Time>,
    mut runtime: ResMut<GameRuntimeState>,
    mut q_cards: Query<(&TopResourceCardKind, &mut Text, &mut TextColor)>,
) {
    let dt = time.delta_secs();
    if runtime.ui_resource_flash_timer > 0.0 {
        runtime.ui_resource_flash_timer = (runtime.ui_resource_flash_timer - dt).max(0.0);
    }

    let flash_t = (runtime.ui_resource_flash_timer / 0.65).clamp(0.0, 1.0);
    let player = runtime.sim.player_deity();
    let res = player.resources;
    let inc = player.last_tick_income;
    let dom_count = runtime.sim.dominated_universe_count(PLAYER_DEITY_ID);
    let full_count = runtime.sim.full_allegiance_universe_count(PLAYER_DEITY_ID);

    for (kind, mut text, mut color) in &mut q_cards {
        let base_col = match kind {
            TopResourceCardKind::Souls if inc.souls < 0 => COL_ACCENT_CRIMSON,
            TopResourceCardKind::Souls if inc.souls > 0 => {
                lerp_color(COL_TEXT_PRIMARY, COL_ACCENT_TURQUOISE, 0.35)
            }
            TopResourceCardKind::Influence if inc.influence < 0 => COL_ACCENT_CRIMSON,
            TopResourceCardKind::Influence if inc.influence > 0 => {
                lerp_color(COL_TEXT_PRIMARY, COL_ACCENT_GOLD, 0.35)
            }
            TopResourceCardKind::Essence if inc.cosmic_essence < 0 => COL_ACCENT_CRIMSON,
            TopResourceCardKind::Essence if inc.cosmic_essence > 0 => {
                lerp_color(COL_TEXT_PRIMARY, COL_ACCENT_TURQUOISE, 0.40)
            }
            TopResourceCardKind::TurnAndSpeed => COL_TEXT_SECONDARY,
            _ => COL_TEXT_PRIMARY,
        };
        let target_col = lerp_color(base_col, COL_ACCENT_GOLD, flash_t * 0.85);
        if color_differs(color.0, target_col) {
            color.0 = target_col;
        }
        let next_str = match kind {
            TopResourceCardKind::DeityIdentityAndTurn => player.name.clone(),
            TopResourceCardKind::TurnAndSpeed => {
                format!(
                    "TUR {} · {}",
                    runtime.sim.tick,
                    runtime.speed.label_tr().to_uppercase()
                )
            }
            TopResourceCardKind::Souls => format!("{}  {:+}", res.souls, inc.souls),
            TopResourceCardKind::Influence => {
                format!("{}  {:+}", res.influence, inc.influence)
            }
            TopResourceCardKind::Essence => {
                format!("{}  {:+}", res.cosmic_essence, inc.cosmic_essence)
            }
            TopResourceCardKind::DominionAndVictory => {
                format!(
                    "Tam {}/{} · Baskın {}/{} · %{:.0}",
                    full_count,
                    DOMINION_REQUIRED_FULL_ALLEGIANCE,
                    dom_count,
                    DOMINION_REQUIRED_DOMINATED,
                    player.ascension_progress
                )
            }
        };
        set_text_if_changed(&mut text, next_str);
    }
}

pub(super) fn refresh_left_panel_text(
    runtime: Res<GameRuntimeState>,
    mut pool_cache: Local<FilteredPoolCache>,
    mut last_page: Local<Option<usize>>,
    mut last_key: Local<FilteredPoolCacheKey>,
    mut q_summary: Single<&mut Text, (With<LeftPoolSummaryText>, Without<LeftQuickSlotLabel>)>,
    mut q_slots: Query<(&LeftQuickSlotLabel, &mut Text), Without<LeftPoolSummaryText>>,
) {
    let cur_key = FilteredPoolCache::current_key(&runtime);
    if *last_key == cur_key && *last_page == Some(runtime.pool_page) {
        return;
    }
    *last_key = cur_key;
    *last_page = Some(runtime.pool_page);
    let filtered = pool_cache.get(&runtime);

    let discovered_total = runtime
        .sim
        .universes
        .iter()
        .filter(|u| u.discovered_by_player && !u.is_destroyed)
        .count();
    let full_allegiance_total = runtime.sim.full_allegiance_universe_count(PLAYER_DEITY_ID);
    let total_pages = (filtered.len().saturating_sub(1) / POOL_SLOTS_PER_PAGE) + 1;
    let cur_page = (runtime.pool_page + 1).min(total_pages);

    let type_name = runtime
        .type_filter
        .map(|t| t.short_tag_tr())
        .unwrap_or("Tümü");

    set_text_if_changed(
        &mut q_summary,
        format!(
            "Durum: {} · Tür: {} · Sıra: {}\nSayfa: {}/{} ({} Evren) · Keşif: {}/60 · ★ Tam: {}",
            runtime.ownership_filter.label_tr(),
            type_name,
            runtime.sort_mode.label_tr(),
            cur_page,
            total_pages,
            filtered.len(),
            discovered_total,
            full_allegiance_total,
        ),
    );

    for (slot_marker, mut slot_text) in &mut q_slots {
        let abs_idx = runtime.pool_page * POOL_SLOTS_PER_PAGE + slot_marker.0;
        let next_slot = if let Some(&u_id) = filtered.get(abs_idx) {
            let u = &runtime.sim.universes[u_id as usize];
            if u.discovered_by_player {
                let inf = u.influence_of(PLAYER_DEITY_ID);
                let badge = if u.has_full_allegiance(PLAYER_DEITY_ID) {
                    "★ TAM"
                } else if u.is_dominated_by(PLAYER_DEITY_ID) {
                    "◆ BİZİM"
                } else if u.dominant_deity().is_some() {
                    "⚔ RAKİP"
                } else {
                    "○ NÖTR"
                };
                format!("[{}] {} (%{:.0})", badge, u.name, inf)
            } else {
                format!("[? GİZEMLİ] Bölge #{}", u.id + 1)
            }
        } else {
            "- Boş Yuva -".to_string()
        };
        set_text_if_changed(&mut slot_text, next_slot);
    }
}

/// Inspector content identity; a change scrolls the reading area back to the top.
type InspectorView = (InspectorTab, u32, usize, Option<(u32, u32)>);

/// Tracks whether the mouse is over a HUD node and scrolls the reading area.
#[allow(clippy::too_many_arguments)] // Bevy system parameters
pub(super) fn handle_ui_pointer_and_scroll(
    hover_map: Res<bevy::picking::hover::HoverMap>,
    mouse_scroll: Res<bevy::input::mouse::AccumulatedMouseScroll>,
    runtime: Res<GameRuntimeState>,
    mut pointer_over_ui: ResMut<PointerOverUi>,
    q_nodes: Query<(), With<Node>>,
    q_parents: Query<&ChildOf>,
    mut q_scroll: Query<(Entity, &mut ScrollPosition, &ComputedNode), With<ScrollableBody>>,
    mut last_view: Local<Option<InspectorView>>,
) {
    let hovered: Vec<Entity> = hover_map
        .values()
        .flat_map(|hits| hits.keys().copied())
        .filter(|&e| q_nodes.contains(e))
        .collect();
    let over = !hovered.is_empty();
    if pointer_over_ui.0 != over {
        pointer_over_ui.0 = over;
    }

    // A new page of content starts at the top.
    let view = (
        runtime.active_tab,
        runtime.selected_universe_id,
        runtime.guide_chapter_index,
        runtime.inspected_gateway,
    );
    let reset = *last_view != Some(view);
    *last_view = Some(view);

    let dy = match mouse_scroll.unit {
        bevy::input::mouse::MouseScrollUnit::Line => mouse_scroll.delta.y * 42.0,
        bevy::input::mouse::MouseScrollUnit::Pixel => mouse_scroll.delta.y,
    };
    for (entity, mut pos, computed) in &mut q_scroll {
        if reset && pos.y != 0.0 {
            pos.y = 0.0;
            continue;
        }
        if dy.abs() < 0.01 {
            continue;
        }
        let inside = hovered.iter().any(|&h| {
            let mut cur = h;
            for _ in 0..8 {
                if cur == entity {
                    return true;
                }
                match q_parents.get(cur) {
                    Ok(parent) => cur = parent.parent(),
                    Err(_) => return false,
                }
            }
            false
        });
        if inside {
            let max = ((computed.content_size.y - computed.size.y) * computed.inverse_scale_factor)
                .max(0.0);
            pos.y = (pos.y - dy).clamp(0.0, max);
        }
    }
}
