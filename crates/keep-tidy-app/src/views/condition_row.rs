use iced::widget::{button, pick_list, row, text, text_input};
use iced::Element;
use keep_tidy_core::{CompareOp, Condition, DateRef, FileKind, SizeUnit};

use crate::message::Message;
use crate::theme;

pub fn view(idx: usize, condition: &Condition) -> Element<'_, Message> {
    let (inverted, inner) = match condition {
        Condition::Not(c) => (true, c.as_ref()),
        c => (false, c),
    };

    let type_picker = pick_list(
        condition_types(),
        Some(condition_type_label(inner)),
        move |label| {
            let new_cond = default_for_label(label);
            Message::EditorUpdateCondition(
                idx,
                if inverted { Condition::Not(Box::new(new_cond)) } else { new_cond },
            )
        },
    )
    .width(140)
    .padding([6, 10])
    .text_size(14)
    .style(theme::dark_pick);

    let not_btn = button(text("NOT").size(12).color(if inverted { theme::ACCENT } else { theme::TEXT_DIM }))
        .on_press(Message::EditorUpdateCondition(
            idx,
            if inverted {
                inner.clone()
            } else {
                Condition::Not(Box::new(condition.clone()))
            },
        ))
        .padding([3, 8])
        .style(theme::btn_ghost(if inverted { theme::ACCENT } else { theme::TEXT_DIM }));

    let editor = condition_editor(idx, inner, inverted);

    let remove_btn = button(text("×").size(16).color(theme::DANGER))
        .on_press(Message::EditorRemoveCondition(idx))
        .padding([3, 8])
        .style(theme::btn_ghost(theme::DANGER));

    row![type_picker, not_btn, editor, remove_btn]
        .spacing(6)
        .align_y(iced::Alignment::Center)
        .into()
}

fn condition_editor(idx: usize, condition: &Condition, inverted: bool) -> Element<'_, Message> {
    let wrap = move |c: Condition| -> Condition {
        if inverted { Condition::Not(Box::new(c)) } else { c }
    };

    match condition {
        Condition::NameGlob(s) | Condition::NameRegex(s) => {
            let c = condition.clone();
            text_input("pattern…", s)
                .on_input(move |new| {
                    let updated = match &c {
                        Condition::NameGlob(_)  => Condition::NameGlob(new),
                        Condition::NameRegex(_) => Condition::NameRegex(new),
                        _ => unreachable!(),
                    };
                    Message::EditorUpdateCondition(idx, wrap(updated))
                })
                .width(200)
                .padding([6, 10])
                .size(14)
                .style(theme::dark_input)
                .into()
        }
        Condition::Extension(s) => {
            let s = s.clone();
            text_input("pdf", &s)
                .on_input(move |new| {
                    Message::EditorUpdateCondition(idx, wrap(Condition::Extension(new)))
                })
                .width(100)
                .padding([6, 10])
                .size(14)
                .style(theme::dark_input)
                .into()
        }
        Condition::Kind(k) => {
            pick_list(
                vec!["File", "Folder", "Any"],
                Some(kind_label(k)),
                move |label| {
                    let kind = match label {
                        "Folder" => FileKind::Folder,
                        "Any"    => FileKind::Any,
                        _        => FileKind::File,
                    };
                    Message::EditorUpdateCondition(idx, wrap(Condition::Kind(kind)))
                },
            )
            .width(100)
            .padding([6, 10])
            .text_size(14)
            .style(theme::dark_pick)
            .into()
        }
        Condition::Size(op, val, unit) => {
            let op_c   = op.clone();
            let unit_c = unit.clone();
            let val_s  = val.to_string();
            let val_c  = *val;
            let op2    = op.clone();
            let unit2  = unit.clone();

            row![
                pick_list(ops(), Some(op_label(op)), move |label| {
                    Message::EditorUpdateCondition(
                        idx,
                        wrap(Condition::Size(op_from_label(label), val_c, unit_c.clone())),
                    )
                })
                .width(80)
                .padding([6, 10])
                .text_size(14)
                .style(theme::dark_pick),
                text_input("0", &val_s)
                    .on_input(move |s| {
                        let v = s.parse().unwrap_or(0.0);
                        Message::EditorUpdateCondition(
                            idx,
                            wrap(Condition::Size(op_c.clone(), v, unit2.clone())),
                        )
                    })
                    .width(80)
                    .padding([6, 10])
                    .size(14)
                    .style(theme::dark_input),
                pick_list(
                    vec!["Bytes", "KB", "MB", "GB"],
                    Some(unit_label(unit)),
                    move |label| {
                        Message::EditorUpdateCondition(
                            idx,
                            wrap(Condition::Size(op2.clone(), val_c, unit_from_label(label))),
                        )
                    }
                )
                .width(80)
                .padding([6, 10])
                .text_size(14)
                .style(theme::dark_pick),
            ]
            .spacing(4)
            .into()
        }
        Condition::DateModified(op, dr) | Condition::DateCreated(op, dr) => {
            let days   = match dr { DateRef::DaysAgo(d) => *d, DateRef::Timestamp(_) => 0 };
            let days_s = days.to_string();
            let op2    = op.clone();
            let is_mod = matches!(condition, Condition::DateModified(..));

            row![
                pick_list(ops(), Some(op_label(op)), move |label| {
                    Message::EditorUpdateCondition(
                        idx,
                        wrap(if is_mod {
                            Condition::DateModified(op_from_label(label), DateRef::DaysAgo(days))
                        } else {
                            Condition::DateCreated(op_from_label(label), DateRef::DaysAgo(days))
                        }),
                    )
                })
                .width(80)
                .padding([6, 10])
                .text_size(14)
                .style(theme::dark_pick),
                text_input("7", &days_s)
                    .on_input(move |s| {
                        let d = s.parse().unwrap_or(0);
                        Message::EditorUpdateCondition(
                            idx,
                            wrap(if is_mod {
                                Condition::DateModified(op2.clone(), DateRef::DaysAgo(d))
                            } else {
                                Condition::DateCreated(op2.clone(), DateRef::DaysAgo(d))
                            }),
                        )
                    })
                    .width(60)
                    .padding([6, 10])
                    .size(14)
                    .style(theme::dark_input),
                text("days ago").size(14).color(theme::TEXT_DIM),
            ]
            .spacing(4)
            .align_y(iced::Alignment::Center)
            .into()
        }
        Condition::Not(_) => unreachable!("Not is unwrapped before calling condition_editor"),
    }
}

fn condition_types() -> Vec<&'static str> {
    vec![
        "Name (glob)", "Name (regex)", "Extension",
        "Kind", "Size", "Date Modified", "Date Created",
    ]
}

fn condition_type_label(c: &Condition) -> &'static str {
    match c {
        Condition::NameGlob(_)      => "Name (glob)",
        Condition::NameRegex(_)     => "Name (regex)",
        Condition::Extension(_)     => "Extension",
        Condition::Kind(_)          => "Kind",
        Condition::Size(..)         => "Size",
        Condition::DateModified(..) => "Date Modified",
        Condition::DateCreated(..)  => "Date Created",
        Condition::Not(_)           => "Name (glob)",
    }
}

fn default_for_label(label: &str) -> Condition {
    match label {
        "Name (regex)"  => Condition::NameRegex(String::new()),
        "Extension"     => Condition::Extension(String::new()),
        "Kind"          => Condition::Kind(FileKind::File),
        "Size"          => Condition::Size(CompareOp::GreaterThan, 0.0, SizeUnit::MB),
        "Date Modified" => Condition::DateModified(CompareOp::GreaterThan, DateRef::DaysAgo(7)),
        "Date Created"  => Condition::DateCreated(CompareOp::GreaterThan, DateRef::DaysAgo(7)),
        _               => Condition::NameGlob(String::new()),
    }
}

fn kind_label(k: &FileKind) -> &'static str {
    match k { FileKind::File => "File", FileKind::Folder => "Folder", FileKind::Any => "Any" }
}

fn ops() -> Vec<&'static str> { vec!["<", ">", "="] }

fn op_label(op: &CompareOp) -> &'static str {
    match op { CompareOp::LessThan => "<", CompareOp::GreaterThan => ">", CompareOp::Equals => "=" }
}

fn op_from_label(label: &str) -> CompareOp {
    match label { "<" => CompareOp::LessThan, "=" => CompareOp::Equals, _ => CompareOp::GreaterThan }
}

fn unit_label(u: &SizeUnit) -> &'static str {
    match u { SizeUnit::Bytes => "Bytes", SizeUnit::KB => "KB", SizeUnit::MB => "MB", SizeUnit::GB => "GB" }
}

fn unit_from_label(label: &str) -> SizeUnit {
    match label { "Bytes" => SizeUnit::Bytes, "KB" => SizeUnit::KB, "GB" => SizeUnit::GB, _ => SizeUnit::MB }
}
