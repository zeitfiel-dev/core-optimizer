# Architecture Decisions — Core Optimizer Rust Migration

## ADR-001: Whole-App Standalone Rust Architecture
Status: accepted (2026-12-07)
Context: Core Optimizer currently ships as a 25.4 MB PyInstaller bundle (`CoreOptimizer.exe`) running `web_app.py` (Python `ThreadingHTTPServer` + `pywebview` EdgeChromium + `pystray` + `web/` HTML/CSS/JS frontend). Legacy `ui_app.py` and `charts.py` (CustomTkinter/Matplotlib) are already excluded in `CoreOptimizer.spec`.
Decision: Migrate the active application (`web_app.py` and its 8 core backend modules) to a standalone pure Rust Windows binary (`CoreOptimizer.exe`) using `rust-anything`'s whole-app workflow (`app record` -> `app front-door` -> wave-by-wave unit porting + `app wire` -> `app lift`). Legacy `ui_app.py` and `charts.py` are out of scope.
Consequences: Eliminates the Python runtime and PyInstaller overhead; keeps the existing `web/` UI untouched and compatible with all `/api/*` JSON contracts.

## ADR-002: Rust Crate Replacements for Python Dependencies
Status: accepted (2026-12-07)
Context: `rust-anything analyze --whole-app` flagged external Python dependencies (`psutil`, `webview`, `pystray`, `clr`/`System`, `PIL`).
Decision:
- HTTP Server (`http.server.ThreadingHTTPServer`): `axum` + `tokio` + `tower-http` (or embedded static assets via `rust-embed`).
- System Metrics & Processes (`psutil`): `sysinfo` + `windows` (Win32 `psapi`/`processthreadsapi` for `EmptyWorkingSet`, priority boost, etc.).
- Windows Registry & OS APIs (`winreg`, `ctypes.windll`, `SHFILEOPSTRUCTW`): `winreg` + `windows` crate (Win32 Shell, DWM dark titlebar, `CreateMutexW` single-instance, `SetCurrentProcessExplicitAppUserModelID`).
- Desktop WebView2 Window (`pywebview`): `wry` + `tao` (native Windows WebView2, dark titlebar, close-confirm hook, minimize-to-tray).
- System Tray & Icons (`pystray`, `PIL`): `tray-icon` + `image` (or embedded `.ico` resource).
- Disk Walking & Hashing (`os.scandir`, `hashlib`): `walkdir` / `rayon` + `sha2`.
- Serialization & Config (`json`, `dataclasses`): `serde` + `serde_json` + `indexmap` (where key order matters).
- Regex (`re`): `regex` (and `fancy-regex` where lookaround/backreferences exist).
Consequences: Zero Python or .NET (`clr`/`pythonnet`) dependency in the final executable.

## ADR-003: Isolated Safe Recording & Equivalence Bar
Status: accepted (2026-12-07)
Context: Core Optimizer mutates real Windows settings (Registry, `powercfg`, DNS, Recycle Bin, disk caches). `rust-anything record` executes the real original code.
Decision:
- All work happens in a separate Git copy (`C:\Users\user\Desktop\Core Optimizer-rust`); the original folder on Desktop is never modified.
- Automated `app record` and unit `record` runs execute against an isolated temporary `APPDATA` directory and cover read-only, dry-run preview, static asset, authentication, and isolated-state endpoints.
- Host-mutating Windows operations (Registry writes, DNS apply, power plan changes, Recycle Bin deletion, disk cleanup) are verified via unit tests with mocked/temp targets and explicit user-approved dry-run/manual tests rather than blind automated mutation of the host OS.
- Equivalence bar: HTTP status codes, JSON keys/types, error codes (`401`/`403`/`404`), and TR/EN strings must match the original; dynamic machine telemetry (live CPU/RAM/timestamps/random alert IDs) is normalized via `app record` wildcards.
Consequences: 100% safe automated replay without risking host Windows configuration.

## ADR-004: Target Platform & Toolchain
Status: accepted (2026-12-07)
Context: Core Optimizer is a Windows desktop utility (`win32`/Win64).
Decision: Target `x86_64-pc-windows-msvc` with Rust stable (1.100+) and Visual Studio 2022 C++ Build Tools. Final release binary embeds `web/` and `CoreOptimizer.ico` into a single `CoreOptimizer.exe`.
Consequences: Requires MSVC linker (`link.exe`) for building and running `rust-anything` build/diff/gate/front-door steps.

## ADR-005: Dual-Mode Standalone Binary (Desktop WebView2 + Headless HTTP Replay)
Status: accepted (2026-12-07)
Context: Core Optimizer needs to launch cleanly as a native Windows GUI app with zero console window (`windows_subsystem = "windows"`), while `rust-anything app replay` verifies HTTP API parity by launching the binary with `PORT` and `RUST_ANYTHING_FALLBACK_LOG`.
Decision: Ship a single `CoreOptimizer.exe` binary that runs in headless HTTP server mode whenever `PORT`, `RUST_ANYTHING_FALLBACK_LOG`, or `--headless` is provided (isolating `APPDATA`/`TEMP` during replay), and launches the native `wry`/`tao` WebView2 window + `tray-icon` + background watchdog + single-instance mutex otherwise.
Consequences: The exact release `CoreOptimizer.exe` shipped to the user is directly verified by `rust-anything app replay` with 0.0% fallback.
