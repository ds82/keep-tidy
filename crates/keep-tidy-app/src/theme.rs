//! Centralized widget styling — inspired by xmodits (github.com/B0ney/xmodits).
//!
//! Palette constants and all widget style functions live here so every visual
//! decision is in one file. Views import `crate::theme` and reference named
//! functions rather than writing inline closures.

use iced::widget::{button, checkbox, container, pick_list, text_input};
use iced::{Background, Border, Color, Shadow, Vector};

// ── Design constants ──────────────────────────────────────────────────────────

/// Border radius shared across every widget.
pub const BR: f32 = 5.0;
const BW: f32 = 1.5;

fn bordered(color: Color) -> Border {
    Border {
        color,
        width: BW,
        radius: BR.into(),
    }
}

// ── Palette (three-layer dark, inspired by xmodits "Dark" theme) ──────────────

pub const BG: Color = Color {
    r: 0.0824,
    g: 0.0824,
    b: 0.0824,
    a: 1.0,
}; // #151515
pub const MG: Color = Color {
    r: 0.1529,
    g: 0.1529,
    b: 0.1529,
    a: 1.0,
}; // #272727
pub const FG: Color = Color {
    r: 0.2078,
    g: 0.2078,
    b: 0.2078,
    a: 1.0,
}; // #353535
pub const BORDER: Color = Color {
    r: 0.3333,
    g: 0.3333,
    b: 0.3333,
    a: 1.0,
}; // #555555
pub const ACCENT: Color = Color {
    r: 0.7294,
    g: 0.5176,
    b: 0.9882,
    a: 1.0,
}; // #BA84FC
pub const TEXT: Color = Color {
    r: 0.8784,
    g: 0.8784,
    b: 0.8784,
    a: 1.0,
}; // #E0E0E0
pub const TEXT_DIM: Color = Color {
    r: 0.5569,
    g: 0.5569,
    b: 0.5765,
    a: 1.0,
}; // #8E8E93
pub const DANGER: Color = Color {
    r: 1.0,
    g: 0.3333,
    b: 0.3333,
    a: 1.0,
}; // #FF5555
pub const SUCCESS: Color = Color {
    r: 0.2863,
    g: 0.9216,
    b: 0.4784,
    a: 1.0,
}; // #49EB7A
pub const WHITE: Color = Color {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 1.0,
}; // #FFFFFF
   // ── Button ─────────────────────────────────────────────────────────────────────

/// FG background with accent border/text — top-level "add" actions.
pub fn btn_primary(_: &iced::Theme, status: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered | button::Status::Pressed => Color { a: 0.4, ..ACCENT },
            _ => FG,
        })),
        border: bordered(Color { a: 0.5, ..ACCENT }),
        text_color: match status {
            button::Status::Hovered | button::Status::Pressed => TEXT,
            _ => ACCENT,
        },
        ..Default::default()
    }
}

/// FG background with colored border, colored text — inline actions (▶ Edit ×).
pub fn btn_ghost(color: Color) -> impl Fn(&iced::Theme, button::Status) -> button::Style + 'static {
    move |_, status| button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered => Color { a: 0.40, ..color },
            button::Status::Pressed => Color { a: 0.55, ..color },
            _ => FG,
        })),
        border: bordered(Color { a: 0.5, ..color }),
        text_color: match status {
            button::Status::Hovered | button::Status::Pressed => TEXT,
            _ => color,
        },
        ..Default::default()
    }
}

/// MG background with border — matches the checkbox appearance.
pub fn btn_icon(color: Color) -> impl Fn(&iced::Theme, button::Status) -> button::Style + 'static {
    move |_, status| button::Style {
        background: Some(Background::Color(MG)),
        border: Border {
            color: match status {
                button::Status::Hovered | button::Status::Pressed => ACCENT,
                _ => BORDER,
            },
            width: match status {
                button::Status::Hovered | button::Status::Pressed => 2.0,
                _ => BW,
            },
            radius: BR.into(),
        },
        text_color: match status {
            button::Status::Hovered | button::Status::Pressed => ACCENT,
            _ => color,
        },
        ..Default::default()
    }
}

/// Accent-filled background, dark text — confirms an editor save.
pub fn btn_save(_: &iced::Theme, status: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered => Color {
                r: 0.79,
                g: 0.58,
                b: 1.0,
                a: 1.0,
            },
            button::Status::Pressed => Color {
                r: 0.65,
                g: 0.44,
                b: 0.90,
                a: 1.0,
            },
            _ => ACCENT,
        })),
        border: Border {
            radius: BR.into(),
            ..Default::default()
        },
        text_color: Color {
            r: 0.08,
            g: 0.08,
            b: 0.08,
            a: 1.0,
        },
        ..Default::default()
    }
}

/// MG background with border — dismisses without saving.
pub fn btn_cancel(_: &iced::Theme, status: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered => Color { a: 0.15, ..TEXT },
            button::Status::Pressed => Color { a: 0.25, ..TEXT },
            _ => MG,
        })),
        border: bordered(BORDER),
        text_color: TEXT,
        ..Default::default()
    }
}

/// Sidebar row — ACCENT fill when selected, subtle hover otherwise.
pub fn btn_sidebar(
    selected: bool,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style + 'static {
    move |_, status| button::Style {
        background: Some(Background::Color(if selected {
            ACCENT
        } else {
            match status {
                button::Status::Hovered => Color { a: 0.15, ..TEXT },
                button::Status::Pressed => Color { a: 0.22, ..TEXT },
                _ => Color::TRANSPARENT,
            }
        })),
        border: Border {
            radius: BR.into(),
            ..Default::default()
        },
        text_color: if selected {
            Color {
                r: 0.08,
                g: 0.08,
                b: 0.08,
                a: 1.0,
            }
        } else {
            TEXT
        },
        ..Default::default()
    }
}

// ── Container ──────────────────────────────────────────────────────────────────

/// Darkest layer — main content pane.
pub fn ct_panel(_: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG)),
        text_color: Some(TEXT),
        ..Default::default()
    }
}

/// Mid layer — sidebar background.
pub fn ct_sidebar(_: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(MG)),
        text_color: Some(TEXT),
        ..Default::default()
    }
}

/// Raised surface with border — rule cards, editor sections.
pub fn ct_frame(_: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(FG)),
        border: bordered(BORDER),
        text_color: Some(TEXT),
        ..Default::default()
    }
}

/// Activity log area.
pub fn ct_log(_: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(MG)),
        border: bordered(BORDER),
        text_color: Some(TEXT),
        ..Default::default()
    }
}

/// Semi-transparent black overlay behind modals.
pub fn ct_backdrop(_: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.65,
        })),
        ..Default::default()
    }
}

/// Floating modal card with drop shadow.
pub fn ct_card(_: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(FG)),
        border: Border {
            radius: 8.0.into(),
            color: BORDER,
            width: BW,
        },
        shadow: Shadow {
            color: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.55,
            },
            offset: Vector::new(0.0, 8.0),
            blur_radius: 32.0,
        },
        text_color: Some(TEXT),
        ..Default::default()
    }
}

/// 1 px horizontal separator — use as a 1-pixel-tall container fill.
pub fn ct_separator(_: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BORDER)),
        ..Default::default()
    }
}

// ── Text input ─────────────────────────────────────────────────────────────────

pub fn dark_input(_: &iced::Theme, status: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: Background::Color(MG),
        border: bordered(match status {
            text_input::Status::Focused => ACCENT,
            text_input::Status::Hovered => Color { a: 0.7, ..BORDER },
            _ => BORDER,
        }),
        icon: TEXT_DIM,
        placeholder: TEXT_DIM,
        value: TEXT,
        selection: Color { a: 0.3, ..ACCENT },
    }
}

// ── Pick list ──────────────────────────────────────────────────────────────────

pub fn dark_pick(_: &iced::Theme, status: pick_list::Status) -> pick_list::Style {
    pick_list::Style {
        text_color: TEXT,
        placeholder_color: TEXT_DIM,
        handle_color: TEXT_DIM,
        background: Background::Color(MG),
        border: bordered(match status {
            pick_list::Status::Opened | pick_list::Status::Hovered => ACCENT,
            _ => BORDER,
        }),
    }
}

// ── Checkbox ───────────────────────────────────────────────────────────────────

pub fn dark_check(_: &iced::Theme, status: checkbox::Status) -> checkbox::Style {
    checkbox::Style {
        background: Background::Color(MG),
        icon_color: ACCENT,
        border: Border {
            color: match status {
                checkbox::Status::Hovered { .. } => ACCENT,
                _ => BORDER,
            },
            width: match status {
                checkbox::Status::Hovered { .. } => 2.0,
                _ => BW,
            },
            radius: BR.into(),
        },
        text_color: Some(TEXT),
    }
}
