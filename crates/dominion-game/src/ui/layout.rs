//! One-time HUD construction and button spawn helpers.

use super::*;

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
                d.name.chars().take(9).collect()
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
                padding: UiRect::all(px(8)),
                row_gap: px(8),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            // ==================== 1. TOP BAR (Görsel Kaynak Kartları, İlah Kimliği ve Zaman Kontrolü) ====================
            root.spawn((
                GameplayHudLayer,
                Node {
                    width: percent(100),
                    height: px(58),
                    padding: UiRect::axes(px(10), px(5)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(14)),
                    ..default()
                },
                BackgroundColor(COL_BG_DEEP),
                BorderColor::all(COL_ACCENT_PURPLE.with_alpha(0.28)),
            ))
            .with_children(|top| {
                // Visual Resource Pills Row
                top.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(6),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|cards| {
                    cards.spawn((
                        TopBarPlayerSigil,
                        ImageNode::new(player_sigil.clone()),
                        Node {
                            width: px(40),
                            height: px(40),
                            ..default()
                        },
                    ));
                    spawn_top_resource_card(
                        cards,
                        TopResourceCardKind::DeityIdentityAndTurn,
                        "♛ Aethelgard · Tur 0 · 1x",
                        COL_ACCENT_GOLD,
                        166.0,
                    );
                    spawn_top_resource_card(
                        cards,
                        TopResourceCardKind::Souls,
                        "◆ Ruh: 300 (+0)",
                        COL_ACCENT_PURPLE,
                        136.0,
                    );
                    spawn_top_resource_card(
                        cards,
                        TopResourceCardKind::Influence,
                        "♛ Nüfuz: 130 (+0)",
                        COL_ACCENT_GOLD,
                        138.0,
                    );
                    spawn_top_resource_card(
                        cards,
                        TopResourceCardKind::Essence,
                        "✦ Öz: 40 (+0)",
                        COL_ACCENT_TURQUOISE,
                        126.0,
                    );
                    spawn_top_resource_card(
                        cards,
                        TopResourceCardKind::DominionAndVictory,
                        "★ Tam: 1/18 · Baskın: 2/35",
                        COL_ACCENT_GOLD,
                        220.0,
                    );
                });

                // Time & System Controls Row
                top.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(4),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|btns| {
                    spawn_action_btn(
                        btns,
                        "☰ Menü",
                        UiAction::ToggleMainMenu,
                        56.0,
                    );
                    spawn_action_btn(btns, "Duraklat", UiAction::SetSpeed(SimSpeed::Paused), 52.0);
                    spawn_action_btn(btns, "1x", UiAction::SetSpeed(SimSpeed::Normal1x), 24.0);
                    spawn_action_btn(btns, "2x", UiAction::SetSpeed(SimSpeed::Fast2x), 24.0);
                    spawn_action_btn(btns, "5x", UiAction::SetSpeed(SimSpeed::Ultra5x), 24.0);
                    spawn_action_btn(btns, "+1 Tur", UiAction::StepOneTick, 42.0);
                    spawn_action_btn(
                        btns,
                        "◎ Katman",
                        UiAction::CycleMapOverlayMode,
                        54.0,
                    );
                    spawn_action_btn(btns, "❖ Tema", UiAction::CycleUiTheme, 46.0);
                    spawn_action_btn(btns, "♪ Ses", UiAction::ToggleAudio, 42.0);
                    spawn_action_btn(
                        btns,
                        "Wiki (F1)",
                        UiAction::SelectTab(InspectorTab::GuideAndTutorial),
                        56.0,
                    );
                    spawn_action_btn(btns, "Kaydet", UiAction::QuickSave, 44.0);
                    spawn_action_btn(btns, "Yükle", UiAction::QuickLoad, 42.0);
                });
            });

            // ==================== 2. MIDDLE ROW (SOL HAVUZ + HARİTA + SAĞ DENETÇİ) ====================
            root.spawn((
                GameplayHudLayer,
                Node {
                    width: percent(100),
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|mid| {
                // -------- SOL PANEL: 60 EVREN HAVUZU, AİDİYET FİLTRELERİ VE SAYFALAMA --------
                mid.spawn((
                    Node {
                        width: px(244),
                        height: percent(100),
                        padding: UiRect::all(px(8)),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(4),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(14)),
                        ..default()
                    },
                    BackgroundColor(COL_BG_DEEP),
                    BorderColor::all(COL_ACCENT_PURPLE.with_alpha(0.22)),
                ))
                .with_children(|left| {
                    left.spawn((
                        Text::new("KOZMİK EVREN HAVUZU (60)"),
                        TextFont {
                            font_size: FontSize::Px(11.5),
                            ..default()
                        },
                        TextColor(COL_ACCENT_GOLD),
                    ));

                    // Ownership & Status Quick Filters (2 rows of 3)
                    left.spawn(Node {
                        width: percent(100),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: px(3),
                        row_gap: px(3),
                        ..default()
                    })
                    .with_children(|f_row| {
                        for of in OwnershipFilter::ALL {
                            spawn_action_btn(
                                f_row,
                                of.label_tr(),
                                UiAction::SetOwnershipFilter(of),
                                71.0,
                            );
                        }
                    });

                    // Type Cycle + Sort Cycle Row
                    left.spawn(Node {
                        width: percent(100),
                        flex_direction: FlexDirection::Row,
                        column_gap: px(4),
                        ..default()
                    })
                    .with_children(|c_row| {
                        spawn_action_btn(c_row, "Kategori ↻", UiAction::CycleTypeFilter, 109.0);
                        spawn_action_btn(c_row, "Sırala ↻", UiAction::CycleSortMode, 109.0);
                    });

                    left.spawn(Node {
                        width: percent(100),
                        height: px(28),
                        overflow: Overflow::clip(),
                        ..default()
                    })
                    .with_children(|sum_box| {
                        sum_box.spawn((
                            LeftPoolSummaryText,
                            Text::new("Havuz yükleniyor..."),
                            TextFont {
                                font_size: FontSize::Px(10.0),
                                ..default()
                            },
                            TextColor(COL_TEXT_SECONDARY),
                        ));
                    });

                    // 8 Dynamic Universe Slots per page
                    for slot in 0..POOL_SLOTS_PER_PAGE {
                        spawn_dynamic_slot_btn(left, slot, UiAction::SelectFilteredSlot(slot));
                    }

                    // Pagination Row (< Önceki | Sonraki >)
                    left.spawn(Node {
                        width: percent(100),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: px(4),
                        ..default()
                    })
                    .with_children(|p_row| {
                        spawn_action_btn(p_row, "< Önceki Sayfa", UiAction::PrevPoolPage, 109.0);
                        spawn_action_btn(p_row, "Sonraki Sayfa >", UiAction::NextPoolPage, 109.0);
                    });
                });

                // -------- MERKEZ: ZAFER / YENİLGİ SON-OYUN PENCERESİ (Başlangıçta Gizli) --------
                mid.spawn((
                    EndgameModalOverlay,
                    Node {
                        width: px(460),
                        padding: UiRect::all(px(16)),
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(8)),
                        align_self: AlignSelf::Center,
                        display: Display::None,
                        flex_direction: FlexDirection::Column,
                        row_gap: px(10),
                        ..default()
                    },
                    BackgroundColor(COL_BG_DEEP.with_alpha(0.97)),
                    BorderColor::all(COL_ACCENT_GOLD),
                ))
                .with_children(|modal| {
                    modal.spawn((
                        EndgameModalBodyText,
                        Text::new("Kozmik Sonuç"),
                        TextFont {
                            font_size: FontSize::Px(11.8),
                            ..default()
                        },
                        TextColor(COL_TEXT_PRIMARY),
                    ));

                    modal
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: px(6),
                            row_gap: px(6),
                            ..default()
                        })
                        .with_children(|m_btns| {
                            spawn_action_btn(
                                m_btns,
                                "★ Sonsuz Havuz Modunda Devam Et (Sandbox)",
                                UiAction::ContinueInSandbox,
                                420.0,
                            );
                            spawn_action_btn(
                                m_btns,
                                "Yeni Oyun: Kozmik Yükseliş",
                                UiAction::StartScenario(0),
                                207.0,
                            );
                            spawn_action_btn(
                                m_btns,
                                "Yeni Oyun: Zor Senaryo",
                                UiAction::StartScenario(1),
                                207.0,
                            );
                            spawn_action_btn(
                                m_btns,
                                "Pencereyi Kapat (Haritayı İncele)",
                                UiAction::DismissEndgameModal,
                                420.0,
                            );
                        });
                });

                // -------- SAĞ PANEL: 5 SEKMELİ DENETÇİ, GÖRSEL ÇUBUKLAR & EMİRLER --------
                mid.spawn((
                    Node {
                        width: px(384),
                        height: percent(100),
                        padding: UiRect::all(px(8)),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(5),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(14)),
                        ..default()
                    },
                    BackgroundColor(COL_BG_DEEP),
                    BorderColor::all(COL_ACCENT_PURPLE.with_alpha(0.22)),
                ))
                .with_children(|right| {
                    // 5-Tab Single Row Selector (NoWrap + safe widths so tabs never wrap or shift)
                    right
                        .spawn(Node {
                            width: percent(100),
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::NoWrap,
                            column_gap: px(3),
                            ..default()
                        })
                        .with_children(|tabs| {
                            for tab in InspectorTab::ALL {
                                spawn_action_btn(
                                    tabs,
                                    tab.label_tr(),
                                    UiAction::SelectTab(tab),
                                    69.0,
                                );
                            }
                        });

                    // Collapsible Interactive Tutorial Banner + "▶ Uygula" & "Daralt/Aç" (Fixed height per state so text never shifts layout)
                    right
                        .spawn((
                            TutorialBannerContainer,
                            Node {
                                width: percent(100),
                                height: px(60),
                                padding: UiRect::all(px(6)),
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(5)),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::SpaceBetween,
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(COL_BG_PANEL),
                            BorderColor::all(COL_ACCENT_GOLD.with_alpha(0.55)),
                        ))
                        .with_children(|t_box| {
                            t_box.spawn((
                                RightTutorialBannerText,
                                Text::new("Eğitici görev yükleniyor..."),
                                TextFont {
                                    font_size: FontSize::Px(10.0),
                                    ..default()
                                },
                                TextColor(COL_ACCENT_GOLD),
                            ));

                            t_box
                                .spawn((
                                    RightTutorialButtonsRow,
                                    Node {
                                        flex_direction: FlexDirection::Row,
                                        column_gap: px(4),
                                        ..default()
                                    },
                                ))
                                .with_children(|t_btns| {
                                    spawn_action_btn(
                                        t_btns,
                                        "▶ Görevi Şimdi Uygula",
                                        UiAction::ExecuteOrShowTutorialStep,
                                        142.0,
                                    );
                                    spawn_action_btn(
                                        t_btns,
                                        "Wiki (F1)",
                                        UiAction::SelectTab(InspectorTab::GuideAndTutorial),
                                        106.0,
                                    );
                                    spawn_action_btn(
                                        t_btns,
                                        "Daralt/Aç",
                                        UiAction::ToggleTutorialCollapse,
                                        86.0,
                                    );
                                });
                        });

                    // Visual Status Progress Bars Card (3 Bars: Stability/Dominion, Danger/Transcendence, Allegiance/Creation)
                    right
                        .spawn((
                            Node {
                                width: percent(100),
                                padding: UiRect::all(px(6)),
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(5)),
                                flex_direction: FlexDirection::Column,
                                row_gap: px(3),
                                ..default()
                            },
                            BackgroundColor(COL_BG_PANEL),
                            BorderColor::all(COL_ACCENT_TURQUOISE.with_alpha(0.35)),
                        ))
                        .with_children(|bars_box| {
                            for idx in 0..3 {
                                spawn_visual_progress_bar(bars_box, idx);
                            }
                        });

                    // Faz 4.3: pantheon card (visible on the Deities tab)
                    spawn_pantheon_card(right);

                    // Inspector Main Details Box (flex_basis: 0 + min_height: 0 so text changes NEVER push buttons below!)
                    right
                        .spawn((
                            Node {
                                width: percent(100),
                                padding: UiRect::all(px(8)),
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(6)),
                                flex_grow: 1.0,
                                flex_basis: px(0),
                                min_height: px(0),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(COL_BG_PANEL),
                            BorderColor::all(COL_ACCENT_PURPLE.with_alpha(0.35)),
                        ))
                        .with_children(|box_node| {
                            box_node.spawn((
                                RightInspectorBodyText,
                                Text::new("Denetçi yükleniyor..."),
                                TextFont {
                                    font_size: FontSize::Px(10.3),
                                    ..default()
                                },
                                TextColor(COL_TEXT_PRIMARY),
                            ));
                        });

                    // Contextual Action Containers per Tab
                    // Tab 1: Universe & Gateway Actions (Split into Infiltration vs. Sovereign Authority!)
                    right
                        .spawn((
                            TabContainer(InspectorTab::Universe),
                            Node {
                                width: percent(100),
                                flex_direction: FlexDirection::Column,
                                row_gap: px(3),
                                ..default()
                            },
                        ))
                        .with_children(|u_col| {
                            // Dilemma Row (Always present so buttons never jump when a dilemma triggers)
                            u_col
                                .spawn((
                                    DilemmaButtonRow,
                                    Node {
                                        width: percent(100),
                                        flex_direction: FlexDirection::Row,
                                        column_gap: px(4),
                                        ..default()
                                    },
                                ))
                                .with_children(|d_row| {
                                    spawn_action_btn(
                                        d_row,
                                        "★ İkilem A: Kutsama (+İstikrar)",
                                        UiAction::ResolveDilemmaChoice(true),
                                        176.0,
                                    );
                                    spawn_action_btn(
                                        d_row,
                                        "★ İkilem B: Sömür (+Ruh/Öz)",
                                        UiAction::ResolveDilemmaChoice(false),
                                        176.0,
                                    );
                                });

                            spawn_signature_button(
                                u_col,
                                signature_icon.clone(),
                                player_signature.name_tr(),
                            );

                            // Section 1: Infiltration & Contestation (Available in ALL discovered universes)
                            u_col.spawn((
                                Text::new("⚔ SIZMA & MÜCADELE (Her Keşfedilen Evrende Açık)"),
                                TextFont {
                                    font_size: FontSize::Px(9.4),
                                    ..default()
                                },
                                TextColor(COL_ACCENT_TURQUOISE),
                            ));

                            u_col
                                .spawn(Node {
                                    width: percent(100),
                                    flex_direction: FlexDirection::Row,
                                    flex_wrap: FlexWrap::Wrap,
                                    column_gap: px(4),
                                    row_gap: px(3),
                                    ..default()
                                })
                                .with_children(|inf_btns| {
                                    spawn_action_btn(
                                        inf_btns,
                                        "Kehanet Yay (20R 25N)",
                                        UiAction::SpreadProphecy,
                                        176.0,
                                    );
                                    spawn_action_btn(
                                        inf_btns,
                                        "Rakip Vur (75R 35N 10Ö)",
                                        UiAction::SmiteRival,
                                        176.0,
                                    );
                                    spawn_action_btn(
                                        inf_btns,
                                        "İsyan (30R 40N)",
                                        UiAction::InciteRebellion,
                                        116.0,
                                    );
                                    spawn_action_btn(
                                        inf_btns,
                                        "Geçit Aç (40R 20N 10Ö)",
                                        UiAction::OpenConnectedGateways,
                                        116.0,
                                    );
                                    spawn_action_btn(
                                        inf_btns,
                                        "◎ Son Olay (E)",
                                        UiAction::FocusLatestEventUniverse,
                                        116.0,
                                    );
                                });

                            // Section 2: Sovereign Authority Commands (ONLY unlocked in Player-Dominated universes!)
                            u_col.spawn((
                                UniverseSovereigntyBannerText,
                                Text::new(
                                    "♛ HÂKİMİYET & EVREN ETKİLEŞİM EMİRLERİ (Söz Sahibi Evrenlerde)",
                                ),
                                TextFont {
                                    font_size: FontSize::Px(9.4),
                                    ..default()
                                },
                                TextColor(COL_ACCENT_GOLD),
                            ));

                            u_col
                                .spawn(Node {
                                    width: percent(100),
                                    flex_direction: FlexDirection::Row,
                                    flex_wrap: FlexWrap::Wrap,
                                    column_gap: px(4),
                                    row_gap: px(3),
                                    ..default()
                                })
                                .with_children(|sov_btns| {
                                    spawn_action_btn(
                                        sov_btns,
                                        "Ruh Hasadı (25N -> +Ruh)",
                                        UiAction::HarvestSouls,
                                        176.0,
                                    );
                                    spawn_action_btn(
                                        sov_btns,
                                        "Mucize Bahşet (60R 25N)",
                                        UiAction::BestowMiracle,
                                        176.0,
                                    );
                                    spawn_action_btn(
                                        sov_btns,
                                        "Kozmik Öz Çıkar (65R 25N)",
                                        UiAction::ExtractCosmicEssence,
                                        176.0,
                                    );
                                    spawn_action_btn(
                                        sov_btns,
                                        "☀ Uygarlığı Aydınlat (35R 20N)",
                                        UiAction::EnlightenCivilizations,
                                        176.0,
                                    );
                                    spawn_action_btn(
                                        sov_btns,
                                        "☸ Dokuyu Dönüştür (55R 25N 20Ö)",
                                        UiAction::ReshapeUniverseDomain,
                                        176.0,
                                    );
                                    spawn_action_btn(
                                        sov_btns,
                                        "⚡ Kozmik Rezonans (30N 10Ö)",
                                        UiAction::ChannelAmbientEnergy,
                                        176.0,
                                    );
                                    spawn_action_btn(
                                        sov_btns,
                                        "Yaşam Tohumla (110R 40N 25Ö)",
                                        UiAction::SeedLifeAndOrder,
                                        176.0,
                                    );
                                    spawn_action_btn(
                                        sov_btns,
                                        "Gerçekliği Onar (85R 35N 20Ö)",
                                        UiAction::StabilizeReality,
                                        176.0,
                                    );
                                    spawn_action_btn(
                                        sov_btns,
                                        "Keşif (20R 20N)",
                                        UiAction::ScoutRegion,
                                        86.0,
                                    );
                                    spawn_action_btn(
                                        sov_btns,
                                        "Geçit Kapat",
                                        UiAction::CloseConnectedGateways,
                                        86.0,
                                    );
                                    spawn_action_btn(
                                        sov_btns,
                                        "★ Odaklan (F)",
                                        UiAction::FocusSelectedUniverse,
                                        86.0,
                                    );
                                    spawn_action_btn(
                                        sov_btns,
                                        "Evrene Dön",
                                        UiAction::ClearInspectedGateway,
                                        86.0,
                                    );
                                });
                        });

                    // Tab 2: Power Trees Actions
                    right
                        .spawn((
                            TabContainer(InspectorTab::Powers),
                            Node {
                                width: percent(100),
                                display: Display::None,
                                flex_direction: FlexDirection::Column,
                                row_gap: px(3),
                                ..default()
                            },
                        ))
                        .with_children(|p_btns| {
                            for tree in PowerTree::ALL {
                                spawn_action_btn(
                                    p_btns,
                                    &format!("{} Ağacını Geliştir", tree.name_tr()),
                                    UiAction::UnlockNextInTree(tree),
                                    356.0,
                                );
                            }
                        });

                    // Tab 3: Upgraded Deities, Direct Selection, Territory Locator & Diplomacy Menu
                    right
                        .spawn((
                            TabContainer(InspectorTab::Deities),
                            Node {
                                width: percent(100),
                                display: Display::None,
                                flex_direction: FlexDirection::Column,
                                row_gap: px(3),
                                ..default()
                            },
                        ))
                        .with_children(|d_col| {
                            // Direct clickable buttons for all 8 Rival Deities (2 rows of 4)
                            d_col
                                .spawn(Node {
                                    width: percent(100),
                                    flex_direction: FlexDirection::Row,
                                    flex_wrap: FlexWrap::Wrap,
                                    column_gap: px(3),
                                    row_gap: px(3),
                                    ..default()
                                })
                                .with_children(|r_grid| {
                                    for (d_id, label, sigil) in &pantheon {
                                        spawn_deity_chip(r_grid, *d_id, label, sigil.clone());
                                    }
                                });

                            // Interactive Diplomacy, Territory Focus & Warfare Menu
                            d_col
                                .spawn(Node {
                                    width: percent(100),
                                    flex_direction: FlexDirection::Row,
                                    flex_wrap: FlexWrap::Wrap,
                                    column_gap: px(4),
                                    row_gap: px(3),
                                    ..default()
                                })
                                .with_children(|d_btns| {
                                    spawn_action_btn(
                                        d_btns,
                                        "< Önceki Rakip",
                                        UiAction::PrevRivalDeity,
                                        106.0,
                                    );
                                    spawn_action_btn(
                                        d_btns,
                                        "◎ Rakibin Evrenini Bul",
                                        UiAction::FocusRivalUniverse,
                                        136.0,
                                    );
                                    spawn_action_btn(
                                        d_btns,
                                        "Sonraki Rakip >",
                                        UiAction::NextRivalDeity,
                                        106.0,
                                    );
                                    spawn_action_btn(
                                        d_btns,
                                        "✦ Ruh Armağanı (70R 5Ö)",
                                        UiAction::SendDivineGift,
                                        176.0,
                                    );
                                    spawn_action_btn(
                                        d_btns,
                                        "⚖ Ateşkes Paktı (35R 45N)",
                                        UiAction::OfferPact,
                                        176.0,
                                    );
                                    spawn_action_btn(
                                        d_btns,
                                        "♛ Haraç İste (20R 35N)",
                                        UiAction::DemandTribute,
                                        176.0,
                                    );
                                    spawn_action_btn(
                                        d_btns,
                                        "⚔ Kutsal Rekabet (60R 40N 10Ö)",
                                        UiAction::DeclareHolyWar,
                                        176.0,
                                    );
                                    spawn_action_btn(
                                        d_btns,
                                        "⚡ Ritüeli Sabote Et (-%20 · 220R 110N 45Ö)",
                                        UiAction::DisruptRivalRitual,
                                        356.0,
                                    );
                                    spawn_action_btn(
                                        d_btns,
                                        "★ Zayıflamış Tanrıyı Mühürle (320R 150N 80Ö)",
                                        UiAction::SealRival,
                                        356.0,
                                    );
                                });
                        });

                    // Tab 4: Victory, Ledger & New Game Actions
                    right
                        .spawn((
                            TabContainer(InspectorTab::VictoryAndLedger),
                            Node {
                                width: percent(100),
                                display: Display::None,
                                flex_direction: FlexDirection::Row,
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: px(4),
                                row_gap: px(3),
                                ..default()
                            },
                        ))
                        .with_children(|v_btns| {
                            spawn_action_btn(
                                v_btns,
                                "★ Aşkınlık Ritüelini İlerlet (+%10 · 10 Aşama)",
                                UiAction::AdvanceAscension,
                                356.0,
                            );
                            spawn_action_btn(
                                v_btns,
                                "Yeni: Kozmik Yükseliş",
                                UiAction::StartScenario(0),
                                116.0,
                            );
                            spawn_action_btn(
                                v_btns,
                                "Yeni: Zor Senaryo",
                                UiAction::StartScenario(1),
                                116.0,
                            );
                            spawn_action_btn(
                                v_btns,
                                "Yeni: Serbest Mod",
                                UiAction::StartScenario(2),
                                116.0,
                            );
                            spawn_action_btn(
                                v_btns,
                                "Tehlike Uyarı Sembolleri Aç/Kapat",
                                UiAction::ToggleHighContrastSymbols,
                                356.0,
                            );
                        });

                    // Tab 5: Interactive Tutorial & Guide Actions
                    right
                        .spawn((
                            TabContainer(InspectorTab::GuideAndTutorial),
                            Node {
                                width: percent(100),
                                display: Display::None,
                                flex_direction: FlexDirection::Row,
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: px(4),
                                row_gap: px(3),
                                ..default()
                            },
                        ))
                        .with_children(|g_btns| {
                            spawn_action_btn(
                                g_btns,
                                "▶ Aktif Görevi Uygula",
                                UiAction::ExecuteOrShowTutorialStep,
                                176.0,
                            );
                            spawn_action_btn(
                                g_btns,
                                "Eğitimi Sıfırla",
                                UiAction::ResetTutorial,
                                176.0,
                            );
                            spawn_action_btn(
                                g_btns,
                                "< Önceki Wiki Konusu",
                                UiAction::PrevGuideChapter,
                                176.0,
                            );
                            spawn_action_btn(
                                g_btns,
                                "Sonraki Wiki Konusu >",
                                UiAction::NextGuideChapter,
                                176.0,
                            );
                            let wiki_labels = [
                                (0usize, "1:Evrenler"),
                                (1usize, "2:Ekonomi"),
                                (2usize, "3:Emirler"),
                                (3usize, "4:Güçler"),
                                (4usize, "5:Türler"),
                                (5usize, "6:Olaylar"),
                                (6usize, "7:İlahlar"),
                                (7usize, "8:Zafer"),
                            ];
                            for (idx, lbl) in wiki_labels {
                                spawn_action_btn(
                                    g_btns,
                                    lbl,
                                    UiAction::SelectGuideChapter(idx),
                                    86.0,
                                );
                            }
                        });
                });
            });

            // ==================== 3. BOTTOM EVENT LOG & STATUS BAR ====================
            root.spawn((
                GameplayHudLayer,
                Node {
                    width: percent(100),
                    height: px(86),
                    padding: UiRect::axes(px(14), px(8)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(14)),
                    ..default()
                },
                BackgroundColor(COL_BG_DEEP),
                BorderColor::all(COL_ACCENT_PURPLE.with_alpha(0.22)),
            ))
            .with_children(|bottom| {
                bottom.spawn((
                    BottomEventLogText,
                    Text::new("Kozmik Olay Günlüğü hazır."),
                    TextFont {
                        font_size: FontSize::Px(10.8),
                        ..default()
                    },
                    TextColor(COL_TEXT_PRIMARY),
                ));
            });

            // ==================== 4. FULL-SCREEN COSMIC MAIN MENU ====================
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
                            width: px(420),
                            min_width: px(320),
                            max_width: percent(46),
                            height: percent(100),
                            flex_direction: FlexDirection::Column,
                            border: UiRect::right(px(1)),
                            ..default()
                        },
                        BackgroundColor(COL_BG_DEEP.with_alpha(0.96)),
                        BorderColor::all(COL_ACCENT_GOLD.with_alpha(0.28)),
                    ))
                    .with_children(|surface| {
                        // Keep the rail focused on the current identity, scenario, and actions.
                        surface
                            .spawn((
                                Node {
                                    width: percent(100),
                                    height: percent(100),
                                    padding: UiRect::axes(px(30), px(26)),
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::FlexStart,
                                    align_items: AlignItems::FlexStart,
                                    row_gap: px(15),
                                    ..default()
                                },
                                BackgroundColor(COL_BG_DEEP.with_alpha(0.0)),
                                BorderColor::all(COL_ACCENT_GOLD.with_alpha(0.0)),
                            ))
                            .with_children(|menu| {
                                menu.spawn(Node {
                                    width: percent(100),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::FlexStart,
                                    row_gap: px(5),
                                    ..default()
                                })
                                .with_children(|heading| {
                                    heading.spawn((
                                        Text::new("KozMO"),
                                        TextFont {
                                            font_size: FontSize::Px(30.0),
                                            ..default()
                                        },
                                        TextColor(COL_TEXT_PRIMARY),
                                    ));
                                    heading.spawn((
                                        Text::new("ETERNAL DOMINION"),
                                        TextFont {
                                            font_size: FontSize::Px(9.5),
                                            ..default()
                                        },
                                        TextColor(COL_ACCENT_GOLD.with_alpha(0.82)),
                                    ));
                                });

                                menu.spawn((
                                    Node {
                                        width: percent(100),
                                        border: UiRect::bottom(px(1)),
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::FlexStart,
                                        row_gap: px(5),
                                        ..default()
                                    },
                                    BackgroundColor(COL_BG_DEEP.with_alpha(0.0)),
                                    BorderColor::all(COL_TEXT_SECONDARY.with_alpha(0.18)),
                                ))
                                .with_children(|name_box| {
                                    name_box.spawn((
                                        Text::new("İLAH KİMLİĞİN"),
                                        TextFont {
                                            font_size: FontSize::Px(9.0),
                                            ..default()
                                        },
                                        TextColor(COL_ACCENT_GOLD),
                                    ));
                                    name_box.spawn((
                                        MainMenuDeityNameText,
                                        Text::new("♛  Aethelgard"),
                                        TextFont {
                                            font_size: FontSize::Px(16.0),
                                            ..default()
                                        },
                                        TextColor(COL_TEXT_PRIMARY),
                                    ));
                                    name_box.spawn((
                                        Text::new("Klavye: A–Z · Backspace ile sil"),
                                        TextFont {
                                            font_size: FontSize::Px(9.0),
                                            ..default()
                                        },
                                        TextColor(COL_TEXT_SECONDARY),
                                    ));
                                    spawn_main_menu_btn(
                                        name_box,
                                        "Rastgele ilah adı",
                                        UiAction::CycleRandomDeityName,
                                        240.0,
                                    );
                                });

                                menu.spawn(Node {
                                    width: percent(100),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(5),
                                    ..default()
                                })
                                .with_children(|scenario| {
                                    scenario.spawn((
                                        Text::new("BAŞLANGIÇ SENARYOSU"),
                                        TextFont {
                                            font_size: FontSize::Px(9.0),
                                            ..default()
                                        },
                                        TextColor(COL_TEXT_SECONDARY),
                                    ));
                                    scenario.spawn((
                                        MainMenuScenarioText,
                                        Text::new("Kozmik Yükseliş (Ana Senaryo)"),
                                        TextFont {
                                            font_size: FontSize::Px(11.0),
                                            ..default()
                                        },
                                        TextColor(COL_TEXT_PRIMARY),
                                    ));
                                });

                                menu.spawn(Node {
                                    width: percent(100),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::FlexStart,
                                    row_gap: px(4),
                                    ..default()
                                })
                                .with_children(|v_menu| {
                                    spawn_main_menu_btn(
                                        v_menu,
                                        "YENİ OYUN BAŞLAT",
                                        UiAction::MainMenuStartNewGame,
                                        300.0,
                                    );
                                    spawn_main_menu_btn(
                                        v_menu,
                                        "KOZMOSA DÖN  ·  ESC",
                                        UiAction::ToggleMainMenu,
                                        300.0,
                                    );
                                    spawn_main_menu_btn(
                                        v_menu,
                                        "SENARYO VE AYARLAR",
                                        UiAction::ToggleMainMenuSettings,
                                        300.0,
                                    );
                                    spawn_main_menu_btn(
                                        v_menu,
                                        "ÇIKIŞ",
                                        UiAction::ExitGame,
                                        300.0,
                                    );
                                });

                                // Collapsible scenario and accessibility settings remain in-menu.
                                menu.spawn((
                                    MainMenuSettingsContainer,
                                    Node {
                                        width: percent(100),
                                        padding: UiRect::axes(px(10), px(8)),
                                        border: UiRect::left(px(1)),
                                        display: Display::None,
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(6),
                                        ..default()
                                    },
                                    BackgroundColor(COL_BG_PANEL.with_alpha(0.42)),
                                    BorderColor::all(COL_ACCENT_GOLD.with_alpha(0.42)),
                                ))
                                .with_children(|s_box| {
                                    s_box.spawn((
                                        MainMenuSettingsText,
                                        Text::new("Ayarlar yükleniyor..."),
                                        TextFont {
                                            font_size: FontSize::Px(10.5),
                                            ..default()
                                        },
                                        TextColor(COL_TEXT_PRIMARY),
                                    ));

                                    s_box
                                        .spawn(Node {
                                            width: percent(100),
                                            flex_direction: FlexDirection::Row,
                                            flex_wrap: FlexWrap::Wrap,
                                            column_gap: px(5),
                                            row_gap: px(4),
                                            justify_content: JustifyContent::Center,
                                            ..default()
                                        })
                                        .with_children(|s_btns| {
                                            spawn_action_btn(
                                                s_btns,
                                                "Senaryo 1: Dengeli Yükseliş",
                                                UiAction::StartScenario(0),
                                                142.0,
                                            );
                                            spawn_action_btn(
                                                s_btns,
                                                "Senaryo 2: Büyük Üstat (Zor)",
                                                UiAction::StartScenario(1),
                                                142.0,
                                            );
                                            spawn_action_btn(
                                                s_btns,
                                                "Senaryo 3: Sonsuz Sandbox",
                                                UiAction::StartScenario(2),
                                                142.0,
                                            );
                                            spawn_action_btn(
                                                s_btns,
                                                "Tehlike Sembolleri (▲) Aç/Kapat",
                                                UiAction::ToggleHighContrastSymbols,
                                                142.0,
                                            );
                                            spawn_action_btn(
                                                s_btns,
                                                "Uzak Evren Optimizasyonu",
                                                UiAction::ToggleBackgroundOptimization,
                                                142.0,
                                            );
                                            spawn_action_btn(
                                                s_btns,
                                                "Tema Değiştir (T)",
                                                UiAction::CycleUiTheme,
                                                142.0,
                                            );
                                            spawn_action_btn(
                                                s_btns,
                                                "♪ Ses Aç/Kapat (V)",
                                                UiAction::ToggleAudio,
                                                142.0,
                                            );
                                        });
                                });

                                menu.spawn((
                                    Text::new("ESC  ·  HARİTAYA DÖN"),
                                    TextFont {
                                        font_size: FontSize::Px(8.5),
                                        ..default()
                                    },
                                    TextColor(COL_TEXT_SECONDARY.with_alpha(0.8)),
                                ));
                            });
                    });
            });

            // ==================== 5. FLOATING 2-SECOND BUTTON HOVER TOOLTIP OVERLAY ====================
            root.spawn((
                ButtonHoverTooltipOverlay,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(258),
                    bottom: px(98),
                    width: px(540),
                    padding: UiRect::all(px(10)),
                    border: UiRect::all(px(1.5)),
                    border_radius: BorderRadius::all(px(6)),
                    display: Display::None,
                    ..default()
                },
                ZIndex(95),
                Pickable::IGNORE,
                BackgroundColor(COL_BG_DEEP.with_alpha(0.97)),
                BorderColor::all(COL_ACCENT_GOLD),
            ))
            .with_children(|tip| {
                tip.spawn((
                    ButtonHoverTooltipText,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(10.6),
                        ..default()
                    },
                    TextColor(COL_TEXT_PRIMARY),
                ));
            });
        });
}

pub(super) fn spawn_top_resource_card(
    parent: &mut ChildSpawnerCommands,
    kind: TopResourceCardKind,
    initial_text: &str,
    accent: Color,
    min_width_px: f32,
) {
    parent
        .spawn((
            Node {
                min_width: px(min_width_px),
                height: px(32),
                padding: UiRect::axes(px(12), px(4)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(16)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(COL_BG_PANEL),
            BorderColor::all(accent.with_alpha(0.65)),
        ))
        .with_children(|card| {
            card.spawn((
                kind,
                Text::new(initial_text),
                TextFont {
                    font_size: FontSize::Px(11.0),
                    ..default()
                },
                TextColor(COL_TEXT_PRIMARY),
            ));
        });
}

pub(super) fn spawn_visual_progress_bar(parent: &mut ChildSpawnerCommands, index: usize) {
    parent
        .spawn(Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            ..default()
        })
        .with_children(|col| {
            col.spawn((
                InspectorBarLabel(index),
                Text::new("Durum Çubuğu"),
                TextFont {
                    font_size: FontSize::Px(9.8),
                    ..default()
                },
                TextColor(COL_TEXT_SECONDARY),
            ));

            col.spawn((
                Node {
                    width: percent(100),
                    height: px(7),
                    border_radius: BorderRadius::all(px(3)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(COL_BG_DEEP),
            ))
            .with_children(|track| {
                track.spawn((
                    InspectorBarFill(index),
                    Node {
                        width: percent(50),
                        height: percent(100),
                        border_radius: BorderRadius::all(px(3)),
                        ..default()
                    },
                    BackgroundColor(COL_ACCENT_TURQUOISE),
                ));
            });
        });
}

pub(super) fn spawn_action_btn(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    action: UiAction,
    width_px: f32,
) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            action,
            Node {
                width: px(width_px),
                height: px(24),
                padding: UiRect::axes(px(4), px(2)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(7)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(COL_BTN_NORMAL),
            BorderColor::all(COL_ACCENT_PURPLE.with_alpha(0.45)),
        ))
        .with_children(|btn| {
            btn.spawn((
                Text::new(label),
                TextFont {
                    font_size: FontSize::Px(9.7),
                    ..default()
                },
                TextColor(COL_TEXT_PRIMARY),
            ));
        });
}

pub(super) fn spawn_main_menu_btn(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    action: UiAction,
    width_px: f32,
) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            action,
            MainMenuActionButton,
            Node {
                width: px(width_px),
                height: px(38),
                padding: UiRect::axes(px(10), px(5)),
                border: UiRect::bottom(px(1)),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(COL_BG_PANEL.with_alpha(0.16)),
            BorderColor::all(COL_TEXT_SECONDARY.with_alpha(0.18)),
        ))
        .with_children(|btn| {
            btn.spawn((
                Text::new(label),
                TextFont {
                    font_size: FontSize::Px(11.5),
                    ..default()
                },
                TextColor(COL_TEXT_PRIMARY),
            ));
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
                height: px(23),
                padding: UiRect::axes(px(6), px(2)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(4)),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(COL_BTN_NORMAL),
            BorderColor::all(COL_ACCENT_TURQUOISE.with_alpha(0.35)),
        ))
        .with_children(|btn| {
            btn.spawn((
                LeftQuickSlotLabel(slot_idx),
                Text::new(format!("#{} Evren", slot_idx + 1)),
                TextFont {
                    font_size: FontSize::Px(10.0),
                    ..default()
                },
                TextColor(COL_TEXT_PRIMARY),
            ));
        });
}
