use egui::ScrollArea;
use keep_tidy_core::WatchedFolder;

use crate::message::Message;
use crate::palette;

pub fn show(
    ui: &mut egui::Ui,
    folders: &[WatchedFolder],
    selected: Option<usize>,
    msgs: &mut Vec<Message>,
) {
    ui.with_layout(
        egui::Layout::top_down_justified(egui::Align::LEFT),
        |ui| {
            let available = ui.available_height();
            ScrollArea::vertical()
                .max_height(available - 42.0)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (i, folder) in folders.iter().enumerate() {
                        folder_row(ui, i, folder, selected == Some(i), msgs);
                    }
                });

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(4.0);

            let add_btn = egui::Button::new(
                egui::RichText::new(format!("{}  Add Folder", palette::ICON_PLUS))
                    .color(palette::ACCENT)
                    .size(15.0),
            )
            .fill(egui::Color32::TRANSPARENT)
            .stroke(egui::Stroke::new(1.0, palette::ACCENT))
            .rounding(palette::ROUNDING)
            .min_size(egui::vec2(ui.available_width(), 28.0));

            if ui.add(add_btn).clicked() {
                msgs.push(Message::OpenFolderPicker);
            }
        },
    );
}

fn folder_row(
    ui: &mut egui::Ui,
    idx: usize,
    folder: &WatchedFolder,
    is_selected: bool,
    msgs: &mut Vec<Message>,
) {
    let name: String = folder
        .path
        .file_name()
        .unwrap_or(folder.path.as_os_str())
        .to_string_lossy()
        .into_owned();

    ui.push_id(idx, |ui| {
        let row_bg = if is_selected {
            palette::ACCENT
        } else {
            egui::Color32::TRANSPARENT
        };

        egui::Frame::none()
            .fill(row_bg)
            .rounding(palette::ROUNDING)
            .inner_margin(egui::Margin::symmetric(8.0, 5.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    // Name (clickable area to select)
                    let text_color = if is_selected {
                        palette::BG
                    } else if !folder.enabled {
                        palette::TEXT_DIM
                    } else {
                        palette::TEXT
                    };
                    let label = egui::Label::new(
                        egui::RichText::new(&name).color(text_color).size(15.0),
                    )
                    .sense(egui::Sense::click())
                    .truncate();

                    if ui
                        .add_sized(
                            [ui.available_width() - 58.0, 20.0],
                            label,
                        )
                        .clicked()
                    {
                        msgs.push(Message::SelectFolder(idx));
                    }

                    // Enabled toggle
                    let mut enabled = folder.enabled;
                    let check_color = if is_selected { palette::BG } else { palette::ACCENT };
                    ui.visuals_mut().selection.bg_fill = check_color;
                    if ui.checkbox(&mut enabled, "").changed() {
                        msgs.push(Message::ToggleFolder(idx, enabled));
                    }

                    // Remove button
                    let x_color = if is_selected { palette::BG } else { palette::TEXT_DIM };
                    if ui
                        .add(
                            egui::Button::new(palette::icon(palette::ICON_X, 13.0).color(x_color))
                                .fill(egui::Color32::TRANSPARENT)
                                .frame(false),
                        )
                        .clicked()
                    {
                        msgs.push(Message::RemoveFolder(idx));
                    }
                });
            });
    });
}
