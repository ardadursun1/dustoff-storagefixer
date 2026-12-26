# PRD: dustoff-storagefixer (v0.1 MVP)

## 1. Overview
`dustoff-storagefixer` (CLI/binary: `dustoff`) is a single-binary Rust tool for Windows and macOS that scans and safely cleans reproducible developer build/cache artifacts (`node_modules`, `target`, `.venv`, Unity `Library`, etc.) in parallel.

## 2. Scope (v0.1)

### In-Scope
- **Multi-Ecosystem Support:**
  - **Node.js:** `node_modules`, `.next`, `.nuxt`, `dist` (Marker: `package.json`)
  - **Rust:** `target` (Marker: `Cargo.toml`)
  - **Python:** `.venv`, `venv`, `__pycache__`, `.pytest_cache` (Marker: `pyproject.toml`, `requirements.txt`, or `.py` file in parent)
  - **Unity / C#:** `Library`, `Temp`, `Obj` (Markers: `Assets/` and `ProjectSettings/`)
  - **Java / Gradle:** `build`, `.gradle` (Marker: `pom.xml`, `build.gradle`, or `build.gradle.kts`)
- **Safety Verification:** Never list a target directory unless its parent contains the required ecosystem marker.
- **Parallel Scan & Pruning:** Multi-core traversal via `jwalk` + `rayon`; prune traversal upon matching a target directory and compute its size separately.
- **CLI & TUI (`clap` + `ratatui`):**
  - `dustoff [PATH]` (default: current directory)
  - `--older-than <DAYS>`: Filter projects untouched for N days
  - `--dry-run`: Report reclaimable space without deleting
  - `--permanent`: Bypass OS Trash and delete permanently
  - TUI controls: Arrow keys / `j-k` navigate, `Space` select, `s` sort (size/date), `d` delete with confirmation, `q` quit.
- **Safe Deletion:** Send to OS Trash (`trash` crate) by default.

### Out-of-Scope (v0.2+)
- System/global caches (`%TEMP%`, `~/Library/Caches`, Xcode `DerivedData`, global `npm`/`cargo` caches).
- Custom user rules via `.toml` config.
- Desktop GUI (`egui` or `Tauri`).

## 3. Technical & Safety Requirements
- **Symlink Protection:** Never follow symlinks or junctions.
- **Fault Tolerance:** Permission errors or locked files must not crash the app; collect them in `DeleteReport.failed_items`.
- **Single Binary:** `cargo build --release` produces a standalone `dustoff.exe` / `dustoff` binary with zero runtime dependencies.