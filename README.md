# Dustoff (`dustoff-storagefixer`)

A fast, cross-platform **Storage Analyzer & Developer Cache Cleaner** built in Rust — available as both a **native Tauri v2 desktop application** and a **single-binary CLI / interactive TUI** (`dustoff`).

---

## Features (v1.0.0)

### Desktop GUI (`gui/` — Tauri v2 + React + TypeScript)
- **Disk Analyzer:** Parallel directory breakdown with an interactive SVG **Donut Chart** & **Segmented Bar**, click-to-drill-down navigation, breadcrumbs, clickable column sorting, live table filtering, Reveal in Explorer, and direct deletion.
- **Quick Clean:** Multi-ecosystem build/cache artifact scanner with one-click `--system` global developer cache toggle.
- **Large File Finder:** Instant scan across `50 MB`, `100 MB`, `500 MB`, and `1 GB` thresholds with sortable name, extension, size, and modified date columns.
- **Duplicate Finder:** 3-stage parallel scanner (exact file size → 4 KB partial `BLAKE3` hash → streaming full `BLAKE3` hash) with **Auto-Select Copies** (preserves the oldest original file per group) and last-copy deletion warnings.
- **Settings & Localization:** Built-in visual editor for `dustoff.toml`, Dark/Light themes, and instant **Turkish / English (`TR` / `EN`)** switching.
- **Non-Blocking & Cancellable:** Heavy filesystem work runs on background worker threads with instant `AtomicBool` scan cancellation.

### CLI & Terminal UI (`dustoff`)
- Interactive `ratatui` TUI with live background scanning, keyboard navigation, sorting, and confirmation modals.
- Headless CLI modes for `--dry-run`, `--analyze`, and `--large-files [MB]`.

---

## Safety Guarantees

- **OS Trash by Default (`DeleteMode::Trash`):** Files and folders are sent to the OS Recycle Bin / Trash unless permanent deletion is explicitly confirmed.
- **Parent Marker Validation:** Build directories (`node_modules`, `target`, `.venv`, `Library`, `build`, etc.) are never listed or cleaned unless their parent directory contains the required project marker.
- **No Symlink or Junction Traversal:** All walkers enforce `follow_links(false)` and reject deleting symlinks.
- **Windows OneDrive / Cloud Placeholder Protection:** Reparse-point directories (`FILE_ATTRIBUTE_REPARSE_POINT`) are pruned, and OneDrive Files On-Demand placeholders (`OFFLINE`, `RECALL_ON_OPEN`, `RECALL_ON_DATA_ACCESS`) are never opened or hashed — preventing unintended cloud downloads or hangs.
- **Protected System Root Blocklist:** Critical OS paths (`C:\`, `C:\Windows`, `C:\Program Files`, `C:\Users`, `/`, `/System`, `/usr`, `/bin`, `/etc`, etc.) are strictly blocked from deletion.
- **Fault Tolerance:** Locked files and permission errors are skipped and reported without aborting scans or cleanups.

---

## Supported Ecosystems (Quick Clean)

| Ecosystem | Target Directories | Required Parent Marker |
| :--- | :--- | :--- |
| **Node.js** | `node_modules`, `.next`, `.nuxt`, `dist` | `package.json` |
| **Rust** | `target` | `Cargo.toml` |
| **Python** | `.venv`, `venv`, `__pycache__`, `.pytest_cache` | `pyproject.toml`, `requirements.txt`, or any `.py` file |
| **Unity / C#** | `Library`, `Temp`, `Obj` | Both `Assets/` and `ProjectSettings/` directories |
| **Java / Gradle** | `build`, `.gradle` | `pom.xml`, `build.gradle`, or `build.gradle.kts` |
| **Global Caches (`--system`)** | Cargo registry cache, NuGet packages, Gradle caches, pip cache, npm cache, Xcode `DerivedData`, Homebrew cache | OS-specific safe allowlist (never `%TEMP%` or `~/Library/Caches` roots) |

---

## CLI & TUI Usage

```text
dustoff [PATH] [OPTIONS]
```

| Flag / Argument | Description |
| :--- | :--- |
| `[PATH]` | Root directory to scan (priority: `CLI [PATH]` > `config.default_path` > `.`) |
| `--older-than <DAYS>` | Only include project artifacts untouched for at least `DAYS` days |
| `--system` | Include known global developer caches in the scan |
| `--dry-run` | Report reclaimable space to stdout without launching the TUI or deleting files |
| `--permanent` | Bypass OS Trash and permanently delete selected artifacts |
| `--analyze` | Print directory/file disk usage breakdown with percentage bars |
| `--large-files [MB]` | List largest files above threshold in MiB (default: `100`) |
| `--config <PATH>` | Load a specific TOML configuration file |

### CLI Examples

```bash
# Launch interactive TUI
dustoff ~/dev

# Preview reclaimable space including global developer caches
dustoff ~/dev --system --dry-run

# Print folder size distribution in terminal
dustoff ~/dev --analyze

# List files >= 250 MiB
dustoff ~/dev --large-files 250
```

### TUI Keyboard Controls

| Key | Action |
| :--- | :--- |
| `↑` / `↓` or `j` / `k` | Navigate artifact list |
| `Space` | Toggle selection on current row |
| `a` | Select all / clear all |
| `s` | Toggle sort order (`Size ↓` ↔ `Date ↑`) |
| `d` | Open delete confirmation modal |
| `y` / `Enter` | Confirm deletion |
| `n` / `Esc` | Cancel deletion |
| `q` / `Esc` | Quit |

---

## Configuration (`dustoff.toml` / `.dustoff.toml`)

`dustoff` loads `.dustoff.toml` from the current directory or `dustoff.toml` from your OS user config directory (also editable via the Desktop GUI **Settings** tab). Missing config files fall back to safe defaults.

```toml
# Default root directory when no [PATH] argument is passed (supports ~)
default_path = "~/dev"

# Directories to skip completely during scanning
ignore_paths = ["~/dev/archived-project"]

# Default minimum project age in days (overridden by --older-than)
min_age_days = 14

# Optional custom ecosystem rules (marker validation is always enforced)
[[custom_rules]]
name = "Go"
target_dirs = ["vendor"]
project_markers = ["go.mod"]
```

---

## Build & Package from Source

### 1. Core Library & CLI/TUI Binary

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

Produces the standalone binary at `target/release/dustoff.exe` (Windows) or `target/release/dustoff` (macOS/Linux).

### 2. Desktop GUI (Tauri v2)

```bash
cd gui
npm install

# Run desktop app in development mode
npx tauri dev

# Build production desktop app & OS installers (.exe / .msi / .dmg / .AppImage)
npx tauri build
```

---

## License

MIT — see [LICENSE](./LICENSE).
