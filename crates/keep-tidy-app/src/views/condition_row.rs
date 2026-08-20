use keep_tidy_core::{CompareOp, Condition, DateRef, FileKind, SizeUnit};

use crate::palette;

/// Returns true if the row requested its own removal.
pub fn show(ui: &mut egui::Ui, idx: usize, condition: &mut Condition) -> bool {
    let is_inverted = matches!(condition, Condition::Not(_));
    let inner_label = condition_type_label(unwrap_not(condition));

    // Deferred mutations — avoids &mut captures inside nested closures.
    let mut new_type: Option<&'static str> = None;
    let mut toggle_not = false;
    let mut remove = false;

    ui.horizontal(|ui| {
        // ── Type picker ──────────────────────────────────────────────
        egui::ComboBox::new(("cond_type", idx), "")
            .selected_text(inner_label)
            .width(130.0)
            .show_ui(ui, |ui| {
                // Only captures new_type, NOT condition.
                for &label in condition_types() {
                    if ui.selectable_label(inner_label == label, label).clicked() {
                        new_type = Some(label);
                    }
                }
            });

        // ── NOT toggle ───────────────────────────────────────────────
        let not_color = if is_inverted { palette::ACCENT } else { palette::TEXT_DIM };
        let not_btn = egui::Button::new(egui::RichText::new("NOT").color(not_color).size(12.0))
            .fill(egui::Color32::TRANSPARENT)
            .stroke(egui::Stroke::new(1.0, not_color))
            .rounding(palette::ROUNDING);
        if ui.add(not_btn).clicked() {
            toggle_not = true;
        }

        // ── Inline editor (direct &mut mutation, no nested closure) ──
        {
            let inner = unwrap_not_mut(condition);
            condition_editor(ui, idx, inner);
        }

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

    // Apply deferred type change.
    if let Some(label) = new_type {
        let new_inner = default_for_label(label);
        *condition = if is_inverted {
            Condition::Not(Box::new(new_inner))
        } else {
            new_inner
        };
    }

    // Apply NOT toggle.
    if toggle_not {
        let taken = std::mem::replace(condition, Condition::NameGlob(String::new()));
        *condition = if is_inverted {
            match taken {
                Condition::Not(c) => *c,
                c => c,
            }
        } else {
            Condition::Not(Box::new(taken))
        };
    }

    remove
}

fn condition_editor(ui: &mut egui::Ui, idx: usize, condition: &mut Condition) {
    match condition {
        Condition::NameGlob(s) | Condition::NameRegex(s) => {
            ui.add(
                egui::TextEdit::singleline(s)
                    .hint_text("pattern…")
                    .desired_width(180.0)
                    .font(egui::FontId::proportional(15.0)),
            );
        }
        Condition::Extension(s) => {
            ui.add(
                egui::TextEdit::singleline(s)
                    .hint_text("pdf")
                    .desired_width(80.0)
                    .font(egui::FontId::proportional(15.0)),
            );
        }
        Condition::Kind(k) => {
            let current = kind_label(k);
            let mut pending: Option<FileKind> = None;
            egui::ComboBox::new(("cond_kind", idx), "")
                .selected_text(current)
                .width(90.0)
                .show_ui(ui, |ui| {
                    for (label, variant) in [
                        ("File", FileKind::File),
                        ("Folder", FileKind::Folder),
                        ("Any", FileKind::Any),
                    ] {
                        if ui.selectable_label(current == label, label).clicked() {
                            pending = Some(variant);
                        }
                    }
                });
            if let Some(v) = pending { *k = v; }
        }
        Condition::Size(op, val, unit) => {
            let cur_op = op_label(op);
            let cur_unit = unit_label(unit);
            let mut pending_op: Option<CompareOp> = None;
            let mut pending_unit: Option<SizeUnit> = None;

            egui::ComboBox::new(("cond_size_op", idx), "")
                .selected_text(cur_op)
                .width(55.0)
                .show_ui(ui, |ui| {
                    for (label, variant) in [
                        ("<", CompareOp::LessThan),
                        (">", CompareOp::GreaterThan),
                        ("=", CompareOp::Equals),
                    ] {
                        if ui.selectable_label(cur_op == label, label).clicked() {
                            pending_op = Some(variant);
                        }
                    }
                });

            let mut val_s = val.to_string();
            if ui
                .add(
                    egui::TextEdit::singleline(&mut val_s)
                        .desired_width(60.0)
                        .font(egui::FontId::proportional(15.0)),
                )
                .changed()
            {
                if let Ok(v) = val_s.parse() { *val = v; }
            }

            egui::ComboBox::new(("cond_size_unit", idx), "")
                .selected_text(cur_unit)
                .width(65.0)
                .show_ui(ui, |ui| {
                    for (label, variant) in [
                        ("Bytes", SizeUnit::Bytes),
                        ("KB", SizeUnit::KB),
                        ("MB", SizeUnit::MB),
                        ("GB", SizeUnit::GB),
                    ] {
                        if ui.selectable_label(cur_unit == label, label).clicked() {
                            pending_unit = Some(variant);
                        }
                    }
                });

            if let Some(o) = pending_op { *op = o; }
            if let Some(u) = pending_unit { *unit = u; }
        }
        Condition::DateModified(op, dr) | Condition::DateCreated(op, dr) => {
            let cur_op = op_label(op);
            let mut pending_op: Option<CompareOp> = None;

            egui::ComboBox::new(("cond_date_op", idx), "")
                .selected_text(cur_op)
                .width(55.0)
                .show_ui(ui, |ui| {
                    for (label, variant) in [
                        ("<", CompareOp::LessThan),
                        (">", CompareOp::GreaterThan),
                        ("=", CompareOp::Equals),
                    ] {
                        if ui.selectable_label(cur_op == label, label).clicked() {
                            pending_op = Some(variant);
                        }
                    }
                });
            if let Some(o) = pending_op { *op = o; }

            let days = match *dr { DateRef::DaysAgo(d) => d, DateRef::Timestamp(_) => 0 };
            let mut days_s = days.to_string();
            if ui
                .add(
                    egui::TextEdit::singleline(&mut days_s)
                        .desired_width(50.0)
                        .font(egui::FontId::proportional(15.0)),
                )
                .changed()
            {
                if let Ok(d) = days_s.parse() { *dr = DateRef::DaysAgo(d); }
            }

            ui.label(egui::RichText::new("days ago").color(palette::TEXT_DIM).size(14.0));
        }
        Condition::Not(_) => {} // unwrapped before this call
    }
}

fn unwrap_not(c: &Condition) -> &Condition {
    match c { Condition::Not(inner) => inner.as_ref(), c => c }
}

fn unwrap_not_mut(c: &mut Condition) -> &mut Condition {
    match c { Condition::Not(inner) => inner.as_mut(), c => c }
}

fn condition_types() -> &'static [&'static str] {
    &[
        "Name (glob)", "Name (regex)", "Extension",
        "Kind", "Size", "Date Modified", "Date Created",
    ]
}

fn condition_type_label(c: &Condition) -> &'static str {
    match c {
        Condition::NameGlob(_) => "Name (glob)",
        Condition::NameRegex(_) => "Name (regex)",
        Condition::Extension(_) => "Extension",
        Condition::Kind(_) => "Kind",
        Condition::Size(..) => "Size",
        Condition::DateModified(..) => "Date Modified",
        Condition::DateCreated(..) => "Date Created",
        Condition::Not(_) => "Name (glob)",
    }
}

fn default_for_label(label: &str) -> Condition {
    match label {
        "Name (regex)" => Condition::NameRegex(String::new()),
        "Extension" => Condition::Extension(String::new()),
        "Kind" => Condition::Kind(FileKind::File),
        "Size" => Condition::Size(CompareOp::GreaterThan, 0.0, SizeUnit::MB),
        "Date Modified" => Condition::DateModified(CompareOp::GreaterThan, DateRef::DaysAgo(7)),
        "Date Created" => Condition::DateCreated(CompareOp::GreaterThan, DateRef::DaysAgo(7)),
        _ => Condition::NameGlob(String::new()),
    }
}

fn kind_label(k: &FileKind) -> &'static str {
    match k { FileKind::File => "File", FileKind::Folder => "Folder", FileKind::Any => "Any" }
}

fn op_label(op: &CompareOp) -> &'static str {
    match op { CompareOp::LessThan => "<", CompareOp::GreaterThan => ">", CompareOp::Equals => "=" }
}

fn unit_label(u: &SizeUnit) -> &'static str {
    match u { SizeUnit::Bytes => "Bytes", SizeUnit::KB => "KB", SizeUnit::MB => "MB", SizeUnit::GB => "GB" }
}
