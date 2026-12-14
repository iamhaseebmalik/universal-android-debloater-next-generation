#![deny(clippy::unwrap_used)]

//! This module is intended to group everything that's "intrinsic" of ADB.
//!
//! Following the design philosophy of most of Rust `std`,
//! `*Command` are intended to be "thin wrappers" (low-overhead abstractions)
//! around the ADB CLI or `adb_client`
//! ([in the future](https://github.com/Universal-Debloater-Alliance/universal-android-debloater-next-generation/issues/700) ),
//! which implies:
//! - no "magic"
//! - no custom commands
//! - no chaining ("piping") of existing commands
//!
//! This guarantees a 1-to-1 mapping between methods and cmds,
//! thereby reducing surprises such as:
//! - Non-atomic operations: consider what happens if a pack changes state
//!   in the middle of listing enabled and disabled packs!
//! - Non-standard semantics: what would happen if a new ADB version
//!   supports a feature we already defined,
//!   but has _slightly_ different behavior?
//!
//! Despite being "low-level", we can still "have cake and eat it too";
//! After all, what's the point of an abstraction if it doesn't come with goodies?:
//! We can reserve some artistic license, such as:
//! - pre-parsing or validanting output, to provide types with invariants
//! - strongly-typed rather than "stringly-typed" APIs
//! - nicer IDE support
//! - compile-time prevention of malformed cmds
//! - implicit enforcement of a narrow set of operations
//!
//! About that last point, if there's ever a need for an ADB feature
//! which these APIs don't expose,
//! please, **PLEASE** refrain from falling-back to any `Command`-like API.
//! Rather, please extend these APIs in a consistent way.
//!
//! Thank you! ❤️
//!
//! For comprehensive info about ADB,
//! [see this](https://android.googlesource.com/platform/packages/modules/adb/+/refs/heads/master/docs/)

use std::rc::Rc;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use crate::utils::is_all_w_c;
use log::{error, info, warn};

/// Convert ADB output bytes to a trimmed UTF-8 string.
/// Uses lossy conversion to prevent panics on non-UTF8 output from certain OEMs.
#[must_use]
pub fn to_trimmed_utf8(v: &[u8]) -> String {
    String::from_utf8_lossy(v).trim_end().to_string()
}

#[cfg(debug_assertions)]
#[must_use]
fn is_version_triple(s: &str) -> bool {
    let mut components = s.split('.');
    for _ in 0..3 {
        if !components
            .next()
            .is_some_and(|comp| comp.as_bytes().iter().all(u8::is_ascii_digit))
        {
            return false;
        }
    }
    components.next().is_none()
}

/// Builder object for an Android Debug Bridge CLI command,
/// using the type-state and new-type patterns.
///
/// This is not intended to model the entire ADB API.
/// It only models the subset that concerns UADNG.
///
/// [More info here](https://developer.android.com/tools/adb)
#[derive(Debug)]
pub struct ACommand(std::process::Command);
impl ACommand {
    /// `adb` command builder
    #[must_use]
    pub fn new() -> Self {
        Self(std::process::Command::new("adb"))
    }

    /// `shell` sub-command builder.
    ///
    /// If `device_serial` is empty, it lets ADB choose the default device.
    #[must_use]
    pub fn shell<S: AsRef<str>>(mut self, device_serial: S) -> ShellCommand {
        let serial = device_serial.as_ref();
        if !serial.is_empty() {
            self.0.args(["-s", serial]);
        }
        self.0.arg("shell");
        ShellCommand(self)
    }

    /// Header-less list of attached devices (as serials) and their statuses:
    /// - USB
    /// - TCP/IP: WIFI, Ethernet, etc...
    /// - Local emulators
    ///
    /// Status can be (but not limited to):
    /// - "unauthorized"
    /// - "device"
    pub fn devices(mut self) -> Result<Vec<(String, String)>, String> {
        self.0.arg("devices");
        Ok(self
            .run()?
            .lines()
            .skip(1) // header
            .filter_map(|dev_stat| {
                // True on Linux,
                // no matter if ADB is piped or connected to terminal.
                // Skip anything else (blank lines, daemon chatter).
                let tab_idx = dev_stat.find('\t')?;
                Some((
                    // serial
                    dev_stat[..tab_idx].to_string(),
                    // status
                    dev_stat[(tab_idx + 1)..].to_string(),
                ))
            })
            .collect())
    }

    /// `pair <host>:<port> <code>` sub-command (Android 11+ Wireless debugging).
    ///
    /// Note: ADB may exit with `0` even when pairing failed,
    /// so the raw output is returned for the caller to validate.
    pub fn pair(mut self, host_port: &str, code: &str) -> Result<String, String> {
        self.0.args(["pair", host_port, code]);
        self.run()
    }

    /// `connect <host>[:<port>]` sub-command.
    ///
    /// Note: ADB exits with `0` even when it "failed to connect",
    /// so the raw output is returned for the caller to validate.
    pub fn connect(mut self, host_port: &str) -> Result<String, String> {
        self.0.args(["connect", host_port]);
        self.run()
    }

    /// `disconnect <host>[:<port>]` sub-command.
    pub fn disconnect(mut self, host_port: &str) -> Result<String, String> {
        self.0.args(["disconnect", host_port]);
        self.run()
    }

    /// `tcpip <port>` sub-command: restarts `adbd` on the device
    /// listening on TCP `port` (legacy wireless mode, any Android version).
    ///
    /// If `device_serial` is empty, it lets ADB choose the default device.
    pub fn tcpip<S: AsRef<str>>(mut self, device_serial: S, port: u16) -> Result<String, String> {
        let serial = device_serial.as_ref();
        if !serial.is_empty() {
            self.0.args(["-s", serial]);
        }
        self.0.args(["tcpip", &port.to_string()]);
        self.run()
    }

    /// `mdns services` sub-command, parsed into `(instance, service_type, host_port)`.
    ///
    /// ## Format
    /// Tab-separated columns (shown here with spaces):
    /// ```txt
    /// List of discovered mdns services
    /// adb-R58M1234-AbCdEf  _adb-tls-connect._tcp  192.168.1.23:37023
    /// uadng-1a2b3c         _adb-tls-pairing._tcp  192.168.1.23:41567
    /// ```
    /// Older ADB versions append a trailing `.` to the service type.
    pub fn mdns_services(mut self) -> Result<Vec<MdnsService>, String> {
        self.0.args(["mdns", "services"]);
        Ok(parse_mdns_services(&self.run()?))
    }

    /// `version` sub-command
    ///
    /// ## Format
    /// This is just a sample,
    /// we don't know which guarantees are stable (yet):
    /// ```txt
    /// Android Debug Bridge version 1.0.41
    /// Version 34.0.5-debian
    /// Installed as /usr/lib/android-sdk/platform-tools/adb
    /// Running on Linux 6.12.12-amd64 (x86_64)
    /// ```
    ///
    /// The expected format should be like:
    /// ```txt
    /// Android Debug Bridge version <num>.<num>.<num>
    /// Version <num>.<num>.<num>-<no spaces>
    /// Installed as <ANDROID_SDK_HOME>/platform-tools/adb[.exe]
    /// Running on <OS/kernel version> (<CPU arch>)
    /// ```
    #[expect(clippy::panic_in_result_fn, reason = "Assertions are fine")]
    pub fn version(mut self) -> Result<String, String> {
        self.0.arg("version");
        let out = self.run()?;

        #[cfg(debug_assertions)]
        {
            const ADBV: &str = "Android Debug Bridge version ";
            const V: &str = "Version ";

            let mut lns = out.lines();

            assert!(
                lns.next()
                    .is_some_and(|ln| ln.starts_with(ADBV) && is_version_triple(&ln[ADBV.len()..]))
            );
            assert!(lns.next().is_some_and(|ln| ln.starts_with(V)
                && is_version_triple(&ln[V.len()..ln.find('-').unwrap_or(ln.len())])));
            // missing test for valid path
            assert!(lns.next().is_some_and(|ln| ln.starts_with("Installed as ")
                && (ln.ends_with("adb") || ln.ends_with("adb.exe"))));
            // missing test for x86/ARM (both 64b)
            assert!(lns.next().is_some_and(|ln| ln.starts_with("Running on ")));
            if lns.next().is_some() {
                unreachable!("Expected < 5 lines")
            }
        }

        Ok(out)
    }

    /// General executor
    fn run(self) -> Result<String, String> {
        let mut cmd = self.0;
        #[cfg(target_os = "windows")]
        let cmd = cmd.creation_flags(0x0800_0000); // do not open a cmd window

        info!(
            "Ran command: adb {}",
            cmd.get_args()
                .map(|s| s.to_str().unwrap_or_else(|| unreachable!()))
                .collect::<Vec<_>>()
                .join(" ")
        );
        match cmd.output() {
            Err(e) => {
                error!("ADB: {e}");
                Err("Cannot run ADB, likely not found".to_string())
            }
            Ok(o) => {
                let stdout = to_trimmed_utf8(&o.stdout);
                if o.status.success() {
                    Ok(stdout)
                } else {
                    let stderr = to_trimmed_utf8(&o.stderr);
                    // ADB does really weird things:
                    // Some errors are not redirected to `stderr`
                    let err = if stdout.is_empty() { stderr } else { stdout };
                    Err(err)
                }
            }
        }
    }
}

/// A service advertised over mDNS and seen by the ADB server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MdnsService {
    /// Service instance name, e.g. `adb-R58M1234-AbCdEf`
    pub instance: String,
    /// e.g. `_adb-tls-pairing._tcp` or `_adb-tls-connect._tcp` (no trailing dot)
    pub service_type: String,
    /// `<ip>:<port>`
    pub host_port: String,
}

fn parse_mdns_services(out: &str) -> Vec<MdnsService> {
    out.lines()
        .filter_map(|ln| {
            let mut cols = ln.split('\t').map(str::trim).filter(|c| !c.is_empty());
            let instance = cols.next()?;
            let service_type = cols.next()?.trim_end_matches('.');
            let host_port = cols.next()?;
            if !service_type.starts_with('_') || !host_port.contains(':') {
                return None;
            }
            Some(MdnsService {
                instance: instance.to_string(),
                service_type: service_type.to_string(),
                host_port: host_port.to_string(),
            })
        })
        .collect()
}

impl Default for ACommand {
    fn default() -> Self {
        Self::new()
    }
}

/// Builder object for a command that runs on the device's default `sh` implementation.
/// Typically MKSH, but could be Ash.
///
/// [More info](https://chromium.googlesource.com/aosp/platform/system/core/+/refs/heads/upstream/shell_and_utilities).
#[derive(Debug)]
pub struct ShellCommand(ACommand);
impl ShellCommand {
    /// `pm` command builder
    pub fn pm(mut self) -> PmCommand {
        self.0.0.arg("pm");
        PmCommand(self)
    }
    /// Query a device property value, by its key.
    /// These can be of any type:
    /// - `boolean`
    /// - `int`
    /// - chars
    /// - etc...
    ///
    /// So to avoid lossy conversions, we return strs
    pub fn getprop(mut self, key: &str) -> Result<String, String> {
        self.0.0.args(["getprop", key]);
        self.0.run()
    }
    /// Reboots device
    pub fn reboot(mut self) -> Result<String, String> {
        self.0.0.arg("reboot");
        self.0.run()
    }

    /// Reboots the device into a specific mode.
    ///
    /// `target` is one of `recovery`, `bootloader`, `download`, `fastboot`,
    /// `sideload`, or empty for a normal reboot. Only a fixed allow-list is
    /// accepted, so the value can never inject extra shell arguments.
    pub fn reboot_to(mut self, target: RebootTarget) -> Result<String, String> {
        self.0.0.arg("reboot");
        if let Some(arg) = target.arg() {
            self.0.0.arg(arg);
        }
        self.0.run()
    }

    /// Execute an arbitrary shell action string on the device's default shell.
    /// The action string is passed as a single argument to `adb shell` and
    /// interpreted by the remote shell (which splits on spaces).
    pub fn raw(mut self, action: &str) -> Result<String, String> {
        self.0.0.arg(action);
        self.0.run()
    }
}

/// A target boot mode for [`ShellCommand::reboot_to`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RebootTarget {
    /// Normal reboot back to Android.
    System,
    /// Recovery mode (stock or custom recovery).
    Recovery,
    /// Bootloader / fastboot mode.
    Bootloader,
    /// Download / Odin mode (Samsung and some others).
    Download,
}

impl RebootTarget {
    /// The `adb reboot` argument, or `None` for a normal reboot.
    #[must_use]
    pub const fn arg(self) -> Option<&'static str> {
        match self {
            Self::System => None,
            Self::Recovery => Some("recovery"),
            Self::Bootloader => Some("bootloader"),
            Self::Download => Some("download"),
        }
    }

    /// Short label for the UI.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Recovery => "Recovery",
            Self::Bootloader => "Bootloader",
            Self::Download => "Download",
        }
    }
}

#[must_use]
pub const fn is_pkg_component(s: &[u8]) -> bool {
    if s.is_empty() {
        return false;
    }
    s[0].is_ascii_alphabetic()
        && if s.len() > 1 {
            is_all_w_c(s.split_at(1).1)
        } else {
            true
        }
}

/// String with the invariant of being a valid package-name.
/// See [`PackageId::new`] for validation details.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PackageId(Rc<str>);
impl PackageId {
    /// Creates a package-ID if it's `"android"` or valid according to:
    /// - <https://developer.android.com/guide/topics/manifest/manifest-element.html#package>
    /// - <https://developer.android.com/build/configure-app-module#set-application-id>
    #[must_use]
    pub fn new(p_id: &str) -> Option<Self> {
        if p_id == "android" {
            return Some(Self(p_id.into()));
        }
        let mut components = p_id.split('.');
        for _ in 0..2 {
            if !components
                .next()
                .is_some_and(|comp| is_pkg_component(comp.as_bytes()))
            {
                return None;
            }
        }
        if components.all(|comp| is_pkg_component(comp.as_bytes())) {
            Some(Self(p_id.into()))
        } else {
            None
        }
    }
}

/// `pm list packages` flag/state/type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PmListPacksFlag {
    /// `-u`, not to be confused with `-a`
    IncludeUninstalled,
    /// `-e`
    OnlyEnabled,
    /// `-d`
    OnlyDisabled,
}
impl PmListPacksFlag {
    // is there a trait for this?
    fn to_str(self) -> &'static str {
        match self {
            Self::IncludeUninstalled => "-u",
            Self::OnlyEnabled => "-e",
            Self::OnlyDisabled => "-d",
        }
    }
}
#[expect(clippy::to_string_trait_impl, reason = "This is not user-facing")]
impl ToString for PmListPacksFlag {
    fn to_string(&self) -> String {
        self.to_str().to_string()
    }
}

const PACK_PREFIX: &str = "package:";

fn parse_package_list(pack_ls: &str) -> Vec<String> {
    pack_ls
        .lines()
        .filter_map(|p_ln| {
            debug_assert!(p_ln.starts_with(PACK_PREFIX));
            // `.lines()` handles CRLF; older ADB output may contain extra `\r`s.
            let p = p_ln[PACK_PREFIX.len()..].trim_end_matches('\r');
            if PackageId::new(p).is_some() {
                Some(String::from(p))
            } else {
                warn!("skipping nonstandard package name: {p:?}");
                None
            }
        })
        .collect()
}

pub const PM_CLEAR_PACK: &str = "pm clear";

/// Builder object for an Android Package Manager command.
/// <https://developer.android.com/tools/adb#pm>
#[derive(Debug)]
#[must_use]
pub struct PmCommand(ShellCommand);
impl PmCommand {
    /// `list packages -s` sub-command, [`PACK_PREFIX`] stripped from each element.
    ///
    /// `Ok` variant:
    /// - isn't 100% guaranteed to contain valid pack-IDs
    ///   but you can assume it does (except in `unsafe {}` blocks)
    /// - isn't sorted
    /// - duplicates never _seem_ to happen, but don't assume uniqueness
    pub fn list_packages_sys(
        mut self,
        f: Option<PmListPacksFlag>,
        user_id: Option<u16>,
    ) -> Result<Vec<String>, String> {
        let cmd = &mut self.0.0.0;

        cmd.args(["list", "packages", "-s"]);
        if let Some(s) = f {
            cmd.arg(s.to_str());
        }
        if let Some(u) = user_id {
            cmd.arg("--user");
            cmd.arg(u.to_string());
        }

        self.0.0.run().map(|pack_ls| parse_package_list(&pack_ls))
    }

    /// `list users` sub-command, deserialized/parsed.
    ///
    /// - <https://source.android.com/docs/devices/admin/multi-user-testing>
    /// - <https://stackoverflow.com/questions/37495126/android-get-list-of-users-and-profile-name>
    pub fn list_users(mut self) -> Result<Box<[UserInfo]>, String> {
        self.0.0.0.args(["list", "users"]);
        Ok(self
            .0
            .0
            .run()?
            .lines()
            .skip(1) // omit header
            .map(|ln| {
                // this could be optimized by making more API-stability assumptions
                let ln = ln.trim_ascii_start();
                let ln = ln.strip_prefix("UserInfo").unwrap_or(ln).trim_ascii_start();
                let ln = ln.strip_prefix('{').unwrap_or(ln).trim_ascii();
                //let run;
                let ln = if let Some(l) = ln.strip_suffix("running") {
                    //run = true;
                    l.trim_ascii_end()
                } else {
                    //run = false;
                    ln
                };
                let ln = ln.strip_suffix('}').unwrap_or(ln).trim_ascii_end();
                // https://android.googlesource.com/platform/frameworks/base/+/refs/heads/main/core/java/android/content/pm/UserInfo.java
                // The format looks stable today, but google may change it in future Android versions
                // (and very old Androids might differ). Keep parsing defensive.
                // Expected shape: "UserInfo{<id>:<name>:<flags>}[ running]"

                let mut comps = ln.split(':');

                let id = comps
                    .next()
                    .expect("There must be at least 1 ':'-separated component")
                    .parse()
                    .expect("string assumed to be UID numeral");
                //let name = comps
                //    .next()
                //    .expect("There must be at least 2 ':'-separated components. 2nd is user-name");
                //let flags = u32::from_str_radix(
                //    comps.next().expect(
                //        "There must be at least 3 ':'-separated components. 3rd is user bit-flags",
                //    ),
                //    16,
                //)
                //.expect("string assumed to be hexadecimal bit-flags");
                UserInfo {
                    id,
                    //name: name.into(),
                    //flags,
                    //running: run,
                }
            })
            .collect())
    }
}

/// Mirror of AOSP `UserInfo` Java Class, with an extra field
#[derive(Debug, Clone)]
pub struct UserInfo {
    id: u16,
    //name: Box<str>,
    //flags: u32,
    //running: bool,
}
impl UserInfo {
    #[must_use]
    pub const fn get_id(&self) -> u16 {
        self.id
    }
    /*
    /// Check if the user was logged-in at the time `pm list users` was invoked
    #[must_use]
    #[allow(dead_code, reason = "Currently unused by UI; kept for future features")]
    pub const fn was_running(&self) -> bool {
        self.running
    }
    */
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_list_lf_and_crlf() {
        for newline in ["\n", "\r\n"] {
            let output =
                format!("package:android{newline}package:com.android.MtpApplication{newline}");
            assert_eq!(
                parse_package_list(&output),
                ["android", "com.android.MtpApplication"]
            );
        }
    }

    #[test]
    fn package_list_extra_carriage_returns() {
        let output = "package:android\r\r\npackage:com.android.MtpApplication\r\r\n";
        assert_eq!(
            parse_package_list(&to_trimmed_utf8(output.as_bytes())),
            ["android", "com.android.MtpApplication"]
        );
    }

    #[test]
    fn package_list_without_final_newline() {
        for output in ["package:com.example", "package:com.example\r"] {
            assert_eq!(parse_package_list(output), ["com.example"]);
        }
        assert_eq!(parse_package_list(""), Vec::<String>::new());
    }

    #[test]
    fn package_list_rejects_invalid_ids() {
        let output = concat!(
            "package:com..example\n",
            "package:com.example withspace\n",
            "package:com.example \n",
            "package:com.example\t\n",
            "package:com.example\u{a0}\n",
            "package:com.example\n",
        );
        assert_eq!(parse_package_list(output), ["com.example"]);
    }

    #[test]
    fn mdns_services_parsing() {
        let out = concat!(
            "List of discovered mdns services\n",
            "adb-R58M1234-AbCdEf\t_adb-tls-connect._tcp\t192.168.1.23:37023\n",
            "uadng-1a2b3c\t_adb-tls-pairing._tcp.\t192.168.1.23:41567\n",
            "garbage line\n",
        );
        let svcs = parse_mdns_services(out);
        assert_eq!(svcs.len(), 2);
        assert_eq!(svcs[0].service_type, "_adb-tls-connect._tcp");
        assert_eq!(svcs[1].instance, "uadng-1a2b3c");
        assert_eq!(svcs[1].service_type, "_adb-tls-pairing._tcp");
        assert_eq!(svcs[1].host_port, "192.168.1.23:41567");
        assert_eq!(parse_mdns_services(""), []);
    }

    #[test]
    fn invalid_pack_ids() {
        for p_id in [
            "",
            "   ",
            ".",
            "nodots",
            "com..example",
            "net.hello.",
            "org.0example",
            "org._foobar",
            "the.🎂.is.a.lie",
            "EXCLAMATION!!!!",
        ] {
            assert_eq!(PackageId::new(p_id), None);
        }
    }

    #[test]
    fn valid_pack_ids() {
        for p_id in [
            "A.a",
            "x.X",
            "org.example",
            "net.hello",
            "uwu.owo",
            "Am0Gu5.Zuz",
            "net.net.net.net.net.net.net.net.net.net.net",
            "com.github.w1nst0n",
            "this_.String_.is_.not_.real_",
        ] {
            assert_ne!(PackageId::new(p_id), None);
        }
    }
}
