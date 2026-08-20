use egui::{Color32, FontFamily, FontId, RichText};

// macOS dark-mode system colors
pub const BG: Color32 = Color32::from_rgb(28, 28, 30);      // systemBackground
pub const MG: Color32 = Color32::from_rgb(44, 44, 46);      // secondarySystemBackground
pub const FG: Color32 = Color32::from_rgb(58, 58, 60);      // tertiarySystemBackground
pub const BORDER: Color32 = Color32::from_rgb(84, 84, 88);  // separator
pub const ACCENT: Color32 = Color32::from_rgb(10, 132, 255); // macOS dark mode system blue
pub const TEXT: Color32 = Color32::from_rgb(224, 224, 224);
pub const TEXT_DIM: Color32 = Color32::from_rgb(142, 142, 147); // secondaryLabel
pub const DANGER: Color32 = Color32::from_rgb(255, 69, 58);  // systemRed
pub const SUCCESS: Color32 = Color32::from_rgb(48, 209, 88); // systemGreen

pub const ROUNDING: f32 = 6.0;

// ── Phosphor icon helpers ────────────────────────────────────────────────────

pub const ICON_PLAY: char = '\u{E3D0}';
pub const ICON_PENCIL: char = '\u{E3B4}';
pub const ICON_TRASH: char = '\u{E4A6}';
pub const ICON_PLUS: char = '\u{E3D4}';
pub const ICON_X: char = '\u{E4F6}';
pub const ICON_X_CIRCLE: char = '\u{E4F8}';
pub const ICON_ARROW_RIGHT: char = '\u{E06C}';

pub fn icon(cp: char, size: f32) -> RichText {
    RichText::new(cp.to_string())
        .font(FontId::new(size, FontFamily::Name("Phosphor".into())))
}
