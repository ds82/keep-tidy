mod app;
mod message;
mod palette;
mod views;

use app::AppState;

const ICON_BYTES: &[u8] = include_bytes!("../assets/icon.png");

fn main() -> Result<(), eframe::Error> {
    env_logger::init();

    let icon = load_icon();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 720.0])
            .with_title("keep-tidy")
            .with_icon(std::sync::Arc::new(icon)),
        ..Default::default()
    };

    eframe::run_native(
        "keep-tidy",
        options,
        Box::new(|cc| Ok(Box::new(AppState::new(cc)))),
    )
}

fn load_icon() -> egui::IconData {
    use image::GenericImageView;
    let img = image::load_from_memory(ICON_BYTES).expect("icon PNG");
    let (w, h) = img.dimensions();
    egui::IconData {
        rgba: img.into_rgba8().into_raw(),
        width: w,
        height: h,
    }
}
