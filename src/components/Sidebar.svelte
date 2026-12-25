<script>
  import { monogram, profileStats, resolveIconSource } from "../lib/helpers.js";

  let {
    profiles = [],
    activeProfileId = null,
    scriptsDir = "",
    theme = "system",
    iconPreviews = {},
    onSelectProfile,
    onCreateProfile,
    onChangeTheme,
    onPickScriptsDir,
    onOpenScriptsDir,
  } = $props();

  const themeOptions = [
    { id: "system", label: "Auto" },
    { id: "light", label: "Light" },
    { id: "dark", label: "Dark" },
  ];

  function previewFor(profile) {
    const src = resolveIconSource(profile);
    return src.path ? iconPreviews[src.path] : null;
  }
</script>

<aside class="sidebar">
  <div class="brand">
    <div class="brand-mark" aria-hidden="true">
      <svg viewBox="0 0 24 24" fill="none">
        <path d="M7.5 5L19 12L7.5 19L10.4 12L7.5 5Z" fill="currentColor" />
      </svg>
    </div>
    <div class="brand-text">
      <h1>RaceKickStarter</h1>
      <span>Launch Suite Generator</span>
    </div>
  </div>

  <div class="section-header">
    <span>Profiles</span>
    <button class="add-pill" type="button" onclick={onCreateProfile} title="Create a new profile">
      <svg viewBox="0 0 16 16" fill="none">
        <path d="M8 3.2v9.6M3.2 8h9.6" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" />
      </svg>
      New
    </button>
  </div>

  <div class="profile-list" role="list">
    {#each profiles as profile (profile.id)}
      <button
        type="button"
        class={["profile-item", profile.id === activeProfileId && "active"]}
        onclick={() => onSelectProfile(profile.id)}
      >
        <div class="thumb">
          {#if previewFor(profile)}
            <img src={previewFor(profile)} alt="" />
          {:else}
            <span>{monogram(profile.name)}</span>
          {/if}
        </div>
        <div class="item-meta">
          <div class="item-name">{profile.name.trim() || "Untitled Profile"}</div>
          <div class="item-sub">{profileStats(profile)}</div>
        </div>
      </button>
    {/each}
  </div>

  <div class="sidebar-footer">
    <div class="footer-block">
      <div class="footer-row">
        <span class="caption">Appearance</span>
      </div>
      <div class="segmented" role="radiogroup" aria-label="Colour theme">
        {#each themeOptions as opt (opt.id)}
          <button
            type="button"
            class={["seg-btn", theme === opt.id && "active"]}
            aria-checked={theme === opt.id}
            role="radio"
            onclick={() => onChangeTheme(opt.id)}
          >
            {opt.label}
          </button>
        {/each}
      </div>
    </div>

    <div class="footer-block">
      <div class="footer-row">
        <span class="caption">Scripts Folder</span>
        <div class="footer-links">
          <button type="button" class="text-link" onclick={onOpenScriptsDir}>Open</button>
          <button type="button" class="text-link" onclick={onPickScriptsDir}>Change</button>
        </div>
      </div>
      <div class="dir-box" title={scriptsDir}>{scriptsDir}</div>
    </div>
  </div>
</aside>

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    background: var(--bg-sidebar);
    border-right: 1px solid var(--border-hairline);
    min-height: 0;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 16px 16px 14px;
    border-bottom: 1px solid var(--border-hairline);
  }

  .brand-mark {
    width: 30px;
    height: 30px;
    border-radius: 8px;
    background: var(--accent);
    color: #ffffff;
    display: grid;
    place-items: center;
    flex-shrink: 0;
  }

  .brand-mark svg {
    width: 17px;
    height: 17px;
  }

  .brand-text h1 {
    font-size: 13.5px;
    font-weight: 600;
    letter-spacing: -0.015em;
  }

  .brand-text span {
    display: block;
    font-size: 11px;
    color: var(--text-muted);
  }

  .section-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 14px 16px 7px;
    font-size: 11px;
    font-weight: 600;
    color: var(--text-muted);
    letter-spacing: 0.02em;
  }

  .add-pill {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    background: transparent;
    border: none;
    color: var(--accent);
    font-family: var(--font-ui);
    font-size: 12px;
    font-weight: 500;
    padding: 2px 6px;
    border-radius: 6px;
    cursor: pointer;
    transition: background 0.12s;
  }

  .add-pill svg {
    width: 12px;
    height: 12px;
  }

  .add-pill:hover {
    background: var(--accent-soft);
  }

  .profile-list {
    flex: 1;
    overflow-y: auto;
    padding: 2px 10px 12px;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .profile-item {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px;
    border-radius: var(--radius-md);
    border: none;
    background: transparent;
    color: var(--text-primary);
    font-family: var(--font-ui);
    cursor: pointer;
    text-align: left;
    transition: background 0.12s;
  }

  .profile-item:hover {
    background: var(--bg-sidebar-hover);
  }

  .profile-item.active {
    background: var(--bg-sidebar-active);
  }

  .profile-item.active .item-name {
    color: var(--text-sidebar-active);
  }

  .thumb {
    width: 34px;
    height: 34px;
    border-radius: 8px;
    background: var(--bg-card);
    border: 1px solid var(--border-hairline);
    display: grid;
    place-items: center;
    font-size: 11.5px;
    font-weight: 600;
    color: var(--text-secondary);
    flex-shrink: 0;
    overflow: hidden;
  }

  .thumb img {
    width: 30px;
    height: 30px;
    object-fit: contain;
  }

  .item-meta {
    min-width: 0;
    flex: 1;
  }

  .item-name {
    font-size: 13px;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .item-sub {
    font-size: 11px;
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .sidebar-footer {
    padding: 12px 14px 14px;
    border-top: 1px solid var(--border-hairline);
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .footer-block {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .footer-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .caption {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-muted);
  }

  .segmented {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    background: var(--bg-segmented);
    border-radius: 8px;
    padding: 2px;
    gap: 2px;
  }

  .seg-btn {
    border: none;
    background: transparent;
    color: var(--text-secondary);
    font-family: var(--font-ui);
    font-size: 11.5px;
    font-weight: 500;
    padding: 4px 0;
    border-radius: 6px;
    cursor: pointer;
    transition: background 0.14s, color 0.14s, box-shadow 0.14s;
  }

  .seg-btn:hover {
    color: var(--text-primary);
  }

  .seg-btn.active {
    background: var(--bg-segmented-active);
    color: var(--text-primary);
    box-shadow: var(--shadow-segmented);
  }

  .footer-links {
    display: flex;
    gap: 10px;
  }

  .text-link {
    background: none;
    border: none;
    color: var(--accent);
    font-family: var(--font-ui);
    font-size: 11.5px;
    font-weight: 500;
    cursor: pointer;
  }

  .text-link:hover {
    text-decoration: underline;
  }

  .dir-box {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--text-secondary);
    background: var(--bg-input);
    border: 1px solid var(--border-hairline);
    border-radius: var(--radius-sm);
    padding: 5px 8px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
