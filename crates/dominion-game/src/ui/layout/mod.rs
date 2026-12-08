//! One-time HUD construction ("Taş Oyma" design, see DESIGN.md).
//!
//! All sizes are 1080p design pixels; `display` scales them to the native
//! resolution. Runtime systems find nodes through marker components only, so the
//! hierarchy here can change freely.

use super::*;

mod inspector_tabs;
mod main_menu;
mod widgets;

use inspector_tabs::spawn_inspector;
use main_menu::spawn_main_menu;
use widgets::{
    button_row, segmented, spawn_action_btn, spawn_dynamic_slot_btn, spawn_top_resource_card, BtnW,
};

pub(super) fn setup_cosmic_ui(
    mut commands: Commands,
    art: Res<ArtLibrary>,
    runtime: Res<GameRuntimeState>,
) {
    let player = runtime.sim.player_deity();
    let player_sigil = art.sigil(player.archetype);
    let player_signature = player.signature();
    let signature_icon = art.signature_icon(player_signature);
    let pantheon: Vec<(u32, String, Handle<Image>)> = runtime
        .sim
        .deities
        .iter()
        .map(|d| {
            let label = if d.id == PLAYER_DEITY_ID {
                "Sen".to_string()
            } else {
                d.name.chars().take(10).collect()
            };
            (d.id, label, art.sigil(d.archetype))
        })
        .collect();
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::all(px(HUD_GAP)),
                row_gap: px(HUD_GAP),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            spawn_top_bar(root, player_sigil.clone());
            spawn_middle_row(root, signature_icon, player_signature.name_tr(), &pantheon);
            spawn_event_log(root);
            spawn_main_menu(root, player_sigil);
            spawn_hover_tooltip(root);
        });
}

// ==================== 1. TOP BAR ====================

fn spawn_top_bar(root: &mut ChildSpawnerCommands, player_sigil: Handle<Image>) {
    root.spawn((
        GameplayHudLayer,
        Node {
            width: percent(100),
            height: px(66),
            padding: UiRect::axes(px(12), px(6)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            column_gap: px(10),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(PANEL_RADIUS)),
            flex_shrink: 0.0,
            ..default()
        },
        stone_panel(),
    ))
    .with_children(|top| {
        // Identity: sigil + deity name + turn/speed
        top.spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(10),
            ..default()
        })
        .with_children(|id| {
            id.spawn((
                TopBarPlayerSigil,
                ImageNode::new(player_sigil),
                Node {
                    width: px(50),
                    height: px(50),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            id.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(1),
                min_width: px(150),
                ..default()
            })
            .with_children(|col| {
                col.spawn((
                    TopResourceCardKind::DeityIdentityAndTurn,
                    label("Aethelgard", TS_TITLE, COL_TEXT_PRIMARY),
                ));
                col.spawn((
                    TopResourceCardKind::TurnAndSpeed,
                    label("Tur 0 · 1x", TS_SMALL, COL_TEXT_SECONDARY),
                ));
            });
        });

        // Resource tiles
        top.spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(8),
            flex_grow: 1.0,
            ..default()
        })
        .with_children(|tiles| {
            spawn_top_resource_card(tiles, TopResourceCardKind::Souls, "Ruh", 128.0);
            spawn_top_resource_card(tiles, TopResourceCardKind::Influence, "Nüfuz", 128.0);
            spawn_top_resource_card(tiles, TopResourceCardKind::Essence, "Kozmik öz", 128.0);
            spawn_top_resource_card(
                tiles,
                TopResourceCardKind::DominionAndVictory,
                "Zafer yolu",
                250.0,
            );
        });

        // Time controls and system buttons
        top.spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(8),
            ..default()
        })
        .with_children(|right| {
            right.spawn(segmented()).with_children(|speed| {
                spawn_action_btn(
                    speed,
                    "❚❚",
                    UiAction::SetSpeed(SimSpeed::Paused),
                    BtnW::Auto,
                );
                spawn_action_btn(
                    speed,
                    "1x",
                    UiAction::SetSpeed(SimSpeed::Normal1x),
                    BtnW::Auto,
                );
                spawn_action_btn(
                    speed,
                    "2x",
                    UiAction::SetSpeed(SimSpeed::Fast2x),
                    BtnW::Auto,
                );
                spawn_action_btn(
                    speed,
                    "5x",
                    UiAction::SetSpeed(SimSpeed::Ultra5x),
                    BtnW::Auto,
                );
                spawn_action_btn(speed, "+1 Tur", UiAction::StepOneTick, BtnW::Auto);
            });
            right.spawn(segmented()).with_children(|sys| {
                spawn_action_btn(sys, "◎ Katman", UiAction::CycleMapOverlayMode, BtnW::Auto);
                spawn_action_btn(
                    sys,
                    "Wiki",
                    UiAction::SelectTab(InspectorTab::GuideAndTutorial),
                    BtnW::Auto,
                );
                spawn_action_btn(sys, "Kaydet", UiAction::QuickSave, BtnW::Auto);
                spawn_action_btn(sys, "Yükle", UiAction::QuickLoad, BtnW::Auto);
                spawn_action_btn(sys, "☰ Menü", UiAction::ToggleMainMenu, BtnW::Auto);
            });
        });
    });
}

// ==================== 2. MIDDLE ROW ====================

fn spawn_middle_row(
    root: &mut ChildSpawnerCommands,
    signature_icon: Handle<Image>,
    signature_name: &str,
    pantheon: &[(u32, String, Handle<Image>)],
) {
    root.spawn((
        GameplayHudLayer,
        Node {
            width: percent(100),
            flex_grow: 1.0,
            flex_basis: px(0),
            min_height: px(0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            overflow: Overflow::clip(),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|mid| {
        spawn_universe_atlas(mid);
        spawn_endgame_modal(mid);
        spawn_inspector(mid, signature_icon, signature_name, pantheon);
    });
}

/// Left panel: the 60-universe atlas with filters and pages.
fn spawn_universe_atlas(mid: &mut ChildSpawnerCommands) {
    mid.spawn((
        Node {
            width: px(LEFT_PANEL_W),
            height: percent(100),
            min_height: px(0),
            padding: UiRect::all(px(14)),
            flex_direction: FlexDirection::Column,
            row_gap: px(7),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(PANEL_RADIUS)),
            flex_shrink: 0.0,
            overflow: Overflow::clip(),
            ..default()
        },
        stone_panel(),
    ))
    .with_children(|left| {
        left.spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(1),
            ..default()
        })
        .with_children(|h| {
            h.spawn(label("Evren Atlası", TS_TITLE, COL_TEXT_PRIMARY));
            h.spawn((label("Kozmik havuz · 60 EVREN", TS_SMALL, COL_ACCENT_GOLD),));
        });

        spawn_section_header(left, "Süzgeç", COL_ACCENT_TURQUOISE);
        left.spawn(button_row()).with_children(|f_row| {
            for of in OwnershipFilter::ALL {
                spawn_action_btn(
                    f_row,
                    of.label_tr(),
                    UiAction::SetOwnershipFilter(of),
                    BtnW::Third,
                );
            }
        });
        left.spawn(button_row()).with_children(|c_row| {
            spawn_action_btn(c_row, "Kategori ↻", UiAction::CycleTypeFilter, BtnW::Half);
            spawn_action_btn(c_row, "Sırala ↻", UiAction::CycleSortMode, BtnW::Half);
        });

        left.spawn((
            LeftPoolSummaryText,
            label("Havuz yükleniyor...", TS_SMALL, COL_TEXT_SECONDARY),
            LineHeight::RelativeToFont(1.35),
        ));

        spawn_section_header(left, "Evrenler", COL_ACCENT_GOLD);
        left.spawn(Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
            flex_grow: 1.0,
            min_height: px(0),
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|list| {
            for slot in 0..POOL_SLOTS_PER_PAGE {
                spawn_dynamic_slot_btn(list, slot, UiAction::SelectFilteredSlot(slot));
            }
        });

        left.spawn(button_row()).with_children(|p_row| {
            spawn_action_btn(p_row, "‹ Önceki", UiAction::PrevPoolPage, BtnW::Half);
            spawn_action_btn(p_row, "Sonraki ›", UiAction::NextPoolPage, BtnW::Half);
        });
    });
}

/// Centre: victory / defeat window (hidden until the game ends).
fn spawn_endgame_modal(mid: &mut ChildSpawnerCommands) {
    mid.spawn((
        EndgameModalOverlay,
        Node {
            width: px(600),
            padding: UiRect::all(px(24)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(PANEL_RADIUS)),
            align_self: AlignSelf::Center,
            display: Display::None,
            flex_direction: FlexDirection::Column,
            row_gap: px(14),
            ..default()
        },
        BackgroundColor(Color::srgba_u8(0x0C, 0x11, 0x24, 0xF7)),
        BorderColor::all(COL_ACCENT_GOLD.with_alpha(0.7)),
        raised_shadow(),
    ))
    .with_children(|modal| {
        modal.spawn((
            EndgameModalBodyText,
            body_text("Kozmik Sonuç", COL_TEXT_PRIMARY),
        ));
        modal.spawn(button_row()).with_children(|m_btns| {
            spawn_action_btn(
                m_btns,
                "Sonsuz Havuz Modunda Devam Et (Sandbox)",
                UiAction::ContinueInSandbox,
                BtnW::Full,
            );
            spawn_action_btn(
                m_btns,
                "Yeni Oyun: Kozmik Yükseliş",
                UiAction::StartScenario(0),
                BtnW::Half,
            );
            spawn_action_btn(
                m_btns,
                "Yeni Oyun: Zor Senaryo",
                UiAction::StartScenario(1),
                BtnW::Half,
            );
            spawn_action_btn(
                m_btns,
                "Pencereyi Kapat (Haritayı İncele)",
                UiAction::DismissEndgameModal,
                BtnW::Full,
            );
        });
    });
}

// ==================== 3. EVENT LOG ====================

fn spawn_event_log(root: &mut ChildSpawnerCommands) {
    root.spawn((
        GameplayHudLayer,
        Node {
            width: percent(100),
            height: px(112),
            padding: UiRect::axes(px(18), px(10)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(PANEL_RADIUS)),
            flex_direction: FlexDirection::Row,
            column_gap: px(18),
            flex_shrink: 0.0,
            overflow: Overflow::clip(),
            ..default()
        },
        stone_panel(),
    ))
    .with_children(|bottom| {
        bottom
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
                width: px(118),
                flex_shrink: 0.0,
                padding: UiRect::right(px(14)),
                border: UiRect::right(px(1)),
                ..default()
            })
            .insert(BorderColor::all(COL_HAIRLINE))
            .with_children(|cap| {
                cap.spawn((
                    HeadingText,
                    label("Olay günlüğü", TS_LABEL, COL_TEXT_PRIMARY),
                ));
                cap.spawn(label("E · son olaya git", TS_SMALL, COL_TEXT_SECONDARY));
            });
        bottom.spawn((
            BottomEventLogText,
            label("Kozmik Olay Günlüğü hazır.", TS_LABEL, COL_TEXT_PRIMARY),
            LineHeight::RelativeToFont(1.42),
            Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                ..default()
            },
        ));
        bottom
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
                width: px(400),
                flex_shrink: 0.0,
                padding: UiRect::left(px(14)),
                border: UiRect::left(px(1)),
                ..default()
            })
            .insert(BorderColor::all(COL_HAIRLINE))
            .with_children(|col| {
                col.spawn((HeadingText, label("Bu tur", TS_LABEL, COL_TEXT_PRIMARY)));
                col.spawn((
                    TurnSummaryText,
                    label("", TS_SMALL, COL_TEXT_SECONDARY),
                    LineHeight::RelativeToFont(1.38),
                ));
            });
    });
}

// ==================== 4. HOVER TOOLTIP ====================

fn spawn_hover_tooltip(root: &mut ChildSpawnerCommands) {
    root.spawn((
        ButtonHoverTooltipOverlay,
        Node {
            position_type: PositionType::Absolute,
            left: px(320),
            top: px(120),
            width: px(460),
            padding: UiRect::axes(px(16), px(13)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(CARD_RADIUS)),
            display: Display::None,
            ..default()
        },
        ZIndex(95),
        Pickable::IGNORE,
        BackgroundColor(Color::srgba_u8(0x0C, 0x11, 0x24, 0xF7)),
        BorderColor::all(COL_ACCENT_GOLD.with_alpha(0.6)),
        raised_shadow(),
    ))
    .with_children(|tip| {
        tip.spawn((
            ButtonHoverTooltipText,
            body_text("", COL_TEXT_PRIMARY),
            Pickable::IGNORE,
        ));
    });
}
