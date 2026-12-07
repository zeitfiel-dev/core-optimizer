# Migration Map — Core Optimizer (Whole App to Pure Rust)

- **Goal:** Port Core Optimizer (`web_app.py` + 8 backend modules) to a standalone pure Rust Windows desktop executable (`Axum` + `Wry/Tao` WebView2 + `tray-icon`), verified against `rust-anything` recordings.
- **Decisions:** [DECISIONS.md](DECISIONS.md) (ADR-001 through ADR-004)
- **Glossary:** [GLOSSARY.md](GLOSSARY.md)
- **Rules:** [RULES.md](RULES.md)
- **Out of scope:** Legacy `ui_app.py` (CustomTkinter) and `charts.py` (Matplotlib), excluded by `CoreOptimizer.spec`.

## Phases & Waves

| Wave | Unit | Lines | State | Notes |
| ---: | --- | ---: | --- | --- |
| Prep | Toolchain + Baseline HTTP Recording (`app-cases/`) | — | in_progress | Rustup installed; 25/25 HTTP baseline recorded & replayed; awaiting MSVC C++ Build Tools (UAC) |
| Front Door | `rust/app` (Axum proxy front door) | — | open | Requires MSVC linker |
| 0 | `settings_store.py` | 51 | open | Leaf, atomic JSON settings + legacy migration |
| 0 | `i18n.py` | 117 | open | Leaf, TR/EN language & labels |
| 1 | `win_system_helpers.py` | 616 | open | Win32 Registry, hidden proc, powercfg, UDP DNS benchmark |
| 2 | `scanner.py` | 3,425 | open | Core scanning, hashing, metrics, specs, integrity, drivers |
| 3 | `sensors.py` | 201 | open | `nvidia-smi`, LHM/OHM WMI, cooling policy |
| 3 | `backup_manager.py` | 622 | open | Snapshots, reversible cleanup vault, recycle log |
| 4 | `ai_optimizer.py` | 744 | open | AI fine-tuning profiles + Smart DNS |
| 4 | `capsules.py` | 2,251 | open | Performance capsules, quick health, auto-watcher |
| 5 | `web_app.py` (API + Watchdog + WebView2/Tray) | 2,812 | open | Complete HTTP routes + native desktop shell -> `app lift` |
