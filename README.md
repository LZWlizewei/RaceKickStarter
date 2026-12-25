# RaceKickStarter

A lightweight Windows GUI game launch generator built with **Rust**, **Tauri v2**, and **Svelte 5**.

Designed for sim-racing rigs and multi-tool game setups (such as wheelbase drivers, CrewChief, SimHub, overlays, and iRacing UI), RaceKickStarter lets you arrange your launch sequence in a minimalist macOS-inspired interface, configure delays and launch parameters, and choose between two launch paths:

1. **Zero-overhead Desktop Shortcut (`.lnk`)**: Generates a standalone PowerShell launch script in your chosen scripts folder and creates a Windows `.lnk` shortcut on your Desktop. Mark any application in the sequence as the **Primary Icon**, and RaceKickStarter automatically extracts its icon and composites a crisp `KICKSTARTER` base layer underneath to distinguish it from the stock shortcut.
2. **Direct GUI Launch**: Click **Launch Now** inside the application to start every enabled step in order with live step-by-step progress feedback.

## Features

- **macOS minimalist design**: Calm, high-clarity layout with **Light**, **Dark**, and **Auto (follow system)** appearance modes synchronised with the native Windows titlebar.
- **Primary application icon badging**: Pick a primary application (`.exe`, `.lnk`, or custom `.ico`/`.png`) and automatically generate a multi-resolution `.ico` (`16/32/48/64/256 px`) featuring a `KICKSTARTER` base badge underneath.
- **Drag-and-drop ordering & delays**: Reorder applications smoothly and set exact wait intervals between consecutive steps.
- **Live script preview**: Inspect the exact PowerShell launch script generated for the active profile.
- **Lightweight footprint**: Compiled Svelte 5 + Vite assets embedded directly into a compact native Tauri v2 executable.

## Building and Running

Requires Rust (`stable-x86_64-pc-windows-msvc`), Node.js (for frontend bundling), MSVC Build Tools, and the Windows WebView2 Runtime.

```powershell
# Install frontend dev dependencies
npm install

# Build frontend bundle
npm run build

# Run in development mode
cargo run

# Build an optimised release binary
cargo build --release

# Run Rust tests
cargo test
```

The optimised release executable is written to `target\release\race-kickstarter.exe`.
