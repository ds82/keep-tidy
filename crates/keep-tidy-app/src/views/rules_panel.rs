use std::collections::VecDeque;

use egui::ScrollArea;
use keep_tidy_core::{Rule, WatchedFolder};

use crate::message::{ActionResult, Message};
use crate::palette;

pub fn show(
    ui: &mut egui::Ui,
    folder: Option<&WatchedFolder>,
    activity_log: &VecDeque<ActionResult>,
    msgs: &mut Vec<Message>,
) {
    let Some(folder) = folder else {
        ui.centered_and_justified(|ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() / 2.0 - 30.0);
                ui.label(
                    egui::RichText::new("No folder selected")
                        .color(palette::TEXT_DIM)
                        .size(17.0),
                );
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("Pick a folder from the sidebar to manage its rules.")
                        .color(palette::TEXT_DIM)
                        .size(15.0),
                );
            });
        });
        return;
    };

    let path_str = folder.path.to_string_lossy().into_owned();

    egui::Frame::none()
        .inner_margin(egui::Margin::symmetric(24.0, 20.0))
        .show(ui, |ui| {
            // Folder path header
            ui.label(egui::RichText::new(&path_str).color(palette::TEXT_DIM).size(15.0));
            ui.add_space(12.0);

            // ── Rules section ───────────────────────────────────────
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("RULES")
                        .color(palette::TEXT_DIM)
                        .size(15.0)
                        .strong(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let add = egui::Button::new(
                        egui::RichText::new("+ Add Rule").color(palette::ACCENT).size(15.0),
                    )
                    .fill(egui::Color32::TRANSPARENT)
                    .stroke(egui::Stroke::new(1.0, palette::ACCENT))
                    .rounding(palette::ROUNDING);
                    if ui.add(add).clicked() {
                        msgs.push(Message::AddRule);
                    }
                });
            });

            ui.add_space(8.0);

            let rules_height = ui.available_height() * 0.6;
            ScrollArea::vertical()
                .id_salt("rules_scroll")
                .max_height(rules_height)
                .show(ui, |ui| {
                    if folder.rules.is_empty() {
                        ui.label(
                            egui::RichText::new("No rules yet. Add one below.")
                                .color(palette::TEXT_DIM)
                                .size(15.0),
                        );
                    } else {
                        ui.spacing_mut().item_spacing.y = 6.0;
                        for rule in &folder.rules {
                            rule_card(ui, rule, msgs);
                        }
                    }
                });

            ui.add_space(16.0);

            // ── Activity section ────────────────────────────────────
            ui.label(
                egui::RichText::new("ACTIVITY")
                    .color(palette::TEXT_DIM)
                    .size(15.0)
                    .strong(),
            );
            ui.add_space(6.0);

            let log_frame = egui::Frame::none()
                .fill(palette::MG)
                .stroke(egui::Stroke::new(1.0, palette::BORDER))
                .rounding(palette::ROUNDING)
                .inner_margin(egui::Margin::symmetric(10.0, 8.0));

            log_frame.show(ui, |ui| {
                ScrollArea::vertical()
                    .id_salt("activity_scroll")
                    .max_height(ui.available_height().max(80.0))
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        if activity_log.is_empty() {
                            ui.label(
                                egui::RichText::new("No activity yet.")
                                    .color(palette::TEXT_DIM)
                                    .size(15.0),
                            );
                        } else {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            for entry in activity_log.iter().rev().take(50) {
                                log_entry(ui, entry);
                            }
                        }
                    });
            });
        });
}

fn rule_card(ui: &mut egui::Ui, rule: &Rule, msgs: &mut Vec<Message>) {
    let id = rule.id;

    let card_frame = egui::Frame::none()
        .fill(palette::FG)
        .stroke(egui::Stroke::new(1.0, palette::BORDER))
        .rounding(palette::ROUNDING)
        .inner_margin(egui::Margin::symmetric(14.0, 10.0));

    card_frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            // Enabled checkbox
            let mut enabled = rule.enabled;
            if ui.checkbox(&mut enabled, "").changed() {
                msgs.push(Message::ToggleRule(id, enabled));
            }

            ui.add_space(4.0);

            // Rule name + condition count
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let name_color = if rule.enabled { palette::TEXT } else { palette::TEXT_DIM };
                ui.label(egui::RichText::new(&rule.name).color(name_color).size(15.0).strong());

                let cond_label = match rule.conditions.len() {
                    0 => "no conditions".into(),
                    1 => "1 condition".into(),
                    n => format!("{n} conditions"),
                };
                ui.label(egui::RichText::new(cond_label).color(palette::TEXT_DIM).size(15.0));
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Remove
                if icon_btn(ui, palette::ICON_TRASH, palette::DANGER).clicked() {
                    msgs.push(Message::RemoveRule(id));
                }
                // Edit
                if icon_btn(ui, palette::ICON_PENCIL, palette::TEXT_DIM).clicked() {
                    msgs.push(Message::EditRule(id));
                }
                // Run
                if icon_btn(ui, palette::ICON_PLAY, palette::SUCCESS).clicked() {
                    msgs.push(Message::RunRule(id));
                }
            });
        });
    });
}

fn log_entry(ui: &mut egui::Ui, entry: &ActionResult) {
    let file_name = entry
        .file
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    let (status_icon, status_detail, status_color) = match &entry.outcome {
        Ok(dest) => (
            palette::ICON_ARROW_RIGHT,
            dest.file_name().unwrap_or_default().to_string_lossy().to_string(),
            palette::SUCCESS,
        ),
        Err(e) => (palette::ICON_X_CIRCLE, e.clone(), palette::DANGER),
    };

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("[{}]", entry.rule_name))
                .color(palette::TEXT_DIM)
                .size(15.0)
                .strong(),
        );
        ui.label(egui::RichText::new(&file_name).color(palette::TEXT).size(15.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(&status_detail).color(status_color).size(15.0));
            ui.label(palette::icon(status_icon, 12.0).color(status_color));
        });
    });
}

fn icon_btn(ui: &mut egui::Ui, cp: char, color: egui::Color32) -> egui::Response {
    ui.add(
        egui::Button::new(palette::icon(cp, 16.0).color(color))
            .fill(palette::FG)
            .stroke(egui::Stroke::new(1.0, color.linear_multiply(0.5)))
            .rounding(palette::ROUNDING),
    )
}
