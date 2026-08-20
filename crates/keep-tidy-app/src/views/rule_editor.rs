use keep_tidy_core::{Action, Condition, ConditionLogic};

use crate::app::RuleEditorState;
use crate::message::Message;
use crate::palette;
use crate::views::{action_row, condition_row};

pub fn show(ctx: &egui::Context, editor: &mut RuleEditorState, msgs: &mut Vec<Message>) {
    let title = if editor.rule_id.is_none() { "New Rule" } else { "Edit Rule" };

    // Dim background overlay
    let screen = ctx.screen_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("modal_backdrop"),
    ));
    painter.rect_filled(screen, 0.0, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 160));

    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .fixed_size(egui::vec2(560.0, 0.0))
        .frame(
            egui::Frame::window(&ctx.style())
                .fill(palette::FG)
                .stroke(egui::Stroke::new(1.0, palette::BORDER))
                .rounding(10.0)
                .shadow(egui::Shadow {
                    offset: egui::vec2(0.0, 8.0),
                    blur: 32.0,
                    spread: 0.0,
                    color: egui::Color32::from_rgba_unmultiplied(0, 0, 0, 140),
                }),
        )
        .show(ctx, |ui| {
            ui.set_width(560.0);
            ui.spacing_mut().item_spacing.y = 8.0;

            // ── Name ─────────────────────────────────────────────────
            section_label(ui, "NAME");
            ui.add(
                egui::TextEdit::singleline(&mut editor.draft.name)
                    .hint_text("Rule name…")
                    .desired_width(f32::INFINITY)
                    .font(egui::FontId::proportional(15.0)),
            );

            separator(ui);

            // ── When (conditions) ────────────────────────────────────
            ui.horizontal(|ui| {
                section_label(ui, "WHEN");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Logic picker
                    let logic_label = match editor.draft.condition_logic {
                        ConditionLogic::All => "All conditions",
                        ConditionLogic::Any => "Any condition",
                    };
                    let mut pending_logic: Option<ConditionLogic> = None;
                    egui::ComboBox::new("logic_picker", "Match")
                        .selected_text(logic_label)
                        .width(140.0)
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(logic_label == "All conditions", "All conditions").clicked() {
                                pending_logic = Some(ConditionLogic::All);
                            }
                            if ui.selectable_label(logic_label == "Any condition", "Any condition").clicked() {
                                pending_logic = Some(ConditionLogic::Any);
                            }
                        });
                    if let Some(l) = pending_logic {
                        editor.draft.condition_logic = l;
                    }
                });
            });

            let mut remove_cond: Option<usize> = None;
            for (i, cond) in editor.draft.conditions.iter_mut().enumerate() {
                if condition_row::show(ui, i, cond) {
                    remove_cond = Some(i);
                }
            }
            if let Some(i) = remove_cond {
                editor.draft.conditions.remove(i);
            }

            if ghost_btn(ui, "+ Add Condition") {
                editor.draft.conditions.push(Condition::NameGlob(String::new()));
            }

            separator(ui);

            // ── Then (actions) ───────────────────────────────────────
            section_label(ui, "THEN");

            let mut remove_action: Option<usize> = None;
            for (i, action) in editor.draft.actions.iter_mut().enumerate() {
                if action_row::show(ui, i, action) {
                    remove_action = Some(i);
                }
            }
            if let Some(i) = remove_action {
                editor.draft.actions.remove(i);
            }

            if ghost_btn(ui, "+ Add Action") {
                editor.draft.actions.push(Action::MoveToTrash);
            }

            separator(ui);

            // ── Footer ───────────────────────────────────────────────
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Save button
                    let save_btn = egui::Button::new(
                        egui::RichText::new("Save Rule").color(palette::BG).size(15.0).strong(),
                    )
                    .fill(palette::ACCENT)
                    .stroke(egui::Stroke::NONE)
                    .rounding(palette::ROUNDING)
                    .min_size(egui::vec2(90.0, 32.0));
                    if ui.add(save_btn).clicked() {
                        msgs.push(Message::EditorSave);
                    }

                    ui.add_space(4.0);

                    // Cancel button
                    let cancel_btn = egui::Button::new(
                        egui::RichText::new("Cancel").color(palette::TEXT).size(15.0),
                    )
                    .fill(palette::MG)
                    .stroke(egui::Stroke::new(1.0, palette::BORDER))
                    .rounding(palette::ROUNDING)
                    .min_size(egui::vec2(70.0, 32.0));
                    if ui.add(cancel_btn).clicked() {
                        msgs.push(Message::EditorCancel);
                    }
                });
            });
        });
}

fn section_label(ui: &mut egui::Ui, label: &str) {
    ui.label(
        egui::RichText::new(label)
            .color(palette::TEXT_DIM)
            .size(12.0)
            .strong(),
    );
}

fn separator(ui: &mut egui::Ui) {
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);
}

fn ghost_btn(ui: &mut egui::Ui, label: &str) -> bool {
    ui.add(
        egui::Button::new(egui::RichText::new(label).color(palette::ACCENT).size(15.0))
            .fill(egui::Color32::TRANSPARENT)
            .stroke(egui::Stroke::new(1.0, palette::ACCENT))
            .rounding(palette::ROUNDING),
    )
    .clicked()
}
