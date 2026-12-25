export type Lang = 'en' | 'zh';

export interface DemoSpec {
  id: 'iracing' | 'multisim';
  tabLabel: string;
  gif: string;
  staticFallback: string;
  mp4: string;
  caption: string;
  steps: [string, string, string];
  waits: [string, string];
}

export interface Copy {
  title: string;
  eyebrow: string;
  heroLine1: string;
  heroLine2: string;
  heroSubtitle: string;
  ctaDownload: string;
  ctaGithub: string;
  demos: DemoSpec[];
  mp4Label: string;
  seqLiveLabel: string;
  pillars: { title: string; desc: string }[];
  editorLabel: string;
  editorThemeLight: string;
  editorThemeDark: string;
  downloadTitle: string;
  downloadSub: string;
  btnInstaller: string;
  btnPortable: string;
  footerReleases: string;
  footerReadme: string;
  ipTooltipPrefix: string;
}

export const COPY: Record<Lang, Copy> = {
  en: {
    title: 'RaceKickStarter — One Shortcut for Your Sim Rig',
    eyebrow: 'Windows 10 / 11 · Open Source',
    heroLine1: 'One shortcut.',
    heroLine2: 'Your entire sim rig in order.',
    heroSubtitle:
      'Launch wheelbase software, overlays, spotter, and sim in sequence — keeping your original game shortcut untouched.',
    ctaDownload: 'Download for Windows',
    ctaGithub: 'GitHub',
    demos: [
      {
        id: 'iracing',
        tabLabel: 'iRacing Rig',
        gif: 'reddit/iRacing.gif',
        staticFallback: 'reddit/iRacing-shortcuts.png',
        mp4: 'reddit/iRacing.mp4',
        caption: 'Original iRacing UI stays untouched. Double-click the badged iRacing Rig shortcut when ready to race.',
        steps: ['MOZA Pit House', 'Crew Chief', 'iRacing UI'],
        waits: ['1.5 s', '1.0 s'],
      },
      {
        id: 'multisim',
        tabLabel: 'Multi-Sim',
        gif: 'reddit/simracing.gif',
        staticFallback: 'reddit/simracing-shortcuts.png',
        mp4: 'reddit/simracing.mp4',
        caption: 'Separate desktop shortcuts for ACC, Le Mans Ultimate, and iRacing — each with its own apps and delays.',
        steps: ['MOZA Pit House', 'SimHub', 'Le Mans Ultimate'],
        waits: ['1.5 s', '1.0 s'],
      },
    ],
    mp4Label: 'MP4',
    seqLiveLabel: 'SEQUENCE',
    pillars: [
      {
        title: 'Ordered & Timed',
        desc: 'Drag cards to reorder and tune 0.5 s delays between drivers, overlays, and sim.',
      },
      {
        title: 'Badged & Silent',
        desc: 'Distinct desktop shortcut icon. Runs headlessly with zero console popups.',
      },
      {
        title: 'Steam & Multi-Sim',
        desc: 'Mix local .exe apps, Steam .url shortcuts, and steam:// URIs per game.',
      },
    ],
    editorLabel: 'Visual Profile Editor',
    editorThemeLight: 'Light',
    editorThemeDark: 'Dark',
    downloadTitle: 'Ready for the grid.',
    downloadSub: 'Free, open source, built with Rust & Tauri 2 for Windows x64.',
    btnInstaller: 'Installer (.exe)',
    btnPortable: 'Portable (.zip)',
    footerReleases: 'Releases',
    footerReadme: 'README',
    ipTooltipPrefix: 'Auto · IP',
  },
  zh: {
    title: 'RaceKickStarter — 模拟赛车一键顺序启动器',
    eyebrow: 'Windows 10 / 11 · 开源免费',
    heroLine1: '一个快捷方式，',
    heroLine2: '按顺序启动整套赛车软件。',
    heroSubtitle:
      '依次启动基座驱动、Overlay、Crew Chief 与游戏本体，同时完整保留原版游戏快捷方式。',
    ctaDownload: '下载 Windows 版',
    ctaGithub: 'GitHub',
    demos: [
      {
        id: 'iracing',
        tabLabel: 'iRacing Rig',
        gif: 'reddit/iRacing.gif',
        staticFallback: 'reddit/iRacing-shortcuts.png',
        mp4: 'reddit/iRacing.mp4',
        caption: '平时看赛程照常打开原版 iRacing UI；准备上车时双击带角标的 iRacing Rig，自动按序启动全套软件。',
        steps: ['MOZA Pit House', 'Crew Chief', 'iRacing UI'],
        waits: ['1.5 s', '1.0 s'],
      },
      {
        id: 'multisim',
        tabLabel: '多游戏方案',
        gif: 'reddit/simracing.gif',
        staticFallback: 'reddit/simracing-shortcuts.png',
        mp4: 'reddit/simracing.mp4',
        caption: 'ACC、Le Mans Ultimate、iRacing 各自拥有独立快捷方式，分别保留对应的配套软件与延迟。',
        steps: ['MOZA Pit House', 'SimHub', 'Le Mans Ultimate'],
        waits: ['1.5 s', '1.0 s'],
      },
    ],
    mp4Label: 'MP4',
    seqLiveLabel: '启动队列',
    pillars: [
      {
        title: '顺序与延迟',
        desc: '拖拽卡片排序，以 0.5 秒步进设置驱动、Overlay 与游戏的等待间隔。',
      },
      {
        title: '角标与静默',
        desc: '桌面图标自动叠加角标，双击直达 Rust 无窗口执行器，不弹黑框。',
      },
      {
        title: 'Steam 与多游戏',
        desc: '混排本地 .exe、Steam 桌面 .url 与 steam:// 协议，每款游戏独立配置。',
      },
    ],
    editorLabel: '可视化方案编辑器',
    editorThemeLight: '浅色',
    editorThemeDark: '深色',
    downloadTitle: '准备好发车了吗？',
    downloadSub: '免费开源，基于 Rust 与 Tauri 2 构建，支持 Windows x64。',
    btnInstaller: '安装版 (.exe)',
    btnPortable: '便携版 (.zip)',
    footerReleases: '版本发布',
    footerReadme: '中文说明',
    ipTooltipPrefix: '自动 · IP',
  },
};
