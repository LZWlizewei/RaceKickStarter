# RaceKickStarter

A lightweight Windows GUI game launch generator built with **Rust**, **Tauri v2**, and **Svelte 5**.

Designed for sim-racing rigs and multi-tool game setups (such as wheelbase drivers, CrewChief, SimHub, overlays, and iRacing UI), RaceKickStarter lets you arrange your launch sequence in a minimalist macOS-inspired interface and choose between two clean launch paths:

1. **Zero-overhead Desktop Shortcut (`.lnk` → `race-kickstarter-runner.exe`)**: Creates a Windows `.lnk` shortcut on your Desktop that directly invokes the tiny native `race-kickstarter-runner.exe --profile "<id>"` CLI executable. No PowerShell scripts, no `conhost` hacks, no console flash, and no GUI overhead.
2. **Direct GUI Launch**: Click **Launch Now** inside the application to start every enabled step in order with live step-by-step progress feedback.

## Features

- **macOS minimalist interface**: Calm, high-clarity layout with **Light**, **Dark**, and **Auto (follow system)** appearance modes synchronised with the native Windows titlebar.
- **Bilingual UI**: Instant switching between **British English** and **简体中文**.
- **Primary application icon badging**: Mark any application in the sequence as **Primary Icon** to automatically extract its icon and composite a `KICKSTARTER` base layer underneath into a multi-resolution `.ico` (`16/32/48/64/256 px`).
- **Smooth pointer-based drag-and-drop**: Reorder applications effortlessly by dragging their grip handles and set exact inter-step wait delays.
- **Minimal footprint**: Two native Windows binaries — `race-kickstarter.exe` (~6.4 MB GUI configurator) and `race-kickstarter-runner.exe` (~0.3 MB headless runner).

## Building and Running

Requires Rust (`stable-x86_64-pc-windows-msvc`), Node.js (for frontend bundling), MSVC Build Tools, and the Windows WebView2 Runtime.

```powershell
# Install frontend dev dependencies and bundle UI
npm install
npm run build

# Build both the GUI and native runner in release mode
cargo build --workspace --release

# Run all workspace tests
cargo test --workspace
```

Both release binaries are written side-by-side to `target\release\`:
- `target\release\race-kickstarter.exe`
- `target\release\race-kickstarter-runner.exe`
