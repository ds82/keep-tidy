use iced::widget::{
    button, column, container, pick_list, row, scrollable, text, text_input, Space,
};
use iced::{Element, Length};
use keep_tidy_core::ConditionLogic;

use crate::app::RuleEditorState;
use crate::font;
use crate::message::Message;
use crate::theme;
use crate::views::{action_row, condition_row};

pub fn view(editor: &RuleEditorState) -> Element<'_, Message> {
    let title = if editor.rule_id.is_none() { "New Rule" } else { "Edit Rule" };

    // ── Name ─────────────────────────────────────────────────────────
    let name_section = column![
        section_label("NAME"),
        text_input("Rule name…", &editor.draft.name)
            .on_input(Message::EditorSetName)
            .padding([8, 12])
            .size(14)
            .style(theme::dark_input),
    ]
    .spacing(6);

    // ── Conditions ───────────────────────────────────────────────────
    let logic_picker = row![
        text("Match").size(14).color(theme::TEXT_DIM),
        pick_list(
            vec!["All conditions", "Any condition"],
            Some(match editor.draft.condition_logic {
                ConditionLogic::All => "All conditions",
                ConditionLogic::Any => "Any condition",
            }),
            |label| {
                Message::EditorSetLogic(if label == "All conditions" {
                    ConditionLogic::All
                } else {
                    ConditionLogic::Any
                })
            },
        )
        .width(160)
        .text_size(14)
        .padding([6, 10])
        .style(theme::dark_pick),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center);

    let mut cond_col = column![].spacing(6);
    for (i, cond) in editor.draft.conditions.iter().enumerate() {
        cond_col = cond_col.push(condition_row::view(i, cond));
    }

    let when_section = column![
        row![
            section_label("WHEN"),
            Space::with_width(Length::Fill),
            logic_picker,
        ]
        .align_y(iced::Alignment::Center),
        container(
            column![
                scrollable(cond_col).height(Length::Shrink),
                ghost_btn("+ Add Condition", theme::ACCENT, Message::EditorAddCondition),
            ]
            .spacing(8)
            .padding([6, 0]),
        )
        .width(Length::Fill),
    ]
    .spacing(8);

    // ── Actions ──────────────────────────────────────────────────────
    let mut action_col = column![].spacing(6);
    for (i, action) in editor.draft.actions.iter().enumerate() {
        action_col = action_col.push(action_row::view(i, action));
    }

    let then_section = column![
        section_label("THEN"),
        container(
            column![
                scrollable(action_col).height(Length::Shrink),
                ghost_btn("+ Add Action", theme::ACCENT, Message::EditorAddAction),
            ]
            .spacing(8)
            .padding([6, 0]),
        )
        .width(Length::Fill),
    ]
    .spacing(8);

    // ── Footer ───────────────────────────────────────────────────────
    let footer = row![
        Space::with_width(Length::Fill),
        button(text("Cancel").size(14).color(theme::TEXT))
            .on_press(Message::EditorCancel)
            .padding([8, 18])
            .style(theme::btn_cancel),
        button(
            text("Save Rule")
                .size(14)
                .font(font::MEDIUM)
                .color(iced::Color { r: 0.08, g: 0.08, b: 0.08, a: 1.0 }),
        )
        .on_press(Message::EditorSave)
        .padding([8, 18])
        .style(theme::btn_save),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center);

    // ── Card ─────────────────────────────────────────────────────────
    let card_body = column![
        text(title)
            .size(18)
            .color(theme::TEXT)
            .font(font::BOLD),
        name_section,
        separator(),
        when_section,
        separator(),
        then_section,
        separator(),
        footer,
    ]
    .spacing(16)
    .padding([24, 28])
    .max_width(580);

    container(container(card_body).style(theme::ct_card))
        .center(Length::Fill)
        .style(theme::ct_backdrop)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn separator<'a>() -> Element<'a, Message> {
    container(Space::new(Length::Fill, 1))
        .width(Length::Fill)
        .style(theme::ct_separator)
        .into()
}

fn section_label(label: &str) -> Element<'static, Message> {
    text(label.to_owned())
        .size(12)
        .color(theme::TEXT_DIM)
        .font(font::BOLD)
        .into()
}

fn ghost_btn(label: &'static str, color: iced::Color, msg: Message) -> Element<'static, Message> {
    button(text(label).size(14).color(color))
        .on_press(msg)
        .padding([5, 10])
        .style(theme::btn_ghost(color))
        .into()
}
