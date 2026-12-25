# RaceKickStarter

[English (UK)](README.md) | **简体中文**

基于 Rust、Tauri v2 与 Svelte 5 开发的轻量级 Windows 游戏联启工具。

玩模拟赛车时，启动游戏往往伴随着一整套周边软件——方向盘驱动、CrewChief、SimHub、遥测仪表盘与 iRacing UI。RaceKickStarter 用于编排这些软件的启动顺序、等待延迟与启动参数，并生成带专属图标的桌面快捷方式。

## 主要功能

- **多套启动方案**：按游戏或场景维护独立配置（如 iRacing、LMU、ACC 等），按住左侧手柄拖拽排序，支持单步启用/禁用、自定义启动参数、工作目录与步骤间等待时间。
- **两种启动方式**：
  - **桌面快捷方式（`.lnk`）**：直接调用同目录下的轻量级原生程序 `race-kickstarter-runner.exe --profile "<id>"`（约 180 KB）。双击图标即按序启动整套软件，无黑框弹窗，GUI 全程不启动。
  - **GUI 内直接启动**：在主界面点击 **立即启动**，按顺序执行并在每张卡片上实时显示当前状态。
- **主程序图标自动合成**：在列表中指定主程序（支持 `.exe`、`.lnk`、`.ico`、`.png`），自动提取图标并在底部叠加 `01-Apex` 样式底标，输出覆盖 `16`–`256 px` 全尺寸的 `.ico` 文件用于桌面快捷方式。
- **外观与多语言**：支持浅色、深色与跟随系统三种外观模式（同步切换原生窗口标题栏），内置与 iRacing 官方一致的 11 种界面语言（`en-GB`、`zh-CN`、`zh-TW`、`de-DE`、`fr-FR`、`es-ES`、`it-IT`、`pt-BR`、`nl-NL`、`ja-JP`、`ko-KR`）。

## 下载与安装

前往 [Releases](https://github.com/LZWlizewei/RaceKickStarter/releases) 页面获取最新版本：

- **安装包**：`RaceKickStarter_0.1.0_x64-setup.exe`（NSIS 用户级安装包，支持自定义安装路径）。
- **便携版**：解压 `RaceKickStarter-v0.1.0-windows-x64-portable.zip` 到任意目录，保持 `race-kickstarter.exe` 与 `race-kickstarter-runner.exe` 位于同一文件夹即可。

> **关于 Windows SmartScreen 提示**：当前发布版本尚未进行代码签名，首次运行时 Windows 可能会弹出「Windows 已保护你的电脑」提示，点击 **更多信息** -> **仍要运行** 即可正常安装或启动。

## 配置存储说明

所有运行时文件均存放在程序安装目录下的 `data\` 子目录中，不依赖 `%APPDATA%` 或 `%LOCALAPPDATA%` 系统路径：

- `data\config.json` — 启动方案、顺序、主题与语言配置
- `data\icons\` — 合成后的桌面快捷方式 `.ico` 图标
- `data\webview\` — WebView2 运行时缓存

桌面快捷方式通过 `--profile "<id>"` 读取最新配置，后续调整启动顺序、延迟或参数后无需重新生成 `.lnk` 文件。

## 从源码构建

环境要求：Windows 10/11、Rust（`stable-x86_64-pc-windows-msvc`）、MSVC Build Tools、Node.js 20+ 与 WebView2 Runtime。

```powershell
# 安装前端依赖并打包界面资源
npm ci
npm run build

# 编译 GUI 与原生 runner
cargo build --workspace --release

# 运行测试与 Clippy 检查
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

编译产物位于：
- `target\release\race-kickstarter.exe`
- `target\release\race-kickstarter-runner.exe`
