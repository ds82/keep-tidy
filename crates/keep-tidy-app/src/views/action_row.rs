use std::path::PathBuf;

use keep_tidy_core::{Action, RenamePattern, SortSubfolderBy};

use crate::palette;

/// Returns true if the row requested its own removal.
pub fn show(ui: &mut egui::Ui, idx: usize, action: &mut Action) -> bool {
    let current_label = action_type_label(action);
    let mut remove = false;

    ui.horizontal(|ui| {
        // ── Type picker ──────────────────────────────────────────────
        egui::ComboBox::new(("action_type", idx), "")
            .selected_text(current_label)
            .width(150.0)
            .show_ui(ui, |ui| {
                for &label in action_types() {
                    if ui.selectable_label(current_label == label, label).clicked() {
                        *action = default_action_for_label(label);
                    }
                }
            });

        // ── Editor ───────────────────────────────────────────────────
        action_editor(ui, idx, action);

        // ── Remove button ────────────────────────────────────────────
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(
                    egui::Button::new(
                        egui::RichText::new("×").color(palette::DANGER).size(17.0),
                    )
                    .fill(egui::Color32::TRANSPARENT)
                    .frame(false),
                )
                .clicked()
            {
                remove = true;
            }
        });
    });

    remove
}

fn action_editor(ui: &mut egui::Ui, idx: usize, action: &mut Action) {
    match action {
        Action::MoveToFolder(p) | Action::CopyToFolder(p) => {
            let mut s = p.to_string_lossy().into_owned();
            if ui
                .add(
                    egui::TextEdit::singleline(&mut s)
                        .hint_text("destination path…")
                        .desired_width(220.0)
                        .font(egui::FontId::proportional(15.0)),
                )
                .changed()
            {
                *p = PathBuf::from(&s);
            }
        }
        Action::Rename(RenamePattern(s)) => {
            ui.add(
                egui::TextEdit::singleline(s)
                    .hint_text("{name}_{date}.{ext}")
                    .desired_width(180.0)
                    .font(egui::FontId::proportional(15.0)),
            );
        }
        Action::MoveToTrash => {
            ui.label(
                egui::RichText::new("moves file to Trash")
                    .color(palette::TEXT_DIM)
                    .size(14.0),
            );
        }
        Action::RunScript(s) => {
            ui.add(
                egui::TextEdit::singleline(s)
                    .hint_text("shell command (%f = file path)")
                    .desired_width(260.0)
                    .font(egui::FontId::proportional(15.0)),
            );
        }
        Action::SortIntoSubfolder(by) => {
            let current = sort_label(by);
            egui::ComboBox::new(("sort_by", idx), "")
                .selected_text(current)
                .width(120.0)
                .show_ui(ui, |ui| {
                    for label in ["Date Pattern", "Name Prefix", "Extension"] {
                        if ui.selectable_label(current == label, label).clicked() {
                            *by = match label {
                                "Name Prefix" => SortSubfolderBy::NamePrefix(1),
                                "Extension" => SortSubfolderBy::Extension,
                                _ => SortSubfolderBy::DatePattern("%Y/%m".into()),
                            };
                        }
                    }
                });

            match by {
                SortSubfolderBy::DatePattern(s) => {
                    ui.add(
                        egui::TextEdit::singleline(s)
                            .hint_text("%Y/%m")
                            .desired_width(90.0)
                            .font(egui::FontId::proportional(15.0)),
                    );
                }
                SortSubfolderBy::NamePrefix(n) => {
                    let mut s = n.to_string();
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut s)
                                .desired_width(50.0)
                                .font(egui::FontId::proportional(15.0)),
                        )
                        .changed()
                    {
                        *n = s.parse().unwrap_or(*n);
                    }
                }
                SortSubfolderBy::Extension => {}
            }
        }
        Action::Notify(s) => {
            ui.add(
                egui::TextEdit::singleline(s)
                    .hint_text("message (%f = filename)")
                    .desired_width(220.0)
                    .font(egui::FontId::proportional(15.0)),
            );
        }
    }
}

fn action_types() -> &'static [&'static str] {
    &[
        "Move to Folder",
        "Copy to Folder",
        "Rename",
        "Move to Trash",
        "Run Script",
        "Sort into Subfolder",
        "Notify",
    ]
}

fn action_type_label(a: &Action) -> &'static str {
    match a {
        Action::MoveToFolder(_) => "Move to Folder",
        Action::CopyToFolder(_) => "Copy to Folder",
        Action::Rename(_) => "Rename",
        Action::MoveToTrash => "Move to Trash",
        Action::RunScript(_) => "Run Script",
        Action::SortIntoSubfolder(_) => "Sort into Subfolder",
        Action::Notify(_) => "Notify",
    }
}

fn sort_label(by: &SortSubfolderBy) -> &'static str {
    match by {
        SortSubfolderBy::DatePattern(_) => "Date Pattern",
        SortSubfolderBy::NamePrefix(_) => "Name Prefix",
        SortSubfolderBy::Extension => "Extension",
    }
}

fn default_action_for_label(label: &str) -> Action {
    match label {
        "Copy to Folder" => Action::CopyToFolder(PathBuf::new()),
        "Rename" => Action::Rename(RenamePattern("{name}.{ext}".into())),
        "Move to Trash" => Action::MoveToTrash,
        "Run Script" => Action::RunScript(String::new()),
        "Sort into Subfolder" => {
            Action::SortIntoSubfolder(SortSubfolderBy::DatePattern("%Y/%m".into()))
        }
        "Notify" => Action::Notify("Processed %f".into()),
        _ => Action::MoveToFolder(PathBuf::new()),
    }
}
