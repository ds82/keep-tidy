use iced::widget::{button, column, container, pick_list, row, scrollable, text, text_input};
use iced::{Element, Length};
use keep_tidy_core::ConditionLogic;

use crate::app::RuleEditorState;
use crate::message::Message;
use crate::views::{action_row, condition_row};

pub fn view(editor: &RuleEditorState) -> Element<'_, Message> {
    let title = if editor.rule_id.is_none() {
        "New Rule"
    } else {
        "Edit Rule"
    };

    let name_field = text_input("Rule name…", &editor.draft.name)
        .on_input(Message::EditorSetName)
        .padding(8)
        .size(14);

    let logic_toggle = row![
        text("Match:").size(13),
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
            }
        )
        .width(150),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center);

    // Conditions
    let mut cond_col = column![].spacing(6);
    for (i, cond) in editor.draft.conditions.iter().enumerate() {
        cond_col = cond_col.push(condition_row::view(i, cond));
    }
    let add_cond = button("+ Add Condition")
        .on_press(Message::EditorAddCondition)
        .style(button::secondary)
        .padding([4, 10]);

    // Actions
    let mut action_col = column![].spacing(6);
    for (i, action) in editor.draft.actions.iter().enumerate() {
        action_col = action_col.push(action_row::view(i, action));
    }
    let add_action = button("+ Add Action")
        .on_press(Message::EditorAddAction)
        .style(button::secondary)
        .padding([4, 10]);

    let save_btn = button("Save")
        .on_press(Message::EditorSave)
        .style(button::primary)
        .padding([6, 20]);
    let cancel_btn = button("Cancel")
        .on_press(Message::EditorCancel)
        .style(button::secondary)
        .padding([6, 20]);

    let footer = row![cancel_btn, save_btn].spacing(8);

    let body = column![
        text(title).size(18),
        name_field,
        logic_toggle,
        text("Conditions").size(14),
        scrollable(cond_col).height(Length::Shrink),
        add_cond,
        text("Actions").size(14),
        scrollable(action_col).height(Length::Shrink),
        add_action,
        footer,
    ]
    .spacing(12)
    .padding(24)
    .max_width(560);

    // Overlay backdrop + centered card
    container(
        container(body)
            .style(container::rounded_box)
            .max_width(560),
    )
    .center(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(iced::Background::Color(iced::Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.5,
        })),
        ..Default::default()
    })
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
