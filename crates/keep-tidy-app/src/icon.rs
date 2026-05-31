use iced::widget::{text, Text};

use crate::font;

fn icon(codepoint: char) -> Text<'static> {
    text(codepoint).font(font::ICONS)
}

pub fn folder()      -> Text<'static> { icon('\u{E24A}') }
pub fn folder_open() -> Text<'static> { icon('\u{E256}') }
pub fn play()        -> Text<'static> { icon('\u{E3D0}') }
pub fn pencil()      -> Text<'static> { icon('\u{E3B4}') }
pub fn trash()       -> Text<'static> { icon('\u{E4A6}') }
pub fn plus()        -> Text<'static> { icon('\u{E3D4}') }
pub fn x()           -> Text<'static> { icon('\u{E4F6}') }
pub fn floppy_disk() -> Text<'static> { icon('\u{E248}') }
pub fn x_circle()    -> Text<'static> { icon('\u{E4F8}') }
pub fn arrow_right() -> Text<'static> { icon('\u{E06C}') }
