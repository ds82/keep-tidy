use std::path::PathBuf;
use iced::widget::{button, pick_list, row, text, text_input};
use iced::Element;
use keep_tidy_core::{Action, RenamePattern, SortSubfolderBy};

use crate::message::Message;
use crate::theme;

pub fn view(idx: usize, action: &Action) -> Element<'_, Message> {
    let type_picker = pick_list(
        action_types(),
        Some(action_type_label(action)),
        move |label| Message::EditorUpdateAction(idx, default_action_for_label(label)),
    )
    .width(160)
    .padding([6, 10])
    .text_size(14)
    .style(theme::dark_pick);

    let editor = action_editor(idx, action);

    let remove_btn = button(text("×").size(16).color(theme::DANGER))
        .on_press(Message::EditorRemoveAction(idx))
        .padding([3, 8])
        .style(theme::btn_ghost(theme::DANGER));

    row![type_picker, editor, remove_btn]
        .spacing(6)
        .align_y(iced::Alignment::Center)
        .into()
}

fn action_editor(idx: usize, action: &Action) -> Element<'_, Message> {
    match action {
        Action::MoveToFolder(p) | Action::CopyToFolder(p) => {
            let s = p.to_string_lossy().to_string();
            let a = action.clone();
            text_input("destination path…", &s)
                .on_input(move |new| {
                    let updated = match &a {
                        Action::MoveToFolder(_) => Action::MoveToFolder(PathBuf::from(&new)),
                        Action::CopyToFolder(_) => Action::CopyToFolder(PathBuf::from(&new)),
                        _ => unreachable!(),
                    };
                    Message::EditorUpdateAction(idx, updated)
                })
                .width(240)
                .padding([6, 10])
                .size(14)
                .style(theme::dark_input)
                .into()
        }
        Action::Rename(RenamePattern(s)) => {
            let s = s.clone();
            text_input("{name}_{date}.{ext}", &s)
                .on_input(move |new| {
                    Message::EditorUpdateAction(idx, Action::Rename(RenamePattern(new)))
                })
                .width(200)
                .padding([6, 10])
                .size(14)
                .style(theme::dark_input)
                .into()
        }
        Action::MoveToTrash => {
            text("moves file to Trash").size(13).color(theme::TEXT_DIM).into()
        }
        Action::RunScript(s) => {
            let s = s.clone();
            text_input("shell command (%f = file path)", &s)
                .on_input(move |new| Message::EditorUpdateAction(idx, Action::RunScript(new)))
                .width(280)
                .padding([6, 10])
                .size(14)
                .style(theme::dark_input)
                .into()
        }
        Action::SortIntoSubfolder(by) => {
            let (label, val) = match by {
                SortSubfolderBy::DatePattern(s) => ("Date Pattern", s.clone()),
                SortSubfolderBy::NamePrefix(n)  => ("Name Prefix",  n.to_string()),
                SortSubfolderBy::Extension      => ("Extension",     String::new()),
            };
            let by_c = by.clone();
            row![
                pick_list(
                    vec!["Date Pattern", "Name Prefix", "Extension"],
                    Some(label),
                    move |l| {
                        let new_by = match l {
                            "Name Prefix" => SortSubfolderBy::NamePrefix(1),
                            "Extension"   => SortSubfolderBy::Extension,
                            _             => SortSubfolderBy::DatePattern("%Y/%m".into()),
                        };
                        Message::EditorUpdateAction(idx, Action::SortIntoSubfolder(new_by))
                    }
                )
                .width(130)
                .padding([6, 10])
                .text_size(14)
                .style(theme::dark_pick),
                text_input("value", &val)
                    .on_input(move |new| {
                        let new_by = match &by_c {
                            SortSubfolderBy::DatePattern(_) => SortSubfolderBy::DatePattern(new),
                            SortSubfolderBy::NamePrefix(_)  => {
                                SortSubfolderBy::NamePrefix(new.parse().unwrap_or(1))
                            }
                            SortSubfolderBy::Extension => SortSubfolderBy::Extension,
                        };
                        Message::EditorUpdateAction(idx, Action::SortIntoSubfolder(new_by))
                    })
                    .width(120)
                    .padding([6, 10])
                    .size(14)
                    .style(theme::dark_input),
            ]
            .spacing(4)
            .into()
        }
        Action::Notify(s) => {
            let s = s.clone();
            text_input("message (%f = filename)", &s)
                .on_input(move |new| Message::EditorUpdateAction(idx, Action::Notify(new)))
                .width(240)
                .padding([6, 10])
                .size(14)
                .style(theme::dark_input)
                .into()
        }
    }
}

fn action_types() -> Vec<&'static str> {
    vec![
        "Move to Folder", "Copy to Folder", "Rename",
        "Move to Trash", "Run Script", "Sort into Subfolder", "Notify",
    ]
}

fn action_type_label(a: &Action) -> &'static str {
    match a {
        Action::MoveToFolder(_)      => "Move to Folder",
        Action::CopyToFolder(_)      => "Copy to Folder",
        Action::Rename(_)            => "Rename",
        Action::MoveToTrash          => "Move to Trash",
        Action::RunScript(_)         => "Run Script",
        Action::SortIntoSubfolder(_) => "Sort into Subfolder",
        Action::Notify(_)            => "Notify",
    }
}

fn default_action_for_label(label: &str) -> Action {
    match label {
        "Copy to Folder"      => Action::CopyToFolder(PathBuf::new()),
        "Rename"              => Action::Rename(RenamePattern("{name}.{ext}".into())),
        "Move to Trash"       => Action::MoveToTrash,
        "Run Script"          => Action::RunScript(String::new()),
        "Sort into Subfolder" => {
            Action::SortIntoSubfolder(SortSubfolderBy::DatePattern("%Y/%m".into()))
        }
        "Notify"              => Action::Notify("Processed %f".into()),
        _                     => Action::MoveToFolder(PathBuf::new()),
    }
}
