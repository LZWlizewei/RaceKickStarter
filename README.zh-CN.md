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
  <a href="#每款游戏一个快捷方式">多游戏配置</a> ·
  <a href="#添加-steam-游戏">Steam 游戏</a> ·
  <a href="#从源码构建">从源码构建</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/reddit/iRacing-shortcuts.png">
    <img src="docs/reddit/iRacing.gif" width="640" alt="原版快捷方式只打开 iRacing UI。新生成的 iRacing Rig 会依次启动 MOZA Pit House、Crew Chief 和 iRacing UI。">
  </picture>
</p>

<p align="center">
  <a href="docs/reddit/iRacing.mp4">10 秒演示</a> ·
  <a href="docs/reddit/iRacing-shortcuts.png">快捷方式对比图</a> ·
  <a href="docs/reddit/iRacing-profile.png">查看方案截图</a>
</p>

想看下周跑哪条赛道，照常打开 **iRacing UI**。准备上车时，双击带角标的 **iRacing Rig**。上图这套方案会先开 MOZA Pit House 和 Crew Chief，再打开 iRacing UI。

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

> **通过 Steam 启动 LMU、ACC 或其他游戏？** 请先[在 Steam 里创建游戏的桌面快捷方式](#添加-steam-游戏)。桌面上已经有的话，直接选用即可。

打开自带的 **iRacing Rig** 方案，点每张卡片上的 **浏览…**，把示例路径换成你电脑上对应的程序路径。

- 默认方案的第二步是 SimHub。想用上面演示的配置，点这张卡片上的 **浏览…**，改选 Crew Chief，再把卡片名称改成 **Crew Chief**。
- 想保留 SimHub，再加一个 Overlay，点 **浏览并添加软件**。
- 如果基座驱动已随 Windows 启动，关掉卡片右上角的开关就能跳过这一步。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/iracing-dark-zh.png">
  <img src="docs/images/iracing-light-zh.png" width="100%" alt="默认的 iRacing Rig 方案依次启动基座驱动、SimHub 和 iRacing UI。">
</picture>

### 2. 调整顺序和等待时间

按住卡片左上角的六个点拖动，蓝线表示松手后的位置。比如要先开 SimHub，就把它拖到 iRacing UI 上方。

![拖动 SimHub，蓝线出现在 iRacing UI 上方](docs/images/reorder-zh.png)

默认方案先开基座驱动，等 **2 秒** 再开 SimHub，最后等 **1.5 秒** 打开 iRacing UI。点卡片之间的 **− / +** 每次调整半秒，也可以直接输入秒数。

等待时间从发出启动命令时算起。如果游戏打开时基座还在初始化，就把驱动下方的等待时间调长一些。

### 3. 测试并生成快捷方式

想让快捷方式沿用游戏图标，点游戏卡片上的 **设为主程序**。这只影响图标，游戏仍按列表顺序启动。也可以点方案名称左侧的图标，选择自己的 `.ico` 或 `.png`。

点 **立即启动** 试一次，留意每张卡片上的启动状态。确认程序都能打开后，点 **生成桌面快捷方式**。

![iRacing Rig 顶部的图标预览、生成桌面快捷方式和立即启动按钮](docs/images/shortcut-zh.png)

下次开赛前，直接双击桌面的 **iRacing Rig** 就行。RaceKickStarter 可以一直关着，启动时也不会弹出命令行窗口。

## 每款游戏一个快捷方式

点左上角的 **新建**，把顶部的方案名称改成 **LMU Rig**，再添加这款游戏要用的程序。给每套方案取不同的名字，分别点 **生成桌面快捷方式**。

下图的 **LMU Rig** 先启动 MOZA Pit House，等 **1.5 秒** 打开 SimHub，再等 **1 秒** 启动 Le Mans Ultimate。桌面上的 ACC 和 iRacing 快捷方式各自保留原来的设置。

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/reddit/simracing-shortcuts.png">
    <img src="docs/reddit/simracing.gif" width="640" alt="ACC、勒芒终极赛和 iRacing 各有独立的桌面快捷方式，下方演示 LMU Rig 的启动顺序。">
  </picture>
</p>

<p align="center">
  <a href="docs/reddit/simracing.mp4">10 秒演示</a> ·
  <a href="docs/reddit/simracing-shortcuts.png">快捷方式对比图</a> ·
  <a href="docs/reddit/simracing-profile.png">查看 LMU 方案截图</a>
</p>

## 添加 Steam 游戏

以下步骤适用于 **Le Mans Ultimate（LMU）**、**Assetto Corsa Competizione（ACC）** 和其他通过 Steam 启动的游戏。

1. 打开 **Steam 库**，右键点击游戏，选择 **管理 → 添加桌面快捷方式**。桌面上已有该游戏的快捷方式，就跳过这一步。
2. 在 RaceKickStarter 里点 **浏览并添加软件**。如果要替换示例方案里的 iRacing，就点那张卡片上的 **浏览…**。
3. 选中桌面上的 Steam 游戏快捷方式，例如 `Le Mans Ultimate.url`，再点 **打开**。Windows 可能会隐藏 `.url` 后缀。
4. 给方案取个容易区分的名字，例如 **LMU Rig**，再点 **生成桌面快捷方式**。以后双击 **LMU Rig** 就能按顺序启动整套程序。

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/images/steam-zh.png">
    <img src="docs/images/steam-setup-zh.gif" width="880" alt="在 Steam 库里右键点击 Le Mans Ultimate，展开管理菜单找到添加桌面快捷方式，再到 RaceKickStarter 里选中该快捷方式。">
  </picture>
</p>

**请保留 Steam 创建的游戏快捷方式。** RaceKickStarter 保存的是它的路径。如果移动或重命名了这个文件，请点游戏卡片上的 **浏览…** 重新选择。

如果不想保留桌面文件，也可以点 **添加空白步骤**，在 **程序路径 / URI** 中填入 `steam://rungameid/<AppID>`，将 `<AppID>` 换成游戏的数字 ID。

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

## 开源协议

本项目基于 [MIT License](LICENSE) 开源。
