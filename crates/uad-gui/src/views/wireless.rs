//! "Wireless" view: connect devices over Wi-Fi.
//!
//! Three ways in:
//! 1. QR code pairing (Android 11+)
//! 2. Pairing code (Android 11+)
//! 3. Switch a USB-connected device to TCP/IP (any Android version)
//!
//! Plus a plain "connect to IP:PORT" and the list of remembered addresses.

use crate::helpers::{button_primary, button_secondary};
use crate::theme::Theme;
use crate::{
    style,
    widgets::{heading, subheading, text},
};
use iced::widget::{Space, column, container, qr_code, row, scrollable, text_input};
use iced::{Alignment, Element, Length, Renderer, Task};
use log::{error, info};
use std::time::Duration;
use uad_core::config::Config;
use uad_core::sync::Phone;
use uad_core::wireless::{self, DEFAULT_TCPIP_PORT, QrPairing};

/// How long the QR code stays valid while waiting for the phone to scan it.
const QR_TIMEOUT: Duration = Duration::from_secs(120);
/// How long to look for the connect service after pairing.
const AFTER_PAIR_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug)]
pub struct Wireless {
    pair_address: String,
    pair_code: String,
    connect_address: String,
    tcpip_port: String,
    qr: Option<(QrPairing, qr_code::Data)>,
    /// `(is_error, message)`
    status: Option<(bool, String)>,
    busy: bool,
    saved: Vec<String>,
}

impl Default for Wireless {
    fn default() -> Self {
        Self {
            pair_address: String::new(),
            pair_code: String::new(),
            connect_address: String::new(),
            tcpip_port: DEFAULT_TCPIP_PORT.to_string(),
            qr: None,
            status: None,
            busy: false,
            saved: Config::load_configuration_file().wireless_devices,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    PairAddressChanged(String),
    PairCodeChanged(String),
    ConnectAddressChanged(String),
    TcpipPortChanged(String),
    ShowQr,
    CancelQr,
    /// `(QR session name, result)`; results of a cancelled session are ignored
    QrPaired(String, Result<String, String>),
    PairPressed,
    ConnectPressed,
    ConnectSaved(String),
    DisconnectSaved(String),
    ForgetSaved(String),
    SwitchToWifiPressed,
    /// Any flow that ends with a connected device: `Ok(address/serial)`
    Connected(Result<String, String>),
    Disconnected(Result<String, String>),
}

impl Wireless {
    /// Returns the follow-up task, and `true` if the device list should be refreshed.
    #[allow(
        clippy::too_many_lines,
        reason = "One flat match over every wireless flow reads best"
    )]
    pub fn update(&mut self, phone: Option<&Phone>, msg: Message) -> (Task<Message>, bool) {
        match msg {
            Message::PairAddressChanged(s) => self.pair_address = s,
            Message::PairCodeChanged(s) => {
                self.pair_code = s.chars().filter(char::is_ascii_digit).take(6).collect();
            }
            Message::ConnectAddressChanged(s) => self.connect_address = s,
            Message::TcpipPortChanged(s) => {
                self.tcpip_port = s.chars().filter(char::is_ascii_digit).take(5).collect();
            }
            Message::ShowQr => {
                let pairing = QrPairing::generate();
                match qr_code::Data::new(pairing.payload()) {
                    Ok(data) => {
                        let name = pairing.name.clone();
                        let p = pairing.clone();
                        self.qr = Some((pairing, data));
                        self.set_status(false, "Waiting for the phone to scan the QR code...");
                        return (
                            Task::perform(
                                async move {
                                    let res = p.wait_and_pair(QR_TIMEOUT).and_then(|addr| {
                                        wireless::connect_paired(&addr, AFTER_PAIR_TIMEOUT)
                                    });
                                    (name, res)
                                },
                                |(name, res)| Message::QrPaired(name, res),
                            ),
                            false,
                        );
                    }
                    Err(e) => self.set_status(true, format!("Couldn't create QR code: {e}")),
                }
            }
            Message::CancelQr => {
                self.qr = None;
                self.status = None;
            }
            Message::QrPaired(name, res) => {
                // Ignore late results from a QR code that was cancelled or replaced.
                if self.qr.as_ref().is_some_and(|(p, _)| p.name == name) {
                    self.qr = None;
                    return self.update(phone, Message::Connected(res));
                }
            }
            Message::PairPressed => {
                let (addr, code) = (self.pair_address.clone(), self.pair_code.clone());
                return self.run(move || {
                    wireless::pair(&addr, &code)?;
                    wireless::connect_paired(&addr, AFTER_PAIR_TIMEOUT)
                });
            }
            Message::ConnectPressed => {
                let addr = self.connect_address.clone();
                return self.run(move || wireless::connect(&addr));
            }
            Message::ConnectSaved(addr) => {
                return self.run(move || {
                    let new = wireless::reconnect(&addr)?;
                    if new != addr {
                        Config::replace_wireless_device(&addr, &new);
                    }
                    Ok(new)
                });
            }
            Message::DisconnectSaved(addr) => {
                self.busy = true;
                return (
                    Task::perform(
                        async move { wireless::disconnect(&addr) },
                        Message::Disconnected,
                    ),
                    false,
                );
            }
            Message::ForgetSaved(addr) => {
                Config::forget_wireless_device(&addr);
                self.saved.retain(|a| *a != addr);
            }
            Message::SwitchToWifiPressed => {
                let Some(phone) = phone.filter(|p| !wireless::is_wireless_serial(&p.adb_id)) else {
                    self.set_status(true, "Select a USB-connected device first");
                    return (Task::none(), false);
                };
                let port = match self.tcpip_port.parse::<u16>() {
                    Ok(p) if p > 0 => p,
                    _ => {
                        self.set_status(true, "Invalid port");
                        return (Task::none(), false);
                    }
                };
                let serial = phone.adb_id.clone();
                return self.run(move || wireless::switch_to_wifi(&serial, port));
            }
            Message::Connected(res) => {
                self.busy = false;
                match res {
                    Ok(addr) => {
                        info!("[WIRELESS] Connected: {addr}");
                        self.reload_saved();
                        // mDNS serials aren't reachable by `adb connect` later; only keep IP:PORT.
                        if wireless::normalize_address(&addr, None).is_ok()
                            && !self.saved.contains(&addr)
                        {
                            Config::remember_wireless_device(&addr);
                            self.saved.push(addr.clone());
                        }
                        self.set_status(
                            false,
                            format!("Connected to {addr}. You can unplug the USB cable."),
                        );
                        return (Task::none(), true);
                    }
                    Err(e) => {
                        error!("[WIRELESS] {e}");
                        self.set_status(true, e);
                    }
                }
            }
            Message::Disconnected(res) => {
                self.busy = false;
                match res {
                    Ok(out) => self.set_status(false, out),
                    Err(e) => self.set_status(true, e),
                }
                return (Task::none(), true);
            }
        }
        (Task::none(), false)
    }

    /// Re-read remembered addresses (they may have been updated by the startup reconnect).
    pub fn reload_saved(&mut self) {
        self.saved = Config::load_configuration_file().wireless_devices;
    }

    fn set_status(&mut self, is_error: bool, msg: impl Into<String>) {
        self.status = Some((is_error, msg.into()));
    }

    /// Run a blocking wireless operation off the UI thread.
    fn run(
        &mut self,
        f: impl FnOnce() -> Result<String, String> + Send + 'static,
    ) -> (Task<Message>, bool) {
        if self.busy {
            return (Task::none(), false);
        }
        self.busy = true;
        self.set_status(false, "Working...");
        (Task::perform(async move { f() }, Message::Connected), false)
    }

    pub fn view(&self, phone: Option<&Phone>) -> Element<'_, Message, Theme, Renderer> {
        let status: Element<'_, Message, Theme, Renderer> = match &self.status {
            Some((true, msg)) => text(msg.as_str()).style(style::Text::Danger).into(),
            Some((false, msg)) => text(msg.as_str()).style(style::Text::Ok).into(),
            None => Space::new().height(0).into(),
        };

        let content = column![
            heading("Wireless debugging"),
            status,
            subheading("Pair with QR code (Android 11+)"),
            self.qr_container(),
            subheading("Pair with pairing code (Android 11+)"),
            self.pair_container(),
            subheading("Switch USB device to Wi-Fi (any Android version)"),
            self.tcpip_container(phone),
            subheading("Connect to IP address"),
            self.connect_container(),
            subheading("Remembered devices"),
            self.saved_container(),
        ]
        .width(Length::Fill)
        .spacing(15);

        container(scrollable(content))
            .padding(10)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn frame<'a>(
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
    ) -> Element<'a, Message, Theme, Renderer> {
        container(content)
            .padding(10)
            .width(Length::Fill)
            .style(style::Container::Frame)
            .into()
    }

    fn commentary(s: &str) -> Element<'_, Message, Theme, Renderer> {
        text(s).style(style::Text::Commentary).into()
    }

    fn qr_container(&self) -> Element<'_, Message, Theme, Renderer> {
        let body: Element<'_, Message, Theme, Renderer> = match &self.qr {
            Some((_, data)) => row![
                qr_code(data).cell_size(5),
                column![
                    Self::commentary(
                        "On the phone: Developer options → Wireless debugging → \
                         Pair device with QR code, then scan this code.\n\
                         The phone and this computer must be on the same network."
                    ),
                    button_secondary("Cancel").on_press(Message::CancelQr),
                ]
                .spacing(10),
            ]
            .spacing(20)
            .align_y(Alignment::Center)
            .into(),
            None => row![
                button_primary("Show QR code")
                    .on_press_maybe((!self.busy).then_some(Message::ShowQr)),
                Self::commentary("Fastest way: scan it from the phone's Wireless debugging screen"),
            ]
            .spacing(10)
            .align_y(Alignment::Center)
            .into(),
        };
        Self::frame(body)
    }

    fn pair_container(&self) -> Element<'_, Message, Theme, Renderer> {
        let can_pair = !self.busy && self.pair_code.len() == 6 && !self.pair_address.is_empty();
        Self::frame(
            column![
                Self::commentary(
                    "On the phone: Wireless debugging → Pair device with pairing code. \
                     Enter the IP address & port and the 6-digit code it shows."
                ),
                row![
                    text_input("192.168.1.23:41567", &self.pair_address)
                        .on_input(Message::PairAddressChanged)
                        .padding(6)
                        .width(220),
                    text_input("123456", &self.pair_code)
                        .on_input(Message::PairCodeChanged)
                        .on_submit_maybe(can_pair.then_some(Message::PairPressed))
                        .padding(6)
                        .width(100),
                    button_primary("Pair & connect")
                        .on_press_maybe(can_pair.then_some(Message::PairPressed)),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            ]
            .spacing(10),
        )
    }

    fn tcpip_container(&self, phone: Option<&Phone>) -> Element<'_, Message, Theme, Renderer> {
        let usb_phone =
            phone.filter(|p| !p.adb_id.is_empty() && !wireless::is_wireless_serial(&p.adb_id));
        let target = usb_phone.map_or_else(
            || "No USB device selected".to_string(),
            |p| format!("Device: {}", p.model),
        );
        Self::frame(
            column![
                Self::commentary(
                    "Connect the phone over USB once, then switch it to Wi-Fi. \
                     The setting is lost when the phone reboots."
                ),
                row![
                    text("Port"),
                    text_input("5555", &self.tcpip_port)
                        .on_input(Message::TcpipPortChanged)
                        .padding(6)
                        .width(80),
                    button_primary("Switch to Wi-Fi").on_press_maybe(
                        (!self.busy && usb_phone.is_some()).then_some(Message::SwitchToWifiPressed)
                    ),
                    Space::new().width(Length::Fill),
                    text(target).style(style::Text::Commentary),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            ]
            .spacing(10),
        )
    }

    fn connect_container(&self) -> Element<'_, Message, Theme, Renderer> {
        let can_connect = !self.busy && !self.connect_address.trim().is_empty();
        Self::frame(
            row![
                text_input("192.168.1.23:5555", &self.connect_address)
                    .on_input(Message::ConnectAddressChanged)
                    .on_submit_maybe(can_connect.then_some(Message::ConnectPressed))
                    .padding(6)
                    .width(220),
                button_primary("Connect")
                    .on_press_maybe(can_connect.then_some(Message::ConnectPressed)),
                Self::commentary("For devices already paired or switched to TCP/IP"),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
    }

    fn saved_container(&self) -> Element<'_, Message, Theme, Renderer> {
        if self.saved.is_empty() {
            return Self::frame(Self::commentary(
                "Devices you connect over Wi-Fi are remembered and reconnected on startup.",
            ));
        }
        let rows = self.saved.iter().fold(column![].spacing(8), |col, addr| {
            col.push(
                row![
                    text(addr.as_str()),
                    Space::new().width(Length::Fill),
                    button_secondary("Connect")
                        .on_press_maybe((!self.busy).then(|| Message::ConnectSaved(addr.clone()))),
                    button_secondary("Disconnect").on_press_maybe(
                        (!self.busy).then(|| Message::DisconnectSaved(addr.clone()))
                    ),
                    button_secondary("Forget")
                        .style(style::Button::UninstallPackage)
                        .on_press(Message::ForgetSaved(addr.clone())),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
        });
        Self::frame(rows)
    }
}
