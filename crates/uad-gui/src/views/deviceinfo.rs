//! "Device" view: read-only device information and reboot controls.

use crate::helpers::button_secondary;
use crate::theme::Theme;
use crate::{
    style,
    widgets::{BOLD, heading, subheading, text},
};
use iced::widget::{column, container, row, scrollable};
use iced::{Alignment, Element, Length, Renderer, Task};
use log::info;
use uad_core::adb::{ACommand, RebootTarget};
use uad_core::deviceinfo::{self, Section};
use uad_core::sync::Phone;

const TARGETS: [RebootTarget; 4] = [
    RebootTarget::System,
    RebootTarget::Recovery,
    RebootTarget::Bootloader,
    RebootTarget::Download,
];

#[derive(Debug, Default)]
pub struct DeviceInfo {
    sections: Option<Vec<Section>>,
    /// Serial the sections belong to
    loaded: String,
    busy: bool,
    status: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Refresh,
    Loaded(String, Vec<Section>),
    Reboot(RebootTarget),
    Rebooted(RebootTarget),
}

fn serial_of(phone: Option<&Phone>) -> Option<String> {
    phone.map(|p| p.adb_id.clone()).filter(|s| !s.is_empty())
}

impl DeviceInfo {
    /// Load info when the selected device changed since the last load.
    pub fn on_show(&mut self, phone: Option<&Phone>) -> Task<Message> {
        match serial_of(phone) {
            Some(s) if s != self.loaded || self.sections.is_none() => self.refresh(&s),
            Some(_) => Task::none(),
            None => {
                *self = Self::default();
                Task::none()
            }
        }
    }

    fn refresh(&mut self, serial: &str) -> Task<Message> {
        if self.busy {
            return Task::none();
        }
        self.busy = true;
        self.status = None;
        let s = serial.to_string();
        Task::perform(
            async move {
                let sections = deviceinfo::collect(&s);
                (s, sections)
            },
            |(s, sections)| Message::Loaded(s, sections),
        )
    }

    pub fn update(&mut self, phone: Option<&Phone>, msg: Message) -> Task<Message> {
        match msg {
            Message::Refresh => {
                if let Some(serial) = serial_of(phone) {
                    return self.refresh(&serial);
                }
            }
            Message::Loaded(serial, sections) => {
                self.busy = false;
                self.loaded = serial;
                self.sections = Some(sections);
            }
            Message::Reboot(target) => {
                let Some(serial) = serial_of(phone) else {
                    return Task::none();
                };
                info!("[DEVICE] reboot to {}", target.label());
                self.status = Some(format!("Rebooting to {}...", target.label()));
                return Task::perform(
                    async move {
                        let _ = ACommand::new().shell(&serial).reboot_to(target);
                        target
                    },
                    Message::Rebooted,
                );
            }
            Message::Rebooted(target) => {
                self.status = Some(match target {
                    RebootTarget::System => "Rebooting the device.".to_string(),
                    other => format!(
                        "Sent reboot to {}. The device disconnects until it leaves that mode.",
                        other.label()
                    ),
                });
            }
        }
        Task::none()
    }

    pub fn view(&self, phone: Option<&Phone>) -> Element<'_, Message, Theme, Renderer> {
        let has_device = serial_of(phone).is_some();

        let header = row![
            heading("Device").width(Length::Fill),
            button_secondary(if self.busy { "Reading..." } else { "Refresh" })
                .on_press_maybe((has_device && !self.busy).then_some(Message::Refresh)),
        ]
        .align_y(Alignment::Center);

        let mut content = column![header].spacing(14).width(Length::Fill);

        if let Some(s) = &self.status {
            content = content.push(text(s.as_str()).style(style::Text::Ok));
        }

        if !has_device {
            content = content.push(frame(commentary(
                "Connect a device over USB or Wi-Fi to see its details.",
            )));
            return wrap(content);
        }

        content = content.push(match &self.sections {
            None => frame(commentary("Reading device information...")),
            Some(secs) if secs.is_empty() => frame(commentary("Couldn't read device information.")),
            Some(secs) => secs
                .iter()
                .fold(column![].spacing(10), |col, s| col.push(section_card(s)))
                .into(),
        });

        // Reboot controls
        content = content.push(subheading("Reboot"));
        let buttons = TARGETS
            .iter()
            .fold(row![].spacing(8).align_y(Alignment::Center), |r, &t| {
                r.push(
                    button_secondary(t.label())
                        .on_press_maybe((!self.busy).then_some(Message::Reboot(t))),
                )
            });
        content = content.push(frame(
            column![
                commentary(
                    "Recovery, Bootloader and Download modes disconnect the device until you \
                     leave them on the phone. Use them only if you know you need them."
                ),
                buttons,
            ]
            .spacing(10),
        ));

        wrap(content)
    }
}

fn wrap<'a>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer> {
    container(scrollable(
        column![content.into()].padding(iced::Padding::ZERO.right(12)),
    ))
    .padding(14)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn section_card(s: &Section) -> Element<'_, Message, Theme, Renderer> {
    let rows = s.rows.iter().fold(
        column![text(s.title).font(BOLD).size(15)].spacing(6),
        |col, (label, value)| {
            col.push(
                row![
                    text(*label).style(style::Text::Commentary).width(140),
                    text(value.as_str()).width(Length::Fill),
                ]
                .spacing(10)
                .align_y(Alignment::Start),
            )
        },
    );
    container(rows)
        .padding(12)
        .width(Length::Fill)
        .style(style::Container::Frame)
        .into()
}

fn frame<'a>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer> {
    container(content)
        .padding(12)
        .width(Length::Fill)
        .style(style::Container::Frame)
        .into()
}

fn commentary(s: &str) -> Element<'_, Message, Theme, Renderer> {
    text(s).size(13).style(style::Text::Commentary).into()
}
