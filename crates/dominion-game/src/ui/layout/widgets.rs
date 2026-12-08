//! Reusable HUD layout widgets: wrapping button rows, segmented bars, cards and buttons.

use super::super::*;

/// How a button sizes itself inside a wrapping row.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::ui) enum BtnW {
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
pub(super) fn button_row() -> Node {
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
pub(super) fn segmented() -> impl Bundle {
    segmented_with(Node::default())
}

pub(super) fn segmented_with(node: Node) -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(3),
            padding: UiRect::all(px(3)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(2)),
            ..node
        },
        BackgroundColor(COL_BG_VOID.with_alpha(0.55)),
        BorderColor::all(COL_HAIRLINE),
    )
}

/// A top bar tile: accent glyph, small caption and the live value.
pub(in crate::ui) fn spawn_top_resource_card(
    parent: &mut ChildSpawnerCommands,
    kind: TopResourceCardKind,
    caption: &str,
    min_width_px: f32,
) {
    parent
        .spawn((
            Node {
                min_width: px(min_width_px),
                height: px(48),
                padding: UiRect::axes(px(12), px(5)),
                border: UiRect::left(px(1)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                row_gap: px(1),
                ..default()
            },
            BorderColor::all(COL_HAIRLINE),
        ))
        .with_children(|col| {
            col.spawn(label(caption, TS_SMALL, COL_TEXT_SECONDARY));
            col.spawn((kind, label("-", TS_TITLE, COL_TEXT_PRIMARY)));
        });
}

pub(in crate::ui) fn spawn_visual_progress_bar(parent: &mut ChildSpawnerCommands, index: usize) {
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
                    border_radius: BorderRadius::all(px(2)),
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
                        border_radius: BorderRadius::all(px(2)),
                        ..default()
                    },
                    BackgroundColor(COL_ACCENT_TURQUOISE),
                ));
            });
        });
}

pub(in crate::ui) fn spawn_action_btn(
    parent: &mut ChildSpawnerCommands,
    text: &str,
    action: UiAction,
    width: BtnW,
) {
    let mut node = Node {
        min_height: px(32),
        padding: UiRect::axes(px(8), px(4)),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(2)),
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

pub(in crate::ui) fn spawn_main_menu_btn(
    parent: &mut ChildSpawnerCommands,
    text: &str,
    action: UiAction,
) {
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
                border_radius: BorderRadius::all(px(2)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(COL_BG_PANEL.with_alpha(0.16)),
            BorderColor::all(COL_TEXT_SECONDARY.with_alpha(0.18)),
        ))
        .with_children(|btn| {
            btn.spawn((HeadingText, label(text, TS_HEADING, COL_TEXT_PRIMARY)));
        });
}

pub(in crate::ui) fn spawn_dynamic_slot_btn(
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
                border_radius: BorderRadius::all(px(2)),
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
