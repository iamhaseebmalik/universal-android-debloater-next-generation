//! "Security" view: find and remove apps abusing device-administrator rights
//! (ransomware, fake security apps, loan-scam lockers, risky OEM components).

use crate::helpers::{button_primary, button_secondary};
use crate::theme::Theme;
use crate::{
    style,
    widgets::{BOLD, heading, subheading, text},
};
use iced::widget::{column, container, row, scrollable};
use iced::{Alignment, Element, Length, Renderer, Task};
use log::{error, info};
use uad_core::security::{self, DeviceAdmin, OwnerKind, Step, known_note, policy_label};
use uad_core::sync::Phone;

#[derive(Debug, Default)]
pub struct Security {
    /// `None` until the first scan of the selected device
    admins: Option<Vec<DeviceAdmin>>,
    /// Serial the list belongs to
    scanned: String,
    busy: bool,
    error: Option<String>,
    /// Component waiting for "Yes, remove it"
    confirm: Option<String>,
    /// Last removal: `(package, result)`
    report: Option<(String, Result<Vec<Step>, String>)>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Scan,
    Scanned(String, Result<Vec<DeviceAdmin>, String>),
    AskRemove(String),
    CancelRemove,
    ConfirmRemove(String),
    Removed(String, Result<Vec<Step>, String>),
}

fn serial_of(phone: Option<&Phone>) -> Option<String> {
    phone.map(|p| p.adb_id.clone()).filter(|s| !s.is_empty())
}

impl Security {
    /// Scan again if the selected device changed since the last scan.
    pub fn on_show(&mut self, phone: Option<&Phone>) -> Task<Message> {
        match serial_of(phone) {
            Some(s) if s != self.scanned || self.admins.is_none() => {
                let (task, _) = self.update(phone, Message::Scan);
                task
            }
            Some(_) => Task::none(),
            None => {
                *self = Self::default();
                Task::none()
            }
        }
    }

    /// Returns the follow-up task, and `true` if the app list should be refreshed.
    pub fn update(&mut self, phone: Option<&Phone>, msg: Message) -> (Task<Message>, bool) {
        match msg {
            Message::Scan => {
                let Some(serial) = serial_of(phone) else {
                    self.error = Some("Connect a device first".into());
                    return (Task::none(), false);
                };
                if self.busy {
                    return (Task::none(), false);
                }
                if serial != self.scanned {
                    self.report = None;
                    self.confirm = None;
                }
                self.busy = true;
                self.error = None;
                let s = serial.clone();
                return (
                    Task::perform(async move { (s.clone(), security::scan(&s)) }, |(s, r)| {
                        Message::Scanned(s, r)
                    }),
                    false,
                );
            }
            Message::Scanned(serial, res) => {
                self.busy = false;
                self.scanned = serial;
                match res {
                    Ok(list) => self.admins = Some(list),
                    Err(e) => {
                        error!("[SECURITY] scan failed: {e}");
                        self.error = Some(e);
                    }
                }
            }
            Message::AskRemove(c) => self.confirm = Some(c),
            Message::CancelRemove => self.confirm = None,
            Message::ConfirmRemove(component) => {
                self.confirm = None;
                let (Some(serial), Some(admin)) = (
                    serial_of(phone),
                    self.admins
                        .iter()
                        .flatten()
                        .find(|a| a.component == component)
                        .cloned(),
                ) else {
                    return (Task::none(), false);
                };
                if self.busy {
                    return (Task::none(), false);
                }
                self.busy = true;
                self.report = None;
                let pkg = admin.package.clone();
                return (
                    Task::perform(async move { security::remove(&serial, &admin) }, move |r| {
                        Message::Removed(pkg.clone(), r)
                    }),
                    false,
                );
            }
            Message::Removed(pkg, res) => {
                self.busy = false;
                info!("[SECURITY] removal of {pkg}: {res:?}");
                self.report = Some((pkg, res));
                let (task, _) = self.update(phone, Message::Scan);
                return (task, true);
            }
        }
        (Task::none(), false)
    }

    pub fn view(&self, phone: Option<&Phone>) -> Element<'_, Message, Theme, Renderer> {
        let has_device = serial_of(phone).is_some();

        let header =
            row![
            column![
                heading("Device admin apps"),
                commentary(
                    "Apps with device-admin rights can lock your screen, change your PIN or erase \
                     the phone, and Android won't let you uninstall them normally. Ransomware, \
                     fake \"security\" apps and loan-scam apps use this to stay on the phone."
                ),
            ]
            .spacing(6)
            .width(Length::Fill),
            button_primary(if self.busy { "Scanning..." } else { "Scan again" })
                .on_press_maybe((has_device && !self.busy).then_some(Message::Scan)),
        ]
            .spacing(16)
            .align_y(Alignment::Center);

        let mut content = column![header].spacing(14).width(Length::Fill);

        if let Some(e) = &self.error {
            content = content.push(text(e.as_str()).style(style::Text::Danger));
        }
        if let Some(r) = self.report_view() {
            content = content.push(r);
        }

        content = content.push(match (&self.admins, has_device) {
            (_, false) => frame(commentary(
                "Connect the phone over USB or Wi-Fi, then open this tab again.",
            )),
            (None, true) => frame(commentary("Scanning...")),
            (Some(list), true) if list.is_empty() => frame(
                text("No app has device-admin rights. Nothing to remove.").style(style::Text::Ok),
            ),
            (Some(list), true) => list
                .iter()
                .fold(column![].spacing(10), |col, a| col.push(self.admin_card(a)))
                .into(),
        });

        content = content.push(subheading("Phone locked by ransomware?"));
        content = content.push(frame(
            column![
                commentary(
                    "1. If the lock screen covers everything, restart in Safe mode: hold Power, \
                     then long-press \"Power off\" (on some phones: hold Volume Down while it \
                     boots). Third-party apps can't run in Safe mode."
                ),
                commentary(
                    "2. In Safe mode, turn on USB debugging (Settings → About phone → tap \
                     \"Build number\" 7 times, then Developer options), connect the cable and \
                     accept the prompt on the phone."
                ),
                commentary(
                    "3. Click \"Scan again\", then \"Remove\" on the suspicious app. Restart \
                     normally when done."
                ),
                commentary(
                    "If the app changed your screen-lock PIN, Android can't clear it without the \
                     old PIN: you'll need a factory reset (Recovery mode → Wipe data). Never pay \
                     the ransom."
                ),
            ]
            .spacing(6),
        ));

        container(scrollable(content.padding(iced::Padding::ZERO.right(12))))
            .padding(14)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn admin_card<'a>(&'a self, a: &'a DeviceAdmin) -> Element<'a, Message, Theme, Renderer> {
        let suspicious = a.is_suspicious();

        let mut tags = row![].spacing(8).align_y(Alignment::Center);
        if suspicious {
            tags = tags.push(badge("Suspicious", style::Text::Danger));
        }
        tags = tags.push(match a.owner {
            Some(OwnerKind::DeviceOwner) => badge("Device owner", style::Text::Accent),
            Some(OwnerKind::ProfileOwner) => badge("Work profile", style::Text::Accent),
            None if a.user_installed => badge("Installed by user", style::Text::Commentary),
            None => badge("Pre-installed", style::Text::Commentary),
        });
        if a.user != 0 {
            tags = tags.push(badge(format!("User {}", a.user), style::Text::Commentary));
        }

        let policies: Vec<_> = a
            .policies
            .iter()
            .filter_map(|p| policy_label(p))
            .map(|(l, _)| l)
            .collect();
        let mut details = column![
            row![text(a.package.as_str()).font(BOLD).size(15), tags]
                .spacing(12)
                .align_y(Alignment::Center),
        ]
        .spacing(5);
        if !policies.is_empty() {
            details = details.push(commentary_owned(format!("Can: {}", policies.join(" · "))));
        }
        if !a.accessibility_services.is_empty() {
            details = details.push(
                text("Uses an accessibility service: it can read your screen and tap for you")
                    .size(13)
                    .style(style::Text::Danger),
            );
        }
        if let Some(note) = known_note(&a.package) {
            details = details.push(text(note).size(13).style(style::Text::Danger));
        }

        let action: Element<'_, Message, Theme, Renderer> = if a.owner.is_some() {
            commentary_owned(
                "Managed by an organization.\nRemove from its app, or factory reset.".to_string(),
            )
        } else if self.confirm.as_deref() == Some(&a.component) {
            row![
                button_secondary("Cancel").on_press(Message::CancelRemove),
                button_primary("Yes, remove it")
                    .style(style::Button::UninstallPackage)
                    .on_press_maybe(
                        (!self.busy).then(|| Message::ConfirmRemove(a.component.clone()))
                    ),
            ]
            .spacing(8)
            .into()
        } else {
            button_secondary("Remove")
                .style(style::Button::UninstallPackage)
                .on_press_maybe((!self.busy).then(|| Message::AskRemove(a.component.clone())))
                .into()
        };

        container(
            row![details.width(Length::Fill), action]
                .spacing(16)
                .align_y(Alignment::Center),
        )
        .padding(12)
        .width(Length::Fill)
        .style(if suspicious {
            style::Container::BorderedFrame
        } else {
            style::Container::Frame
        })
        .into()
    }

    fn report_view(&self) -> Option<Element<'_, Message, Theme, Renderer>> {
        let (pkg, res) = self.report.as_ref()?;
        let body: Element<'_, Message, Theme, Renderer> = match res {
            Err(e) => text(e.as_str()).style(style::Text::Danger).into(),
            Ok(steps) => {
                let done = steps.last().is_some_and(|s| s.ok);
                let title = if done {
                    text(format!("{pkg} was removed")).style(style::Text::Ok)
                } else {
                    text(format!("{pkg} couldn't be fully removed")).style(style::Text::Danger)
                };
                steps
                    .iter()
                    .fold(column![title.font(BOLD)].spacing(4), |col, s| {
                        let mark = if s.ok {
                            text("✓").style(style::Text::Ok)
                        } else {
                            text("✗").style(style::Text::Danger)
                        };
                        let mut line = row![mark.width(16), text(s.label.as_str()).size(13)]
                            .spacing(6)
                            .align_y(Alignment::Center);
                        if !s.detail.is_empty() {
                            line = line.push(
                                text(s.detail.lines().next().unwrap_or_default())
                                    .size(12)
                                    .style(style::Text::Commentary),
                            );
                        }
                        col.push(line)
                    })
                    .into()
            }
        };
        Some(frame(body))
    }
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

fn commentary_owned<'a>(s: String) -> Element<'a, Message, Theme, Renderer> {
    text(s).size(13).style(style::Text::Commentary).into()
}

fn badge<'a>(
    label: impl Into<String>,
    style: fn(&Theme) -> iced::widget::text::Style,
) -> Element<'a, Message, Theme, Renderer> {
    text(label.into()).size(12).font(BOLD).style(style).into()
}
