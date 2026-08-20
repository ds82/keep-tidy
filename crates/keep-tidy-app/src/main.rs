mod app;
mod font;
mod icon;
mod message;
mod subscription;
mod theme;
mod views;

use app::AppState;
use iced::window;

const ICON_BYTES: &[u8] = include_bytes!("../assets/icon.png");

fn main() -> iced::Result {
    env_logger::init();

    let icon = window::icon::from_file_data(ICON_BYTES, None).ok();

    iced::application(AppState::title, AppState::update, AppState::view)
        .subscription(AppState::subscription)
        .theme(|_| iced::Theme::Dark)
        .font(font::BYTES_REGULAR)
        .font(font::BYTES_MEDIUM)
        .font(font::BYTES_BOLD)
        .font(font::BYTES_ICONS)
        .default_font(font::REGULAR)
        .antialiasing(true)
        .window(window::Settings {
            size: (1100.0, 720.0).into(),
            icon,
            ..Default::default()
        })
        .run_with(AppState::new)
}
