//! Find and remove apps abusing **device administrator** rights.
//!
//! Ransomware, fake "security" apps and loan-scam apps commonly register as
//! device admins: Android then refuses to uninstall them
//! (`DELETE_FAILED_DEVICE_POLICY_MANAGER`) and the Settings toggle is often
//! hidden behind an overlay. Over ADB (no root), a non-owner admin can be removed by:
//!
//! 1. force-stopping it,
//! 2. revoking its screen-overlay permission and accessibility services,
//! 3. `dpm remove-active-admin` (only succeeds for `testOnly` admins),
//! 4. `pm disable-user`: disabling the package makes the system drop its admin,
//! 5. uninstalling it.
//!
//! **Device owner / profile owner** apps (corporate MDM, financing locks, work
//! profiles) are deliberately *not* touched: Android protects them and they can
//! only be removed by their organization or a factory reset.

use crate::adb::{ACommand, PackageId};
use log::{info, warn};
use std::collections::HashSet;

/// Why an admin can't be removed over ADB.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnerKind {
    DeviceOwner,
    ProfileOwner,
}

/// An app holding device-administrator rights.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceAdmin {
    /// `package/receiver`, as reported by the system
    pub component: String,
    pub package: String,
    /// Android user the admin is active for
    pub user: u16,
    pub test_only: bool,
    /// Policy tags, e.g. `wipe-data`, `force-lock`
    pub policies: Vec<String>,
    /// Device/profile owner: can't be removed over ADB
    pub owner: Option<OwnerKind>,
    /// Installed by the user (not pre-installed): the usual sign of a scam app
    pub user_installed: bool,
    /// Accessibility services of this app that are currently enabled
    pub accessibility_services: Vec<String>,
}

impl DeviceAdmin {
    /// Policies that let an app hold a phone hostage.
    #[must_use]
    pub fn dangerous_policies(&self) -> Vec<&'static str> {
        self.policies
            .iter()
            .filter_map(|p| policy_label(p).filter(|(_, dangerous)| *dangerous))
            .map(|(label, _)| label)
            .collect()
    }

    /// Worth removing first: sideloaded, or abusing accessibility, with powerful policies.
    #[must_use]
    pub fn is_suspicious(&self) -> bool {
        self.owner.is_none() && known_note(&self.package).is_some()
            || self.owner.is_none()
                && (self.user_installed || !self.accessibility_services.is_empty())
                && (!self.dangerous_policies().is_empty()
                    || !self.accessibility_services.is_empty())
    }
}

/// Pre-installed admin components known to be risky, with what they do.
const KNOWN: &[(&str, &str)] = &[(
    "com.scorpio.securitycom",
    "Transsion \"SecurityCom\" (Tecno/Infinix/itel). Can download and install apps from a \
     server, starts on boot and keeps itself running. Also used by some phone-financing \
     plans to lock the phone: removing it on a phone you haven't paid off may break that agreement.",
)];

/// A note about a known risky admin package.
#[must_use]
pub fn known_note(package: &str) -> Option<&'static str> {
    KNOWN.iter().find(|(p, _)| *p == package).map(|(_, n)| *n)
}

/// Human label for a policy tag, and whether it's dangerous in the wrong hands.
#[must_use]
pub fn policy_label(tag: &str) -> Option<(&'static str, bool)> {
    Some(match tag {
        "wipe-data" => ("Erase all data", true),
        "reset-password" => ("Change the screen lock", true),
        "force-lock" => ("Lock the screen", true),
        "disable-keyguard-features" => ("Disable lock-screen features", true),
        "limit-password" => ("Set password rules", false),
        "watch-login" => ("Monitor unlock attempts", false),
        "expire-password" => ("Make the password expire", false),
        "encrypted-storage" => ("Require encryption", false),
        "disable-camera" => ("Disable the camera", false),
        _ => return None,
    })
}

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// A component as printed by `dumpsys`: `pkg/cls` or `pkg/.cls`, no spaces.
fn is_component(s: &str) -> bool {
    s.split_once('/').is_some_and(|(pkg, cls)| {
        PackageId::new(pkg).is_some()
            && !cls.is_empty()
            && cls
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'$'))
    })
}

/// Parse `dumpsys device_policy`.
///
/// Relevant shape (indentation varies across Android versions):
/// ```txt
///   Device Owner:
///     admin=ComponentInfo{com.corp.mdm/com.corp.mdm.Receiver}
///   Enabled Device Admins (User 0, provisioningState: 0):
///     com.evil.locker/.AdminReceiver:
///       uid=10234
///       testOnly=false
///       policies:
///         wipe-data
///         force-lock
/// ```
#[must_use]
pub fn parse_device_policy(out: &str) -> Vec<DeviceAdmin> {
    let mut admins: Vec<DeviceAdmin> = vec![];
    let mut owners: Vec<(String, OwnerKind)> = vec![];

    // (header indent, user) of the current "Enabled Device Admins" section
    let mut section: Option<(usize, u16)> = None;
    let mut owner_kind: Option<(usize, OwnerKind)> = None;
    let mut in_policies: Option<usize> = None;

    for line in out.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let ind = indent_of(line);

        // Owner sections
        if trimmed.starts_with("Device Owner") {
            owner_kind = Some((ind, OwnerKind::DeviceOwner));
        } else if trimmed.starts_with("Profile Owner") {
            owner_kind = Some((ind, OwnerKind::ProfileOwner));
        } else if owner_kind.is_some_and(|(i, _)| ind <= i) {
            owner_kind = None;
        }
        if let (Some((_, kind)), Some(rest)) = (owner_kind, trimmed.strip_prefix("admin=")) {
            let comp = rest
                .trim_start_matches("ComponentInfo{")
                .trim_end_matches('}');
            if is_component(comp) {
                owners.push((comp.to_string(), kind));
            }
        }

        // Admin sections
        if let Some(rest) = trimmed.strip_prefix("Enabled Device Admins (User ") {
            let user = rest
                .split(|c: char| !c.is_ascii_digit())
                .next()
                .and_then(|n| n.parse().ok())
                .unwrap_or(0);
            section = Some((ind, user));
            in_policies = None;
            continue;
        }
        let Some((sec_ind, user)) = section else {
            continue;
        };
        if ind <= sec_ind {
            section = None;
            in_policies = None;
            continue;
        }

        if let Some(comp) = trimmed.strip_suffix(':').filter(|c| is_component(c)) {
            let package = comp.split('/').next().unwrap_or_default().to_string();
            admins.push(DeviceAdmin {
                component: comp.to_string(),
                package,
                user,
                test_only: false,
                policies: vec![],
                owner: None,
                user_installed: false,
                accessibility_services: vec![],
            });
            in_policies = None;
            continue;
        }
        let Some(admin) = admins.last_mut() else {
            continue;
        };
        if in_policies.is_some_and(|pi| ind > pi)
            && trimmed.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
        {
            admin.policies.push(trimmed.to_string());
            continue;
        }
        in_policies = None;
        if trimmed == "policies:" {
            in_policies = Some(ind);
        } else if let Some(v) = trimmed.strip_prefix("testOnly=") {
            admin.test_only = v == "true";
        }
    }

    for admin in &mut admins {
        let pkg = admin.package.clone();
        let full = expand_component(&admin.component);
        admin.owner = owners
            .iter()
            .find(|(c, _)| expand_component(c) == full || c.split('/').next() == Some(&pkg))
            .map(|(_, k)| *k);
    }
    admins
}

/// `pkg/.Cls` → `pkg/pkg.Cls`
fn expand_component(c: &str) -> String {
    match c.split_once('/') {
        Some((pkg, cls)) if cls.starts_with('.') => format!("{pkg}/{pkg}{cls}"),
        _ => c.to_string(),
    }
}

/// Parse `settings get secure enabled_accessibility_services` (`:`-separated, or `null`).
fn parse_accessibility(out: &str) -> Vec<String> {
    let out = out.trim();
    if out.is_empty() || out == "null" {
        return vec![];
    }
    out.split(':')
        .map(str::trim)
        .filter(|s| is_component(s))
        .map(str::to_string)
        .collect()
}

fn shell(serial: &str, action: &str) -> Result<String, String> {
    ACommand::new().shell(serial).raw(action)
}

/// List every app holding device-admin rights on the device.
pub fn scan(serial: &str) -> Result<Vec<DeviceAdmin>, String> {
    let mut admins = parse_device_policy(&shell(serial, "dumpsys device_policy")?);

    let third_party: HashSet<String> = shell(serial, "pm list packages -3")
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.trim().strip_prefix("package:"))
        .map(str::to_string)
        .collect();
    let accessibility = parse_accessibility(
        &shell(serial, "settings get secure enabled_accessibility_services").unwrap_or_default(),
    );

    for a in &mut admins {
        a.user_installed = third_party.contains(&a.package);
        a.accessibility_services = accessibility
            .iter()
            .filter(|s| s.split('/').next() == Some(&a.package))
            .cloned()
            .collect();
    }
    // Most suspicious first
    admins.sort_by_key(|a| (!a.is_suspicious(), a.owner.is_some(), !a.user_installed));
    Ok(admins)
}

/// One step of a removal, for the report shown to the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub label: String,
    pub ok: bool,
    pub detail: String,
}

fn step(label: &str, res: Result<String, String>) -> Step {
    let (ok, detail) = match res {
        Ok(out) => {
            // pm/dpm sometimes report failures on stdout with exit code 0
            let failed = ["Failure", "Exception", "Error:", "not allowed"]
                .iter()
                .any(|m| out.contains(m));
            (!failed, out)
        }
        Err(e) => (false, e),
    };
    Step {
        label: label.to_string(),
        ok,
        detail: detail.trim().to_string(),
    }
}

/// Remove a device-admin app. Refuses device/profile owners.
///
/// Returns the step-by-step report; the last step tells whether the app is gone.
pub fn remove(serial: &str, admin: &DeviceAdmin) -> Result<Vec<Step>, String> {
    if let Some(kind) = admin.owner {
        return Err(format!(
            "{} is the {}. Android only lets its organization remove it, or a factory reset.",
            admin.package,
            match kind {
                OwnerKind::DeviceOwner => "device owner",
                OwnerKind::ProfileOwner => "profile owner",
            }
        ));
    }
    // Validated, so they're safe inside single quotes on the device shell.
    if PackageId::new(&admin.package).is_none() || !is_component(&admin.component) {
        return Err(format!("Unexpected package name: {:?}", admin.package));
    }
    let (pkg, comp, user) = (&admin.package, &admin.component, admin.user);
    info!("[SECURITY] Removing device admin {comp} (user {user})");

    let mut steps = vec![step(
        "Stop the app",
        shell(serial, &format!("am force-stop --user {user} '{pkg}'")),
    )];

    steps.push(step(
        "Revoke screen-overlay permission",
        shell(
            serial,
            &format!("appops set --user {user} '{pkg}' SYSTEM_ALERT_WINDOW deny"),
        ),
    ));

    if !admin.accessibility_services.is_empty() {
        let current = parse_accessibility(
            &shell(serial, "settings get secure enabled_accessibility_services")
                .unwrap_or_default(),
        );
        let kept: Vec<_> = current
            .into_iter()
            .filter(|s| s.split('/').next() != Some(pkg.as_str()))
            .collect();
        let res = if kept.is_empty() {
            shell(
                serial,
                "settings delete secure enabled_accessibility_services",
            )
        } else {
            shell(
                serial,
                &format!(
                    "settings put secure enabled_accessibility_services '{}'",
                    kept.join(":")
                ),
            )
        };
        steps.push(step("Turn off its accessibility service", res));
    }

    // Only works for test-only admins; harmless otherwise.
    let rm = step(
        "Deactivate device admin",
        shell(
            serial,
            &format!("dpm remove-active-admin --user {user} '{comp}'"),
        ),
    );
    if !rm.ok {
        warn!("[SECURITY] dpm remove-active-admin refused: {}", rm.detail);
    }
    let deactivated = rm.ok;
    steps.push(Step {
        detail: if deactivated {
            rm.detail
        } else {
            "Refused (normal for non-test apps) — disabling the app below deactivates it instead"
                .to_string()
        },
        ok: true,
        ..rm
    });

    steps.push(step(
        "Disable the app (drops its admin rights)",
        shell(serial, &format!("pm disable-user --user {user} '{pkg}'")),
    ));

    let uninstall = if admin.user_installed {
        format!("pm uninstall '{pkg}'")
    } else {
        // Pre-installed: remove for this user only, like the debloater does
        format!("pm uninstall -k --user {user} '{pkg}'")
    };
    steps.push(step("Uninstall the app", shell(serial, &uninstall)));

    let still_admin = scan(serial).map_or(true, |list| {
        list.iter().any(|a| a.component == admin.component)
    });
    steps.push(Step {
        label: "Check it's gone".to_string(),
        ok: !still_admin,
        detail: if still_admin {
            "Still a device admin. Boot the phone in Safe mode and try again, \
             or deactivate it in Settings → Security → Device admin apps."
                .to_string()
        } else {
            "No longer a device admin".to_string()
        },
    });
    Ok(steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DUMP: &str = "\
Current Device Policy Manager state:
  Immutable state:
    mHasFeature=true
  Device Owner:
    admin=ComponentInfo{com.corp.mdm/com.corp.mdm.AdminReceiver}
    name=
    package=com.corp.mdm
    User ID: 0

  Enabled Device Admins (User 0, provisioningState: 3):
    com.corp.mdm/.AdminReceiver:
      uid=10111
      testOnly=false
      policies:
        wipe-data
        force-lock
    com.evil.locker/com.evil.locker.Lock$Receiver:
      uid=10234
      testOnly=false
      policies:
        wipe-data
        reset-password
        force-lock
      passwordQuality=0x0
    com.google.android.gms/.mdm.receivers.MdmDeviceAdminReceiver:
      uid=10146
      testOnly=false
      policies:
        wipe-data
        force-lock
  Enabled Device Admins (User 10, provisioningState: 0):
    com.test.admin/.Receiver:
      uid=1010200
      testOnly=true
      policies:
        watch-login
  Constants:
    DAS_DIED_SERVICE_RECONNECT_BACKOFF_SEC: 3600
";

    #[test]
    fn parses_admins_users_policies_and_owners() {
        let admins = parse_device_policy(DUMP);
        assert_eq!(admins.len(), 4);

        let mdm = &admins[0];
        assert_eq!(mdm.package, "com.corp.mdm");
        assert_eq!(mdm.owner, Some(OwnerKind::DeviceOwner));

        let evil = &admins[1];
        assert_eq!(
            evil.component,
            "com.evil.locker/com.evil.locker.Lock$Receiver"
        );
        assert_eq!(evil.user, 0);
        assert_eq!(evil.policies, ["wipe-data", "reset-password", "force-lock"]);
        assert_eq!(evil.owner, None);
        assert!(!evil.test_only);

        let test = &admins[3];
        assert_eq!(test.user, 10);
        assert!(test.test_only);
        assert_eq!(test.policies, ["watch-login"]);
    }

    #[test]
    fn empty_or_garbage_output() {
        assert_eq!(parse_device_policy(""), vec![]);
        assert_eq!(
            parse_device_policy("Can't find service: device_policy"),
            vec![]
        );
    }

    #[test]
    fn suspicion_heuristic() {
        let mut admins = parse_device_policy(DUMP);
        admins[1].user_installed = true;
        assert!(admins[1].is_suspicious());
        assert_eq!(
            admins[1].dangerous_policies(),
            [
                "Erase all data",
                "Change the screen lock",
                "Lock the screen"
            ]
        );
        // Pre-installed Google admin isn't flagged
        assert!(!admins[2].is_suspicious());
        // An owner is never flagged as removable
        admins[0].user_installed = true;
        assert!(!admins[0].is_suspicious());
        // Accessibility abuse alone is suspicious
        admins[3].accessibility_services = vec!["com.test.admin/.Svc".into()];
        assert!(admins[3].is_suspicious());
        // Known risky pre-installed admin
        admins[2].package = "com.scorpio.securitycom".into();
        assert!(admins[2].is_suspicious());
    }

    #[test]
    fn accessibility_parsing() {
        assert_eq!(parse_accessibility("null"), Vec::<String>::new());
        assert_eq!(parse_accessibility(""), Vec::<String>::new());
        assert_eq!(
            parse_accessibility("com.a.b/.Svc:com.evil/com.evil.Spy\n"),
            ["com.a.b/.Svc", "com.evil/com.evil.Spy"]
        );
    }

    #[test]
    fn components_are_validated() {
        assert!(is_component("com.a.b/.Svc"));
        assert!(is_component("com.evil/com.evil.Lock$Receiver"));
        assert!(!is_component("com.evil/'; reboot; '"));
        assert!(!is_component("nopackage"));
        assert!(!is_component("bad pkg/.X"));
    }

    #[test]
    fn owners_are_refused() {
        let admins = parse_device_policy(DUMP);
        let err = remove("unused-serial", &admins[0]).unwrap_err();
        assert!(err.contains("device owner"));
    }
}
