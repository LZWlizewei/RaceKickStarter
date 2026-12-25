# RaceKickStarter

**English (UK)** | [简体中文](README.zh-CN.md)

A lightweight Windows launch sequence manager built with Rust, Tauri v2, and Svelte 5.

Sim racing setups usually require several utilities alongside the simulator itself — wheelbase drivers, CrewChief, SimHub, telemetry overlays, and iRacing UI. RaceKickStarter lets you organise those applications into ordered profiles with custom wait delays, launch arguments, and Desktop shortcuts.

## Features

- **Ordered launch profiles**: Create separate profiles for different titles (iRacing, LMU, ACC, etc.), drag cards by their grip handle to change the order, toggle individual steps on or off, and set inter-step delays in seconds.
- **Two launch paths**:
  - **Desktop shortcut (`.lnk`)**: Points directly to the bundled `race-kickstarter-runner.exe --profile "<id>"` (~180 KB native executable). Double-clicking the Desktop icon starts the sequence with no console window and without opening the GUI.
  - **Direct GUI launch**: Click **Launch Now** inside the window to start every enabled step with live per-step status feedback.
- **Automatic shortcut icon badging**: Mark any step as the primary application (`.exe`, `.lnk`, `.ico`, or `.png`) to extract its icon and overlay the `01-Apex` Kickstarter badge across all Windows icon sizes (`16`–`256 px`).
- **Appearance & languages**: Light, Dark, and Auto (follow Windows system theme) modes, plus 11 UI languages matching iRacing's official language list (`en-GB`, `zh-CN`, `zh-TW`, `de-DE`, `fr-FR`, `es-ES`, `it-IT`, `pt-BR`, `nl-NL`, `ja-JP`, `ko-KR`).

## Installation

Download the latest release from the [Releases](https://github.com/LZWlizewei/RaceKickStarter/releases) page:

- **Installer**: `RaceKickStarter_0.1.0_x64-setup.exe` (NSIS per-user installer supporting custom installation directories).
- **Portable**: Extract `RaceKickStarter-v0.1.0-windows-x64-portable.zip` to a folder of your choice and keep `race-kickstarter.exe` and `race-kickstarter-runner.exe` in the same directory.

> **Note on Windows SmartScreen**: Release binaries are not code-signed yet, so Windows may show a "Windows protected your PC" prompt on first launch. Click **More info** -> **Run anyway** to proceed.

## How Configuration Works

All runtime files live inside `<install_dir>\data\` alongside the executable — nothing is written to Windows `%APPDATA%` or `%LOCALAPPDATA%`:

- `data\config.json` — profiles, sequence order, theme, and language
- `data\icons\` — composited Desktop shortcut `.ico` files
- `data\webview\` — WebView2 runtime cache

Because Desktop shortcuts pass `--profile "<id>"` to `race-kickstarter-runner.exe`, edits to launch order, arguments, or delays take effect immediately without regenerating the `.lnk` file.

## Building from Source

Requirements: Windows 10/11, Rust (`stable-x86_64-pc-windows-msvc`), MSVC Build Tools, Node.js 20+, and the WebView2 Runtime.

```powershell
# Install frontend dependencies and build static assets
npm ci
npm run build

# Build both the GUI and the native runner
cargo build --workspace --release

# Run tests and Clippy
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Output binaries:
- `target\release\race-kickstarter.exe`
- `target\release\race-kickstarter-runner.exe`
