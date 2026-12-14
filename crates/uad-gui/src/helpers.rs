use crate::style;
use crate::theme::Theme;
use iced::Element;
use iced::widget::button::Button;

/// Filled accent button: the main action of a screen or section
pub fn button_primary<'a, Message>(
    content: impl Into<Element<'a, Message, Theme>>,
) -> Button<'a, Message, Theme> {
    iced::widget::button(content)
        .padding([6, 14])
        .style(style::Button::Primary)
}

/// Neutral outlined button: secondary actions
pub fn button_secondary<'a, Message>(
    content: impl Into<Element<'a, Message, Theme>>,
) -> Button<'a, Message, Theme> {
    iced::widget::button(content)
        .padding([6, 14])
        .style(style::Button::Secondary)
}

/// Opens a file picker dialog to select a folder
pub async fn open_folder() -> Result<std::path::PathBuf, uad_core::utils::Error> {
    rfd::AsyncFileDialog::new()
        .set_title("Choose a backup location")
        .pick_folder()
        .await
        .ok_or(uad_core::utils::Error::DialogClosed)
        .map(|f| f.path().to_path_buf())
}
