# CLAUDE.md

## Project Overview

nia-memo is a simple notepad application with image embedding support, built with Rust and egui.

## Tech Stack

- **Language**: Rust (2021 edition)
- **GUI**: egui 0.31 / eframe 0.31 (immediate mode GUI)
- **Image decoding**: image 0.25
- **Serialization**: serde / serde_json
- **File dialogs**: rfd 0.15
- **Dev environment**: Nix flake (fenix for Rust toolchain)

## Build

The project is configured for Windows cross-compilation by default (`.cargo/config.toml`).

```bash
# Native (Linux) build
cargo build --target x86_64-unknown-linux-gnu

# Windows cross-compilation (requires nix devshell)
nix develop --command cargo zigbuild --release --target x86_64-pc-windows-gnu

# Lint & format
cargo fmt
cargo clippy --target x86_64-unknown-linux-gnu
```

## Architecture

Single-file application (`src/main.rs`). Content is modeled as `Vec<ContentBlock>` where blocks are either `Text` or `Image`. Images are stored as external file path references. Files are saved in `.niamemo` JSON format with backward-compatible plain text loading.

## Key Shortcuts

- `Ctrl+N` New, `Ctrl+O` Open, `Ctrl+S` Save, `Ctrl+Shift+S` Save As
- `Ctrl+I` Insert Image
- Drag & drop images onto the window to insert
