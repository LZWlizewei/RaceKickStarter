<script>
  import { monogram, profileStats, resolveIconSource } from "../lib/helpers.js";

  let {
    profile,
    iconPreviews = {},
    saveStatus = "Saved",
    isLaunching = false,
    isGenerating = false,
    onNameInput,
    onPickCustomIcon,
    onClearCustomIcon,
    onGenerateShortcut,
    onLaunchNow,
    onDeleteProfile,
  } = $props();

  let iconSource = $derived(resolveIconSource(profile));
  let previewUri = $derived(iconSource.path ? iconPreviews[iconSource.path] : null);
</script>

<header class="profile-header">
  <div class="identity">
    <div class="icon-wrap">
      <button
        type="button"
        class="icon-tile"
        onclick={onPickCustomIcon}
        title="Click to choose a custom icon override (.ico / .exe / .png)"
      >
        {#if previewUri}
          <img src={previewUri} alt="Shortcut icon preview" />
        {:else}
          <span class="icon-fallback">{monogram(profile.name)}</span>
        {/if}
        <span class="hover-hint">Custom</span>
      </button>

      {#if !iconSource.fromPrimary && profile.iconPath}
        <button
          type="button"
          class="clear-btn"
          onclick={onClearCustomIcon}
          title="Clear custom icon"
        >
          &times;
        </button>
      {/if}
    </div>

    <div class="meta">
      <div class="title-row">
        <input
          class="name-input"
          type="text"
          value={profile.name}
          oninput={(e) => onNameInput(e.currentTarget.value)}
          placeholder="Profile name (e.g. iRacing Rig)"
          spellcheck="false"
        />
        <span class={["save-badge", saveStatus === "Saving…" && "saving"]}>{saveStatus}</span>
      </div>

      <div class="sub-row">
        <span>{profileStats(profile)}</span>
        <span class="dot">&middot;</span>
        <span
          class={["icon-badge-info", iconSource.fromPrimary && "is-primary"]}
          title={iconSource.path}
        >
          {iconSource.label}
        </span>
      </div>
    </div>
  </div>

  <div class="actions">
    <button
      type="button"
      class="btn btn-icon-danger"
      onclick={onDeleteProfile}
      title="Delete this profile"
    >
      <svg viewBox="0 0 16 16" fill="none">
        <path
          d="M3 4.5h10M6.2 4.5V3.3c0-.4.3-.8.8-.8h2c.5 0 .8.4.8.8v1.2m-5.3 0l.6 8.2c0 .5.4.8.9.8h4c.5 0 .9-.3.9-.8l.6-8.2"
          stroke="currentColor"
          stroke-width="1.35"
          stroke-linecap="round"
          stroke-linejoin="round"
        />
      </svg>
    </button>

    <button
      type="button"
      class="btn btn-primary"
      disabled={isGenerating}
      onclick={onGenerateShortcut}
      title="Generate standalone launch script and Desktop shortcut with Kickstarter icon"
    >
      <svg viewBox="0 0 16 16" fill="none">
        <path
          d="M9.5 2.5H13.5V6.5M13.5 2.5L7 9M12.5 9.5V12.5C12.5 13.05 12.05 13.5 11.5 13.5H3.5C2.95 13.5 2.5 13.05 2.5 12.5V4.5C2.5 3.95 2.95 3.5 3.5 3.5H6.5"
          stroke="currentColor"
          stroke-width="1.45"
          stroke-linecap="round"
          stroke-linejoin="round"
        />
      </svg>
      {isGenerating ? "Generating…" : "Generate Shortcut"}
    </button>

    <button
      type="button"
      class="btn btn-launch"
      disabled={isLaunching}
      onclick={onLaunchNow}
      title="Launch this sequence directly from RaceKickStarter"
    >
      <svg viewBox="0 0 16 16" fill="none">
        <path d="M4.5 3L13 8L4.5 13V3Z" fill="currentColor" />
      </svg>
      {isLaunching ? "Launching…" : "Launch Now"}
    </button>
  </div>
</header>

<style>
  .profile-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 18px 26px;
    border-bottom: 1px solid var(--border-hairline);
    background: var(--bg-header);
    backdrop-filter: blur(14px);
  }

  .identity {
    display: flex;
    align-items: center;
    gap: 14px;
    min-width: 0;
    flex: 1;
  }

  .icon-wrap {
    position: relative;
    flex-shrink: 0;
  }

  .icon-tile {
    width: 60px;
    height: 60px;
    border-radius: 14px;
    background: var(--bg-input);
    border: 1px solid var(--border-hairline);
    display: grid;
    place-items: center;
    cursor: pointer;
    position: relative;
    overflow: hidden;
    transition: border-color 0.14s, transform 0.12s;
  }

  .icon-tile:hover {
    border-color: var(--accent);
    transform: translateY(-1px);
  }

  .icon-tile img {
    width: 52px;
    height: 52px;
    object-fit: contain;
  }

  .icon-fallback {
    font-size: 18px;
    font-weight: 600;
    color: var(--text-secondary);
  }

  .hover-hint {
    position: absolute;
    inset: auto 0 0 0;
    background: rgba(0, 0, 0, 0.65);
    color: #ffffff;
    font-size: 10px;
    font-weight: 500;
    padding: 2px 0;
    text-align: center;
    opacity: 0;
    transition: opacity 0.14s;
  }

  .icon-tile:hover .hover-hint {
    opacity: 1;
  }

  .clear-btn {
    position: absolute;
    top: -5px;
    right: -5px;
    width: 19px;
    height: 19px;
    border-radius: 50%;
    border: 1px solid var(--border-strong);
    background: var(--bg-card);
    color: var(--text-secondary);
    font-size: 13px;
    line-height: 1;
    cursor: pointer;
    display: grid;
    place-items: center;
  }

  .clear-btn:hover {
    background: var(--red);
    color: #ffffff;
    border-color: var(--red);
  }

  .meta {
    min-width: 0;
    flex: 1;
  }

  .title-row {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .name-input {
    background: transparent;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    color: var(--text-primary);
    font-family: var(--font-ui);
    font-size: 19px;
    font-weight: 600;
    letter-spacing: -0.02em;
    padding: 2px 7px;
    margin-left: -7px;
    width: min(340px, 100%);
    transition: background 0.14s, border-color 0.14s;
  }

  .name-input:hover {
    background: var(--bg-sidebar-hover);
  }

  .name-input:focus {
    outline: none;
    background: var(--bg-input-focus);
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-ring);
  }

  .save-badge {
    font-size: 11px;
    color: var(--text-muted);
    white-space: nowrap;
  }

  .save-badge.saving {
    color: var(--amber);
  }

  .sub-row {
    display: flex;
    align-items: center;
    gap: 7px;
    margin-top: 3px;
    font-size: 12px;
    color: var(--text-secondary);
    min-width: 0;
  }

  .dot {
    color: var(--text-muted);
  }

  .icon-badge-info {
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .icon-badge-info.is-primary {
    color: var(--accent);
    font-weight: 500;
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
  }
</style>
