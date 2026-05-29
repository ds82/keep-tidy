use std::collections::VecDeque;
use iced::widget::{button, checkbox, column, container, row, scrollable, text, Space};
use iced::{Element, Length};
use keep_tidy_core::{Rule, WatchedFolder};

use crate::message::{ActionResult, Message};

pub fn view<'a>(
    folder: Option<&'a WatchedFolder>,
    activity_log: &'a VecDeque<ActionResult>,
) -> Element<'a, Message> {
    let Some(folder) = folder else {
        return container(
            text("Select a folder from the sidebar to manage its rules.")
                .size(14)
                .color([0.5, 0.5, 0.5]),
        )
        .center(Length::Fill)
        .into();
    };

    // Header
    let path_str = folder.path.to_string_lossy().into_owned();
    let header = text(path_str).size(13).color([0.5, 0.5, 0.5]);

    // Rules list
    let mut rules_list = column![].spacing(6);
    for rule in &folder.rules {
        rules_list = rules_list.push(rule_row(rule));
    }

    let add_rule_btn = button("+ Add Rule")
        .on_press(Message::AddRule)
        .style(button::secondary);

    let rules_section = column![
        text("Rules").size(16),
        scrollable(rules_list).height(Length::FillPortion(2)),
        add_rule_btn,
    ]
    .spacing(8);

    // Activity log
    let mut log_col = column![].spacing(4);
    for entry in activity_log.iter().rev().take(50) {
        let file_name = entry
            .file
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let status = match &entry.outcome {
            Ok(dest) => format!(
                "→ {}",
                dest.file_name().unwrap_or_default().to_string_lossy()
            ),
            Err(e) => format!("✗ {e}"),
        };
        let line = text(format!("[{}]  {file_name}  {status}", entry.rule_name)).size(12);
        log_col = log_col.push(line);
    }

    let log_section = column![
        text("Activity").size(14),
        scrollable(log_col).height(Length::FillPortion(1)),
    ]
    .spacing(4);

    let content = column![header, rules_section, log_section]
        .spacing(16)
        .padding(16)
        .height(Length::Fill);

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn rule_row(rule: &Rule) -> Element<'_, Message> {
    let id = rule.id;
    let toggle = checkbox("", rule.enabled)
        .on_toggle(move |v| Message::ToggleRule(id, v))
        .size(14);
    let name = text(&rule.name).size(14);
    let run_btn = button("▶ Run")
        .on_press(Message::RunRule(id))
        .padding([3, 10])
        .style(button::success);
    let edit_btn = button("Edit")
        .on_press(Message::EditRule(id))
        .padding([3, 10])
        .style(button::secondary);
    let remove_btn = button("×")
        .on_press(Message::RemoveRule(id))
        .padding([3, 8])
        .style(button::danger);

    row![
        toggle,
        name,
        Space::with_width(Length::Fill),
        run_btn,
        edit_btn,
        remove_btn
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center)
    .into()
}
