//! Main menu overlay and collapsible display/gameplay settings panel.

use super::super::*;
use super::widgets::{button_row, spawn_action_btn, spawn_main_menu_btn, BtnW};

pub(super) fn spawn_main_menu(root: &mut ChildSpawnerCommands, player_sigil: Handle<Image>) {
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
                raised_shadow(),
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
                t.spawn((label("Eternal Dominion", TS_SMALL, COL_ACCENT_GOLD),));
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
            spawn_action_btn(row, "♪ Ses Aç/Kapat (V)", UiAction::ToggleAudio, BtnW::Half);
            spawn_action_btn(
                row,
                "♫ Müzik Aç/Kapat (B)",
                UiAction::ToggleMusic,
                BtnW::Half,
            );
        });
    });

    menu.spawn((label(
        "ESC  ·  haritaya dön",
        TS_SMALL,
        COL_TEXT_SECONDARY.with_alpha(0.8),
    ),));
}
