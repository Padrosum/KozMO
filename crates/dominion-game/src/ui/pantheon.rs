//! Faz 4.3 pantheon card: sigil, lore and signature miracle of the focused deity,
//! plus sigil chips for choosing which deity to read about.

use super::*;
use crate::art::ArtLibrary;
use dominion_content::deity_lore;

pub(super) fn spawn_pantheon_card(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            PantheonCard,
            Node {
                width: percent(100),
                padding: UiRect::all(px(14)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(CARD_RADIUS)),
                flex_direction: FlexDirection::Column,
                row_gap: px(10),
                flex_shrink: 0.0,
                display: Display::None,
                ..default()
            },
            card(COL_ACCENT_GOLD),
        ))
        .with_children(|card| {
            card.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(14),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|head| {
                head.spawn((
                    PantheonSigilImage,
                    ImageNode::default(),
                    Node {
                        width: px(92),
                        height: px(92),
                        flex_shrink: 0.0,
                        ..default()
                    },
                ));
                head.spawn((
                    PantheonHeaderText,
                    label("", TS_HEADING, COL_TEXT_PRIMARY),
                    LineHeight::RelativeToFont(1.3),
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                ));
            });
            card.spawn((PantheonLoreText, body_text("", COL_TEXT_SECONDARY)));
            card.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(12),
                    align_items: AlignItems::Center,
                    padding: UiRect::all(px(10)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(10)),
                    ..default()
                },
                super::card(COL_ACCENT_PURPLE),
            ))
            .with_children(|sig| {
                sig.spawn((
                    PantheonSignatureIcon,
                    ImageNode::default(),
                    Node {
                        width: px(54),
                        height: px(54),
                        flex_shrink: 0.0,
                        ..default()
                    },
                ));
                sig.spawn((
                    PantheonSignatureText,
                    label("", TS_LABEL, COL_TEXT_PRIMARY),
                    LineHeight::RelativeToFont(1.35),
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                ));
            });
        });
}

/// A deity selection chip: small sigil plus a short name.
pub(super) fn spawn_deity_chip(
    parent: &mut ChildSpawnerCommands,
    deity_id: u32,
    label: &str,
    sigil: Handle<Image>,
) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            UiAction::SelectPantheonDeity(deity_id),
            Node {
                flex_basis: percent(30),
                flex_grow: 1.0,
                height: px(34),
                padding: UiRect::axes(px(5), px(2)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(17)),
                column_gap: px(6),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(COL_BTN_NORMAL),
            BorderColor::all(COL_ACCENT_PURPLE.with_alpha(0.35)),
        ))
        .with_children(|chip| {
            chip.spawn((
                DeityChip(deity_id),
                ImageNode::new(sigil),
                Node {
                    width: px(26),
                    height: px(26),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            chip.spawn(super::label(label, TS_SMALL, COL_TEXT_PRIMARY));
        });
}

type CardImageQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut ImageNode,
        Has<PantheonSigilImage>,
        Has<PantheonSignatureIcon>,
    ),
    Or<(With<PantheonSigilImage>, With<PantheonSignatureIcon>)>,
>;

type CardTextQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        Has<PantheonHeaderText>,
        Has<PantheonLoreText>,
    ),
    Or<(
        With<PantheonHeaderText>,
        With<PantheonLoreText>,
        With<PantheonSignatureText>,
    )>,
>;

type ChipImageQuery<'w, 's> = Query<
    'w,
    's,
    (&'static DeityChip, &'static mut ImageNode),
    (Without<PantheonSigilImage>, Without<PantheonSignatureIcon>),
>;

type DilemmaRowQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<DilemmaButtonRow>,
        Without<PantheonCard>,
        Without<ProgressBarsCard>,
    ),
>;

/// Shows the pantheon card, progress card and dilemma row for the active tab.
#[allow(clippy::too_many_arguments)] // Bevy system parameters
pub(super) fn refresh_pantheon_card(
    runtime: Res<GameRuntimeState>,
    art: Res<ArtLibrary>,
    mut q_card: Query<&mut Node, With<PantheonCard>>,
    mut q_images: CardImageQuery,
    mut q_texts: CardTextQuery,
    mut q_chips: ChipImageQuery,
    mut q_bars: Query<&mut Node, (With<ProgressBarsCard>, Without<PantheonCard>)>,
    mut q_dilemma: DilemmaRowQuery,
) {
    // Dilemma choices only take room while a dilemma waits for an answer.
    let dilemma_display = if runtime.sim.active_dilemma.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut q_dilemma {
        if node.display != dilemma_display {
            node.display = dilemma_display;
        }
    }
    let show_bars = matches!(
        runtime.active_tab,
        InspectorTab::Universe | InspectorTab::VictoryAndLedger
    );
    for mut node in &mut q_bars {
        let want = if show_bars {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != want {
            node.display = want;
        }
    }
    let visible = runtime.active_tab == InspectorTab::Deities;
    for mut node in &mut q_card {
        let want = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != want {
            node.display = want;
        }
    }
    // Sealed deities fade in the chip row everywhere, even when the card is hidden.
    for (chip, mut image) in &mut q_chips {
        let sealed = runtime
            .sim
            .deities
            .get(chip.0 as usize)
            .is_some_and(|d| d.is_sealed);
        let want = Color::WHITE.with_alpha(if sealed { 0.3 } else { 1.0 });
        if image.color != want {
            image.color = want;
        }
    }
    if !visible {
        return;
    }
    let Some(deity) = runtime.sim.deities.get(runtime.pantheon_deity_id as usize) else {
        return;
    };
    let lore = deity_lore(deity.archetype);
    let miracle = lore.signature;

    for (mut image, is_sigil, is_icon) in &mut q_images {
        let want = if is_sigil {
            art.sigil(deity.archetype)
        } else if is_icon {
            art.signature_icon(miracle)
        } else {
            continue;
        };
        if image.image != want {
            image.image = want;
        }
        let tint = Color::WHITE.with_alpha(if deity.is_sealed { 0.35 } else { 1.0 });
        if image.color != tint {
            image.color = tint;
        }
    }

    let who = if deity.id == PLAYER_DEITY_ID {
        "Sen".to_string()
    } else {
        format!("#{}", deity.id)
    };
    let sealed = if deity.is_sealed {
        "  ⊗ MÜHÜRLÜ"
    } else {
        ""
    };
    let header = format!(
        "{}{sealed}\n{} · {who}\n{}",
        deity.name, deity.title, lore.epithet_tr
    );
    let body = format!(
        "Alan: {}\nMizaç: {}\n\n{}\n\n“{}”",
        lore.domain_tr, lore.temperament_tr, lore.origin_tr, lore.creed_tr
    );
    let wait = deity.signature_cooldown_remaining(runtime.sim.tick);
    let cost = miracle.cost();
    let state = if deity.is_sealed {
        "Mühürlü — kullanılamaz".to_string()
    } else if wait > 0 {
        format!("◷ {wait} tur sonra hazır")
    } else {
        "✓ Hazır".to_string()
    };
    let signature = format!(
        "✧ {}\n{}\nBedel: {} Ruh · {} Nüfuz · {} Öz  |  Bekleme: {} tur  |  {state}",
        miracle.name_tr(),
        miracle.effect_tr(),
        cost.souls,
        cost.influence,
        cost.cosmic_essence,
        miracle.cooldown_ticks()
    );
    for (mut text, is_header, is_lore) in &mut q_texts {
        let want = if is_header {
            header.clone()
        } else if is_lore {
            body.clone()
        } else {
            signature.clone()
        };
        set_text_if_changed(&mut text, want);
    }
}

/// Wide button for the player's signature miracle, with its procedural icon.
pub(super) fn spawn_signature_button(
    parent: &mut ChildSpawnerCommands,
    icon: Handle<Image>,
    miracle_name: &str,
) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            UiAction::InvokeSignature,
            Node {
                width: percent(100),
                height: px(44),
                padding: UiRect::axes(px(10), px(4)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(11)),
                column_gap: px(10),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(COL_BTN_NORMAL),
            BorderColor::all(COL_ACCENT_GOLD.with_alpha(0.55)),
        ))
        .with_children(|btn| {
            btn.spawn((
                ImageNode::new(icon),
                Node {
                    width: px(34),
                    height: px(34),
                    ..default()
                },
            ));
            btn.spawn((
                HeadingText,
                label(
                    format!("✧ İmza Mucizesi · {miracle_name}"),
                    TS_LABEL,
                    COL_ACCENT_GOLD,
                ),
            ));
        });
}
