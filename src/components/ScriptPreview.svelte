<script>
  let { filename = "", script = "", expanded = false, onToggle } = $props();
</script>

<section class="drawer">
  <button type="button" class="toggle" aria-expanded={expanded} onclick={onToggle}>
    <span class="left">
      <svg class={["chevron", expanded && "open"]} viewBox="0 0 16 16" fill="none">
        <path
          d="M6 4l4 4-4 4"
          stroke="currentColor"
          stroke-width="1.5"
          stroke-linecap="round"
          stroke-linejoin="round"
        />
      </svg>
      <span>Launch Script Preview</span>
      <code class="filename">{filename}</code>
    </span>
    <span class="note">Standalone PowerShell launch sequence</span>
  </button>

  {#if expanded}
    <pre class="code">{script}</pre>
  {/if}
</section>

<style>
  .drawer {
    border-top: 1px solid var(--border-hairline);
    background: var(--bg-drawer);
  }

  .toggle {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 9px 26px;
    background: transparent;
    border: none;
    color: var(--text-secondary);
    font-family: var(--font-ui);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
  }

  .toggle:hover {
    color: var(--text-primary);
    background: var(--bg-sidebar-hover);
  }

  .left {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .chevron {
    width: 13px;
    height: 13px;
    transition: transform 0.15s;
  }

  .chevron.open {
    transform: rotate(90deg);
  }

  .filename {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--accent);
    background: var(--accent-soft);
    padding: 2px 7px;
    border-radius: 5px;
  }

  .note {
    font-size: 11px;
    color: var(--text-muted);
  }

  .code {
    max-height: 185px;
    overflow: auto;
    padding: 12px 26px 16px;
    border-top: 1px solid var(--border-hairline);
    font-family: var(--font-mono);
    font-size: 11.5px;
    line-height: 1.55;
    color: var(--text-secondary);
    background: var(--bg-code);
    user-select: text;
    white-space: pre;
  }
</style>
