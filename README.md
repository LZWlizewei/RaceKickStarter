# RaceKickStarter

A lightweight Windows GUI game launch generator built with **Rust** and **Tauri v2**.

Designed for sim-racing rigs and multi-tool game setups (such as wheelbase drivers, SimHub, overlays, plugins, and iRacing UI), RaceKickStarter lets you visually arrange your launch sequence, configure delays, launch arguments, and icons, and choose between two launch paths:

1. **Zero-overhead Desktop Shortcut (`.lnk`)**: Generates a standalone PowerShell launch script in your chosen scripts directory and creates a Windows `.lnk` shortcut on your Desktop with your chosen `.ico` (or `.exe`) icon. Double-clicking the Desktop shortcut launches the entire suite silently via headless `conhost` — the RaceKickStarter GUI never opens.
2. **Direct GUI Launch**: Click **Launch Now** inside the application to start every enabled step in order with live step-by-step progress feedback.

## Features

- **Multiple launch profiles**: Maintain separate suites for iRacing, Assetto Corsa Competizione, or any other Windows game.
- **Drag-and-drop ordering**: Reorder applications smoothly by dragging their grip handles.
- **Inter-step delays**: Configure precise wait intervals between consecutive applications (e.g. `Wheelbase Driver → Wait 2.0 s → SimHub → Wait 1.5 s → iRacing UI`).
- **Custom icons & parameters**: Select `.ico` or `.exe` icons for the Desktop shortcut, pass custom launch arguments, and override working directories.
- **Live script preview**: Inspect the exact PowerShell launch script generated for the active profile.
- **Minimal footprint**: Zero frontend build pipeline or JavaScript framework overhead — static HTML/CSS/JS embedded directly into a native Tauri v2 executable.

## Building and Running

Requires Rust (`stable-x86_64-pc-windows-msvc`), MSVC Build Tools, and the Windows WebView2 Runtime.

```powershell
# Run in development mode
cargo run

# Build an optimised release binary
cargo build --release

# Run unit tests
cargo test
```

The optimised release executable is written to `target\release\race-kickstarter.exe`.
