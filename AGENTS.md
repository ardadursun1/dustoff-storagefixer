# AGENTS.md — dustoff-storagefixer

## Project Info
- **Repo:** `dustoff-storagefixer`
- **Binary:** `dustoff` (`[[bin]] name = "dustoff"` in `Cargo.toml`)
- **Stack:** Rust (Edition 2021+), cross-platform (primary: Windows `.exe`, secondary: macOS/Linux).

## Architecture Rules
1. **Core / UI Separation:** `src/core/` must have zero dependencies on `ratatui`, `crossterm`, or `clap`. Keep the core engine usable as a standalone library (`src/lib.rs`).
2. **Mandatory Pruning:** In `scanner.rs`, stop descending into matched target directories (e.g., `node_modules`) and calculate their sizes in parallel.
3. **Safety First:**
   - Never return an `ArtifactItem` without passing parent marker validation.
   - Always set `follow_links(false)` during traversal.
   - Default deletion mode must always be `DeleteMode::Trash`.

## Code Quality & Error Handling
- Avoid `unwrap()` and `expect()` in `src/core/`; use `thiserror` and explicit `Result` types.
- Skip and report filesystem permission errors or locked files without aborting scans/deletions.
- Run and pass these checks after every major change:
  - `cargo fmt --check`
  - `cargo clippy --all-targets -- -D warnings`
  - `cargo test`

## Testing Rules
- All scanner and cleaner tests must run in isolated `tempfile::TempDir` directories.
- Never write tests that touch real user directories.