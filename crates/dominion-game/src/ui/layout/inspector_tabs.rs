//! Right-hand inspector shell and its five order tabs (Universe, Powers, Deities, Victory, Wiki).

use super::super::*;
use super::widgets::{
    button_row, segmented_with, spawn_action_btn, spawn_visual_progress_bar, BtnW,
};

/// Right panel: tabs, guidance banner, progress, pantheon card, reading area, orders.
pub(super) fn spawn_inspector(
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
        stone_panel(),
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
                        "İkilem A: Kutsama (+İstikrar)",
                        UiAction::ResolveDilemmaChoice(true),
                        BtnW::Half,
                    );
                    spawn_action_btn(
                        d_row,
                        "İkilem B: Sömür (+Ruh/Öz)",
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
                    "♛ Hâkimiyet emirleri (Söz Sahibi Evrenlerde)",
                    TS_SMALL,
                    COL_ACCENT_GOLD,
                ),
            ));
            u_col.spawn(button_row()).with_children(|sov_btns| {
                for (text, action) in [
                    ("Ruh Hasadı (25N → +Ruh)", UiAction::HarvestSouls),
                    ("Mucize Bahşet (60R 25N)", UiAction::BestowMiracle),
                    ("Öz Çıkar (65R 25N)", UiAction::ExtractCosmicEssence),
                    ("☀ Aydınlat (35R 20N)", UiAction::EnlightenCivilizations),
                    ("☸ Dönüştür (55R 25N 20Ö)", UiAction::ReshapeUniverseDomain),
                    ("Rezonans (30N 10Ö)", UiAction::ChannelAmbientEnergy),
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
                    "Odak (F)",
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
                    "Ruh Armağanı (70R 5Ö)",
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
                    "Ritüeli Sabote Et (-%20 · 220R 110N 45Ö)",
                    UiAction::DisruptRivalRitual,
                    BtnW::Full,
                );
                spawn_action_btn(
                    d_btns,
                    "Zayıflamış Tanrıyı Mühürle (600R 280N 150Ö)",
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
                    "Ruh Sunusu (Ruh -> Nüfuz)",
                    UiAction::ConsecrateSouls,
                    BtnW::Full,
                );
                spawn_action_btn(
                    v_btns,
                    "Aşkınlık Ritüelini İlerlet (+%10 · 10 Aşama)",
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
