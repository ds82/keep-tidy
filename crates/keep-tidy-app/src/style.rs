use iced::widget::{pick_list, text_input};
use iced::{Background, Border, Color};

use crate::palette;

pub const BR: f32 = 5.0;
pub const BW: f32 = 1.5;

pub fn dark_input(_: &iced::Theme, status: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: Background::Color(palette::MG),
        border: Border {
            color: match status {
                text_input::Status::Focused => palette::ACCENT,
                text_input::Status::Hovered => Color { a: 0.7, ..palette::BORDER },
                _ => palette::BORDER,
            },
            width: BW,
            radius: BR.into(),
        },
        icon: palette::TEXT_DIM,
        placeholder: palette::TEXT_DIM,
        value: palette::TEXT,
        selection: Color { a: 0.3, ..palette::ACCENT },
    }
}

pub fn dark_pick(_: &iced::Theme, status: pick_list::Status) -> pick_list::Style {
    pick_list::Style {
        text_color: palette::TEXT,
        placeholder_color: palette::TEXT_DIM,
        handle_color: palette::TEXT_DIM,
        background: Background::Color(palette::MG),
        border: Border {
            color: match status {
                pick_list::Status::Opened | pick_list::Status::Hovered => palette::ACCENT,
                _ => palette::BORDER,
            },
            width: BW,
            radius: BR.into(),
        },
    }
}
