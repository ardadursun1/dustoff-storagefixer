# dustoff-storagefixer (`dustoff`)

A fast, single-binary Rust tool for Windows and macOS that scans and safely cleans reproducible developer build/cache directories (`node_modules`, `target`, `.venv`, Unity `Library`, etc.) in parallel.

## Features (v0.1)
- Parallel directory traversal and pruning with `jwalk` + `rayon`
- Project marker verification to prevent accidental data loss
- Safe deletion to OS Trash by default (`--permanent` and `--dry-run` supported)
- Interactive `ratatui` terminal UI

## Build & Run
```bash
cargo build --release
./target/release/dustoff.exe .