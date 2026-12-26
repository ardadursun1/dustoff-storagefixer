# dustoff-storagefixer (`dustoff`)

A fast, single-binary Rust tool for Windows, macOS, and Linux that scans and safely cleans reproducible developer build and cache artifacts in parallel.

## Safety Guarantees
- **Parent Marker Validation:** A target directory is never listed or deleted unless its parent matches the required ecosystem marker.
- **No Symlink Traversal:** Directory symlinks and junctions are never followed (`follow_links(false)`).
- **Safe Deletion by Default:** Selected artifacts are moved to the OS Trash unless `--permanent` is explicitly passed.
- **Fault Tolerance:** Permission errors and locked files are skipped and reported without crashing.
- **Safe Global Cache Targeting:** `--system` only targets specific, reproducible developer caches (never `%TEMP%` or `~/Library/Caches` roots).

## Supported Ecosystems

| Ecosystem | Target Directories | Required Parent Marker |
| :--- | :--- | :--- |
| **Node.js** | `node_modules`, `.next`, `.nuxt`, `dist` | `package.json` |
| **Rust** | `target` | `Cargo.toml` |
| **Python** | `.venv`, `venv`, `__pycache__`, `.pytest_cache` | `pyproject.toml`, `requirements.txt`, or any `.py` file |
| **Unity / C#** | `Library`, `Temp`, `Obj` | Both `Assets/` and `ProjectSettings/` directories |
| **Java / Gradle** | `build`, `.gradle` | `pom.xml`, `build.gradle`, or `build.gradle.kts` |
| **Global Caches (`--system`)** | Cargo registry cache, NuGet packages, Gradle caches, pip cache, npm cache, Xcode `DerivedData`, Homebrew cache | Known OS-specific allowlist |

## CLI Usage

```text
dustoff [PATH] [OPTIONS]
```

| Flag / Argument | Description |
| :--- | :--- |
| `[PATH]` | Root directory to scan (priority: `CLI [PATH]` > `config.default_path` > `.`) |
| `--older-than <DAYS>` | Only include artifacts untouched for at least `DAYS` days |
| `--dry-run` | Print reclaimable space to stdout without launching the TUI or deleting files |
| `--permanent` | Bypass OS Trash and permanently delete selected artifacts |
| `--system` | Include known global developer caches in the scan |
| `--config <PATH>` | Load a specific TOML configuration file |

### Examples

```bash
# Launch interactive TUI using config default_path (or current directory)
dustoff

# Scan a specific workspace for artifacts untouched for 30+ days
dustoff ~/dev --older-than 30

# Include global developer caches in dry-run preview
dustoff ~/dev --system --dry-run

# Launch TUI with a custom config file
dustoff --config ~/.config/dustoff.toml
```

## Configuration (`.dustoff.toml`)

By default, `dustoff` looks for `.dustoff.toml` in the current directory or `dustoff.toml` in your OS user config directory (unless `--config <PATH>` is provided). Missing config files are ignored gracefully.

```toml
# Default root directory when no [PATH] argument is passed (supports ~)
default_path = "~/dev"

# Directories to skip completely during scanning
ignore_paths = ["~/dev/archived-project"]

# Default minimum age in days (overridden by --older-than)
min_age_days = 14

# Optional custom ecosystem rules (marker validation is always required)
[[custom_rules]]
name = "Go"
target_dirs = ["vendor"]
project_markers = ["go.mod"]
```

## TUI Keyboard Controls

| Key | Action |
| :--- | :--- |
| `↑` / `↓` or `j` / `k` | Navigate artifact list |
| `Space` | Toggle selection on current row |
| `a` | Select all / clear all |
| `s` | Toggle sort order (`Size ↓` ↔ `Date ↑`) |
| `d` | Open delete confirmation modal |
| `y` / `Enter` | Confirm deletion (inside modal) |
| `n` / `Esc` | Cancel deletion (inside modal) |
| `q` / `Esc` | Quit |

## Build & Test

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

The standalone release binary is produced at `target/release/dustoff.exe` (Windows) or `target/release/dustoff` (macOS/Linux).
