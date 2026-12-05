//! One-time HUD construction and button spawn helpers ("Usturlap" design, Faz 5).
//!
//! All sizes are 1080p design pixels; `display` scales them to the native
//! resolution. Runtime systems find nodes through marker components only, so the
//! hierarchy here can change freely.

use super::*;

/// How a button sizes itself inside a wrapping row.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum BtnW {
    /// Whole row.
    Full,
    /// Two per row.
    Half,
    /// Three per row.
    Third,
    /// Four per row.
    Quarter,
    /// Share the row equally with the other `Grow` buttons (segmented controls).
    Grow,
    /// Fit the label.
    Auto,
}

impl BtnW {
    fn apply(self, node: &mut Node) {
        let (basis, grow) = match self {
            Self::Full => (percent(100), 1.0),
            Self::Half => (percent(45), 1.0),
            Self::Third => (percent(30), 1.0),
            Self::Quarter => (percent(22), 1.0),
            Self::Grow => (px(0), 1.0),
            Self::Auto => (Val::Auto, 0.0),
        };
        node.flex_basis = basis;
        node.flex_grow = grow;
        node.flex_shrink = if self == Self::Auto { 0.0 } else { 1.0 };
    }
}

/// A wrapping row for buttons.
fn button_row() -> Node {
    Node {
        width: percent(100),
        flex_direction: FlexDirection::Row,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(6),
        row_gap: px(6),
        ..default()
    }
}

/// Small segmented container (speed controls, tabs).
fn segmented() -> impl Bundle {
    segmented_with(Node::default())
}

fn segmented_with(node: Node) -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(3),
            padding: UiRect::all(px(3)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(11)),
            ..node
        },
        BackgroundColor(COL_BG_VOID.with_alpha(0.55)),
        BorderColor::all(COL_HAIRLINE),
    )
}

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
        glass_panel(),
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
                    LetterSpacing::Px(0.6),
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
            spawn_top_resource_card(
                tiles,
                TopResourceCardKind::Souls,
                "◆",
                "RUH",
                COL_ACCENT_PURPLE,
                128.0,
            );
            spawn_top_resource_card(
                tiles,
                TopResourceCardKind::Influence,
                "♛",
                "NÜFUZ",
                COL_ACCENT_GOLD,
                128.0,
            );
            spawn_top_resource_card(
                tiles,
                TopResourceCardKind::Essence,
                "✦",
                "KOZMİK ÖZ",
                COL_ACCENT_TURQUOISE,
                128.0,
            );
            spawn_top_resource_card(
                tiles,
                TopResourceCardKind::DominionAndVictory,
                "★",
                "ZAFER YOLU",
                COL_ACCENT_GOLD,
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
        glass_panel(),
    ))
    .with_children(|left| {
        left.spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(1),
            ..default()
        })
        .with_children(|h| {
            h.spawn(label("Evren Atlası", TS_TITLE, COL_TEXT_PRIMARY));
            h.spawn((
                label("KOZMİK HAVUZ · 60 EVREN", TS_SMALL, COL_ACCENT_GOLD),
                LetterSpacing::Px(1.2),
            ));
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
        BoxShadow::new(Color::BLACK.with_alpha(0.7), px(0), px(12), px(0), px(40)),
    ))
    .with_children(|modal| {
        modal.spawn((
            EndgameModalBodyText,
            body_text("Kozmik Sonuç", COL_TEXT_PRIMARY),
        ));
        modal.spawn(button_row()).with_children(|m_btns| {
            spawn_action_btn(
                m_btns,
                "★ Sonsuz Havuz Modunda Devam Et (Sandbox)",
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

/// Right panel: tabs, guidance banner, progress, pantheon card, reading area, orders.
fn spawn_inspector(
    mid: &mut ChildSpawnerCommands,
    signature_icon: Handle<Image>,
    signature_name: &str,
    pantheon: &[(u32, String, Handle<Image>)],
) {
    mid.spawn((
        Node {
            width: px(RIGHT_PANEL_W),
            height: percent(100),
            min_height: px(0),
            padding: UiRect::all(px(14)),
            flex_direction: FlexDirection::Column,
            row_gap: px(9),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(PANEL_RADIUS)),
            flex_shrink: 0.0,
            overflow: Overflow::clip(),
            ..default()
        },
        glass_panel(),
    ))
    .with_children(|right| {
        right
            .spawn(segmented_with(Node {
                width: percent(100),
                flex_shrink: 0.0,
                ..default()
            }))
            .with_children(|tabs| {
                for tab in InspectorTab::ALL {
                    let text = match tab {
                        InspectorTab::VictoryAndLedger => "Zafer",
                        InspectorTab::GuideAndTutorial => "Wiki",
                        _ => tab.label_tr(),
                    };
                    spawn_action_btn(tabs, text, UiAction::SelectTab(tab), BtnW::Grow);
                }
            });

        // Guidance / dilemma banner
        right
            .spawn((
                TutorialBannerContainer,
                Node {
                    width: percent(100),
                    padding: UiRect::axes(px(12), px(9)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(CARD_RADIUS)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    row_gap: px(6),
                    overflow: Overflow::clip(),
                    flex_shrink: 0.0,
                    ..default()
                },
                card(COL_ACCENT_GOLD),
            ))
            .with_children(|t_box| {
                t_box.spawn((
                    RightTutorialBannerText,
                    label("Eğitici görev yükleniyor...", TS_LABEL, COL_ACCENT_GOLD),
                ));
                t_box
                    .spawn((
                        RightTutorialButtonsRow,
                        Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: px(6),
                            ..default()
                        },
                    ))
                    .with_children(|t_btns| {
                        spawn_action_btn(
                            t_btns,
                            "▶ Görevi Uygula",
                            UiAction::ExecuteOrShowTutorialStep,
                            BtnW::Grow,
                        );
                        spawn_action_btn(
                            t_btns,
                            "Wiki",
                            UiAction::SelectTab(InspectorTab::GuideAndTutorial),
                            BtnW::Auto,
                        );
                        spawn_action_btn(
                            t_btns,
                            "Daralt / Aç",
                            UiAction::ToggleTutorialCollapse,
                            BtnW::Auto,
                        );
                    });
            });

        // Progress bars
        right
            .spawn((
                ProgressBarsCard,
                Node {
                    width: percent(100),
                    padding: UiRect::axes(px(12), px(8)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(CARD_RADIUS)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(5),
                    flex_shrink: 0.0,
                    ..default()
                },
                card(COL_ACCENT_TURQUOISE),
            ))
            .with_children(|bars_box| {
                for idx in 0..3 {
                    spawn_visual_progress_bar(bars_box, idx);
                }
            });

        // Reading area: scrolls with the mouse wheel, never pushes the orders away.
        right
            .spawn((
                ScrollableBody,
                Node {
                    width: percent(100),
                    padding: UiRect::axes(px(14), px(12)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(CARD_RADIUS)),
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_height: px(60),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(12),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ScrollPosition::default(),
                card(COL_ACCENT_PURPLE),
            ))
            .with_children(|box_node| {
                // Pantheon lore (Deities tab) scrolls together with the council text.
                spawn_pantheon_card(box_node);
                box_node.spawn((
                    RightInspectorBodyText,
                    body_text("Denetçi yükleniyor...", COL_TEXT_PRIMARY),
                ));
            });

        spawn_universe_orders(right, signature_icon, signature_name);
        spawn_power_orders(right);
        spawn_deity_orders(right, pantheon);
        spawn_victory_orders(right);
        spawn_guide_orders(right);
    });
}

fn tab_container(tab: InspectorTab, visible: bool) -> impl Bundle {
    (
        TabContainer(tab),
        Node {
            width: percent(100),
            display: if visible {
                Display::Flex
            } else {
                Display::None
            },
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

fn spawn_universe_orders(
    right: &mut ChildSpawnerCommands,
    signature_icon: Handle<Image>,
    signature_name: &str,
) {
    right
        .spawn(tab_container(InspectorTab::Universe, true))
        .with_children(|u_col| {
            // Dilemma row stays in place so buttons never jump when a dilemma triggers.
            u_col
                .spawn((DilemmaButtonRow, button_row()))
                .with_children(|d_row| {
                    spawn_action_btn(
                        d_row,
                        "★ İkilem A: Kutsama (+İstikrar)",
                        UiAction::ResolveDilemmaChoice(true),
                        BtnW::Half,
                    );
                    spawn_action_btn(
                        d_row,
                        "★ İkilem B: Sömür (+Ruh/Öz)",
                        UiAction::ResolveDilemmaChoice(false),
                        BtnW::Half,
                    );
                });

            spawn_signature_button(u_col, signature_icon, signature_name);

            spawn_section_header(u_col, "⚔ Sızma & Mücadele", COL_ACCENT_TURQUOISE);
            u_col.spawn(button_row()).with_children(|inf_btns| {
                spawn_action_btn(
                    inf_btns,
                    "Kehanet Yay (20R 25N)",
                    UiAction::SpreadProphecy,
                    BtnW::Half,
                );
                spawn_action_btn(
                    inf_btns,
                    "Rakip Vur (75R 35N 10Ö)",
                    UiAction::SmiteRival,
                    BtnW::Half,
                );
                spawn_action_btn(
                    inf_btns,
                    "İsyan (30R 40N)",
                    UiAction::InciteRebellion,
                    BtnW::Half,
                );
                spawn_action_btn(
                    inf_btns,
                    "Geçit Aç (40R 20N 10Ö)",
                    UiAction::OpenConnectedGateways,
                    BtnW::Half,
                );
            });

            u_col.spawn((
                UniverseSovereigntyBannerText,
                HeadingText,
                label(
                    "♛ HÂKİMİYET EMİRLERİ (Söz Sahibi Evrenlerde)",
                    TS_SMALL,
                    COL_ACCENT_GOLD,
                ),
                LetterSpacing::Px(0.8),
            ));
            u_col.spawn(button_row()).with_children(|sov_btns| {
                for (text, action) in [
                    ("Ruh Hasadı (25N → +Ruh)", UiAction::HarvestSouls),
                    ("Mucize Bahşet (60R 25N)", UiAction::BestowMiracle),
                    ("Öz Çıkar (65R 25N)", UiAction::ExtractCosmicEssence),
                    ("☀ Aydınlat (35R 20N)", UiAction::EnlightenCivilizations),
                    ("☸ Dönüştür (55R 25N 20Ö)", UiAction::ReshapeUniverseDomain),
                    ("⚡ Rezonans (30N 10Ö)", UiAction::ChannelAmbientEnergy),
                    ("Tohumla (110R 40N 25Ö)", UiAction::SeedLifeAndOrder),
                    ("Gerçeği Onar (85R 35N 20Ö)", UiAction::StabilizeReality),
                    ("Keşif (20R 20N)", UiAction::ScoutRegion),
                    ("Geçit Kapat", UiAction::CloseConnectedGateways),
                ] {
                    spawn_action_btn(sov_btns, text, action, BtnW::Half);
                }
            });
            u_col.spawn(button_row()).with_children(|nav| {
                spawn_action_btn(
                    nav,
                    "◎ Son Olay (E)",
                    UiAction::FocusLatestEventUniverse,
                    BtnW::Third,
                );
                spawn_action_btn(
                    nav,
                    "★ Odak (F)",
                    UiAction::FocusSelectedUniverse,
                    BtnW::Third,
                );
                spawn_action_btn(
                    nav,
                    "Evrene Dön",
                    UiAction::ClearInspectedGateway,
                    BtnW::Third,
                );
            });
        });
}

fn spawn_power_orders(right: &mut ChildSpawnerCommands) {
    right
        .spawn(tab_container(InspectorTab::Powers, false))
        .with_children(|p_btns| {
            spawn_section_header(p_btns, "Güç Ağaçları", COL_ACCENT_PURPLE);
            p_btns.spawn(button_row()).with_children(|row| {
                for tree in PowerTree::ALL {
                    spawn_action_btn(
                        row,
                        &format!("{} Ağacını Geliştir", tree.name_tr()),
                        UiAction::UnlockNextInTree(tree),
                        BtnW::Full,
                    );
                }
            });
        });
}

fn spawn_deity_orders(right: &mut ChildSpawnerCommands, pantheon: &[(u32, String, Handle<Image>)]) {
    right
        .spawn(tab_container(InspectorTab::Deities, false))
        .with_children(|d_col| {
            spawn_section_header(d_col, "Panteon", COL_ACCENT_GOLD);
            d_col
                .spawn(Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(5),
                    row_gap: px(5),
                    ..default()
                })
                .with_children(|r_grid| {
                    for (d_id, text, sigil) in pantheon {
                        spawn_deity_chip(r_grid, *d_id, text, sigil.clone());
                    }
                });

            spawn_section_header(d_col, "Diplomasi & Savaş", COL_ACCENT_CRIMSON);
            d_col.spawn(button_row()).with_children(|d_btns| {
                spawn_action_btn(d_btns, "‹ Önceki", UiAction::PrevRivalDeity, BtnW::Third);
                spawn_action_btn(
                    d_btns,
                    "◎ Evrenini Bul",
                    UiAction::FocusRivalUniverse,
                    BtnW::Third,
                );
                spawn_action_btn(d_btns, "Sonraki ›", UiAction::NextRivalDeity, BtnW::Third);
                spawn_action_btn(
                    d_btns,
                    "✦ Ruh Armağanı (70R 5Ö)",
                    UiAction::SendDivineGift,
                    BtnW::Half,
                );
                spawn_action_btn(
                    d_btns,
                    "⚖ Ateşkes Paktı (35R 45N)",
                    UiAction::OfferPact,
                    BtnW::Half,
                );
                spawn_action_btn(
                    d_btns,
                    "♛ Haraç İste (20R 35N)",
                    UiAction::DemandTribute,
                    BtnW::Half,
                );
                spawn_action_btn(
                    d_btns,
                    "⚔ Kutsal Rekabet (60R 40N 10Ö)",
                    UiAction::DeclareHolyWar,
                    BtnW::Half,
                );
                spawn_action_btn(
                    d_btns,
                    "⚡ Ritüeli Sabote Et (-%20 · 220R 110N 45Ö)",
                    UiAction::DisruptRivalRitual,
                    BtnW::Full,
                );
                spawn_action_btn(
                    d_btns,
                    "★ Zayıflamış Tanrıyı Mühürle (320R 150N 80Ö)",
                    UiAction::SealRival,
                    BtnW::Full,
                );
            });
        });
}

fn spawn_victory_orders(right: &mut ChildSpawnerCommands) {
    right
        .spawn(tab_container(InspectorTab::VictoryAndLedger, false))
        .with_children(|v_col| {
            v_col.spawn(button_row()).with_children(|v_btns| {
                spawn_action_btn(
                    v_btns,
                    "★ Aşkınlık Ritüelini İlerlet (+%10 · 10 Aşama)",
                    UiAction::AdvanceAscension,
                    BtnW::Full,
                );
            });
            spawn_section_header(v_col, "Yeni Oyun", COL_ACCENT_GOLD);
            v_col.spawn(button_row()).with_children(|v_btns| {
                spawn_action_btn(
                    v_btns,
                    "Kozmik Yükseliş",
                    UiAction::StartScenario(0),
                    BtnW::Third,
                );
                spawn_action_btn(
                    v_btns,
                    "Zor Senaryo",
                    UiAction::StartScenario(1),
                    BtnW::Third,
                );
                spawn_action_btn(
                    v_btns,
                    "Serbest Mod",
                    UiAction::StartScenario(2),
                    BtnW::Third,
                );
                spawn_action_btn(
                    v_btns,
                    "Tehlike Uyarı Sembolleri Aç/Kapat",
                    UiAction::ToggleHighContrastSymbols,
                    BtnW::Full,
                );
            });
        });
}

fn spawn_guide_orders(right: &mut ChildSpawnerCommands) {
    right
        .spawn(tab_container(InspectorTab::GuideAndTutorial, false))
        .with_children(|g_col| {
            g_col.spawn(button_row()).with_children(|g_btns| {
                spawn_action_btn(
                    g_btns,
                    "‹ Önceki Konu",
                    UiAction::PrevGuideChapter,
                    BtnW::Half,
                );
                spawn_action_btn(
                    g_btns,
                    "Sonraki Konu ›",
                    UiAction::NextGuideChapter,
                    BtnW::Half,
                );
            });
            g_col.spawn(button_row()).with_children(|g_btns| {
                for (idx, text) in [
                    "Evrenler", "Ekonomi", "Emirler", "Güçler", "Türler", "Olaylar", "İlahlar",
                    "Zafer",
                ]
                .into_iter()
                .enumerate()
                {
                    spawn_action_btn(
                        g_btns,
                        &format!("{} · {text}", idx + 1),
                        UiAction::SelectGuideChapter(idx),
                        BtnW::Quarter,
                    );
                }
            });
            g_col.spawn(button_row()).with_children(|g_btns| {
                spawn_action_btn(
                    g_btns,
                    "▶ Aktif Görevi Uygula",
                    UiAction::ExecuteOrShowTutorialStep,
                    BtnW::Half,
                );
                spawn_action_btn(
                    g_btns,
                    "Eğitimi Sıfırla",
                    UiAction::ResetTutorial,
                    BtnW::Half,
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
        glass_panel(),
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
                    label("OLAY", TS_SMALL, COL_ACCENT_GOLD),
                    LetterSpacing::Px(1.6),
                ));
                cap.spawn((
                    HeadingText,
                    label("GÜNLÜĞÜ", TS_SMALL, COL_ACCENT_GOLD),
                    LetterSpacing::Px(1.6),
                ));
                cap.spawn(label("E · son olaya git", TS_SMALL, COL_TEXT_SECONDARY));
            });
        bottom.spawn((
            BottomEventLogText,
            label("Kozmik Olay Günlüğü hazır.", TS_LABEL, COL_TEXT_PRIMARY),
            LineHeight::RelativeToFont(1.42),
        ));
    });
}

// ==================== 4. MAIN MENU ====================

fn spawn_main_menu(root: &mut ChildSpawnerCommands, player_sigil: Handle<Image>) {
    root.spawn((
        MainMenuOverlay,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::FlexStart,
            ..default()
        },
        ZIndex(60),
        BackgroundColor(COL_BG_VOID.with_alpha(0.0)),
    ))
    .with_children(|overlay| {
        overlay
            .spawn((
                MainMenuIntroPanel,
                UiTransform::IDENTITY,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: px(540),
                    max_width: percent(60),
                    height: percent(100),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::right(px(1)),
                    ..default()
                },
                BackgroundColor(COL_BG_DEEP.with_alpha(0.96)),
                BorderColor::all(COL_HAIRLINE),
                BoxShadow::new(Color::BLACK.with_alpha(0.6), px(10), px(0), px(0), px(40)),
            ))
            .with_children(|surface| {
                surface
                    .spawn(Node {
                        width: percent(100),
                        height: percent(100),
                        padding: UiRect::axes(px(44), px(40)),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::FlexStart,
                        align_items: AlignItems::FlexStart,
                        row_gap: px(22),
                        overflow: Overflow::clip(),
                        ..default()
                    })
                    .with_children(|menu| spawn_main_menu_content(menu, player_sigil));
            });
    });
}

fn spawn_main_menu_content(menu: &mut ChildSpawnerCommands, player_sigil: Handle<Image>) {
    // Brand
    menu.spawn(Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(18),
        ..default()
    })
    .with_children(|brand| {
        brand.spawn((
            ImageNode::new(player_sigil),
            Node {
                width: px(96),
                height: px(96),
                flex_shrink: 0.0,
                ..default()
            },
        ));
        brand
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
                ..default()
            })
            .with_children(|t| {
                t.spawn(label("KozMO", TS_DISPLAY, COL_TEXT_PRIMARY));
                t.spawn((
                    label("ETERNAL DOMINION", TS_SMALL, COL_ACCENT_GOLD),
                    LetterSpacing::Px(3.2),
                ));
            });
    });

    // Identity
    menu.spawn(Node {
        width: percent(100),
        flex_direction: FlexDirection::Column,
        row_gap: px(7),
        ..default()
    })
    .with_children(|name_box| {
        spawn_section_header(name_box, "İlah Kimliğin", COL_ACCENT_GOLD);
        name_box.spawn((
            MainMenuDeityNameText,
            label("♛  Aethelgard", 26.0, COL_TEXT_PRIMARY),
        ));
        name_box.spawn(label(
            "Klavye: A–Z ile yaz · Backspace ile sil",
            TS_SMALL,
            COL_TEXT_SECONDARY,
        ));
        name_box.spawn(button_row()).with_children(|row| {
            spawn_action_btn(
                row,
                "⟳ Rastgele ilah adı",
                UiAction::CycleRandomDeityName,
                BtnW::Auto,
            );
        });
    });

    // Scenario
    menu.spawn(Node {
        width: percent(100),
        flex_direction: FlexDirection::Column,
        row_gap: px(7),
        ..default()
    })
    .with_children(|scenario| {
        spawn_section_header(scenario, "Başlangıç Senaryosu", COL_ACCENT_TURQUOISE);
        scenario.spawn((
            MainMenuScenarioText,
            body_text("Kozmik Yükseliş (Ana Senaryo)", COL_TEXT_PRIMARY),
        ));
    });

    // Primary actions
    menu.spawn(Node {
        width: percent(100),
        flex_direction: FlexDirection::Column,
        row_gap: px(8),
        ..default()
    })
    .with_children(|v_menu| {
        spawn_main_menu_btn(v_menu, "Yeni Oyun Başlat", UiAction::MainMenuStartNewGame);
        spawn_main_menu_btn(v_menu, "Kozmosa Dön  ·  ESC", UiAction::ToggleMainMenu);
        spawn_main_menu_btn(
            v_menu,
            "Senaryo, Görüntü ve Ayarlar",
            UiAction::ToggleMainMenuSettings,
        );
        spawn_main_menu_btn(v_menu, "Çıkış", UiAction::ExitGame);
    });

    // Settings (collapsible)
    menu.spawn((
        MainMenuSettingsContainer,
        Node {
            width: percent(100),
            padding: UiRect::all(px(14)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(CARD_RADIUS)),
            display: Display::None,
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
            ..default()
        },
        card(COL_ACCENT_GOLD),
    ))
    .with_children(|s_box| {
        s_box.spawn((
            MainMenuSettingsText,
            label("Ayarlar yükleniyor...", TS_LABEL, COL_TEXT_PRIMARY),
            LineHeight::RelativeToFont(1.45),
        ));
        spawn_section_header(s_box, "Görüntü", COL_ACCENT_TURQUOISE);
        s_box.spawn(button_row()).with_children(|row| {
            spawn_action_btn(
                row,
                "Ekran Modu ↻ (F11)",
                UiAction::CycleDisplayMode,
                BtnW::Half,
            );
            spawn_action_btn(row, "Yazı Boyutu ↻", UiAction::CycleTextScale, BtnW::Half);
            spawn_action_btn(row, "Harita Işıması", UiAction::ToggleBloom, BtnW::Half);
            spawn_action_btn(row, "Tema Değiştir (T)", UiAction::CycleUiTheme, BtnW::Half);
        });
        spawn_section_header(s_box, "Oyun", COL_ACCENT_GOLD);
        s_box.spawn(button_row()).with_children(|row| {
            spawn_action_btn(
                row,
                "Dengeli Yükseliş",
                UiAction::StartScenario(0),
                BtnW::Third,
            );
            spawn_action_btn(row, "Büyük Üstat", UiAction::StartScenario(1), BtnW::Third);
            spawn_action_btn(
                row,
                "Sonsuz Sandbox",
                UiAction::StartScenario(2),
                BtnW::Third,
            );
            spawn_action_btn(
                row,
                "Tehlike Sembolleri (▲)",
                UiAction::ToggleHighContrastSymbols,
                BtnW::Half,
            );
            spawn_action_btn(
                row,
                "Uzak Evren Optimizasyonu",
                UiAction::ToggleBackgroundOptimization,
                BtnW::Half,
            );
            spawn_action_btn(row, "♪ Ses Aç/Kapat (V)", UiAction::ToggleAudio, BtnW::Full);
        });
    });

    menu.spawn((
        label(
            "ESC  ·  HARİTAYA DÖN",
            TS_SMALL,
            COL_TEXT_SECONDARY.with_alpha(0.8),
        ),
        LetterSpacing::Px(1.4),
    ));
}

// ==================== 5. HOVER TOOLTIP ====================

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
        BoxShadow::new(Color::BLACK.with_alpha(0.65), px(0), px(10), px(0), px(28)),
    ))
    .with_children(|tip| {
        tip.spawn((
            ButtonHoverTooltipText,
            body_text("", COL_TEXT_PRIMARY),
            Pickable::IGNORE,
        ));
    });
}

// ==================== HELPERS ====================

/// A top bar tile: accent glyph, small caption and the live value.
pub(super) fn spawn_top_resource_card(
    parent: &mut ChildSpawnerCommands,
    kind: TopResourceCardKind,
    glyph: &str,
    caption: &str,
    accent: Color,
    min_width_px: f32,
) {
    parent
        .spawn((
            Node {
                min_width: px(min_width_px),
                height: px(48),
                padding: UiRect::axes(px(12), px(5)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(12)),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(10),
                ..default()
            },
            card(accent),
        ))
        .with_children(|tile| {
            tile.spawn(label(glyph, 22.0, accent));
            tile.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(0),
                ..default()
            })
            .with_children(|col| {
                col.spawn((
                    HeadingText,
                    label(caption, 11.0, accent.with_alpha(0.85)),
                    LetterSpacing::Px(1.3),
                ));
                col.spawn((kind, label("—", TS_HEADING, COL_TEXT_PRIMARY)));
            });
        });
}

pub(super) fn spawn_visual_progress_bar(parent: &mut ChildSpawnerCommands, index: usize) {
    parent
        .spawn(Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(3),
            ..default()
        })
        .with_children(|col| {
            col.spawn((
                InspectorBarLabel(index),
                label("Durum Çubuğu", TS_SMALL, COL_TEXT_SECONDARY),
            ));
            col.spawn((
                Node {
                    width: percent(100),
                    height: px(6),
                    border_radius: BorderRadius::all(px(3)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(COL_BG_VOID.with_alpha(0.8)),
            ))
            .with_children(|track| {
                track.spawn((
                    InspectorBarFill(index),
                    Node {
                        width: percent(50),
                        height: percent(100),
                        border_radius: BorderRadius::all(px(4)),
                        ..default()
                    },
                    BackgroundColor(COL_ACCENT_TURQUOISE),
                    BackgroundGradient::from(LinearGradient::to_right(vec![
                        ColorStop::auto(Color::WHITE.with_alpha(0.0)),
                        ColorStop::auto(Color::WHITE.with_alpha(0.28)),
                    ])),
                ));
            });
        });
}

pub(super) fn spawn_action_btn(
    parent: &mut ChildSpawnerCommands,
    text: &str,
    action: UiAction,
    width: BtnW,
) {
    let mut node = Node {
        min_height: px(32),
        padding: UiRect::axes(px(8), px(4)),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(9)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    };
    width.apply(&mut node);
    parent
        .spawn((
            Button,
            Hovered::default(),
            action,
            node,
            BackgroundColor(COL_BTN_NORMAL),
            BorderColor::all(COL_ACCENT_PURPLE.with_alpha(0.34)),
        ))
        .with_children(|btn| {
            btn.spawn((
                label(text, TS_LABEL, COL_TEXT_PRIMARY),
                TextLayout::justify(Justify::Center),
            ));
        });
}

pub(super) fn spawn_main_menu_btn(parent: &mut ChildSpawnerCommands, text: &str, action: UiAction) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            action,
            MainMenuActionButton,
            Node {
                width: percent(100),
                height: px(54),
                padding: UiRect::axes(px(20), px(6)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(12)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(COL_BG_PANEL.with_alpha(0.16)),
            BorderColor::all(COL_TEXT_SECONDARY.with_alpha(0.18)),
        ))
        .with_children(|btn| {
            btn.spawn((
                HeadingText,
                label(text.to_uppercase(), TS_HEADING, COL_TEXT_PRIMARY),
                LetterSpacing::Px(1.6),
            ));
            btn.spawn(label("›", 22.0, COL_ACCENT_GOLD.with_alpha(0.8)));
        });
}

pub(super) fn spawn_dynamic_slot_btn(
    parent: &mut ChildSpawnerCommands,
    slot_idx: usize,
    action: UiAction,
) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            LeftQuickSlotButton(slot_idx),
            action,
            Node {
                width: percent(100),
                min_height: px(36),
                padding: UiRect::axes(px(12), px(4)),
                border: UiRect {
                    left: px(3),
                    right: px(1),
                    top: px(1),
                    bottom: px(1),
                },
                border_radius: BorderRadius::all(px(8)),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(COL_BTN_NORMAL),
            BorderColor::all(COL_ACCENT_TURQUOISE.with_alpha(0.35)),
        ))
        .with_children(|btn| {
            btn.spawn((
                LeftQuickSlotLabel(slot_idx),
                label(
                    format!("#{} Evren", slot_idx + 1),
                    TS_LABEL,
                    COL_TEXT_PRIMARY,
                ),
            ));
        });
}
