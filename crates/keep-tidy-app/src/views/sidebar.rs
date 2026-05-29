use iced::widget::{button, checkbox, column, container, row, scrollable, text, Space};
use iced::{Element, Length};
use keep_tidy_core::WatchedFolder;

use crate::message::Message;
use crate::theme;
use crate::{font, icon};

pub fn view(folders: &[WatchedFolder], selected: Option<usize>) -> Element<'_, Message> {
    let mut list = column![].spacing(2);

    for (i, folder) in folders.iter().enumerate() {
        list = list.push(folder_row(i, folder, selected == Some(i)));
    }

    let add_btn = button(
        row![
            icon::plus().size(14).color(theme::ACCENT),
            text("Add Folder").size(14).color(theme::ACCENT),
        ]
        .spacing(6)
        .align_y(iced::Alignment::Center),
    )
    .on_press(Message::OpenFolderPicker)
    .width(Length::Fill)
    .padding([7, 10])
    .style(theme::btn_ghost(theme::ACCENT));

    let inner = column![scrollable(list).height(Length::Fill), add_btn]
        .spacing(6)
        .padding([8, 6])
        .height(Length::Fill);

    container(inner)
        .width(220)
        .height(Length::Fill)
        .style(theme::ct_sidebar)
        .into()
}

fn folder_row(idx: usize, folder: &WatchedFolder, is_selected: bool) -> Element<'_, Message> {
    let name: String = folder
        .path
        .file_name()
        .unwrap_or(folder.path.as_os_str())
        .to_string_lossy()
        .into_owned();

    let name_label = text(name)
        .size(14)
        .color(if is_selected {
            theme::WHITE
            // iced::Color {
            //     r: 0.08,
            //     g: 0.08,
            //     b: 0.08,
            //     a: 1.0,
            // }
        } else if !folder.enabled {
            theme::TEXT_DIM
        } else {
            theme::TEXT
        })
        .font(if is_selected {
            font::BOLD
        } else {
            font::MEDIUM
        });

    let enabled_toggle = checkbox("", folder.enabled)
        .on_toggle(move |v| Message::ToggleFolder(idx, v))
        .size(20)
        .style(theme::dark_check);

    let remove = button(icon::x().size(13).color(theme::TEXT_DIM))
        .on_press(Message::RemoveFolder(idx))
        .padding([2, 5])
        .style(theme::btn_icon(theme::TEXT_DIM));

    let inner = row![
        name_label,
        Space::with_width(Length::Fill),
        enabled_toggle,
        remove,
    ]
    .spacing(6)
    .align_y(iced::Alignment::Center)
    .padding([6, 8]);

    button(inner)
        .on_press(Message::SelectFolder(idx))
        .width(Length::Fill)
        .style(theme::btn_sidebar(is_selected))
        .into()
}
