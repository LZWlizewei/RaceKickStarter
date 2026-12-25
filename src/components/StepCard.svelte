<script>
  let {
    t,
    step,
    index,
    appIcon = null,
    isPrimary = false,
    statusInfo = null,
    isDragged = false,
    dropPosition = null,
    onUpdate,
    onExeBlur,
    onTogglePrimary,
    onRemove,
    onBrowseExe,
    onBrowseDir,
    onStartPointerDrag,
  } = $props();

  let statusText = $derived.by(() => {
    if (!statusInfo) return "";
    if (statusInfo.status === "launching") return t.statusStarting;
    if (statusInfo.status === "launched") return t.statusLaunched;
    if (statusInfo.status === "failed") return t.statusFailed;
    if (statusInfo.status === "waiting") {
      const secs = ((statusInfo.delayMs || 0) / 1000).toFixed(1).replace(/\.0$/, "");
      return t.statusWaiting(secs);
    }
    return "";
  });
</script>

<div
  class={[
    "step-card",
    !step.enabled && "is-disabled",
    isPrimary && "is-primary",
    isDragged && "is-dragging",
    dropPosition === "before" && "drop-before",
    dropPosition === "after" && "drop-after",
    statusInfo?.status === "launching" && "status-launching",
    statusInfo?.status === "launched" && "status-launched",
    statusInfo?.status === "failed" && "status-failed",
  ]}
  data-step-id={step.id}
  role="listitem"
>
  <div class="rail">
    <button
      type="button"
      class="drag-handle"
      title={t.dragToReorder}
      aria-label={t.dragToReorder}
      onpointerdown={(e) => onStartPointerDrag(e, step.id)}
    >
      <svg width="14" height="14" viewBox="0 0 16 16" fill="currentColor">
        <circle cx="5.5" cy="4" r="1.25" />
        <circle cx="10.5" cy="4" r="1.25" />
        <circle cx="5.5" cy="8" r="1.25" />
        <circle cx="10.5" cy="8" r="1.25" />
        <circle cx="5.5" cy="12" r="1.25" />
        <circle cx="10.5" cy="12" r="1.25" />
      </svg>
    </button>
    <span class="index-badge">{index + 1}</span>
  </div>

  <div class="body">
    <div class="top-row">
      <div class={["step-app-icon", !appIcon && "is-placeholder"]} aria-hidden="true">
        {#if appIcon}
          <img src={appIcon} alt="" />
        {:else}
          <svg viewBox="0 0 16 16" fill="none">
            <rect
              x="2.2"
              y="2.5"
              width="11.6"
              height="11"
              rx="2.4"
              stroke="currentColor"
              stroke-width="1.3"
            />
            <path d="M2.4 5.8h11.2" stroke="currentColor" stroke-width="1.2" />
          </svg>
        {/if}
      </div>

      <input
        class="name-input"
        type="text"
        value={step.name}
        oninput={(e) => onUpdate({ name: e.currentTarget.value })}
        placeholder={t.stepNamePlaceholder}
        spellcheck="false"
      />

      {#if statusInfo && statusText}
        <span class="status-pill {statusInfo.status}" title={statusInfo.error || ""}>
          {statusText}
        </span>
      {/if}

      <button
        type="button"
        class={["primary-pill", isPrimary && "active"]}
        onclick={onTogglePrimary}
        title={isPrimary ? t.primaryTooltipActive : t.primaryTooltipInactive}
      >
        <svg viewBox="0 0 16 16" fill={isPrimary ? "currentColor" : "none"}>
          <path
            d="M8 2.2l1.75 3.55 3.92.57-2.84 2.77.67 3.91L8 11.15 4.5 13l.67-3.91L2.33 6.32l3.92-.57L8 2.2z"
            stroke="currentColor"
            stroke-width="1.3"
            stroke-linejoin="round"
          />
        </svg>
        {isPrimary ? t.primaryIcon : t.setPrimary}
      </button>

      <label class="toggle" title={step.enabled ? t.stepEnabledTooltip : t.stepDisabledTooltip}>
        <input
          type="checkbox"
          checked={step.enabled}
          onchange={(e) => onUpdate({ enabled: e.currentTarget.checked })}
        />
        <span class="slider"></span>
      </label>

      <button type="button" class="remove-btn" onclick={onRemove} title={t.removeStep}>
        &times;
      </button>
    </div>

    <div class="field-group">
      <label for={`exe-${step.id}`}>{t.appUriLabel}</label>
      <div class="input-row">
        <input
          id={`exe-${step.id}`}
          class="text-input"
          type="text"
          value={step.executable}
          oninput={(e) => onUpdate({ executable: e.currentTarget.value })}
          onblur={onExeBlur}
          placeholder={t.appUriPlaceholder}
          spellcheck="false"
        />
        <button type="button" class="mini-btn" onclick={onBrowseExe}>{t.browse}</button>
      </div>
    </div>

    <div class="detail-grid">
      <div class="field-group">
        <label for={`args-${step.id}`}>{t.argumentsLabel}</label>
        <input
          id={`args-${step.id}`}
          class="text-input"
          type="text"
          value={step.arguments}
          oninput={(e) => onUpdate({ arguments: e.currentTarget.value })}
          placeholder={t.argumentsPlaceholder}
          spellcheck="false"
        />
      </div>

      <div class="field-group">
        <label for={`dir-${step.id}`}>{t.workingDirLabel}</label>
        <div class="input-row">
          <input
            id={`dir-${step.id}`}
            class="text-input"
            type="text"
            value={step.workingDir}
            oninput={(e) => onUpdate({ workingDir: e.currentTarget.value })}
            placeholder={t.workingDirPlaceholder}
            spellcheck="false"
          />
          <button type="button" class="mini-btn" onclick={onBrowseDir}>{t.folder}</button>
        </div>
      </div>
    </div>
  </div>
</div>

<style>
  .step-card {
    background: var(--bg-card);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow-card);
    padding: 13px 15px;
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 12px;
    position: relative;
    transition: opacity 0.15s, box-shadow 0.14s, background 0.15s;
  }

  .step-card:hover {
    background: var(--bg-card-hover);
  }

  .step-card.is-primary {
    box-shadow: 0 0 0 1.5px var(--accent), 0 2px 8px rgba(0, 122, 255, 0.08);
  }

  .step-card.is-disabled {
    opacity: 0.48;
  }

  .step-card.is-dragging {
    opacity: 0.36;
    outline: 1.5px dashed var(--accent);
    outline-offset: -1.5px;
  }

  .step-card.drop-before::before,
  .step-card.drop-after::after {
    content: "";
    position: absolute;
    left: 10px;
    right: 10px;
    height: 3px;
    border-radius: 99px;
    background: var(--accent);
    box-shadow: 0 0 8px var(--accent-ring);
    pointer-events: none;
    z-index: 5;
  }

  .step-card.drop-before::before {
    top: -6px;
  }

  .step-card.drop-after::after {
    bottom: -6px;
  }

  .step-card.status-launching {
    box-shadow: 0 0 0 1.5px var(--amber);
  }

  .step-card.status-launched {
    box-shadow: 0 0 0 1.5px var(--green);
  }

  .step-card.status-failed {
    box-shadow: 0 0 0 1.5px var(--red);
  }

  .rail {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding-top: 2px;
  }

  .drag-handle {
    width: 26px;
    height: 26px;
    border: none;
    background: transparent;
    border-radius: 6px;
    display: grid;
    place-items: center;
    color: var(--text-muted);
    cursor: grab;
    touch-action: none;
    transition: background 0.12s, color 0.12s;
  }

  .drag-handle:hover {
    background: var(--bg-sidebar-hover);
    color: var(--text-primary);
  }

  .drag-handle:active {
    cursor: grabbing;
  }

  .index-badge {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: var(--bg-pill);
    color: var(--text-secondary);
    font-size: 11px;
    font-weight: 600;
    display: grid;
    place-items: center;
  }

  .body {
    display: flex;
    flex-direction: column;
    gap: 9px;
    min-width: 0;
  }

  .top-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .step-app-icon {
    width: 24px;
    height: 24px;
    border-radius: 6px;
    display: grid;
    place-items: center;
    flex-shrink: 0;
    overflow: hidden;
  }

  .step-app-icon img {
    width: 22px;
    height: 22px;
    object-fit: contain;
  }

  .step-app-icon.is-placeholder {
    background: var(--bg-pill);
    color: var(--text-muted);
  }

  .step-app-icon svg {
    width: 14px;
    height: 14px;
  }

  .name-input {
    flex: 1;
    min-width: 0;
    background: transparent;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    color: var(--text-primary);
    font-family: var(--font-ui);
    font-size: 14px;
    font-weight: 600;
    padding: 3px 6px;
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

  .primary-pill {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 3px 9px;
    border-radius: 99px;
    border: 1px solid var(--border-hairline);
    background: transparent;
    color: var(--text-muted);
    font-family: var(--font-ui);
    font-size: 11px;
    font-weight: 500;
    cursor: pointer;
    white-space: nowrap;
    transition: background 0.14s, color 0.14s, border-color 0.14s;
  }

  .primary-pill svg {
    width: 12px;
    height: 12px;
  }

  .primary-pill:hover {
    color: var(--text-primary);
    border-color: var(--border-strong);
  }

  .primary-pill.active {
    background: var(--accent-soft);
    border-color: transparent;
    color: var(--accent);
    font-weight: 600;
  }

  .status-pill {
    font-size: 11px;
    font-weight: 600;
    padding: 2px 8px;
    border-radius: 99px;
    white-space: nowrap;
  }

  .status-pill.launching,
  .status-pill.waiting {
    background: var(--amber-soft);
    color: var(--amber);
  }

  .status-pill.launched {
    background: var(--green-soft);
    color: var(--green);
  }

  .status-pill.failed {
    background: var(--red-soft);
    color: var(--red);
  }

  .toggle {
    position: relative;
    display: inline-block;
    width: 34px;
    height: 19px;
    flex-shrink: 0;
  }

  .toggle input {
    opacity: 0;
    width: 0;
    height: 0;
  }

  .slider {
    position: absolute;
    inset: 0;
    background: var(--bg-segmented);
    border-radius: 99px;
    cursor: pointer;
    transition: background 0.16s;
  }

  .slider::before {
    content: "";
    position: absolute;
    width: 15px;
    height: 15px;
    left: 2px;
    top: 2px;
    background: #ffffff;
    border-radius: 50%;
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.22);
    transition: transform 0.16s;
  }

  .toggle input:checked + .slider {
    background: var(--green);
  }

  .toggle input:checked + .slider::before {
    transform: translateX(15px);
  }

  .remove-btn {
    width: 24px;
    height: 24px;
    border-radius: 6px;
    border: none;
    background: transparent;
    color: var(--text-muted);
    font-size: 16px;
    line-height: 1;
    cursor: pointer;
    display: grid;
    place-items: center;
  }

  .remove-btn:hover {
    background: var(--red-soft);
    color: var(--red);
  }

  .detail-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }

  .field-group {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }

  .field-group label {
    font-size: 11px;
    font-weight: 500;
    color: var(--text-muted);
  }

  .input-row {
    display: flex;
    gap: 6px;
    min-width: 0;
  }

  .text-input {
    flex: 1;
    min-width: 0;
    background: var(--bg-input);
    border: 1px solid var(--border-hairline);
    border-radius: var(--radius-sm);
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 11.5px;
    padding: 6px 9px;
    user-select: text;
    transition: border-color 0.14s, background 0.14s, box-shadow 0.14s;
  }

  .text-input::placeholder {
    color: var(--text-muted);
    opacity: 0.7;
  }

  .text-input:focus {
    outline: none;
    background: var(--bg-input-focus);
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-ring);
  }

  .mini-btn {
    background: var(--bg-pill);
    border: 1px solid var(--border-hairline);
    color: var(--text-secondary);
    border-radius: var(--radius-sm);
    padding: 0 10px;
    font-family: var(--font-ui);
    font-size: 11.5px;
    font-weight: 500;
    cursor: pointer;
    white-space: nowrap;
    transition: background 0.12s, color 0.12s;
  }

  .mini-btn:hover {
    color: var(--text-primary);
    border-color: var(--border-strong);
  }
</style>
