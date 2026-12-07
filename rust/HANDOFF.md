# Handoff — Core Optimizer Pure Rust Migration

## Current State
- **Workspace:** `C:\Users\user\Desktop\Core Optimizer-rust` (isolated Git copy; original Masaüstü folder untouched).
- **Standalone Release Binary:** `CoreOptimizer.exe` (built from `rust/app/` with `opt-level = "z"`, LTO, stripped, embedded `web/` assets and `CoreOptimizer.ico`).
- **Verification:** `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `rust-anything app replay . --build CoreOptimizer.exe` over 36 recorded HTTP cases with 0.0% fallback.

## Key Files
- [MAP.md](MAP.md) — Wave-by-wave migration status
- [DECISIONS.md](DECISIONS.md) — ADR-001 through ADR-005
- [GLOSSARY.md](GLOSSARY.md) — Python -> Rust module/type mapping
- [RULES.md](RULES.md) — Porting & safety rules
- [app-cases/replay-report.md](app-cases/replay-report.md) — Latest `rust-anything app replay` report

## How to Rebuild & Verify
```powershell
cd "C:\Users\user\Desktop\Core Optimizer-rust\rust\app"
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
Copy-Item target\release\CoreOptimizer.exe ..\..\CoreOptimizer.exe -Force
cd ..\..
rust-anything app replay . --build CoreOptimizer.exe
```
