mod app;
mod font;
mod icon;
mod message;
mod subscription;
mod theme;
mod views;

use app::AppState;

fn main() -> iced::Result {
    env_logger::init();
    iced::application(AppState::title, AppState::update, AppState::view)
        .subscription(AppState::subscription)
        .theme(|_| iced::Theme::Dark)
        .font(font::BYTES_REGULAR)
        .font(font::BYTES_MEDIUM)
        .font(font::BYTES_BOLD)
        .font(font::BYTES_ICONS)
        .default_font(font::REGULAR)
        .antialiasing(true)
        .window_size((1100.0, 720.0))
        .run_with(AppState::new)
}
