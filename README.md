<div align="center">

# Universal Android Debloater · NG

**Remove bloatware from any Android phone. No root needed. Now over Wi-Fi too.**

[![Latest release](https://img.shields.io/github/v/release/iamhaseebmalik/universal-android-debloater-next-generation?style=flat-square&color=6C5CE7&label=download)](https://github.com/iamhaseebmalik/universal-android-debloater-next-generation/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-6C5CE7?style=flat-square)](LICENSE)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=flat-square&logo=windows&logoColor=white)
![macOS](https://img.shields.io/badge/macOS-Intel%20%7C%20Apple%20Silicon-000000?style=flat-square&logo=apple&logoColor=white)
![Linux](https://img.shields.io/badge/Linux-x86__64%20%7C%20ARM-FCC624?style=flat-square&logo=linux&logoColor=black)
![Built with Rust](https://img.shields.io/badge/built%20with-Rust-B7410E?style=flat-square&logo=rust&logoColor=white)

<img width="80%" alt="UAD-ng home screen" src="./resources/screenshots/home.png">

<br><br>

[<img alt="Download for Windows" src="https://img.shields.io/badge/Download-Windows-0078D4?style=for-the-badge&logo=windows&logoColor=white">](https://github.com/iamhaseebmalik/universal-android-debloater-next-generation/releases/latest/download/uad-ng-windows.exe)
[<img alt="Download for macOS (Apple Silicon)" src="https://img.shields.io/badge/Download-macOS%20Apple%20Silicon-000000?style=for-the-badge&logo=apple&logoColor=white">](https://github.com/iamhaseebmalik/universal-android-debloater-next-generation/releases/latest/download/uad-ng-macos.tar.gz)
[<img alt="Download for macOS (Intel)" src="https://img.shields.io/badge/Download-macOS%20Intel-555555?style=for-the-badge&logo=apple&logoColor=white">](https://github.com/iamhaseebmalik/universal-android-debloater-next-generation/releases/latest/download/uad-ng-macos-intel.tar.gz)
[<img alt="Download for Linux" src="https://img.shields.io/badge/Download-Linux-FCC624?style=for-the-badge&logo=linux&logoColor=black">](https://github.com/iamhaseebmalik/universal-android-debloater-next-generation/releases/latest/download/uad-ng-linux.tar.gz)

<sub>Every download comes with a SHA-256 checksum on the <a href="https://github.com/iamhaseebmalik/universal-android-debloater-next-generation/releases/latest">Releases page</a>.</sub>

</div>

> [!WARNING]
> **Use at your own risk.** Removing the wrong system app can make a phone unstable or stuck at boot.
> **Back up your phone first**, stick to the **Recommended** list, and read the description of every package before removing it.

UAD-ng removes the pre-installed apps you never asked for: carrier apps, OEM extras, trackers and duplicates. It runs on your **computer** and talks to your phone through **ADB** (Android Debug Bridge). Fewer apps means better **privacy**, **battery life** and **performance**, and a smaller **attack surface**.

This fork is built on [UAD-ng](https://github.com/Universal-Debloater-Alliance/universal-android-debloater-next-generation) and adds:

- 📶 **Wireless debugging.** Connect with a **QR code**, a pairing code or one click from USB. No cable needed.
- 🛡 **Device-admin & ransomware app removal.** Find apps that hijacked device-admin rights (ransomware, fake "security" apps, loan-scam lockers) and remove them in one click.
- 🎨 **A redesigned interface.** Modern Dark, Light and Lupin themes, clearer buttons, and readable contrast everywhere.

---

## Contents

- [Features](#-features)
- [Screenshots](#-screenshots)
- [Quick start](#-quick-start)
- [Download & run](#-download--run) (easiest)
- [Build from source](#-build-from-source): [Windows](#-windows) · [macOS](#-macos) · [Linux](#-linux)
- [Connect your phone](#-connect-your-phone): [USB](#usb) · [Wi-Fi](#wi-fi-wireless-debugging)
- [Remove ransomware & device-admin apps](#-remove-ransomware--device-admin-apps)
- [How to debloat safely](#-how-to-debloat-safely)
- [Troubleshooting](#-troubleshooting)
- [Updating](#-updating)
- [Privacy](#-privacy) · [Credits](#-credits) · [License](#-license)

---

## ✨ Features

| | |
|---|---|
| 🧹 **Debloat without root** | Uninstall or disable system apps for the current user. Everything can be restored. |
| 📚 **Curated package lists** | Every package has a description and a safety rating (*Recommended → Unsafe*), sorted by Google, OEM, carrier and AOSP. |
| 📶 **Wireless ADB** | QR-code pairing, pairing-code pairing, USB-to-Wi-Fi switch, and remembered devices that reconnect on startup. |
| 🛡 **Device-admin removal** | Lists every app with admin rights, flags suspicious ones, and removes them even when Android's *Uninstall* button is greyed out. |
| 👥 **Multi-user** | Works on work profiles and secondary users, and can apply changes to all users at once. |
| 💾 **Backup & restore** | Save the state of your phone and roll back in one click. |
| 📱 **Multi-device** | Connect several phones at once and switch between them. |
| 📝 **Full log** | Every action is logged, so you always know what changed. |
| 🎨 **Themes** | Dark, Light, Lupin, or follow your system's theme. |

## 🖼 Screenshots

<table>
<tr>
<td width="50%"><img alt="Wireless debugging screen" src="./resources/screenshots/wireless.png"><p align="center"><b>Wireless debugging</b>: QR code, pairing code or USB → Wi-Fi</p></td>
<td width="50%"><img alt="About screen" src="./resources/screenshots/about.png"><p align="center"><b>About</b>: package list and ADB status</p></td>
</tr>
</table>

---

## 🚀 Quick start

1. **On the phone:** open *Settings → About phone* and tap **Build number** 7 times to unlock *Developer options*.
   Then turn on **USB debugging** in *Settings → System → Developer options* (also **Wireless debugging** if you want Wi-Fi).
2. **On the computer:** install **ADB**, then [download the app](#-download--run) for your system (or [build it yourself](#-build-from-source)).
3. **Connect** the phone by USB, or over Wi-Fi from the **Wireless** tab. Tap **Allow** on the phone when it asks.
4. Pick packages from the **Recommended** list, click **Review selection**, then **Apply**.

> [!TIP]
> Signed in to a Samsung, Xiaomi or other manufacturer account? **Sign out of it before** removing that manufacturer's packages, or the phone may lock you out.

---

## ⬇️ Download & run

Ready-made apps are on the **[Releases page](https://github.com/iamhaseebmalik/universal-android-debloater-next-generation/releases/latest)**. You only need **ADB** on your computer, nothing else.

| System | Download | Install ADB |
|---|---|---|
| **Windows 10/11** | [`uad-ng-windows.exe`](https://github.com/iamhaseebmalik/universal-android-debloater-next-generation/releases/latest/download/uad-ng-windows.exe) | `winget install Google.PlatformTools` |
| **macOS, Apple Silicon (M1–M4)** | [`uad-ng-macos.tar.gz`](https://github.com/iamhaseebmalik/universal-android-debloater-next-generation/releases/latest/download/uad-ng-macos.tar.gz) | `brew install --cask android-platform-tools` |
| **macOS, Intel** | [`uad-ng-macos-intel.tar.gz`](https://github.com/iamhaseebmalik/universal-android-debloater-next-generation/releases/latest/download/uad-ng-macos-intel.tar.gz) | `brew install --cask android-platform-tools` |
| **Linux x86_64** | [`uad-ng-linux.tar.gz`](https://github.com/iamhaseebmalik/universal-android-debloater-next-generation/releases/latest/download/uad-ng-linux.tar.gz) | `sudo apt install adb` · `sudo dnf install android-tools` · `sudo pacman -S android-tools` |

<details open>
<summary><b>🪟 Windows</b></summary>

1. Install ADB: open **PowerShell** and run `winget install Google.PlatformTools`.
2. Download **`uad-ng-windows.exe`** and double-click it.
3. If Windows shows *"Windows protected your PC"*, click **More info → Run anyway**. The app isn't code-signed, which is normal for open-source tools.

</details>

<details open>
<summary><b>🍎 macOS</b></summary>

Download the file for your Mac (**Apple menu → About This Mac** tells you if it's Apple Silicon or Intel), then in **Terminal**:

```bash
cd ~/Downloads
tar -xzf uad-ng-macos.tar.gz     # Intel Macs: uad-ng-macos-intel.tar.gz
xattr -c uad-ng-macos            # Intel Macs: uad-ng-macos-intel (lets this unsigned app open)
./uad-ng-macos                   # Intel Macs: ./uad-ng-macos-intel
```

</details>

<details open>
<summary><b>🐧 Linux</b></summary>

```bash
cd ~/Downloads
tar -xzf uad-ng-linux.tar.gz
./uad-ng-linux
```

Optionally install it system-wide with `sudo install -m 755 uad-ng-linux /usr/local/bin/uad-ng`. Built on Ubuntu 22.04: works on any distro from 2022 or newer.

</details>

The app **updates itself**: when a new version is out, a green **Update** button appears in the top bar.

---

## 🛠 Build from source

Prefer to compile it yourself, or using a system without a download above (e.g. Linux on ARM)? All three systems use the same steps: install the prerequisites, clone the repo, build, and run.

### 🪟 Windows

<details open>
<summary><b>Windows 10 / 11: step by step</b></summary>

**1. Install the prerequisites.** Open **PowerShell** and run:

```powershell
winget install --id Rustlang.Rustup -e
winget install --id Git.Git -e
winget install --id Google.PlatformTools -e
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

These install Rust, Git, ADB, and the C++ build tools that Rust needs on Windows.

**2. Close PowerShell and open it again** so the new commands are found. Then check:

```powershell
rustc --version
adb version
```

**3. Download and build:**

```powershell
git clone https://github.com/iamhaseebmalik/universal-android-debloater-next-generation.git
cd universal-android-debloater-next-generation
cargo build --release --locked -p uad-gui
```

**4. Run it:**

```powershell
.\target\release\uad-ng.exe
```

💡 To launch it from the Start menu, right-click `target\release\uad-ng.exe` → **Pin to Start**, or copy it anywhere you like. It's a single file.

> **Phone not detected over USB?** Windows may need your phone maker's USB driver (for example the *Samsung Android USB Driver*), or the [Google USB Driver](https://developer.android.com/studio/run/win-usb) for Pixels. Wi-Fi debugging doesn't need any driver.

</details>

### 🍎 macOS

<details open>
<summary><b>macOS 12+ (Apple Silicon & Intel): step by step</b></summary>

**1. Install the prerequisites.** Open **Terminal** and run:

```bash
xcode-select --install
```

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

```bash
brew install --cask android-platform-tools
```

These install Apple's command-line tools, Rust (via the official installer), and ADB (via [Homebrew](https://brew.sh)).

**2. Open a new Terminal window**, then check:

```bash
rustc --version && adb version
```

**3. Download and build:**

```bash
git clone https://github.com/iamhaseebmalik/universal-android-debloater-next-generation.git
cd universal-android-debloater-next-generation
cargo build --release --locked -p uad-gui
```

**4. Run it:**

```bash
./target/release/uad-ng
```

💡 Optional: copy it somewhere on your `PATH` so you can launch it by typing `uad-ng`:

```bash
sudo cp target/release/uad-ng /usr/local/bin/
```

</details>

### 🐧 Linux

<details open>
<summary><b>Debian / Ubuntu / Mint · Fedora · Arch: step by step</b></summary>

**1. Install the build tools and ADB** for your distribution:

```bash
# Debian, Ubuntu, Linux Mint, Pop!_OS
sudo apt update && sudo apt install -y build-essential pkg-config libfontconfig1-dev libfreetype-dev git adb
```

```bash
# Fedora
sudo dnf install -y gcc pkgconf-pkg-config fontconfig-devel freetype-devel git android-tools
```

```bash
# Arch, Manjaro, EndeavourOS
sudo pacman -S --needed base-devel pkgconf fontconfig freetype2 git android-tools
```

**2. Install Rust:**

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

**3. Download and build:**

```bash
git clone https://github.com/iamhaseebmalik/universal-android-debloater-next-generation.git
cd universal-android-debloater-next-generation
cargo build --release --locked -p uad-gui
```

**4. Run it:**

```bash
./target/release/uad-ng
```

💡 Optional: install it system-wide:

```bash
sudo install -m 755 target/release/uad-ng /usr/local/bin/uad-ng
```

> **"No permissions" / device not found over USB?** Install your distro's Android udev rules (`android-udev` on Arch, `android-sdk-platform-tools-common` on Debian/Ubuntu), then unplug and replug the phone.

</details>

---

## 🔌 Connect your phone

### USB

1. Turn on **USB debugging** (see [Quick start](#-quick-start)).
2. Plug in the phone and choose **File transfer** if it asks for a USB mode.
3. Tap **Allow** on the *"Allow USB debugging?"* prompt. Tick *Always allow from this computer*.
4. Click **⟳ Refresh** in the app. Your phone appears in the device picker.

### Wi-Fi (Wireless debugging)

Open the **Wireless** tab (or press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>W</kbd>). The phone and computer must be on the **same Wi-Fi network**.

| Method | Android version | How |
|---|---|---|
| **QR code** ⭐ | 11 and newer | Click **Show QR code**. On the phone: *Developer options → Wireless debugging → Pair device with QR code*, then scan. The app pairs and connects automatically. |
| **Pairing code** | 11 and newer | On the phone: *Wireless debugging → Pair device with pairing code*. Type the **IP:port** and **6-digit code** it shows, then click **Pair & connect**. |
| **USB → Wi-Fi** | Any | Connect once by USB, then click **Switch to Wi-Fi**. You can unplug the cable afterwards. This lasts until the phone reboots. |
| **IP address** | Any | Already paired? Type the address shown under *Wireless debugging* and click **Connect**. |

Connected phones show **(Wi-Fi)** in the device picker. The app **remembers** them and reconnects on the next launch. If the phone's port changed (Android picks a new one every time Wireless debugging is turned on), the app finds the phone on the network and updates the saved address.

---

## 🚨 Remove ransomware & device-admin apps

Malicious apps register as **device administrators** so Android won't let you uninstall them, then lock the screen, change your PIN or threaten to erase the phone. The **Security** tab (Ctrl+Shift+D) removes them without root:

1. **Screen locked?** Restart the phone in **Safe mode** (hold Power, then long-press *Power off*; on some phones hold Volume Down while it boots). Third-party apps can't run there.
2. Turn on **USB debugging**, connect the phone and open the **Security** tab. Every app with admin rights is listed with what it can do; suspicious ones are marked in red and listed first.
3. Click **Remove → Yes, remove it**. The app is stopped, loses its overlay and accessibility access, is disabled (which drops its admin rights) and uninstalled. Each step is shown with ✓ or ✗.
4. Restart normally.

> [!IMPORTANT]
> Apps that manage the phone for an organization (company device management, work profiles, phone-financing locks) are protected by Android and are **not** touched. If ransomware changed your PIN, Android can't clear it without the old one: a factory reset is the only way back in. **Never pay the ransom.**

Also flags known risky pre-installed admins, such as Transsion's *SecurityCom* (`com.scorpio.securitycom`) on Tecno / Infinix / itel phones, which can install apps from a server ([analysis](https://github.com/TisoneK/security-plugin)).

---

## 🛡 How to debloat safely

1. **Back up first:** go to *Settings (⚙) → Backup / Restore → Backup*.
2. Keep the filter on **Recommended**. Packages marked **Unsafe** are locked unless you turn on expert mode in Settings. Leave it off.
3. Click a package to read **what it does** before selecting it.
4. Prefer **Disable** to **Uninstall** where your phone supports it (*Settings → Clear and disable packages instead of uninstalling them*).
5. Click **Review selection** and check the summary, then click **Apply**.
6. Changed your mind? Filter by **Uninstalled** or **Disabled** and click **Restore**, or use *Settings → Restore*.

> [!IMPORTANT]
> "Uninstalling" a system app only removes it **for your user**. It doesn't delete it from the system partition. A **factory reset** brings every app back, and so does `adb shell cmd package install-existing <package>`.

---

## 🧰 Troubleshooting

| Problem | Fix |
|---|---|
| **"ADB is not installed"** | Install ADB for your OS (see above), then **restart the app**. Check with `adb version` in a terminal. |
| **Phone shows as *unauthorized*** | Unlock the phone and accept the *Allow USB debugging?* prompt. If it never appears, revoke USB debugging authorizations in Developer options and replug. |
| **Phone not detected (Windows)** | Install your phone maker's USB driver, or use the **Wireless** tab instead. |
| **Phone not detected (Linux)** | Install the Android udev rules (see the Linux section), then replug. |
| **Wi-Fi: "Connection refused"** | Make sure *Wireless debugging* is **on** and both devices are on the same network. Then use **Show QR code** or click **Connect** next to the remembered device. The app finds the new port itself. |
| **Wi-Fi: QR code never pairs** | Some networks (guest/office Wi-Fi) block device discovery. Use **Pair with pairing code**, or a home or hotspot network. |
| **App window doesn't open (Linux/VM)** | Your GPU driver may lack Vulkan support. Run `ICED_BACKEND=tiny-skia ./target/release/uad-ng` to use software rendering. |
| **Build error: `linker not found` (Windows)** | The C++ build tools are missing. Rerun the last `winget` command from the Windows section. |
| **Phone acts up after removing something** | Restore the package (see above). If it won't boot, a factory reset brings everything back. |

Logs are in the folder that **About → Locate the logfiles** opens.

---

## 🔄 Updating

- **Downloaded app:** click the green **Update** button in the top bar when it appears. The app replaces itself with the new version and restarts.
- **Built from source:** run `git pull`, then rebuild with the same `cargo build` command.

The debloat **package lists** update separately and automatically. You can also click **About → Update** to fetch them right away.

---

## 🔒 Privacy

UAD-ng doesn't collect or send any of your data. It only makes `GET` requests to GitHub to download the [package list](resources/assets/uad_lists.json) ([crates/uad-core/src/uad_lists.rs](crates/uad-core/src/uad_lists.rs)) and to check for new versions ([crates/uad-core/src/update.rs](crates/uad-core/src/update.rs)). Wireless pairing happens **only on your local network**.

## 🙏 Credits

- **[Universal-Debloater-Alliance](https://github.com/Universal-Debloater-Alliance/universal-android-debloater-next-generation)**: UAD-ng, which this fork is built on, and the community-maintained package lists. Questions about specific packages belong in [their wiki](https://github.com/Universal-Debloater-Alliance/universal-android-debloater-next-generation/wiki) and [Discord](https://discord.gg/CzwbMCPEZa).
- **[@0x192](https://github.com/0x192)**: the original Universal Android Debloater.
- **[Iced](https://github.com/iced-rs/iced)**: the Rust GUI library behind the interface.

## 📄 License

[GPL-3.0](LICENSE). You're free to use, study, share and modify this software, as long as your changes stay open source under the same license.
