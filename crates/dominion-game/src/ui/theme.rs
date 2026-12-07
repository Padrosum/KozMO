//! Palette constants, theme helpers and small colour/text utilities.

use super::*;

// "Taş Oyma" design language (see DESIGN.md): the HUD is the god's stone tablet.
// Flat, opaque basalt surfaces separated by carved lines and spacing; bone-white
// text; one accent (ochre) reserved for selection and the player. Gradients,
// blur and glow are not used; shadows only on layers that truly float above the
// map (tooltip, endgame window, main menu). Sizes are 1080p design pixels and
// `display` scales the whole HUD to the native resolution.
pub(super) const COL_BG_VOID: Color = Color::srgb_u8(0x0E, 0x0C, 0x09);
/// Panel surface (basalt).
pub(super) const COL_BG_DEEP: Color = Color::srgba_u8(0x17, 0x14, 0x0F, 0xF7);
/// Inset surface inside a panel.
pub(super) const COL_BG_PANEL: Color = Color::srgb_u8(0x20, 0x1B, 0x15);
pub(super) const COL_BTN_NORMAL: Color = Color::srgb_u8(0x2B, 0x24, 0x1C);
pub(super) const COL_BTN_ACTIVE: Color = Color::srgb_u8(0x45, 0x34, 0x1D);
pub(super) const COL_BTN_HOVER: Color = Color::srgb_u8(0x37, 0x2E, 0x24);
pub(super) const COL_BTN_PRESSED: Color = Color::srgb_u8(0x5A, 0x42, 0x22);
pub(super) const COL_BTN_LOCKED: Color = Color::srgb_u8(0x1A, 0x16, 0x12);
/// Bone text: 13.9:1 on the panel surface.
pub(super) const COL_TEXT_PRIMARY: Color = Color::srgb_u8(0xEC, 0xE3, 0xD2);
/// Secondary text: 8.2:1 on the panel surface.
pub(super) const COL_TEXT_SECONDARY: Color = Color::srgb_u8(0xB9, 0xAD, 0x97);
/// Neutral stone used where older code asked for a decorative accent.
pub(super) const COL_ACCENT_PURPLE: Color = Color::srgb_u8(0xC4, 0xB4, 0x98);
/// The single accent: ochre (selection, active tab, the player). 7.4:1.
pub(super) const COL_ACCENT_GOLD: Color = Color::srgb_u8(0xD4, 0x9A, 0x45);
/// Meaning colour: gain / success (moss). 7.4:1.
pub(super) const COL_ACCENT_TURQUOISE: Color = Color::srgb_u8(0x8F, 0xAE, 0x74);
/// Meaning colour: danger / locked (brick). 5.1:1.
pub(super) const COL_ACCENT_CRIMSON: Color = Color::srgb_u8(0xD9, 0x65, 0x4F);
/// Carved line used for panel borders and section rules.
pub(super) const COL_HAIRLINE: Color = Color::srgb_u8(0x4A, 0x3F, 0x31);

// Type scale (1080p design pixels).
pub(super) const TS_DISPLAY: f32 = 44.0;
pub(super) const TS_TITLE: f32 = 19.0;
pub(super) const TS_HEADING: f32 = 15.5;
pub(super) const TS_BODY: f32 = 14.5;
pub(super) const TS_LABEL: f32 = 13.5;
pub(super) const TS_SMALL: f32 = 12.5;

// Panel geometry (1080p design pixels). Stone edges: almost square corners.
pub(super) const HUD_GAP: f32 = 10.0;
pub(super) const LEFT_PANEL_W: f32 = 300.0;
pub(super) const RIGHT_PANEL_W: f32 = 480.0;
pub(super) const PANEL_RADIUS: f32 = 2.0;
pub(super) const CARD_RADIUS: f32 = 2.0;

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

/// Top-level panel: flat basalt with a carved border. No shadow: panels sit on
/// the same plane as the map frame.
pub(super) fn stone_panel() -> impl Bundle {
    (BackgroundColor(COL_BG_DEEP), BorderColor::all(COL_HAIRLINE))
}

/// Shadow for layers that really float above everything else (tooltip, modal, menu).
pub(super) fn raised_shadow() -> BoxShadow {
    BoxShadow::new(
        Color::srgba(0.0, 0.0, 0.0, 0.55),
        px(0),
        px(6),
        px(0),
        px(18),
    )
}

/// Inset card inside a panel. The accent only tints the border, so deity colours
/// (data) can mark their own cards without adding decoration.
pub(super) fn card(accent: Color) -> impl Bundle {
    (
        BackgroundColor(COL_BG_PANEL),
        BorderColor::all(lerp_color(COL_HAIRLINE, accent, 0.35)),
    )
}

/// Section title with the identity motif: a double carved line beneath it.
pub(super) fn spawn_section_header(parent: &mut ChildSpawnerCommands, title: &str, _accent: Color) {
    parent
        .spawn(Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            margin: UiRect::top(px(6)),
            ..default()
        })
        .with_children(|col| {
            col.spawn((HeadingText, label(title, TS_HEADING, COL_TEXT_PRIMARY)));
            col.spawn(carved_rule());
        });
}

/// Two 1 px lines 2 px apart: the "carved" divider used under every section title.
pub(super) fn carved_rule() -> impl Bundle {
    (
        Node {
            width: percent(100),
            height: px(4),
            border: UiRect::vertical(px(1)),
            ..default()
        },
        BorderColor::all(COL_HAIRLINE),
    )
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

/// Button surfaces per stone theme: (normal background, active background, border).
pub(super) fn theme_btn_palette(theme_idx: usize) -> (Color, Color, Color) {
    match theme_idx % 4 {
        // Bazalt (default): warm dark stone.
        0 => (COL_BTN_NORMAL, COL_BTN_ACTIVE, COL_HAIRLINE),
        // Obsidyen: colder, near-black glassy stone.
        1 => (
            Color::srgb_u8(0x22, 0x24, 0x27),
            Color::srgb_u8(0x3E, 0x36, 0x27),
            Color::srgb_u8(0x43, 0x46, 0x4A),
        ),
        // Kil: fired red clay.
        2 => (
            Color::srgb_u8(0x33, 0x22, 0x1B),
            Color::srgb_u8(0x50, 0x34, 0x1F),
            Color::srgb_u8(0x5A, 0x3D, 0x2E),
        ),
        // Kireçtaşı: pale grey limestone in shadow.
        _ => (
            Color::srgb_u8(0x2C, 0x2A, 0x26),
            Color::srgb_u8(0x47, 0x3B, 0x28),
            Color::srgb_u8(0x55, 0x51, 0x4A),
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
