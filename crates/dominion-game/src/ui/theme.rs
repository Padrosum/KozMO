//! Palette constants, theme helpers and small colour/text utilities.

use super::*;

// Faz 4.3 "Obsidyen Cam" palette: translucent glass panels over the living map,
// cool violet primary accent with gold, jade and crimson signals.
pub(super) const COL_BG_VOID: Color = Color::srgb_u8(0x05, 0x06, 0x0B);
pub(super) const COL_BG_DEEP: Color = Color::srgba_u8(0x0A, 0x0B, 0x16, 0xE0);
pub(super) const COL_BG_PANEL: Color = Color::srgba_u8(0x14, 0x16, 0x2A, 0xDC);
pub(super) const COL_BTN_NORMAL: Color = Color::srgb_u8(0x1A, 0x1C, 0x33);
pub(super) const COL_BTN_ACTIVE: Color = Color::srgb_u8(0x2D, 0x26, 0x5C);
pub(super) const COL_BTN_HOVER: Color = Color::srgb_u8(0x26, 0x29, 0x4A);
pub(super) const COL_BTN_PRESSED: Color = Color::srgb_u8(0x5B, 0x3F, 0xD1);
pub(super) const COL_BTN_LOCKED: Color = Color::srgb_u8(0x10, 0x11, 0x1D);
pub(super) const COL_TEXT_PRIMARY: Color = Color::srgb_u8(0xEE, 0xF0, 0xFA);
pub(super) const COL_TEXT_SECONDARY: Color = Color::srgb_u8(0x9E, 0xA5, 0xC4);
pub(super) const COL_ACCENT_PURPLE: Color = Color::srgb_u8(0xA7, 0x8B, 0xFA);
pub(super) const COL_ACCENT_GOLD: Color = Color::srgb_u8(0xF6, 0xC3, 0x5B);
pub(super) const COL_ACCENT_TURQUOISE: Color = Color::srgb_u8(0x34, 0xE0, 0xC0);
pub(super) const COL_ACCENT_CRIMSON: Color = Color::srgb_u8(0xFB, 0x5A, 0x7D);

pub(super) fn apply_custom_font_to_added_texts(
    fonts: Res<UiFonts>,
    mut q_fonts: Query<&mut TextFont, Added<TextFont>>,
) {
    for mut tf in &mut q_fonts {
        let is_heading = matches!(tf.font_size, FontSize::Px(sz) if sz >= 11.2);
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
            COL_ACCENT_PURPLE.with_alpha(0.52),
        ),
        1 => (
            Color::srgb_u8(0x12, 0x28, 0x2D),
            Color::srgb_u8(0x1D, 0x3E, 0x44),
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
