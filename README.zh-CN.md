<h1 align="center">
  <img src="docs/images/icon.png" width="72" alt=""><br>
  RaceKickStarter
</h1>

<p align="center">双击一个桌面快捷方式，按顺序启动基座驱动、Overlay 和游戏。</p>

<p align="center">
  <a href="README.md">English (UK)</a> · <strong>简体中文</strong>
</p>

<p align="center">
  <a href="https://github.com/LZWlizewei/RaceKickStarter/releases"><strong>下载 Windows x64 版</strong></a> ·
  <a href="#创建桌面快捷方式">快速上手</a> ·
  <a href="#添加-steam-游戏">Steam 游戏</a> ·
  <a href="#从源码构建">从源码构建</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/iracing-dark-zh.png">
  <img src="docs/images/iracing-light-zh.png" width="100%" alt="RaceKickStarter 简体中文界面。iRacing Rig 依次启动基座驱动、SimHub 和 iRacing UI，左侧可切换到 Le Mans Ultimate。">
</picture>

## 下载与安装

支持 Windows 10 / 11 x64。打开 [Releases](https://github.com/LZWlizewei/RaceKickStarter/releases)，在最新版本的 **Assets** 下选择安装版或便携版。

| 版本 | 文件名结尾 | 使用方法 |
| --- | --- | --- |
| 安装版 | `_x64-setup.exe` | 运行安装程序，选择安装目录。 |
| 便携版 | `-windows-x64-portable.zip` | 解压到有写入权限的目录，打开 `race-kickstarter.exe`。两个 `.exe` 文件要放在一起。 |

当前版本尚未签名，Windows SmartScreen 可能会显示警告。请先确认文件来自本项目的 Releases 页面。

**切换中文**　首次打开时，点左下角的 **Language**，选择 **简体中文**。启动器支持 11 种语言，外观可选浅色、深色或跟随系统。

## 创建桌面快捷方式

### 1. 选好要启动的程序

打开自带的 **iRacing Rig** 方案，点每张卡片上的 **浏览…**，把示例路径换成你电脑上对应的程序路径。

- 要加 Crew Chief 或其他 Overlay，点 **浏览并添加软件**。
- 如果基座驱动已随 Windows 启动，关掉卡片右上角的开关就能跳过这一步。
- 想给另一款游戏单独配一套，点左上角的 **新建**，再点顶部的方案名称改名。

### 2. 调整顺序和等待时间

按住卡片左上角的六个点拖动，蓝线表示松手后的位置。比如要先开 SimHub，就把它拖到 iRacing UI 上方。

![拖动 SimHub，蓝线出现在 iRacing UI 上方](docs/images/reorder-zh.png)

默认方案先开基座驱动，等 **2 秒** 再开 SimHub，最后等 **1.5 秒** 打开 iRacing UI。点卡片之间的 **− / +** 每次调整半秒，也可以直接输入秒数。

等待时间从发出启动命令时算起。如果游戏打开时基座还在初始化，就把驱动下方的等待时间调长一些。

### 3. 测试并生成快捷方式

点 **立即启动** 试一次，留意每张卡片上的启动状态。确认程序都能打开后，点 **生成桌面快捷方式**。

![iRacing Rig 顶部的图标预览、生成桌面快捷方式和立即启动按钮](docs/images/shortcut-zh.png)

下次开赛前，直接双击桌面的 **iRacing Rig** 就行。RaceKickStarter 可以一直关着，启动时也不会弹出命令行窗口。

想让快捷方式沿用游戏图标，点游戏卡片上的 **设为主程序**。这只影响图标，游戏仍按列表顺序启动。也可以点方案名称左侧的图标，选择自己的 `.ico` 或 `.png`。生成时会加上 RaceKickStarter 角标。

## 添加 Steam 游戏

以 Le Mans Ultimate 为例，点 **浏览并添加软件**，选中 Steam 在桌面上创建的 `Le Mans Ultimate.url` 快捷方式。

![Le Mans Ultimate 启动卡片，程序路径指向 Steam 创建的 .url 文件](docs/images/steam-zh.png)

已有 Steam 启动链接的话，点 **添加空白步骤**，把 `steam://rungameid/<AppID>` 填到 **程序路径 / URI**，将 `<AppID>` 换成游戏的数字 ID。

## 常见问题

**改了方案，需要重新生成快捷方式吗？**

修改顺序、路径、开关、等待时间或启动参数后，等顶部显示 **已保存**，原快捷方式下次就会读取新设置。如果要更新桌面快捷方式的名称或图标，或是移动了便携版目录，请重新生成快捷方式。

**双击后少开了一个程序，怎么排查？**

用 **立即启动** 再跑一次，留意报错的卡片。检查开关和程序路径，把额外选项单独填在 **启动参数** 里。启动本地程序时，**工作目录** 留空会默认使用程序所在的文件夹。

**怎么备份方案？**

备份程序目录下的 `data\config.json` 即可，里面还保存了语言和外观设置。`data\icons\` 存放快捷方式图标，`data\webview\` 存放 WebView2 缓存。

<details>
<summary><strong>查看桌面快捷方式调用的命令</strong></summary>

展开窗口底部的 **桌面快捷方式启动命令**，可以看到当前方案的完整命令。以默认方案为例，在程序目录下运行以下 PowerShell 命令也能启动已保存的方案。

```powershell
.\race-kickstarter-runner.exe --profile "iracing-rig"
```

`--profile` 后面填方案 ID，显示名称可以单独修改。

</details>

## 从源码构建

界面使用 Svelte 5，桌面应用使用 Rust 和 Tauri 2。构建需要 Windows 10 / 11、MSVC Build Tools、Rust（`stable-x86_64-pc-windows-msvc`）、Node.js 20+ 和 WebView2 Runtime。

在仓库根目录运行以下命令。

```powershell
npm ci
npm run build
cargo build --workspace --release
```

构建完成后，`target\release\` 下会生成 `race-kickstarter.exe` 和 `race-kickstarter-runner.exe`。

<details>
<summary>运行测试和 Clippy 检查</summary>

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

</details>
