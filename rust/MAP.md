# Migration Map — Core Optimizer (Whole App to Pure Rust)

- **Goal:** Port Core Optimizer (`web_app.py` + 8 backend modules) to a standalone pure Rust Windows desktop executable (`Axum` + `Wry/Tao` WebView2 + `tray-icon`), verified against `rust-anything` recordings.
- **Decisions:** [DECISIONS.md](DECISIONS.md) (ADR-001 through ADR-004)
- **Glossary:** [GLOSSARY.md](GLOSSARY.md)
- **Rules:** [RULES.md](RULES.md)
- **Out of scope:** Legacy `ui_app.py` (CustomTkinter) and `charts.py` (Matplotlib), excluded by `CoreOptimizer.spec`.

## Phases & Waves

| Wave | Unit | Lines | State | Notes |
| ---: | --- | ---: | --- | --- |
| Prep | Toolchain + Baseline HTTP Recording (`app-cases/`) | — | done | Rust 1.100.1 + MSVC Build Tools + 36 HTTP baseline cases |
| Front Door | `rust/app` (Axum front door -> lifted standalone) | — | done | 0.0% fallback rate (`rust-anything app replay`) |
| 0 | `settings_store.py` -> `src/settings_store.rs` | 51 | done | Atomic `%APPDATA%\CoreOptimizer\settings.json` + legacy migration |
| 0 | `i18n.py` -> `src/i18n.rs` | 117 | done | Global TR/EN language state + `tr_en` + `fmt_thousands` |
| 1 | `win_system_helpers.py` -> `src/win_helpers.rs` | 616 | done | `winreg` HKCU/HKLM, hidden subprocess, `powercfg`, UDP DNS benchmark + apply |
| 2 | `scanner.py` -> `src/scanner.rs` | 3,425 | done | C: cleanup, SHA-256 duplicates, dev hogs, villain radar, downloads lifecycle, SFC/CBS, drivers, Win32 Recycle Bin |
| 3 | `sensors.py` -> `src/sensors.rs` | 201 | done | `nvidia-smi`, LHM/OHM WMI, CPU-load fallback, cooling policy |
| 3 | `backup_manager.py` -> `src/backup_manager.rs` | 622 | done | Snapshots, 1-click restore, reversible cleanup vault, recycle audit log |
| 4 | `ai_optimizer.py` -> `src/ai_optimizer.rs` | 744 | done | Gaming/Balanced/Quiet analysis, dry-run preview, apply tweaks, Smart DNS |
| 4 | `capsules.py` -> `src/capsules.rs` | 2,251 | done | 5 capsules, preview, delta report, quick health, duplicate safety, finding auto-fix (`EmptyWorkingSet`), `AutoCapsuleWatcher` |
| 5 | `web_app.py` -> `src/state.rs`, `src/routes.rs`, `src/desktop.rs`, `src/main.rs` | 2,812 | done | All 45+ HTTP routes + embedded `web/` + WebView2/tray + watchdog; 36/36 replay pass, 0.0% fallback, 5.35 MB release `.exe` |
