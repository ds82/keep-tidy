mod app;
mod message;
mod subscription;
mod views;

use app::AppState;

fn main() -> iced::Result {
    env_logger::init();
    iced::application(AppState::title, AppState::update, AppState::view)
        .subscription(AppState::subscription)
        .window_size((1000.0, 680.0))
        .run_with(AppState::new)
}
