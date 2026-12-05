//! Palette constants, theme helpers and small colour/text utilities.

use super::*;

// Faz 5 "Usturlap" design language: an astrolabe's brass engraving on deep ink.
// Panels are layered ink-navy glass with a soft vertical sheen, a thin brass
// hairline and a drop shadow; section titles are engraved, letter-spaced capitals
// followed by a hairline rule. Sizes are in 1080p design pixels — `display`
// scales the whole HUD to the native resolution (1080p, 2K, 4K).
pub(super) const COL_BG_VOID: Color = Color::srgb_u8(0x04, 0x06, 0x0D);
pub(super) const COL_BG_DEEP: Color = Color::srgba_u8(0x0A, 0x0F, 0x20, 0xEB);
pub(super) const COL_BG_PANEL: Color = Color::srgba_u8(0x14, 0x1B, 0x35, 0xE6);
pub(super) const COL_BTN_NORMAL: Color = Color::srgb_u8(0x17, 0x1F, 0x3D);
pub(super) const COL_BTN_ACTIVE: Color = Color::srgb_u8(0x2A, 0x2F, 0x5C);
pub(super) const COL_BTN_HOVER: Color = Color::srgb_u8(0x22, 0x2C, 0x55);
pub(super) const COL_BTN_PRESSED: Color = Color::srgb_u8(0x4B, 0x58, 0xC8);
pub(super) const COL_BTN_LOCKED: Color = Color::srgb_u8(0x10, 0x14, 0x27);
pub(super) const COL_TEXT_PRIMARY: Color = Color::srgb_u8(0xF3, 0xEE, 0xE2);
pub(super) const COL_TEXT_SECONDARY: Color = Color::srgb_u8(0xA6, 0xAF, 0xCC);
pub(super) const COL_ACCENT_PURPLE: Color = Color::srgb_u8(0x9F, 0x91, 0xFF);
pub(super) const COL_ACCENT_GOLD: Color = Color::srgb_u8(0xE9, 0xC4, 0x6A);
pub(super) const COL_ACCENT_TURQUOISE: Color = Color::srgb_u8(0x4F, 0xE3, 0xC1);
pub(super) const COL_ACCENT_CRIMSON: Color = Color::srgb_u8(0xFF, 0x6B, 0x81);
/// Brass hairline used for panel borders and section rules.
pub(super) const COL_HAIRLINE: Color = Color::srgba_u8(0xE9, 0xC4, 0x6A, 0x3A);

// Type scale (1080p design pixels).
pub(super) const TS_DISPLAY: f32 = 46.0;
pub(super) const TS_TITLE: f32 = 19.0;
pub(super) const TS_HEADING: f32 = 15.5;
pub(super) const TS_BODY: f32 = 14.5;
pub(super) const TS_LABEL: f32 = 13.5;
pub(super) const TS_SMALL: f32 = 12.5;

// Panel geometry (1080p design pixels).
pub(super) const HUD_GAP: f32 = 10.0;
pub(super) const LEFT_PANEL_W: f32 = 300.0;
pub(super) const RIGHT_PANEL_W: f32 = 480.0;
pub(super) const PANEL_RADIUS: f32 = 16.0;
pub(super) const CARD_RADIUS: f32 = 11.0;

pub(super) fn text_font(size: f32) -> TextFont {
    TextFont {
        font_size: FontSize::Px(size),
        ..default()
    }
}

/// Text bundle with the given size and colour.
pub(super) fn label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(text), text_font(size), TextColor(color))
}

/// Comfortable reading text for long descriptions (wiki, lore, inspector).
pub(super) fn body_text(text: impl Into<String>, color: Color) -> impl Bundle {
    (
        Text::new(text),
        text_font(TS_BODY),
        TextColor(color),
        LineHeight::RelativeToFont(1.38),
    )
}

/// Top-level floating panel: ink glass, sheen, brass hairline and shadow.
pub(super) fn glass_panel() -> impl Bundle {
    (
        BackgroundColor(COL_BG_DEEP),
        BackgroundGradient::from(LinearGradient::to_bottom(vec![
            ColorStop::auto(Color::srgba_u8(0x24, 0x2C, 0x55, 0x40)),
            ColorStop::auto(Color::srgba_u8(0x05, 0x08, 0x12, 0x30)),
        ])),
        BorderColor::all(COL_HAIRLINE),
        BoxShadow::new(
            Color::srgba(0.0, 0.0, 0.02, 0.6),
            px(0),
            px(8),
            px(0),
            px(22),
        ),
    )
}

/// Inner card inside a panel, with an accent-tinted hairline.
pub(super) fn card(accent: Color) -> impl Bundle {
    (
        BackgroundColor(COL_BG_PANEL),
        BackgroundGradient::from(LinearGradient::to_bottom(vec![
            ColorStop::auto(accent.with_alpha(0.07)),
            ColorStop::auto(Color::NONE),
        ])),
        BorderColor::all(accent.with_alpha(0.28)),
    )
}

/// Engraved section title: diamond, letter-spaced capitals and a hairline rule.
pub(super) fn spawn_section_header(parent: &mut ChildSpawnerCommands, title: &str, accent: Color) {
    parent
        .spawn(Node {
            width: percent(100),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(8),
            margin: UiRect::top(px(4)),
            ..default()
        })
        .with_children(|row| {
            row.spawn(label("◆", 9.0, accent));
            row.spawn((
                HeadingText,
                label(title.to_uppercase(), TS_SMALL, accent),
                LetterSpacing::Px(1.4),
            ));
            row.spawn((
                Node {
                    flex_grow: 1.0,
                    height: px(1),
                    ..default()
                },
                BackgroundColor(accent.with_alpha(0.25)),
            ));
        });
}

pub(super) fn apply_custom_font_to_added_texts(
    fonts: Res<UiFonts>,
    mut q_fonts: Query<(&mut TextFont, Has<HeadingText>), Added<TextFont>>,
) {
    for (mut tf, marked_heading) in &mut q_fonts {
        let is_heading =
            marked_heading || matches!(tf.font_size, FontSize::Px(sz) if sz >= TS_HEADING);
        tf.font = if is_heading {
            fonts.bold.clone().into()
        } else {
            fonts.body.clone().into()
        };
    }
}

pub(super) fn theme_btn_palette(theme_idx: usize) -> (Color, Color, Color) {
    match theme_idx % 4 {
        0 => (
            COL_BTN_NORMAL,
            COL_BTN_ACTIVE,
            COL_ACCENT_PURPLE.with_alpha(0.34),
        ),
        1 => (
            Color::srgb_u8(0x10, 0x26, 0x30),
            Color::srgb_u8(0x1A, 0x3C, 0x48),
            COL_ACCENT_TURQUOISE.with_alpha(0.55),
        ),
        2 => (
            Color::srgb_u8(0x2C, 0x15, 0x28),
            Color::srgb_u8(0x45, 0x20, 0x3E),
            COL_ACCENT_CRIMSON.with_alpha(0.55),
        ),
        _ => (
            Color::srgb_u8(0x17, 0x1C, 0x2B),
            Color::srgb_u8(0x24, 0x2C, 0x42),
            COL_ACCENT_GOLD.with_alpha(0.58),
        ),
    }
}

pub(super) fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let ca = a.to_srgba();
    let cb = b.to_srgba();
    let k = t.clamp(0.0, 1.0);
    Color::srgba(
        ca.red + (cb.red - ca.red) * k,
        ca.green + (cb.green - ca.green) * k,
        ca.blue + (cb.blue - ca.blue) * k,
        ca.alpha + (cb.alpha - ca.alpha) * k,
    )
}

pub(super) fn set_text_if_changed(text: &mut Text, new_val: String) {
    if **text != new_val {
        **text = new_val;
    }
}

pub(super) fn color_differs(a: Color, b: Color) -> bool {
    let ca = a.to_srgba();
    let cb = b.to_srgba();
    (ca.red - cb.red).abs() > 0.004
        || (ca.green - cb.green).abs() > 0.004
        || (ca.blue - cb.blue).abs() > 0.004
        || (ca.alpha - cb.alpha).abs() > 0.004
}
