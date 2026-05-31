use std::collections::VecDeque;
use iced::widget::{button, checkbox, column, container, row, scrollable, text, Space};
use iced::{Element, Length};
use keep_tidy_core::{Rule, WatchedFolder};

use crate::font;
use crate::icon;
use crate::message::{ActionResult, Message};
use crate::theme;

pub fn view<'a>(
    folder: Option<&'a WatchedFolder>,
    activity_log: &'a VecDeque<ActionResult>,
) -> Element<'a, Message> {
    let Some(folder) = folder else {
        return container(
            column![
                text("No folder selected").size(16).color(theme::TEXT_DIM),
                text("Pick a folder from the sidebar to manage its rules.")
                    .size(14)
                    .color(theme::TEXT_DIM),
            ]
            .spacing(6)
            .align_x(iced::Alignment::Center),
        )
        .center(Length::Fill)
        .style(theme::ct_panel)
        .into();
    };

    let path_str = folder.path.to_string_lossy().into_owned();

    let folder_header = text(path_str).size(12).color(theme::TEXT_DIM);

    // ── Rules ─────────────────────────────────────────────────────────
    let mut rules_list = column![].spacing(6);
    if folder.rules.is_empty() {
        rules_list = rules_list.push(
            text("No rules yet. Add one below.")
                .size(14)
                .color(theme::TEXT_DIM),
        );
    } else {
        for rule in &folder.rules {
            rules_list = rules_list.push(rule_card(rule));
        }
    }

    let rules_section = column![
        row![
            section_label("RULES"),
            Space::with_width(Length::Fill),
            ghost_btn("+ Add Rule", theme::ACCENT, Message::AddRule),
        ]
        .align_y(iced::Alignment::Center),
        scrollable(rules_list).height(Length::FillPortion(3)),
    ]
    .spacing(8);

    // ── Activity log ──────────────────────────────────────────────────
    let mut log_col = column![].spacing(3);
    if activity_log.is_empty() {
        log_col = log_col.push(
            text("No activity yet.").size(13).color(theme::TEXT_DIM),
        );
    } else {
        for entry in activity_log.iter().rev().take(50) {
            log_col = log_col.push(log_entry(entry));
        }
    }

    let log_section = column![
        section_label("ACTIVITY"),
        container(scrollable(log_col).height(Length::FillPortion(1)))
            .width(Length::Fill)
            .padding([8, 10])
            .style(theme::ct_log),
    ]
    .spacing(8);

    let content = column![folder_header, rules_section, log_section]
        .spacing(20)
        .padding([20, 24])
        .height(Length::Fill);

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::ct_panel)
        .into()
}

fn rule_card(rule: &Rule) -> Element<'_, Message> {
    let id = rule.id;

    let enabled_check = checkbox("", rule.enabled)
        .on_toggle(move |v| Message::ToggleRule(id, v))
        .size(20)
        .style(theme::dark_check);

    let name_label = text(&rule.name)
        .size(15)
        .color(if rule.enabled { theme::TEXT } else { theme::TEXT_DIM })
        .font(font::MEDIUM);

    let cond_count = {
        let n = rule.conditions.len();
        let label = match n {
            0 => "no conditions".into(),
            1 => "1 condition".into(),
            n => format!("{n} conditions"),
        };
        text(label).size(12).color(theme::TEXT_DIM)
    };

    let inner = row![
        enabled_check,
        column![name_label, cond_count].spacing(2),
        Space::with_width(Length::Fill),
        icon_btn(icon::play(),   theme::SUCCESS,  Message::RunRule(id)),
        icon_btn(icon::pencil(), theme::TEXT_DIM, Message::EditRule(id)),
        icon_btn(icon::trash(),  theme::DANGER,   Message::RemoveRule(id)),
    ]
    .spacing(10)
    .align_y(iced::Alignment::Center)
    .padding([10, 14]);

    container(inner)
        .width(Length::Fill)
        .style(theme::ct_frame)
        .into()
}

fn log_entry(entry: &ActionResult) -> Element<'_, Message> {
    let file_name = entry
        .file
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    let (status_icon, status_detail, status_color) = match &entry.outcome {
        Ok(dest) => (
            icon::arrow_right().size(12),
            dest.file_name().unwrap_or_default().to_string_lossy().to_string(),
            theme::SUCCESS,
        ),
        Err(e) => (
            icon::x_circle().size(12),
            e.clone(),
            theme::DANGER,
        ),
    };

    row![
        text(format!("[{}]", entry.rule_name))
            .size(12)
            .color(theme::TEXT_DIM)
            .font(font::MEDIUM),
        text(file_name).size(12).color(theme::TEXT),
        Space::with_width(Length::Fill),
        status_icon.color(status_color),
        text(status_detail).size(12).color(status_color),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center)
    .into()
}

fn section_label(label: &str) -> Element<'static, Message> {
    text(label.to_owned())
        .size(12)
        .color(theme::TEXT_DIM)
        .font(font::BOLD)
        .into()
}

fn ghost_btn(
    label: &'static str,
    color: iced::Color,
    msg: Message,
) -> Element<'static, Message> {
    button(text(label).size(14).color(color))
        .on_press(msg)
        .padding([5, 9])
        .style(theme::btn_ghost(color))
        .into()
}

fn icon_btn(
    ico: iced::widget::Text<'static>,
    color: iced::Color,
    msg: Message,
) -> Element<'static, Message> {
    button(ico.size(16).color(color))
        .on_press(msg)
        .padding([5, 9])
        .style(theme::btn_ghost(color))
        .into()
}
