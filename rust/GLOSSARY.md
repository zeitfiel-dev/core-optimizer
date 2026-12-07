# Glossary — Core Optimizer

| Original Python Term | Meaning | Rust Target Name / Module |
| --- | --- | --- |
| `settings_store` | Persistent user preferences in `%APPDATA%\CoreOptimizer\settings.json` with atomic write & legacy migration | `settings_store` |
| `i18n` (`L(tr, en)`, `LANG_TR`, `LANG_EN`) | Global TR/EN language state and UI labels | `i18n` |
| `win_system_helpers` | Win32 Registry (`HKCU`/`HKLM`), hidden subprocess runner, `powercfg`, UDP DNS benchmark & apply | `win_helpers` |
| `sensors` (`ThermalSnapshot`) | GPU (`nvidia-smi`), LibreHardwareMonitor/OHM WMI thermal & fan snapshot, cooling policy | `sensors` |
| `scanner` (`ScanResult`, `DiskCleanupItem`, `DiagnosticFinding`, `SystemSpecs`, `DriverScanReport`, `SystemIntegrityReport`) | Disk cleanup scanner, duplicate finder, villain radar, dev disk hogs, downloads lifecycle, SFC/CBS integrity, driver freshness | `scanner` |
| `backup_manager` (`BackupSnapshot`, `DiskCleanupBackup`, `RecycleLogEntry`) | Reversible Windows settings snapshots, disk cleanup staging vault, recycle logs | `backup_manager` |
| `ai_optimizer` (`AIAnalysisSnapshot`, `AIOptimizationItem`, `OptimizationDryRunPreview`) | Profile-based Windows fine tuning (`balanced`/`gaming`/`quiet`) + Smart DNS orchestration | `ai_optimizer` |
| `capsules` (`CapsuleSpec`, `CapsuleRunResult`, `CapsuleDryRunPreview`, `CapsuleDeltaReport`, `AutoCapsuleWatcher`) | 1-click performance capsules (`balanced`/`gaming`/`editing`/`workstation`/`custom`), quick health fix, finding auto-fix, automatic process-triggered capsule watcher | `capsules` |
| `web_app` (`CoreOptimizerState`, `SystemAnomalyWatchdog`, `TrayController`) | Embedded HTTP REST API + static `web/` server, live anomaly watchdog, system tray, WebView2 desktop window | `rust/app` (Axum + Wry/Tao + Tray) |
