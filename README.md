<div align="center">

<img src="CoreOptimizer.ico" width="72" height="72" alt="Core Optimizer logo" />

# Core Optimizer

**Lightweight, transparent, open-source Windows 10/11 performance & maintenance cockpit built in pure Rust.**

Zero ads · Zero telemetry · Zero kernel drivers · 1-click reversible snapshots · 11 languages

[![CI](https://github.com/zeitfiel-dev/core-optimizer/actions/workflows/ci.yml/badge.svg)](https://github.com/zeitfiel-dev/core-optimizer/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zeitfiel-dev/core-optimizer?include_prereleases&label=Download)](https://github.com/zeitfiel-dev/core-optimizer/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-10B981.svg)](LICENSE)

[**Download Latest Release**](https://github.com/zeitfiel-dev/core-optimizer/releases/latest) · [**Security & Trust**](SECURITY.md) · [**Privacy Policy**](PRIVACY.md) · [**Türkçe Güvenlik Notu**](SECURITY_AND_TRUST.md)

</div>

---

## Download (Windows 10 / 11 — 64-bit)

Go to the [**Releases page**](https://github.com/zeitfiel-dev/core-optimizer/releases/latest) and choose:

- **Installer (recommended):** `CoreOptimizer-vX.Y.Z-win64-setup.exe` — Installs for your user account (no forced admin rights), with optional desktop shortcut and minimized Windows startup.
- **Portable:** `CoreOptimizer-vX.Y.Z-win64-portable.exe` (or `.zip`) — Single standalone executable, no installation required.

> **Requirements:** Windows 10/11 (x64) with Microsoft Edge WebView2 Runtime (pre-installed on Windows 11 and modern Windows 10).

### Verify Your Download (SHA-256)
Every release includes `SHA256SUMS.txt`. You can verify your file in PowerShell:
```powershell
Get-FileHash .\CoreOptimizer-v0.1.0-win64-setup.exe -Algorithm SHA256
```

---

## Features

- **Smart Optimization & Performance Modes**
  - **Gaming**, **Balanced**, and **Work & Creator** profiles — with 1-click automatic switching when you launch a game or heavy app, and automatic restore when it closes.
  - Never modifies your Windows Power Plan, voltages, or BIOS fan curves.
  - Uses Windows' official **EcoQoS (Efficiency Mode)** API to ease background browsers/helpers while strictly protecting games, anti-cheat engines, Discord, OBS, and core OS processes.
- **Live Anomaly Guard ("Inspect & Fix")**
  - Lightweight, game-aware background monitor with sustained-load thresholds, hysteresis, and per-process cooldowns so it won't spam you mid-match.
  - Pauses GPU thermal polling (`nvidia-smi`) while hidden or in fullscreen games to avoid micro-stutters.
  - Clicking **Inspect & Fix** identifies the actual culprit (game, background browser, Windows Defender, Windows Update, launcher, etc.) and offers targeted 1-click EcoQoS throttling, RAM trimming, or 1-hour mute.
- **Smart DNS & Network Quality**
  - Benchmarks Cloudflare, Google Public DNS, AdGuard DNS, OpenDNS, and Quad9 from your line, applies the fastest DNS with automatic backup, and resets to DHCP in 1 click.
  - Built-in ping, jitter, packet loss, and bufferbloat check plus reversible TCP/IP low-latency settings.
- **Error Center (Stutter & Crash Audit)**
  - Reads Windows Event Logs to surface GPU driver resets, app crashes/hangs, disk stalls, and failing background services with plain-language explanations, guided 1-click fixes, and a separate Resolved list.
- **Storage & Apps**
  - **Caches & Temp Cleanup** and **Old Downloads** (highlights files unopened for 30+ days) — sends files to the Windows Recycle Bin and shows an optional review/empty prompt on exit.
  - **App Uninstaller** (compact native-icon list with standard uninstall, force remove, and leftover file/registry scan — permanently removes only confirmed items).
  - **Startup Apps & Scheduled Tasks** — reversible via Windows' native `StartupApproved` registry keys.
  - **Hardware, Drivers, System Integrity (`sfc`) & Storage Radar** overview.
- **Backups & 1-Click Undo**
  - Every configuration change creates a restore snapshot, plus a preserved original system baseline (**Restore Original**).
- **Modern UI & 11 Languages**
  - Responsive Obsidian-Emerald dark theme and Warm Cream light theme, custom frameless tray menu, and non-focus-stealing bottom-right alert card.
  - Automatic Windows display language detection with full UI + backend translations: **English, Türkçe, Español, Deutsch, Français, Italiano, Português, Русский, 日本語, 한국어, 简体中文**.

---

## Build from Source

Requires the [Rust toolchain](https://rustup.rs/) (edition 2024) on Windows x64, and optionally [Inno Setup 6](https://jrsoftware.org/isinfo.php) to create the installer.

```powershell
# Compile release binary (~11 MB, low CPU usage)
.\packaging\build-release.ps1 -UpdateRootExe

# Run unit tests
cd rust\app
cargo test
```

Packaged outputs (`setup.exe`, `portable.exe`, `portable.zip`, `SHA256SUMS.txt`, `RELEASE_NOTES.md`) are written to `dist\v<version>\`.

---

## Transparency, Privacy & Code Signing

- **Privacy:** Core Optimizer collects **no telemetry or personal data** and shows **no ads**. Read the full [Privacy Policy](PRIVACY.md).
- **Security:** All actions use standard documented Windows APIs with no kernel drivers. Read [SECURITY.md](SECURITY.md) (or [SECURITY_AND_TRUST.md](SECURITY_AND_TRUST.md) in Turkish).
- **Code Signing Policy:**
  - Official releases are built transparently from this repository on GitHub-hosted `windows-latest` runners via [`.github/workflows/release.yml`](.github/workflows/release.yml).
  - Maintainer / committer / release approver: [`@zeitfiel-dev`](https://github.com/zeitfiel-dev). All external pull requests are reviewed before merge.
  - We are applying for free open-source code signing provided by [SignPath.io](https://about.signpath.io/), with certificates by [SignPath Foundation](https://signpath.org/). Until approved, builds are distributed unsigned with `SHA256SUMS.txt` checksums (Windows SmartScreen may display an "Unknown publisher" notice).

---

## Disclaimer

Core Optimizer is a system maintenance utility provided **"as is"**, without warranty of any kind, express or implied, under the [MIT License](LICENSE).

While Core Optimizer intentionally avoids critical low-level modifications (it does **not** install kernel drivers or change Windows Power Plans, CPU/GPU voltages, or BIOS fan curves) and saves automatic reversible snapshots before applying system tweaks, **you use this software at your own risk**:

- Always review the selected items before applying changes, emptying the Windows Recycle Bin, or confirming permanent leftover removal in the **App Uninstaller**.
- Keep regular backups of important personal files on any Windows machine.
- To the maximum extent permitted by law, the authors and contributors (`@zeitfiel-dev` and contributors) are not liable for any data loss, system instability, misconfiguration, or other damages arising from the use or misuse of this software.

---

## License

Released under the [MIT License](LICENSE).
