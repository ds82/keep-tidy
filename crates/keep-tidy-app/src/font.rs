use iced::Font;
use iced::font::{Family, Weight, Stretch, Style};

// "Fira Mono" family (Regular + Bold share the same family name)
pub const REGULAR: Font = Font::with_name("Fira Mono");

// Bold is the same family, different weight
pub const BOLD: Font = Font {
    family: Family::Name("Fira Mono"),
    weight: Weight::Bold,
    stretch: Stretch::Normal,
    style: Style::Normal,
};

pub const MEDIUM: Font = Font {
    family: Family::Name("Fira Mono"),
    weight: Weight::Medium,
    stretch: Stretch::Normal,
    style: Style::Normal,
};

pub const ICONS: Font = Font::with_name("Phosphor");

pub const BYTES_REGULAR: &[u8] = include_bytes!("../assets/fonts/FiraMono-Regular.ttf");
pub const BYTES_MEDIUM:  &[u8] = include_bytes!("../assets/fonts/FiraMono-Medium.ttf");
pub const BYTES_BOLD:    &[u8] = include_bytes!("../assets/fonts/FiraMono-Bold.ttf");
pub const BYTES_ICONS:   &[u8] = include_bytes!("../assets/fonts/Phosphor.ttf");
