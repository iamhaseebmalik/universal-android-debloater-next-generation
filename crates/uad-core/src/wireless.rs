//! Wireless ADB: pairing (Android 11+), connecting, and switching a
//! USB-connected device to legacy TCP/IP mode.
//!
//! Everything here is built on top of the thin wrappers in [`crate::adb`].

use crate::adb::{ACommand, MdnsService};
use log::{info, warn};
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Port used by `adb tcpip` when the user doesn't pick one.
pub const DEFAULT_TCPIP_PORT: u16 = 5555;

/// mDNS service type advertised by a phone showing the "Pair with QR code" dialog.
pub const PAIRING_SERVICE: &str = "_adb-tls-pairing._tcp";
/// mDNS service type advertised by a phone with Wireless debugging enabled.
pub const CONNECT_SERVICE: &str = "_adb-tls-connect._tcp";

/// Validate a user-typed address and return it as `host:port`.
///
/// - `host` may be an IPv4 address or a hostname.
/// - If the port is missing, `default_port` is appended (or an error is returned if `None`).
pub fn normalize_address(input: &str, default_port: Option<u16>) -> Result<String, String> {
    let input = input.trim();
    let (host, port) = match input.rsplit_once(':') {
        Some((h, p)) => {
            let port: u16 = p
                .parse()
                .ok()
                .filter(|&p| p != 0)
                .ok_or_else(|| format!("Invalid port: \"{p}\""))?;
            (h, port)
        }
        None => (
            input,
            default_port.ok_or("Missing port (expected IP:PORT)")?,
        ),
    };
    if host.is_empty()
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
    {
        return Err(format!("Invalid host: \"{host}\""));
    }
    Ok(format!("{host}:{port}"))
}

/// `true` if this ADB serial designates a device connected over the network
/// (either `host:port` or an mDNS `..._adb-tls-connect._tcp` instance).
#[must_use]
pub fn is_wireless_serial(serial: &str) -> bool {
    serial.contains(CONNECT_SERVICE) || normalize_address(serial, None).is_ok()
}

/// Pair with a device using the 6-digit code from
/// *Developer options → Wireless debugging → Pair device with pairing code*.
///
/// `address` is the `IP:PORT` shown in that same dialog
/// (it differs from the connection port).
pub fn pair(address: &str, code: &str) -> Result<String, String> {
    let address = normalize_address(address, None)?;
    let code = code.trim();
    if code.len() != 6 || !code.bytes().all(|b| b.is_ascii_digit()) {
        return Err("The pairing code must be 6 digits".to_string());
    }
    pair_raw(&address, code)
}

fn pair_raw(address: &str, code: &str) -> Result<String, String> {
    let out = ACommand::new().pair(address, code)?;
    if out.contains("Successfully paired") {
        info!("[WIRELESS] Paired with {address}");
        Ok(out)
    } else {
        Err(out)
    }
}

/// Connect to `address` (`IP[:PORT]`, port defaults to [`DEFAULT_TCPIP_PORT`]).
/// Returns the normalized `host:port` on success.
pub fn connect(address: &str) -> Result<String, String> {
    let address = normalize_address(address, Some(DEFAULT_TCPIP_PORT))?;
    let out = ACommand::new().connect(&address)?;
    // ADB returns exit-code 0 for "failed to connect to ..." too.
    if out.starts_with("connected to") || out.starts_with("already connected") {
        info!("[WIRELESS] {out}");
        Ok(address)
    } else {
        Err(out)
    }
}

/// Disconnect from a wireless device.
pub fn disconnect(address: &str) -> Result<String, String> {
    ACommand::new().disconnect(address)
}

fn host_of(address: &str) -> &str {
    address.rsplit_once(':').map_or(address, |(h, _)| h)
}

/// The [`CONNECT_SERVICE`] currently advertised over mDNS by the device at `ip`, if any.
fn find_connect_service(ip: &str) -> Option<MdnsService> {
    ACommand::new()
        .mdns_services()
        .unwrap_or_default()
        .into_iter()
        .find(|s| s.service_type == CONNECT_SERVICE && host_of(&s.host_port) == ip)
}

/// After a successful pairing, connect to the same device.
///
/// The connection port differs from the pairing port, so it is discovered via mDNS
/// ([`CONNECT_SERVICE`]). ADB often auto-connects to freshly paired devices by itself;
/// either way the device's current `IP:PORT` is returned.
pub fn connect_paired(pairing_address: &str, timeout: Duration) -> Result<String, String> {
    let ip = host_of(pairing_address);
    let start = std::time::Instant::now();
    loop {
        if let Some(svc) = find_connect_service(ip) {
            let devices = ACommand::new().devices().unwrap_or_default();
            let auto_connected = devices.iter().any(|(serial, stat)| {
                stat == "device" && (serial.starts_with(&svc.instance) || *serial == svc.host_port)
            });
            if auto_connected {
                return Ok(svc.host_port);
            }
            if let Ok(addr) = connect(&svc.host_port) {
                return Ok(addr);
            }
        }
        if start.elapsed() >= timeout {
            return Err(format!(
                "Paired, but couldn't find {ip} on the network. \
                 Enter the IP:PORT shown under \"Wireless debugging\" to connect."
            ));
        }
        thread::sleep(Duration::from_secs(1));
    }
}

/// Reconnect to a remembered address.
///
/// On Android 11+, the Wireless debugging port changes each time it's toggled,
/// so if the saved port is refused, look up the same IP's current port via mDNS.
/// Returns the address actually connected to (which may differ from `address`).
pub fn reconnect(address: &str) -> Result<String, String> {
    connect(address).or_else(|err| {
        let svc = find_connect_service(host_of(address)).ok_or(err)?;
        info!("[WIRELESS] {address} moved to {}", svc.host_port);
        connect(&svc.host_port)
    })
}

/// Try to reconnect to every saved address, in parallel.
/// Failures are only logged: devices may be simply switched off.
///
/// Returns `(old, new)` for each device found on a different port, so callers can
/// update what they remember.
#[must_use]
pub fn reconnect_all(addresses: &[String]) -> Vec<(String, String)> {
    thread::scope(|s| {
        let handles: Vec<_> = addresses
            .iter()
            .map(|addr| {
                s.spawn(move || match reconnect(addr) {
                    Ok(new) if new != *addr => Some((addr.clone(), new)),
                    Ok(_) => None,
                    Err(e) => {
                        warn!("[WIRELESS] Could not reconnect to {addr}: {e}");
                        None
                    }
                })
            })
            .collect();
        handles
            .into_iter()
            .filter_map(|h| h.join().ok().flatten())
            .collect()
    })
}

/// Extract the device's Wi-Fi IPv4 address from `ip route` output.
fn parse_ip_route(out: &str) -> Option<String> {
    let src_of = |ln: &str| {
        let mut toks = ln.split_ascii_whitespace();
        toks.by_ref().find(|&t| t == "src")?;
        toks.next().map(str::to_string)
    };
    // Prefer Wi-Fi interfaces, then fall back to anything that isn't cellular/loopback.
    out.lines()
        .filter(|ln| ln.contains(" dev wlan"))
        .find_map(src_of)
        .or_else(|| {
            out.lines()
                .filter(|ln| !ln.contains(" dev rmnet") && !ln.contains(" dev lo"))
                .find_map(src_of)
        })
}

/// Wi-Fi IPv4 address of a (USB-connected) device.
pub fn device_wifi_ip(serial: &str) -> Result<String, String> {
    let out = ACommand::new().shell(serial).raw("ip route")?;
    parse_ip_route(&out).ok_or_else(|| {
        "Couldn't find the device's Wi-Fi IP. Is it connected to the same network?".to_string()
    })
}

/// Legacy wireless mode (works on every Android version, needs USB once):
/// `adb tcpip <port>` then `adb connect <device-ip>:<port>`.
///
/// Returns the `host:port` the device is now reachable at.
/// The USB cable can be unplugged afterwards.
pub fn switch_to_wifi(serial: &str, port: u16) -> Result<String, String> {
    // Must be read before `tcpip`, which restarts adbd and drops the USB session for a moment.
    let ip = device_wifi_ip(serial)?;
    ACommand::new().tcpip(serial, port)?;
    let address = format!("{ip}:{port}");
    let mut last_err = String::new();
    for _ in 0..6 {
        thread::sleep(Duration::from_millis(700));
        match connect(&address) {
            Ok(a) => return Ok(a),
            Err(e) => last_err = e,
        }
    }
    Err(format!(
        "Device switched to TCP/IP but connecting failed: {last_err}"
    ))
}

/// Credentials for QR-code pairing (what Android Studio does).
///
/// The phone scans [`QrPairing::payload`], then advertises
/// a [`PAIRING_SERVICE`] mDNS service named [`QrPairing::name`];
/// we then run `adb pair` against it with [`QrPairing::password`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrPairing {
    pub name: String,
    pub password: String,
}

impl QrPairing {
    #[must_use]
    pub fn generate() -> Self {
        const ALPHABET: &[u8] = b"abcdefghijkmnpqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789";
        let mut rng = Rng::new();
        let mut pick = |n: usize| -> String {
            (0..n)
                .map(|_| {
                    #[expect(clippy::cast_possible_truncation, reason = "modulo a small len")]
                    let i = (rng.next() % ALPHABET.len() as u64) as usize;
                    char::from(ALPHABET[i])
                })
                .collect()
        };
        Self {
            name: format!("uadng-{}", pick(8)),
            password: pick(12),
        }
    }

    /// String to be encoded in the QR code. Format defined by AOSP
    /// (`WIFI:` URI scheme, with `T:ADB`).
    #[must_use]
    pub fn payload(&self) -> String {
        format!("WIFI:T:ADB;S:{};P:{};;", self.name, self.password)
    }

    /// Look for the phone that scanned our QR code. `Ok(None)` = not yet.
    pub fn find_device(&self) -> Result<Option<String>, String> {
        Ok(ACommand::new()
            .mdns_services()?
            .into_iter()
            .find(|s| s.service_type == PAIRING_SERVICE && s.instance == self.name)
            .map(|s| s.host_port))
    }

    /// Wait (up to `timeout`) for the phone to scan the QR code, then pair with it.
    /// Returns the address of the paired device.
    pub fn wait_and_pair(&self, timeout: Duration) -> Result<String, String> {
        let start = std::time::Instant::now();
        while start.elapsed() < timeout {
            if let Some(addr) = self.find_device()? {
                pair_raw(&addr, &self.password)?;
                return Ok(addr);
            }
            thread::sleep(Duration::from_secs(1));
        }
        Err("Timed out waiting for the phone to scan the QR code".to_string())
    }
}

/// Small non-cryptographic PRNG seeded from the OS-randomized `RandomState`.
/// Good enough for a short-lived, LAN-only pairing password; avoids a `rand` dependency.
struct Rng(u64);
impl Rng {
    fn new() -> Self {
        let mut h = RandomState::new().build_hasher();
        h.write_u128(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos()),
        );
        Self(h.finish() | 1)
    }
    /// xorshift64*
    const fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_normalization() {
        assert_eq!(
            normalize_address(" 192.168.1.5 ", Some(5555)).unwrap(),
            "192.168.1.5:5555"
        );
        assert_eq!(
            normalize_address("192.168.1.5:37000", Some(5555)).unwrap(),
            "192.168.1.5:37000"
        );
        assert_eq!(
            normalize_address("pixel.lan:40000", None).unwrap(),
            "pixel.lan:40000"
        );
        assert!(normalize_address("192.168.1.5", None).is_err());
        assert!(normalize_address("192.168.1.5:0", None).is_err());
        assert!(normalize_address("192.168.1.5:99999", None).is_err());
        assert!(normalize_address(":5555", None).is_err());
        assert!(normalize_address("evil host;rm:5555", None).is_err());
    }

    #[test]
    fn wireless_serials() {
        assert!(is_wireless_serial("192.168.1.5:5555"));
        assert!(is_wireless_serial(
            "adb-R58M1234-AbCdEf._adb-tls-connect._tcp"
        ));
        assert!(!is_wireless_serial("R58M1234ABC"));
        assert!(!is_wireless_serial("emulator-5554"));
    }

    #[test]
    fn pair_rejects_bad_codes() {
        assert!(pair("192.168.1.5:40000", "12345").is_err());
        assert!(pair("192.168.1.5:40000", "abcdef").is_err());
        assert!(pair("192.168.1.5", "123456").is_err());
    }

    #[test]
    fn ip_route_parsing() {
        let out = concat!(
            "10.12.0.0/16 dev rmnet_data1 proto kernel scope link src 10.12.4.4\n",
            "192.168.1.0/24 dev wlan0 proto kernel scope link src 192.168.1.23\n",
        );
        assert_eq!(parse_ip_route(out).as_deref(), Some("192.168.1.23"));
        assert_eq!(
            parse_ip_route("10.0.0.0/8 dev eth0 proto kernel scope link src 10.0.0.9").as_deref(),
            Some("10.0.0.9")
        );
        assert_eq!(
            parse_ip_route("10.12.0.0/16 dev rmnet_data1 proto kernel scope link src 10.12.4.4"),
            None
        );
        assert_eq!(parse_ip_route(""), None);
    }

    #[test]
    fn qr_pairing_payload() {
        let a = QrPairing::generate();
        let b = QrPairing::generate();
        assert_ne!(a, b);
        assert!(a.name.starts_with("uadng-"));
        assert_eq!(a.password.len(), 12);
        assert_eq!(
            a.payload(),
            format!("WIFI:T:ADB;S:{};P:{};;", a.name, a.password)
        );
    }
}
