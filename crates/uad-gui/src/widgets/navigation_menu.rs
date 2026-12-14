use crate::helpers::button_secondary;
use crate::theme::Theme;
pub use crate::views::about::Message as AboutMessage;
pub use crate::views::list::{List as AppsView, LoadingState as ListLoadingState};
use crate::widgets::BOLD;
use crate::{gui::Message, style, widgets::text};
use iced::widget::{Space, button, container, pick_list, row, tooltip};
use iced::{Alignment, Element, Font, Length, Renderer, alignment, font};
pub use uad_core::sync::Phone;
use uad_core::update::{SelfUpdateState, SelfUpdateStatus};
/// resources/assets/icons.ttf, loaded in [`crate::gui::UadGui`]
pub const ICONS: Font = Font {
    family: font::Family::Name("icomoon"),
    ..Font::DEFAULT
};

/// Which screen is shown, so its tab can be highlighted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavTab {
    Apps,
    Wireless,
    Security,
    DeviceInfo,
    About,
    Settings,
}

fn with_tooltip<'a>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    tip: &'a str,
) -> Element<'a, Message, Theme, Renderer> {
    tooltip(content, text(tip).size(13), tooltip::Position::Bottom)
        .style(style::Container::Tooltip)
        .padding(6)
        .gap(6)
        .into()
}

fn icon_button(glyph: &str) -> button::Button<'_, Message, Theme> {
    button_secondary(
        text(glyph)
            .font(ICONS)
            .width(18)
            .align_x(alignment::Horizontal::Center),
    )
    .padding([7, 10])
}

fn tab<'a>(
    label: impl Into<Element<'a, Message, Theme, Renderer>>,
    msg: Message,
    active: bool,
) -> button::Button<'a, Message, Theme> {
    button(label)
        .padding([6, 14])
        .on_press(msg)
        .style(if active {
            style::Button::NavActive
        } else {
            style::Button::NavInactive
        })
}

#[allow(
    clippy::too_many_lines,
    reason = "Header layout composes many widgets inline"
)]
pub fn nav_menu<'a>(
    device_list: &'a [Phone],
    selected_device: Option<Phone>,
    apps_view: &AppsView,
    self_update_state: &SelfUpdateState,
    active: NavTab,
) -> Element<'a, Message, Theme, Renderer> {
    let brand = row![
        text("UAD").size(20).font(BOLD).style(style::Text::Accent),
        text("NG").size(20).font(BOLD),
    ]
    .spacing(2)
    .align_y(Alignment::Center);

    let refresh_btn = with_tooltip(
        icon_button("\u{E900}").on_press(Message::RefreshButtonPressed),
        "Refresh apps (Ctrl+Shift+5)",
    );

    let reboot_btn = with_tooltip(
        button_secondary("Reboot")
            .padding([6, 12])
            .on_press(Message::RebootButtonPressed),
        "Reboot device (Ctrl+Shift+R)",
    );

    let device_picker: Element<'a, Message, Theme, Renderer> = match selected_device {
        Some(phone) => pick_list(device_list, Some(phone), Message::DeviceSelected)
            .padding([6, 10])
            .width(Length::Shrink)
            .into(),
        None => text(match apps_view.loading_state {
            ListLoadingState::FindingPhones => "Finding connected devices...",
            _ => "No devices/emulators found",
        })
        .style(style::Text::Commentary)
        .into(),
    };

    let version: Element<'a, Message, Theme, Renderer> =
        if let Some(r) = &self_update_state.latest_release {
            let label = match self_update_state.status {
                SelfUpdateStatus::Failed => format!("Failed to update to {}", r.tag_name),
                SelfUpdateStatus::Checking => SelfUpdateStatus::Checking.to_string(),
                SelfUpdateStatus::Done => format!(
                    "Update available: {} → {}",
                    env!("CARGO_PKG_VERSION"),
                    r.tag_name
                ),
                SelfUpdateStatus::Updating => "Updating, please wait...".to_string(),
            };
            row![
                text(label).size(13).style(style::Text::Commentary),
                button(text("Update").size(14).font(BOLD))
                    .on_press(Message::AboutAction(AboutMessage::DoSelfUpdate))
                    .padding([5, 12])
                    .style(style::Button::SelfUpdate),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .into()
        } else {
            text(format!("v{}", env!("CARGO_PKG_VERSION")))
                .size(13)
                .style(style::Text::Commentary)
                .into()
        };

    let tabs = row![
        with_tooltip(
            tab("Apps", Message::AppsPress, active == NavTab::Apps),
            "Ctrl+Shift+A"
        ),
        with_tooltip(
            tab(
                "Wireless",
                Message::WirelessPressed,
                active == NavTab::Wireless
            ),
            "Connect over Wi-Fi (Ctrl+Shift+W)",
        ),
        with_tooltip(
            tab(
                "Security",
                Message::SecurityPressed,
                active == NavTab::Security
            ),
            "Remove device-admin & ransomware apps (Ctrl+Shift+D)",
        ),
        with_tooltip(
            tab(
                "Device",
                Message::DeviceInfoPressed,
                active == NavTab::DeviceInfo
            ),
            "Device info & reboot options (Ctrl+Shift+E)",
        ),
        with_tooltip(
            tab("About", Message::AboutPressed, active == NavTab::About),
            "Ctrl+Shift+I"
        ),
        with_tooltip(
            tab(
                text("\u{E994}")
                    .font(ICONS)
                    .width(18)
                    .align_x(alignment::Horizontal::Center),
                Message::SettingsPressed,
                active == NavTab::Settings,
            )
            .padding([7, 10]),
            "Settings (Ctrl+Shift+S)",
        ),
    ]
    .spacing(4)
    .align_y(Alignment::Center);

    let bar = row![
        brand,
        Space::new().width(12),
        device_picker,
        refresh_btn,
        reboot_btn,
        Space::new().width(Length::Fill),
        version,
        Space::new().width(8),
        tabs,
    ]
    .width(Length::Fill)
    .align_y(Alignment::Center)
    .spacing(8);

    container(bar)
        .width(Length::Fill)
        .padding([10, 16])
        .style(style::Container::Header)
        .into()
}
