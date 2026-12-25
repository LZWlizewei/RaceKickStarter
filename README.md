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
  <a href="#one-shortcut-per-sim">Multiple sims</a> ·
  <a href="#add-a-steam-game">Steam games</a> ·
  <a href="#build-from-source">Build from source</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/reddit/iRacing-shortcuts.png">
    <img src="docs/reddit/iRacing.gif" width="640" alt="The original iRacing shortcut opens the UI. The new iRacing Rig shortcut starts MOZA Pit House, Crew Chief and iRacing UI in sequence.">
  </picture>
</p>

<p align="center">
  <a href="docs/reddit/iRacing.mp4">10-second demo</a> ·
  <a href="docs/reddit/iRacing-shortcuts.png">Compare shortcuts</a> ·
  <a href="docs/reddit/iRacing-profile.png">View profile</a>
</p>

Checking next week's schedule? Open **iRacing UI** as usual. When you're ready to race, double-click **iRacing Rig** to start your other apps too. The small badge on the game icon tells the two shortcuts apart.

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

> **Launching LMU, ACC or another game through Steam?** [Create the game's desktop shortcut in Steam first](#add-a-steam-game), then select it when you browse for the game.

RaceKickStarter opens with a sample profile called **iRacing Rig**. Click **Browse…** on each card to replace the example path with the program installed on your PC.

- The second card defaults to SimHub. To match the demo above, click **Browse…** on that card, select Crew Chief and rename the card **Crew Chief**.
- To keep SimHub and add another app, click **Browse & Add App**.
- If your wheelbase software already starts with Windows, switch it off in the top right of its card to skip it.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/iracing-dark-en.png">
  <img src="docs/images/iracing-light-en.png" width="100%" alt="The default iRacing Rig profile starts the wheelbase software, SimHub and iRacing UI in order.">
</picture>

### 2. Set the order and timing

Drag a card by the six dots in its top left corner. The blue line shows where it will land. To start SimHub before iRacing UI, drop it above the iRacing card.

![Dragging SimHub into position above iRacing UI, with a blue line marking the drop point](docs/images/reorder-en.png)

The sample profile starts the wheelbase software, waits **2 seconds**, starts SimHub, then waits **1.5 seconds** before opening iRacing UI. Use **− / +** between cards to adjust the wait by half a second, or type a value in seconds.

The timer starts when Windows receives the launch request. If your wheelbase is still initialising when the sim opens, increase the wait below the driver card.

### 3. Test the profile and create the shortcut

To use the game's icon, click **Set Primary** on its card. The game can still launch last. To use a custom `.ico` or `.png` instead, click the icon beside the profile name.

Click **Launch Now** to run the sequence and watch the status on each card. Once all your apps open as expected, click **Generate Shortcut**.

![The iRacing Rig header with the shortcut icon preview, Generate Shortcut and Launch Now](docs/images/shortcut-en.png)

Next time you race, double-click **iRacing Rig** on your desktop. The shortcut runs the saved profile without opening the editor or a console window.

## One shortcut per sim

Click **New** in the sidebar, give the profile a distinct name and add the apps you use with that sim. Click **Generate Shortcut** for each profile.

In this example, **LMU Rig** starts MOZA Pit House, waits **1.5 seconds**, opens SimHub, then waits **1 second** before starting Le Mans Ultimate. The ACC and iRacing shortcuts each keep their own settings.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/reddit/simracing-shortcuts.png">
    <img src="docs/reddit/simracing.gif" width="640" alt="Separate desktop shortcuts for ACC, Le Mans Ultimate and iRacing, with the launch order for LMU Rig illustrated below.">
  </picture>
</p>

<p align="center">
  <a href="docs/reddit/simracing.mp4">10-second demo</a> ·
  <a href="docs/reddit/simracing-shortcuts.png">Compare shortcuts</a> ·
  <a href="docs/reddit/simracing-profile.png">View LMU profile</a>
</p>

## Add a Steam game

These steps work for **Le Mans Ultimate (LMU)**, **Assetto Corsa Competizione (ACC)** and other games you launch through Steam.

1. In your **Steam Library**, right-click the game and choose **Manage → Add desktop shortcut**. Skip this step if the shortcut is already on your desktop.
2. In RaceKickStarter, click **Browse & Add App** to add a game or **Browse…** on the iRacing card to replace the sample game.
3. Select the Steam shortcut on your desktop, for example `Le Mans Ultimate.url`, and click **Open**. Windows may hide the `.url` extension.
4. Give your profile a distinct name such as **LMU Rig**, then click **Generate Shortcut**. Double-click **LMU Rig** to start the whole sequence.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/images/steam-en.png">
    <img src="docs/images/steam-setup-en.gif" width="880" alt="Right-clicking Le Mans Ultimate in Steam, finding Add desktop shortcut under Manage and selecting the shortcut in RaceKickStarter.">
  </picture>
</p>

**Keep the Steam shortcut in place.** RaceKickStarter saves its path. If you move or rename it, click **Browse…** on the game card to select it again.

To launch without keeping a desktop file, click **Add Blank Step** and enter `steam://rungameid/<AppID>` in **Application / URI**. Replace `<AppID>` with the game's numeric ID.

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

## Licence

Released under the [MIT License](LICENSE).
