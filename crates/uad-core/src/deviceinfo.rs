//! Read-only device information, gathered over ADB (no root).
//!
//! One `getprop` dump plus a few `dumpsys`/`wm`/`df` calls are parsed into a
//! flat list of labelled sections for display. Nothing here changes the device.

use crate::adb::ACommand;
use std::collections::HashMap;

/// A group of `(label, value)` rows, e.g. "Build" or "Battery".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub title: &'static str,
    pub rows: Vec<(&'static str, String)>,
}

impl Section {
    fn new(title: &'static str) -> Self {
        Self {
            title,
            rows: vec![],
        }
    }
    /// Push a row unless the value is empty.
    fn push(&mut self, label: &'static str, value: impl Into<String>) {
        let value = value.into();
        if !value.trim().is_empty() {
            self.rows.push((label, value.trim().to_string()));
        }
    }
    fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Parse the `[key]: [value]` lines that `getprop` prints into a map.
#[must_use]
pub fn parse_getprop(out: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in out.lines() {
        if let Some((k, v)) = line.split_once("]: [") {
            let key = k.trim_start().trim_start_matches('[');
            let value = v.strip_suffix(']').unwrap_or(v);
            if !key.is_empty() && !value.is_empty() {
                map.insert(key.to_string(), value.to_string());
            }
        }
    }
    map
}

/// Describe the verified-boot / bootloader-lock state in plain words.
#[must_use]
pub fn bootloader_state<S: std::hash::BuildHasher>(
    props: &HashMap<String, String, S>,
) -> Option<String> {
    let verified = props.get("ro.boot.verifiedbootstate").map(String::as_str);
    let locked = props
        .get("ro.boot.flash.locked")
        .or_else(|| props.get("ro.boot.vbmeta.device_state"))
        .map(String::as_str);
    match (locked, verified) {
        (Some("1" | "locked"), _) | (_, Some("green")) => Some("Locked".to_string()),
        (Some("0" | "unlocked"), _) | (_, Some("orange" | "yellow" | "red")) => {
            Some("Unlocked".to_string())
        }
        _ => None,
    }
}

/// Parse `dumpsys battery` into a few friendly rows.
#[must_use]
pub fn parse_battery(out: &str) -> Vec<(&'static str, String)> {
    let mut map = HashMap::new();
    for line in out.lines() {
        if let Some((k, v)) = line.split_once(':') {
            map.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    let mut rows = vec![];
    if let Some(level) = map.get("level") {
        let charging = matches!(map.get("status").map(String::as_str), Some("2"))
            || map.get("AC powered").map(String::as_str) == Some("true")
            || map.get("USB powered").map(String::as_str) == Some("true");
        let suffix = if charging { "% (charging)" } else { "%" };
        rows.push(("Level", format!("{level}{suffix}")));
    }
    if let Some(health) = map.get("health").and_then(|h| battery_health(h)) {
        rows.push(("Health", health.to_string()));
    }
    if let Some(temp) = map.get("temperature").and_then(|t| t.parse::<i32>().ok()) {
        // dumpsys reports tenths of a degree Celsius
        rows.push(("Temperature", format!("{:.1} °C", f64::from(temp) / 10.0)));
    }
    if let Some(tech) = map.get("technology") {
        rows.push(("Technology", tech.clone()));
    }
    rows
}

fn battery_health(code: &str) -> Option<&'static str> {
    Some(match code {
        "2" => "Good",
        "3" => "Overheat",
        "4" => "Dead",
        "5" => "Over voltage",
        "6" => "Unspecified failure",
        "7" => "Cold",
        _ => return None,
    })
}

/// Parse `df` output for a mount point into a `used / total` human string.
#[must_use]
pub fn parse_df(out: &str) -> Option<String> {
    // Data line: Filesystem 1K-blocks Used Available Use% Mounted
    let line = out.lines().find(|l| {
        let f = l.split_whitespace().next().unwrap_or_default();
        f.starts_with("/dev") || f.contains("emulated") || f.starts_with("/data")
    })?;
    let cols: Vec<&str> = line.split_whitespace().collect();
    // Account for a wrapped first column where the filesystem is on its own line.
    let nums: Vec<u64> = cols.iter().filter_map(|c| c.parse::<u64>().ok()).collect();
    if nums.len() >= 2 {
        let total = nums[0];
        let used = nums[1];
        Some(format!("{} used of {}", human_kib(used), human_kib(total)))
    } else {
        None
    }
}

/// Format a count of 1-KiB blocks as GB/MB.
#[allow(
    clippy::cast_precision_loss,
    reason = "storage sizes never approach 2^52 KiB"
)]
fn human_kib(kib: u64) -> String {
    let bytes = kib as f64 * 1024.0;
    let gb = bytes / 1_000_000_000.0;
    if gb >= 1.0 {
        format!("{gb:.1} GB")
    } else {
        format!("{:.0} MB", bytes / 1_000_000.0)
    }
}

fn shell(serial: &str, action: &str) -> String {
    ACommand::new()
        .shell(serial)
        .raw(action)
        .unwrap_or_default()
}

/// Gather everything into display sections. Missing data is simply skipped.
#[must_use]
pub fn collect(serial: &str) -> Vec<Section> {
    let props = parse_getprop(&shell(serial, "getprop"));
    let get = |k: &str| props.get(k).cloned().unwrap_or_default();
    let first = |keys: &[&str]| {
        keys.iter()
            .find_map(|k| props.get(*k).cloned())
            .unwrap_or_default()
    };

    let mut sections = vec![];

    let mut device = Section::new("Device");
    device.push(
        "Model",
        first(&["ro.product.model", "ro.product.vendor.model"]),
    );
    device.push(
        "Manufacturer",
        first(&["ro.product.manufacturer", "ro.product.brand"]),
    );
    device.push("Codename", get("ro.product.device"));
    sections.push(device);

    let mut os = Section::new("Android");
    os.push("Version", get("ro.build.version.release"));
    os.push("API level", get("ro.build.version.sdk"));
    os.push("Security patch", get("ro.build.version.security_patch"));
    os.push("Build", first(&["ro.build.display.id", "ro.build.id"]));
    sections.push(os);

    let mut hw = Section::new("Hardware");
    hw.push(
        "Chipset",
        first(&[
            "ro.soc.model",
            "ro.board.platform",
            "ro.hardware",
            "ro.chipname",
        ]),
    );
    hw.push("CPU ABI", get("ro.product.cpu.abi"));
    let screen = shell(serial, "wm size");
    hw.push("Screen", screen_size(&screen));
    sections.push(hw);

    let mut security = Section::new("Security");
    if let Some(state) = bootloader_state(&props) {
        security.push("Bootloader", state);
    }
    security.push("Encryption", encryption_state(&get("ro.crypto.state")));
    let enforce = shell(serial, "getenforce");
    security.push("SELinux", enforce);
    sections.push(security);

    let battery = parse_battery(&shell(serial, "dumpsys battery"));
    if !battery.is_empty() {
        sections.push(Section {
            title: "Battery",
            rows: battery,
        });
    }

    if let Some(storage) = parse_df(&shell(serial, "df /data")) {
        let mut s = Section::new("Storage");
        s.push("Data partition", storage);
        sections.push(s);
    }

    sections.retain(|s| !s.is_empty());
    sections
}

fn encryption_state(raw: &str) -> String {
    match raw.trim() {
        "encrypted" => "Encrypted".to_string(),
        "unencrypted" => "Not encrypted".to_string(),
        other => other.to_string(),
    }
}

/// Turn `Physical size: 1080x2340` into `1080 × 2340`.
fn screen_size(out: &str) -> String {
    out.lines()
        .find_map(|l| l.split_once(':').map(|(_, v)| v.trim()))
        .map_or_else(String::new, |v| v.replace('x', " × "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn getprop_parsing() {
        let out = "[ro.product.model]: [SM-S911B]\n\
                   [ro.build.version.sdk]: [34]\n\
                   [empty]: []\n\
                   garbage line\n\
                   [ro.boot.flash.locked]: [1]";
        let map = parse_getprop(out);
        assert_eq!(map.get("ro.product.model").unwrap(), "SM-S911B");
        assert_eq!(map.get("ro.build.version.sdk").unwrap(), "34");
        assert!(!map.contains_key("empty"));
        assert_eq!(bootloader_state(&map).as_deref(), Some("Locked"));
    }

    #[test]
    fn bootloader_states() {
        let mut m = HashMap::new();
        assert_eq!(bootloader_state(&m), None);
        m.insert("ro.boot.verifiedbootstate".into(), "orange".into());
        assert_eq!(bootloader_state(&m).as_deref(), Some("Unlocked"));
        m.insert("ro.boot.flash.locked".into(), "1".into());
        assert_eq!(bootloader_state(&m).as_deref(), Some("Locked"));
    }

    #[test]
    fn battery_parsing() {
        let out = "Current Battery Service state:\n  \
                   AC powered: false\n  USB powered: true\n  \
                   status: 2\n  health: 2\n  level: 87\n  \
                   temperature: 305\n  technology: Li-ion";
        let rows = parse_battery(out);
        assert_eq!(rows[0], ("Level", "87% (charging)".to_string()));
        assert_eq!(rows[1], ("Health", "Good".to_string()));
        assert_eq!(rows[2], ("Temperature", "30.5 °C".to_string()));
        assert_eq!(rows[3], ("Technology", "Li-ion".to_string()));
    }

    #[test]
    fn battery_not_charging() {
        let out = "status: 3\n level: 50\n AC powered: false\n USB powered: false";
        let rows = parse_battery(out);
        assert_eq!(rows[0], ("Level", "50%".to_string()));
    }

    #[test]
    fn df_parsing() {
        let out = "Filesystem     1K-blocks     Used Available Use% Mounted on\n\
                   /dev/block/dm-5 110000000 40000000  70000000  37% /data";
        assert_eq!(parse_df(out).as_deref(), Some("41.0 GB used of 112.6 GB"));
        assert_eq!(parse_df("nonsense"), None);
    }

    #[test]
    fn screen_and_encryption() {
        assert_eq!(screen_size("Physical size: 1080x2340"), "1080 × 2340");
        assert_eq!(encryption_state("encrypted"), "Encrypted");
        assert_eq!(encryption_state("unencrypted"), "Not encrypted");
    }
}
