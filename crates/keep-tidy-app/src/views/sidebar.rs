use iced::widget::{button, checkbox, column, container, row, scrollable, text, Space};
use iced::{Element, Length};
use keep_tidy_core::WatchedFolder;

use crate::message::Message;

pub fn view(folders: &[WatchedFolder], selected: Option<usize>) -> Element<'_, Message> {
    let mut list = column![].spacing(4);

    for (i, folder) in folders.iter().enumerate() {
        let name = folder
            .path
            .file_name()
            .unwrap_or(folder.path.as_os_str())
            .to_string_lossy()
            .to_string();

        let is_selected = selected == Some(i);

        let label = text(name).size(13);
        let toggle = checkbox("", folder.enabled)
            .on_toggle(move |v| Message::ToggleFolder(i, v))
            .size(14);
        let remove = button("×")
            .on_press(Message::RemoveFolder(i))
            .padding([2, 6])
            .style(button::danger);

        let row_content = row![toggle, label, Space::with_width(Length::Fill), remove]
            .spacing(6)
            .align_y(iced::Alignment::Center);

        let entry = button(row_content)
            .on_press(Message::SelectFolder(i))
            .width(Length::Fill)
            .style(if is_selected {
                button::primary
            } else {
                button::text
            });

        list = list.push(entry);
    }

    let add_btn = button("+ Add Folder…")
        .on_press(Message::OpenFolderPicker)
        .width(Length::Fill)
        .style(button::secondary);

    let content = column![scrollable(list).height(Length::Fill), add_btn]
        .spacing(8)
        .height(Length::Fill);

    container(content)
        .width(240)
        .height(Length::Fill)
        .padding(10)
        .style(container::rounded_box)
        .into()
}
