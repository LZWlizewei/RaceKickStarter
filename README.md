<h1 align="center">
  <img src="docs/images/icon.png" width="72" alt=""><br>
  RaceKickStarter
</h1>

<p align="center">Start your wheelbase software, overlays and sim in order from one desktop shortcut.</p>

<p align="center">
  <strong>English (UK)</strong> · <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <a href="https://github.com/LZWlizewei/RaceKickStarter/releases"><strong>Download for Windows x64</strong></a> ·
  <a href="#create-a-desktop-shortcut">Quick start</a> ·
  <a href="#add-a-steam-game">Steam games</a> ·
  <a href="#build-from-source">Build from source</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/iracing-dark-en.png">
  <img src="docs/images/iracing-light-en.png" width="100%" alt="RaceKickStarter showing the iRacing Rig profile with a wheelbase driver, SimHub and iRacing UI in order. A separate Le Mans Ultimate profile sits in the sidebar.">
</picture>

## Download and install

For Windows 10 or 11 (x64), choose one of the two downloads under **Assets** on the [Releases page](https://github.com/LZWlizewei/RaceKickStarter/releases).

| Edition | Filename ends in | How to start |
| --- | --- | --- |
| Installer | `_x64-setup.exe` | Run the installer and choose an installation folder. |
| Portable | `-windows-x64-portable.zip` | Extract the archive to a writable folder and open `race-kickstarter.exe`. Keep both `.exe` files together. |

The current builds are unsigned, so Windows SmartScreen may show a warning. Check that the file came from this project's Releases page before opening it.

Choose from 11 languages at the bottom of the sidebar. Under **Appearance**, pick **Light** or **Dark**, or leave it on **Auto** to follow Windows.

## Create a desktop shortcut

### 1. Choose your apps

RaceKickStarter opens with a sample profile called **iRacing Rig**. Click **Browse…** on each card to replace the example path with the program installed on your PC.

- Click **Browse & Add App** to add Crew Chief, an overlay or any other tool.
- If your wheelbase software already starts with Windows, switch it off in the top right of its card to skip it.
- For a separate setup, click **New** in the sidebar and edit the profile name at the top of the window.

### 2. Set the order and timing

Drag a card by the six dots in its top left corner. The blue line shows where it will land. To start SimHub before iRacing UI, drop it above the iRacing card.

![Dragging SimHub into position above iRacing UI, with a blue line marking the drop point](docs/images/reorder-en.png)

The sample profile starts the wheelbase software, waits **2 seconds**, starts SimHub, then waits **1.5 seconds** before opening iRacing UI. Use **− / +** between cards to adjust the wait by half a second, or type a value in seconds.

The timer starts when Windows receives the launch request. If your wheelbase is still initialising when the sim opens, increase the wait below the driver card.

### 3. Test the profile and create the shortcut

Click **Launch Now** to run the sequence and watch the status on each card. Once all your apps open as expected, click **Generate Shortcut**.

![The iRacing Rig header with the shortcut icon preview, Generate Shortcut and Launch Now](docs/images/shortcut-en.png)

Next time you race, double-click **iRacing Rig** on your desktop. The shortcut runs the saved profile without opening the editor or a console window.

To use the game's icon, click **Set Primary** on its card. This only changes the icon, so the game can still launch last. You can also click the icon beside the profile name to choose a custom `.ico` or `.png` file. RaceKickStarter adds its badge when it creates the shortcut.

## Add a Steam game

For Le Mans Ultimate, click **Browse & Add App** and select the `Le Mans Ultimate.url` shortcut that Steam created on your desktop.

![Le Mans Ultimate with the Steam desktop shortcut in the Application / URI field](docs/images/steam-en.png)

If you already have a Steam launch link, click **Add Blank Step** and paste it into **Application / URI**. The format is `steam://rungameid/<AppID>`, where `<AppID>` is the game's numeric ID.

## Common questions

**Do I need to recreate the shortcut after editing a profile?**

Changes to the order, paths, switches, delays and arguments take effect on the next launch once the header shows **Saved**. Generate the shortcut again to update its desktop name or icon, or after moving the portable folder.

**One of my apps didn't open. How do I find out why?**

Run the profile with **Launch Now** and watch for an error on the card. Check that the step is enabled and the path is correct. Put any extra options in **Launch Arguments**. For local programs, a blank **Working Directory** defaults to the program's folder.

**How do I back up my profiles?**

Copy `data\config.json` from the application folder. It also stores your language and theme. The `data\icons\` folder holds shortcut icons and `data\webview\` holds the WebView2 cache.

<details>
<summary><strong>Which command does the desktop shortcut run?</strong></summary>

Expand **Desktop Shortcut Command** at the bottom of the window to see the full command for the selected profile. To run the saved sample profile from PowerShell, open the application folder and run the following command.

```powershell
.\race-kickstarter-runner.exe --profile "iracing-rig"
```

The value after `--profile` is the profile ID. You can change the display name independently.

</details>

## Build from source

RaceKickStarter uses Rust, Tauri 2 and Svelte 5. You'll need Windows 10 or 11, MSVC Build Tools, Rust (`stable-x86_64-pc-windows-msvc`), Node.js 20+ and the WebView2 Runtime.

Run these commands from the repository root.

```powershell
npm ci
npm run build
cargo build --workspace --release
```

Both `race-kickstarter.exe` and `race-kickstarter-runner.exe` are built in `target\release\`.

<details>
<summary>Run tests and Clippy</summary>

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

</details>
