<script>
  import { monogram, profileStats, resolveIconSource } from "../lib/helpers.js";
  import { LANGUAGE_OPTIONS } from "../lib/i18n.js";

  let {
    t,
    profiles = [],
    activeProfileId = null,
    theme = "system",
    language = "en-GB",
    iconPreviews = {},
    onSelectProfile,
    onCreateProfile,
    onChangeTheme,
    onChangeLanguage,
  } = $props();

  let themeOptions = $derived([
    { id: "system", label: t.themeAuto },
    { id: "light", label: t.themeLight },
    { id: "dark", label: t.themeDark },
  ]);

  function previewFor(profile) {
    const src = resolveIconSource(profile, t);
    return src.path ? iconPreviews[src.path] : null;
  }
</script>

<aside class="sidebar">
  <div class="section-header">
    <span>{t.profiles}</span>
    <button class="add-pill" type="button" onclick={onCreateProfile} title={t.newProfileTitle}>
      <svg viewBox="0 0 16 16" fill="none">
        <path d="M8 3.2v9.6M3.2 8h9.6" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" />
      </svg>
      {t.newProfile}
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
          <div class="item-name">{profile.name.trim() || t.untitledProfile}</div>
          <div class="item-sub">{profileStats(profile, t)}</div>
        </div>
      </button>
    {/each}
  </div>

  <div class="sidebar-footer">
    <div class="footer-block">
      <span class="caption">{t.appearance}</span>
      <div class="segmented seg-3" role="radiogroup" aria-label={t.appearance}>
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
      <label class="caption" for="select-language">{t.language}</label>
      <div class="select-wrap">
        <select
          id="select-language"
          class="lang-select"
          value={language}
          onchange={(e) => onChangeLanguage(e.currentTarget.value)}
        >
          {#each LANGUAGE_OPTIONS as opt (opt.id)}
            <option value={opt.id}>{opt.label}</option>
          {/each}
        </select>
        <svg class="select-chevron" viewBox="0 0 16 16" fill="none" aria-hidden="true">
          <path
            d="M4.5 6.25L8 9.75L11.5 6.25"
            stroke="currentColor"
            stroke-width="1.5"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
        </svg>
      </div>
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

  .section-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 16px 16px 8px;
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
    gap: 11px;
  }

  .footer-block {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .caption {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-muted);
  }

  .segmented {
    display: grid;
    background: var(--bg-segmented);
    border-radius: 8px;
    padding: 2px;
    gap: 2px;
  }

  .seg-3 {
    grid-template-columns: repeat(3, 1fr);
  }

  .seg-btn {
    border: none;
    background: transparent;
    color: var(--text-secondary);
    font-family: var(--font-ui);
    font-size: 11.5px;
    font-weight: 500;
    padding: 4px 2px;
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

  .select-wrap {
    position: relative;
  }

  .lang-select {
    width: 100%;
    appearance: none;
    background: var(--bg-card);
    border: 1px solid var(--border-hairline);
    border-radius: var(--radius-sm);
    color: var(--text-primary);
    font-family: var(--font-ui);
    font-size: 12px;
    font-weight: 500;
    padding: 6px 28px 6px 9px;
    cursor: pointer;
    transition: border-color 0.14s, box-shadow 0.14s;
  }

  .lang-select:hover {
    border-color: var(--border-strong);
  }

  .lang-select:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-ring);
  }

  .lang-select option {
    background: var(--bg-card);
    color: var(--text-primary);
  }

  .select-chevron {
    position: absolute;
    right: 8px;
    top: 50%;
    transform: translateY(-50%);
    width: 14px;
    height: 14px;
    color: var(--text-muted);
    pointer-events: none;
  }
</style>
