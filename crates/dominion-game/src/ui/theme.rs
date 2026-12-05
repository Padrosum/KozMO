//! Palette constants, theme helpers and small colour/text utilities.

use super::*;

// Palette constants — Celestial Amber, Emerald Jade, Royal Amethyst & Obsidian Sanctum
pub(super) const COL_BG_VOID: Color = Color::srgb_u8(0x07, 0x05, 0x0F);
pub(super) const COL_BG_DEEP: Color = Color::srgb_u8(0x11, 0x0D, 0x1E);
pub(super) const COL_BG_PANEL: Color = Color::srgb_u8(0x1B, 0x14, 0x2E);
pub(super) const COL_BTN_NORMAL: Color = Color::srgb_u8(0x23, 0x1B, 0x3A);
pub(super) const COL_BTN_ACTIVE: Color = Color::srgb_u8(0x37, 0x26, 0x59);
pub(super) const COL_BTN_HOVER: Color = Color::srgb_u8(0x3F, 0x2B, 0x66);
pub(super) const COL_BTN_PRESSED: Color = Color::srgb_u8(0x64, 0x38, 0xA8);
pub(super) const COL_BTN_LOCKED: Color = Color::srgb_u8(0x14, 0x0E, 0x21);
pub(super) const COL_TEXT_PRIMARY: Color = Color::srgb_u8(0xF8, 0xF3, 0xE6);
pub(super) const COL_TEXT_SECONDARY: Color = Color::srgb_u8(0xB9, 0xAD, 0xD2);
pub(super) const COL_ACCENT_PURPLE: Color = Color::srgb_u8(0xC4, 0x6B, 0xFF);
pub(super) const COL_ACCENT_GOLD: Color = Color::srgb_u8(0xFF, 0xB8, 0x4D);
pub(super) const COL_ACCENT_TURQUOISE: Color = Color::srgb_u8(0x2E, 0xE5, 0xB5);
pub(super) const COL_ACCENT_CRIMSON: Color = Color::srgb_u8(0xFF, 0x4F, 0x79);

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
