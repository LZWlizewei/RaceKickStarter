<script lang="ts">
  import { onMount } from 'svelte';
  import { animate, inView, stagger } from 'motion';
  import { COPY, type Lang } from '../lib/i18n';
  import { detectLocaleByIp, getInitialSyncLocale, saveManualLang } from '../lib/geo';

  interface Props {
    base?: string;
  }

  let { base = '/' }: Props = $props();

  const normalizedBase = $derived(base.endsWith('/') ? base : `${base}/`);
  const asset = (p: string) => `${normalizedBase}${p.replace(/^\//, '')}`;

  let lang = $state<Lang>('en');
  let geoCountry = $state<string | null>(null);
  let geoSource = $state<'url' | 'manual' | 'ip' | 'browser'>('browser');
  let hasEdgeProxy = $state(false);
  let theme = $state<'light' | 'dark'>('light');
  let activeDemoIndex = $state(0);
  let releaseTag = $state<string | null>(null);
  let githubInstallerUrl = $state('https://github.com/LZWlizewei/RaceKickStarter/releases');
  let githubPortableUrl = $state('https://github.com/LZWlizewei/RaceKickStarter/releases');

  // Use Cloudflare edge download proxy for mainland China visitors when hosted on Cloudflare Pages
  const useChinaMirror = $derived(
    hasEdgeProxy && (geoCountry === 'CN' || (geoCountry === null && lang === 'zh'))
  );
  const installerUrl = $derived(
    useChinaMirror ? asset('api/download?type=installer') : githubInstallerUrl
  );
  const portableUrl = $derived(
    useChinaMirror ? asset('api/download?type=portable') : githubPortableUrl
  );

  // Live animated sequence step state: 0=step1, 1=wait1, 2=step2, 3=wait2, 4=step3
  let seqPhase = $state(0);
  let seqCycleKey = $state(0);

  let heroEl: HTMLElement | undefined;
  let pillarsEl: HTMLElement | undefined;
  let editorEl: HTMLElement | undefined;
  let downloadEl: HTMLElement | undefined;

  const t = $derived(COPY[lang]);
  const activeDemo = $derived(t.demos[activeDemoIndex] ?? t.demos[0]);
  const editorSrc = $derived(asset(`images/iracing-${theme}-${lang}.png`));
  const readmeUrl = $derived(
    lang === 'zh'
      ? 'https://github.com/LZWlizewei/RaceKickStarter/blob/main/README.zh-CN.md'
      : 'https://github.com/LZWlizewei/RaceKickStarter/blob/main/README.md'
  );
  const langTooltip = $derived(
    geoSource === 'ip' && geoCountry ? `${t.ipTooltipPrefix} (${geoCountry})` : ''
  );

  function setLangManual(next: Lang) {
    lang = next;
    geoSource = 'manual';
    saveManualLang(next);
    document.documentElement.lang = next === 'zh' ? 'zh-CN' : 'en';
    document.title = COPY[next].title;
  }

  function toggleTheme() {
    theme = theme === 'dark' ? 'light' : 'dark';
    document.documentElement.setAttribute('data-theme', theme);
    try {
      localStorage.setItem('rks-site-theme', theme);
    } catch {
      // ignore
    }
  }

  function selectDemo(idx: number) {
    if (activeDemoIndex === idx) return;
    activeDemoIndex = idx;
    seqPhase = 0;
    seqCycleKey += 1;
  }

  async function hydrateLatestRelease() {
    // 1. Prefer same-origin Cloudflare Pages Function (/api/release) so mainland China never needs api.github.com
    try {
      const edgeRes = await fetch(asset('api/release'), {
        headers: { Accept: 'application/json' },
      });
      if (edgeRes.ok) {
        const edgeData = await edgeRes.json();
        if (edgeData?.source === 'cloudflare') {
          hasEdgeProxy = true;
          if (edgeData.tag) releaseTag = edgeData.tag;
          if (edgeData.installer?.githubUrl) githubInstallerUrl = edgeData.installer.githubUrl;
          if (edgeData.portable?.githubUrl) githubPortableUrl = edgeData.portable.githubUrl;
          return;
        }
      }
    } catch {
      // Fall through to GitHub API when hosted on GitHub Pages
    }

    // 2. Fallback for GitHub Pages / local preview
    try {
      const res = await fetch(
        'https://api.github.com/repos/LZWlizewei/RaceKickStarter/releases/latest',
        { headers: { Accept: 'application/vnd.github+json' } }
      );
      if (!res.ok) return;
      const data = await res.json();
      if (data?.tag_name) releaseTag = data.tag_name;
      const assets = Array.isArray(data?.assets) ? data.assets : [];
      const inst = assets.find((a: { name?: string }) => a.name?.endsWith('_x64-setup.exe'));
      const port = assets.find((a: { name?: string }) => a.name?.endsWith('-windows-x64-portable.zip'));
      if (inst?.browser_download_url) githubInstallerUrl = inst.browser_download_url;
      if (port?.browser_download_url) githubPortableUrl = port.browser_download_url;
    } catch {
      // Keep default Releases page links
    }
  }

  onMount(() => {
    // 1. Sync theme from DOM (already set cleanly by inline script in Layout)
    const domTheme = document.documentElement.getAttribute('data-theme');
    theme = domTheme === 'dark' ? 'dark' : 'light';

    // 2. Initialize locale immediately, then refine via IP geolocation if not overridden
    const initial = getInitialSyncLocale();
    lang = initial.lang;
    geoCountry = initial.country;
    geoSource = initial.source;
    document.documentElement.lang = lang === 'zh' ? 'zh-CN' : 'en';
    document.title = COPY[lang].title;

    if (initial.source === 'browser' || !geoCountry) {
      detectLocaleByIp(normalizedBase).then((detected) => {
        if (!detected) return;
        geoCountry = detected.country;
        // Only auto-switch language if user hasn't explicitly chosen via URL or manual click
        if (geoSource === 'browser') {
          lang = detected.lang;
          geoSource = 'ip';
          document.documentElement.lang = lang === 'zh' ? 'zh-CN' : 'en';
          document.title = COPY[lang].title;
        }
      });
    }

    // 3. Hydrate latest GitHub release badge & direct links
    hydrateLatestRelease();

    // 4. Flat precision entrance & scroll animations (skip if reduced motion)
    const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    const cleanups: Array<() => void> = [];

    if (!reducedMotion) {
      if (heroEl) {
        const items = heroEl.querySelectorAll<HTMLElement>('[data-hero-item]');
        animate(
          items,
          { opacity: [0, 1], y: [18, 0] },
          { duration: 0.58, delay: stagger(0.075), ease: [0.22, 1, 0.36, 1] }
        );
      }

      if (pillarsEl) {
        const cards = pillarsEl.querySelectorAll<HTMLElement>('[data-reveal-card]');
        cards.forEach((c) => {
          c.style.opacity = '0';
        });
        cleanups.push(
          inView(
            pillarsEl,
            () => {
              animate(
                cards,
                { opacity: [0, 1], y: [16, 0] },
                { duration: 0.5, delay: stagger(0.08), ease: [0.22, 1, 0.36, 1] }
              );
            },
            { amount: 0.2 }
          )
        );
      }

      for (const el of [editorEl, downloadEl]) {
        if (!el) continue;
        el.style.opacity = '0';
        cleanups.push(
          inView(
            el,
            () => {
              animate(
                el,
                { opacity: [0, 1], y: [20, 0] },
                { duration: 0.54, ease: [0.22, 1, 0.36, 1] }
              );
            },
            { amount: 0.15 }
          )
        );
      }
    }

    // 5. Looping flat launch-sequence cadence timer
    const durations = [900, 1500, 900, 1000, 2200];
    let timerId = 0;
    const tick = () => {
      timerId = window.setTimeout(() => {
        if (seqPhase === 4) {
          seqPhase = 0;
          seqCycleKey += 1;
        } else {
          seqPhase += 1;
        }
        tick();
      }, durations[seqPhase]);
    };

    if (!reducedMotion) {
      tick();
    } else {
      seqPhase = 4;
    }

    return () => {
      window.clearTimeout(timerId);
      cleanups.forEach((fn) => fn());
    };
  });
</script>

<!-- Minimal Flat Header -->
<header class="sticky top-0 z-40 h-14 surface-bg border-b border-line">
  <div class="mx-auto flex h-full max-w-[960px] items-center justify-between px-5 sm:px-6">
    <a href="#top" class="inline-flex items-center gap-2.5 font-display text-[15px] font-bold tracking-[-0.02em] text-ink">
      <img src={asset('images/icon.png')} alt="" width="26" height="26" class="rounded-[6px]" />
      <span>RaceKickStarter</span>
    </a>

    <div class="flex items-center gap-2">
      <!-- Sliding Pill EN / 中文 Toggle -->
      <div
        class="relative inline-grid grid-cols-2 rounded-[7px] border border-line surface-subtle p-[2px]"
        role="group"
        aria-label="Language"
        title={langTooltip || undefined}
      >
        <span
          aria-hidden="true"
          class="pointer-events-none absolute top-[2px] bottom-[2px] left-[2px] w-[calc(50%-2px)] rounded-[5px] border border-line surface-bg transition-transform duration-200 ease-out"
          style={`transform: translateX(${lang === 'zh' ? '100%' : '0%'});`}
        ></span>
        <button
          type="button"
          onclick={() => setLangManual('en')}
          aria-pressed={lang === 'en'}
          class={`relative z-10 cursor-pointer px-2.5 py-1 text-[12px] font-semibold transition-colors ${
            lang === 'en' ? 'text-ink' : 'text-dim hover:text-ink'
          }`}
        >
          EN
        </button>
        <button
          type="button"
          onclick={() => setLangManual('zh')}
          aria-pressed={lang === 'zh'}
          class={`relative z-10 cursor-pointer px-2.5 py-1 text-[12px] font-semibold transition-colors ${
            lang === 'zh' ? 'text-ink' : 'text-dim hover:text-ink'
          }`}
        >
          中文
        </button>
      </div>

      <!-- Theme Toggle -->
      <button
        type="button"
        onclick={toggleTheme}
        aria-label="Toggle theme"
        class="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-[7px] border border-line surface-subtle text-sub transition-colors hover:border-line-strong hover:text-ink"
      >
        {#if theme === 'dark'}
          <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="12" cy="12" r="4"></circle>
            <path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M4.93 19.07l1.41-1.41M17.66 6.34l1.41-1.41"></path>
          </svg>
        {:else}
          <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M21 12.79A9 9 0 1 1 11.21 3a7 7 0 0 0 9.79 9.79z"></path>
          </svg>
        {/if}
      </button>

      <!-- GitHub Icon Link -->
      <a
        href="https://github.com/LZWlizewei/RaceKickStarter"
        target="_blank"
        rel="noopener noreferrer"
        aria-label="GitHub Repository"
        class="inline-flex h-8 w-8 items-center justify-center rounded-[7px] border border-line surface-subtle text-sub transition-colors hover:border-line-strong hover:text-ink"
      >
        <svg class="h-4 w-4" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
          <path d="M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.531 1.032 1.531 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0 1 12 6.844a9.59 9.59 0 0 1 2.504.337c1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.02 10.02 0 0 0 22 12.017C22 6.484 17.522 2 12 2z" />
        </svg>
      </a>
    </div>
  </div>
</header>

<main id="top">
  <!-- Band 1: Hero + Unified Animated GIF Stage -->
  <section bind:this={heroEl} class="border-b border-line pt-14 pb-16 sm:pt-20 sm:pb-20">
    <div class="mx-auto max-w-[960px] px-5 sm:px-6">
      <div class="mx-auto max-w-[660px] text-center">
        <div
          data-hero-item
          class="mb-6 inline-flex items-center gap-2 rounded-full border border-line surface-subtle px-3.5 py-1 text-[12.5px] font-semibold text-sub"
        >
          <span class="h-2 w-2 rounded-full" style="background: var(--brand);" aria-hidden="true"></span>
          <span>{t.eyebrow}</span>
          {#if releaseTag}
            <span class="font-mono text-[11.5px] text-dim">· {releaseTag}</span>
          {/if}
        </div>

        <h1
          data-hero-item
          class="font-display text-[36px] leading-[1.08] font-bold tracking-[-0.035em] text-ink sm:text-[52px]"
          style="text-wrap: balance;"
        >
          {t.heroLine1}<br />{t.heroLine2}
        </h1>

        <p
          data-hero-item
          class="mx-auto mt-5 max-w-[540px] text-[15.5px] leading-[1.65] text-sub sm:text-[17px]"
        >
          {t.heroSubtitle}
        </p>

        <div data-hero-item class="mt-7 flex flex-wrap items-center justify-center gap-3">
          <a
            href="#download"
            class="cta-primary inline-flex items-center gap-2.5 rounded-[8px] px-5 py-3 text-[14.5px] font-semibold text-white transition-colors"
            style="background: var(--accent);"
          >
            <span>{t.ctaDownload}</span>
            <svg class="cta-chevrons h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <polyline points="6 17 11 12 6 7"></polyline>
              <polyline points="13 17 18 12 13 7"></polyline>
            </svg>
          </a>

          <a
            href="https://github.com/LZWlizewei/RaceKickStarter"
            target="_blank"
            rel="noopener noreferrer"
            class="inline-flex items-center gap-2 rounded-[8px] border border-line-strong surface-bg px-5 py-3 text-[14.5px] font-semibold text-ink transition-colors hover:surface-subtle"
          >
            <span>{t.ctaGithub}</span>
          </a>
        </div>
      </div>

      <!-- Unified Animated Demo Stage -->
      <div
        data-hero-item
        class="mx-auto mt-12 max-w-[840px] overflow-hidden rounded-[12px] border border-line-strong surface-bg"
      >
        <!-- Flat Stage Toolbar -->
        <div class="flex flex-wrap items-center justify-between gap-3 border-b border-line surface-subtle px-4 py-2.5">
          <div
            class="relative inline-grid grid-cols-2 rounded-[7px] border border-line surface-bg p-[2px]"
            role="tablist"
            aria-label="Demo selector"
          >
            <span
              aria-hidden="true"
              class="pointer-events-none absolute top-[2px] bottom-[2px] left-[2px] w-[calc(50%-2px)] rounded-[5px] transition-transform duration-250 ease-out"
              style={`background: var(--text); transform: translateX(${activeDemoIndex * 100}%);`}
            ></span>
            {#each t.demos as demo, idx}
              <button
                type="button"
                role="tab"
                aria-selected={activeDemoIndex === idx}
                onclick={() => selectDemo(idx)}
                class="relative z-10 min-w-[116px] cursor-pointer px-4 py-1.5 text-[12.5px] font-semibold transition-colors whitespace-nowrap"
                style={activeDemoIndex === idx ? 'color: var(--bg);' : 'color: var(--text-secondary);'}
              >
                {demo.tabLabel}
              </button>
            {/each}
          </div>

          <a
            href={asset(activeDemo.mp4)}
            target="_blank"
            rel="noopener noreferrer"
            class="font-mono text-[12px] font-semibold transition-opacity hover:opacity-75"
            style="color: var(--accent);"
          >
            {t.mp4Label} ↗
          </a>
        </div>

        <!-- Animated GIF Canvas -->
        <div class="relative aspect-[1280/990] w-full bg-[#14171f]">
          {#key activeDemo.id}
            <picture class="panel-enter block h-full w-full">
              <source media="(prefers-reduced-motion: reduce)" srcset={asset(activeDemo.staticFallback)} />
              <img
                src={asset(activeDemo.gif)}
                alt={activeDemo.caption}
                width="1280"
                height="990"
                class="h-full w-full object-cover"
              />
            </picture>
          {/key}
        </div>

        <!-- Live Flat Launch Sequence Timeline -->
        <div class="border-t border-line surface-subtle px-4 py-3.5 sm:px-5">
          <div class="flex flex-wrap items-center gap-2 sm:flex-nowrap sm:gap-3">
            <span
              class="font-mono text-[10.5px] font-bold tracking-[0.06em] px-2 py-0.5 rounded-[4px] shrink-0"
              style="color: var(--brand); background: var(--brand-soft);"
            >
              {t.seqLiveLabel}
            </span>

            <div class="flex flex-1 items-center gap-2 overflow-x-auto">
              <!-- Step 1 -->
              <span
                class="inline-flex items-center gap-1.5 rounded-[6px] border px-2.5 py-1 text-[12px] font-semibold whitespace-nowrap transition-colors duration-200"
                style={seqPhase >= 0
                  ? 'border-color: var(--brand); background: var(--bg); color: var(--text);'
                  : 'border-color: var(--border); background: transparent; color: var(--text-muted);'}
              >
                <span class="h-1.5 w-1.5 rounded-full" style="background: var(--brand);"></span>
                {activeDemo.steps[0]}
              </span>

              <!-- Wait 1 -->
              <div class="flex min-w-[54px] flex-1 flex-col items-center gap-1">
                <span class="font-mono text-[10.5px] text-dim">{activeDemo.waits[0]}</span>
                <div class="h-[3px] w-full overflow-hidden rounded-full surface-pill">
                  {#if seqPhase === 1}
                    {#key `${seqCycleKey}-w1`}
                      <div class="seq-bar-fill h-full w-full rounded-full" style="--dur: 1.5s; background: var(--brand);"></div>
                    {/key}
                  {:else if seqPhase > 1}
                    <div class="h-full w-full rounded-full" style="background: var(--brand);"></div>
                  {/if}
                </div>
              </div>

              <!-- Step 2 -->
              <span
                class="inline-flex items-center gap-1.5 rounded-[6px] border px-2.5 py-1 text-[12px] font-semibold whitespace-nowrap transition-colors duration-200"
                style={seqPhase >= 2
                  ? 'border-color: var(--brand); background: var(--bg); color: var(--text);'
                  : 'border-color: var(--border); background: transparent; color: var(--text-muted);'}
              >
                <span
                  class="h-1.5 w-1.5 rounded-full transition-colors"
                  style={`background: ${seqPhase >= 2 ? 'var(--brand)' : 'var(--border-strong)'};`}
                ></span>
                {activeDemo.steps[1]}
              </span>

              <!-- Wait 2 -->
              <div class="flex min-w-[54px] flex-1 flex-col items-center gap-1">
                <span class="font-mono text-[10.5px] text-dim">{activeDemo.waits[1]}</span>
                <div class="h-[3px] w-full overflow-hidden rounded-full surface-pill">
                  {#if seqPhase === 3}
                    {#key `${seqCycleKey}-w2`}
                      <div class="seq-bar-fill h-full w-full rounded-full" style="--dur: 1s; background: var(--brand);"></div>
                    {/key}
                  {:else if seqPhase > 3}
                    <div class="h-full w-full rounded-full" style="background: var(--brand);"></div>
                  {/if}
                </div>
              </div>

              <!-- Step 3 -->
              <span
                class="inline-flex items-center gap-1.5 rounded-[6px] border px-2.5 py-1 text-[12px] font-semibold whitespace-nowrap transition-colors duration-200"
                style={seqPhase >= 4
                  ? 'border-color: var(--green); background: var(--green-soft); color: var(--text);'
                  : 'border-color: var(--border); background: transparent; color: var(--text-muted);'}
              >
                <span
                  class="h-1.5 w-1.5 rounded-full transition-colors"
                  style={`background: ${seqPhase >= 4 ? 'var(--green)' : 'var(--border-strong)'};`}
                ></span>
                {activeDemo.steps[2]}
              </span>
            </div>
          </div>

          <p class="mt-2.5 text-[13px] text-sub">{activeDemo.caption}</p>
        </div>
      </div>
    </div>
  </section>

  <!-- Band 2: 3 Concise Flat Pillars + Clean App Editor Preview -->
  <section class="border-b border-line surface-subtle py-16 sm:py-20">
    <div class="mx-auto max-w-[960px] px-5 sm:px-6">
      <div
        bind:this={pillarsEl}
        class="grid grid-cols-1 overflow-hidden rounded-[12px] border border-line surface-bg md:grid-cols-3"
      >
        {#each t.pillars as pillar, i}
          <article
            data-reveal-card
            class={`p-6 ${i < 2 ? 'border-b border-line md:border-r md:border-b-0' : ''}`}
          >
            <div class="mb-3.5 inline-flex h-8 w-8 items-center justify-center rounded-[7px] border border-line surface-subtle font-mono text-[12px] font-bold" style="color: var(--brand);">
              0{i + 1}
            </div>
            <h2 class="font-display text-[17px] font-bold tracking-[-0.02em] text-ink">
              {pillar.title}
            </h2>
            <p class="mt-1.5 text-[13.5px] leading-[1.6] text-sub">
              {pillar.desc}
            </p>
          </article>
        {/each}
      </div>

      <!-- Single Crisp App Interface Preview (syncs with Light/Dark & EN/ZH) -->
      <div
        bind:this={editorEl}
        class="mt-8 overflow-hidden rounded-[12px] border border-line-strong surface-bg"
      >
        <div class="flex items-center justify-between border-b border-line surface-subtle px-4 py-2.5">
          <span class="text-[12.5px] font-semibold text-ink">{t.editorLabel}</span>
          <span class="font-mono text-[11.5px] text-dim">
            {theme === 'dark' ? t.editorThemeDark : t.editorThemeLight} · {lang === 'zh' ? '简体中文' : 'English'}
          </span>
        </div>
        <div class="aspect-[1590/1224] w-full surface-bg">
          {#key editorSrc}
            <img
              src={editorSrc}
              alt={t.editorLabel}
              width="1590"
              height="1224"
              loading="lazy"
              class="panel-enter h-full w-full object-cover"
            />
          {/key}
        </div>
      </div>
    </div>
  </section>

  <!-- Band 3: Compact Download CTA -->
  <section id="download" class="border-b border-line py-16 sm:py-20">
    <div bind:this={downloadEl} class="mx-auto max-w-[960px] px-5 sm:px-6">
      <div class="flex flex-col items-start justify-between gap-6 rounded-[12px] border border-line-strong surface-subtle p-7 sm:flex-row sm:items-center sm:p-9">
        <div>
          <h2 class="font-display text-[26px] font-bold tracking-[-0.03em] text-ink sm:text-[32px]">
            {t.downloadTitle}
          </h2>
          <p class="mt-1.5 text-[14.5px] text-sub">
            {t.downloadSub}
          </p>
        </div>

        <div class="flex w-full flex-wrap gap-3 sm:w-auto sm:flex-nowrap">
          <a
            href={installerUrl}
            target={useChinaMirror ? undefined : '_blank'}
            rel={useChinaMirror ? undefined : 'noopener noreferrer'}
            class="inline-flex flex-1 items-center justify-center gap-2 rounded-[8px] px-5 py-3 text-[14px] font-semibold text-white transition-colors sm:flex-initial whitespace-nowrap"
            style="background: var(--accent);"
          >
            <svg class="h-4 w-4 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
              <polyline points="7 10 12 15 17 10"></polyline>
              <line x1="12" y1="15" x2="12" y2="3"></line>
            </svg>
            <span>{t.btnInstaller}</span>
          </a>

          <a
            href={portableUrl}
            target={useChinaMirror ? undefined : '_blank'}
            rel={useChinaMirror ? undefined : 'noopener noreferrer'}
            class="inline-flex flex-1 items-center justify-center rounded-[8px] border border-line-strong surface-bg px-5 py-3 text-[14px] font-semibold text-ink transition-colors hover:surface-pill sm:flex-initial whitespace-nowrap"
          >
            {t.btnPortable}
          </a>
        </div>
      </div>
    </div>
  </section>
</main>

<!-- Minimal Flat Footer -->
<footer class="py-7 surface-bg">
  <div class="mx-auto flex max-w-[960px] flex-wrap items-center justify-between gap-4 px-5 sm:px-6 text-[13px] text-dim">
    <div class="inline-flex items-center gap-2 font-medium text-ink">
      <img src={asset('images/icon.png')} alt="" width="20" height="20" class="rounded-[4px]" />
      <span>RaceKickStarter</span>
      <span class="text-dim font-normal">· Rust · Tauri 2 · Svelte 5</span>
    </div>

    <div class="flex items-center gap-5">
      <a href="https://github.com/LZWlizewei/RaceKickStarter" target="_blank" rel="noopener noreferrer" class="transition-colors hover:text-ink">GitHub</a>
      <a href="https://github.com/LZWlizewei/RaceKickStarter/releases" target="_blank" rel="noopener noreferrer" class="transition-colors hover:text-ink">{t.footerReleases}</a>
      <a href={readmeUrl} target="_blank" rel="noopener noreferrer" class="transition-colors hover:text-ink">{t.footerReadme}</a>
    </div>
  </div>
</footer>
