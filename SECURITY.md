# Security Policy

## Reporting a Vulnerability
If you discover a security vulnerability in **Core Optimizer**, please report it responsibly via [GitHub Security Advisories](https://github.com/zeitfiel-dev/core-optimizer/security/advisories/new) instead of opening a public issue.

## Design Principles & Safety Boundaries
- **100% open source, built from source:** Every official release is compiled on GitHub-hosted `windows-latest` runners directly from this public repository.
- **No kernel drivers:** Core Optimizer only calls standard, documented Win32 / Windows APIs and system tools (`SetProcessInformation` / EcoQoS, `SHFileOperationW`, `SHQueryUserNotificationState`, `EmptyWorkingSet`, `netsh`, `ipconfig`, `schtasks`, and standard `HKCU` registry keys).
- **No Power Plan, voltage, or BIOS fan modifications:** Performance Modes never touch Windows Power Plans, CPU/GPU voltages, or BIOS PWM fan curves.
- **Game & system process protection:** EcoQoS background throttling strictly refuses to modify games, anti-cheat services (Vanguard, EAC, BattlEye, FACEIT), voice/streaming apps (Discord, OBS), Windows Defender, Windows Update, and core OS processes.
- **Reversible by default:** System tweaks save an automatic snapshot before applying and can be reverted in 1 click (including restoring the original baseline). Storage & Old Downloads cleanup moves files to the Windows Recycle Bin (with an optional review prompt on exit).
- **Explicit permanent removal:** The **App Uninstaller** invokes each app's own uninstaller and, only after explicit user confirmation, permanently removes selected leftover files and registry entries (it does not send them to the Recycle Bin).

For a detailed Turkish transparency breakdown, see [`SECURITY_AND_TRUST.md`](SECURITY_AND_TRUST.md).

## Code Signing Policy
- **Repository:** https://github.com/zeitfiel-dev/core-optimizer
- **Build environment:** GitHub-hosted `windows-latest` runners via [`.github/workflows/release.yml`](.github/workflows/release.yml)
- **Roles:**
  - Maintainer, committer, and release approver: `@zeitfiel-dev`
  - External pull requests are reviewed and approved by `@zeitfiel-dev` before merge.
- **Verification:** Until official CA code signing via [SignPath Foundation](https://signpath.org/) is active (see `README.md`), releases ship with SHA-256 checksums (`SHA256SUMS.txt`). Always verify the downloaded file's hash before running it:
  ```powershell
  Get-FileHash .\CoreOptimizer-v0.1.0-win64-setup.exe -Algorithm SHA256
  ```

## Disclaimer
Core Optimizer is provided **"as is"** under the [MIT License](LICENSE), without warranty of any kind. Although it avoids kernel drivers and critical hardware/power-plan changes and saves reversible snapshots for tweaks, you use it at your own risk. The authors and contributors are not liable for any data loss, system instability, or damages resulting from its use, including user-confirmed permanent deletions in the App Uninstaller or emptying the Recycle Bin.
