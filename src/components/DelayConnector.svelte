<script>
  let { t, delayAfterMs = 0, onChange } = $props();

  let seconds = $derived((Number(delayAfterMs) || 0) / 1000);
  let hasDelay = $derived(seconds > 0);
  let formatted = $derived(seconds.toFixed(1).replace(/\.0$/, ""));

  function applySeconds(val) {
    const clamped = Math.max(0, Math.min(300, Math.round(val * 10) / 10));
    onChange(Math.round(clamped * 1000));
  }
</script>

<div class="connector">
  <div class={["pill", hasDelay && "has-delay"]}>
    <svg viewBox="0 0 16 16" fill="none">
      <circle cx="8" cy="8.5" r="5.3" stroke="currentColor" stroke-width="1.3" />
      <path d="M8 5.5v3l2 1.2M6.2 1.8h3.6" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" />
    </svg>
    <span>{t.wait}</span>
    <button
      type="button"
      class="nudge"
      onclick={() => applySeconds(seconds - 0.5)}
      title={t.decreaseDelay}
    >
      &minus;
    </button>
    <input
      type="number"
      class="delay-input"
      min="0"
      max="300"
      step="0.5"
      value={formatted}
      onchange={(e) => {
        const parsed = parseFloat(e.currentTarget.value);
        applySeconds(Number.isFinite(parsed) ? parsed : 0);
      }}
    />
    <button
      type="button"
      class="nudge"
      onclick={() => applySeconds(seconds + 0.5)}
      title={t.increaseDelay}
    >
      +
    </button>
    <span>{t.secondsUnit}</span>
  </div>
</div>

<style>
  .connector {
    display: flex;
    align-items: center;
    padding-left: 24px;
    height: 38px;
    position: relative;
  }

  .connector::before {
    content: "";
    position: absolute;
    left: 27px;
    top: 0;
    bottom: 0;
    width: 1.5px;
    background: var(--border-strong);
  }

  .pill {
    position: relative;
    z-index: 1;
    margin-left: 20px;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    background: var(--bg-card);
    border: 1px solid var(--border-hairline);
    border-radius: 99px;
    padding: 2px 9px 2px 8px;
    font-size: 11.5px;
    color: var(--text-muted);
    transition: border-color 0.14s, color 0.14s, background 0.14s;
  }

  .pill.has-delay {
    border-color: rgba(245, 158, 11, 0.38);
    background: var(--amber-soft);
    color: var(--amber);
  }

  .pill svg {
    width: 12.5px;
    height: 12.5px;
  }

  .nudge {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    border: none;
    background: var(--bg-sidebar-hover);
    color: inherit;
    font-size: 13px;
    line-height: 1;
    cursor: pointer;
    display: grid;
    place-items: center;
  }

  .nudge:hover {
    background: var(--border-strong);
  }

  .delay-input {
    width: 44px;
    background: var(--bg-input);
    border: 1px solid var(--border-hairline);
    border-radius: 5px;
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 11px;
    text-align: center;
    padding: 2px 3px;
    user-select: text;
  }

  .delay-input:focus {
    outline: none;
    border-color: var(--accent);
  }
</style>
