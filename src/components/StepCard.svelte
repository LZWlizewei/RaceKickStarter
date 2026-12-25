<script>
  let {
    step,
    index,
    isPrimary = false,
    statusInfo = null,
    isDragged = false,
    dropPosition = null,
    onUpdate,
    onTogglePrimary,
    onRemove,
    onBrowseExe,
    onBrowseDir,
    onDragStart,
    onDragOver,
    onDragLeave,
    onDrop,
    onDragEnd,
  } = $props();

  let draggable = $state(false);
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
  {draggable}
  ondragstart={(e) => onDragStart(e, step.id)}
  ondragover={(e) => onDragOver(e, step.id)}
  ondragleave={onDragLeave}
  ondrop={(e) => onDrop(e, step.id)}
  ondragend={() => {
    draggable = false;
    onDragEnd();
  }}
  role="listitem"
>
  <div class="rail">
    <button
      type="button"
      class="drag-handle"
      title="Drag to reorder"
      aria-label="Drag to reorder"
      onpointerdown={() => (draggable = true)}
      onpointerup={() => (draggable = false)}
    >
      <svg width="14" height="14" viewBox="0 0 16 16" fill="currentColor">
        <circle cx="5.5" cy="4" r="1.2" />
        <circle cx="10.5" cy="4" r="1.2" />
        <circle cx="5.5" cy="8" r="1.2" />
        <circle cx="10.5" cy="8" r="1.2" />
        <circle cx="5.5" cy="12" r="1.2" />
        <circle cx="10.5" cy="12" r="1.2" />
      </svg>
    </button>
    <span class="index-badge">{index + 1}</span>
  </div>

  <div class="body">
    <div class="top-row">
      <input
        class="name-input"
        type="text"
        value={step.name}
        oninput={(e) => onUpdate({ name: e.currentTarget.value })}
        placeholder="Application name (e.g. iRacing UI)"
        spellcheck="false"
      />

      {#if statusInfo}
        <span class="status-pill {statusInfo.status}">{statusInfo.detail}</span>
      {/if}

      <button
        type="button"
        class={["primary-pill", isPrimary && "active"]}
        onclick={onTogglePrimary}
        title={isPrimary
          ? "Primary app — desktop shortcut uses this app's icon with Kickstarter badge"
          : "Set as primary app to use its icon for the desktop shortcut"}
      >
        <svg viewBox="0 0 16 16" fill={isPrimary ? "currentColor" : "none"}>
          <path
            d="M8 2.2l1.75 3.55 3.92.57-2.84 2.77.67 3.91L8 11.15 4.5 13l.67-3.91L2.33 6.32l3.92-.57L8 2.2z"
            stroke="currentColor"
            stroke-width="1.3"
            stroke-linejoin="round"
          />
        </svg>
        {isPrimary ? "Primary Icon" : "Set Primary"}
      </button>

      <label class="toggle" title={step.enabled ? "Enabled in launch sequence" : "Skipped during launch"}>
        <input
          type="checkbox"
          checked={step.enabled}
          onchange={(e) => onUpdate({ enabled: e.currentTarget.checked })}
        />
        <span class="slider"></span>
      </label>

      <button type="button" class="remove-btn" onclick={onRemove} title="Remove step">
        &times;
      </button>
    </div>

    <div class="field-group">
      <label for={`exe-${step.id}`}>Application / URI</label>
      <div class="input-row">
        <input
          id={`exe-${step.id}`}
          class="text-input"
          type="text"
          value={step.executable}
          oninput={(e) => onUpdate({ executable: e.currentTarget.value })}
          placeholder="C:\Path\To\App.exe or steam://rungameid/..."
          spellcheck="false"
        />
        <button type="button" class="mini-btn" onclick={onBrowseExe}>Browse…</button>
      </div>
    </div>

    <div class="detail-grid">
      <div class="field-group">
        <label for={`args-${step.id}`}>Launch Arguments</label>
        <input
          id={`args-${step.id}`}
          class="text-input"
          type="text"
          value={step.arguments}
          oninput={(e) => onUpdate({ arguments: e.currentTarget.value })}
          placeholder="Optional (e.g. --minimised)"
          spellcheck="false"
        />
      </div>

      <div class="field-group">
        <label for={`dir-${step.id}`}>Working Directory</label>
        <div class="input-row">
          <input
            id={`dir-${step.id}`}
            class="text-input"
            type="text"
            value={step.workingDir}
            oninput={(e) => onUpdate({ workingDir: e.currentTarget.value })}
            placeholder="Default: application folder"
            spellcheck="false"
          />
          <button type="button" class="mini-btn" onclick={onBrowseDir}>Folder</button>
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
    transition: opacity 0.15s, box-shadow 0.15s, background 0.15s;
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
    opacity: 0.35;
  }

  .step-card.drop-before {
    box-shadow: 0 -2.5px 0 0 var(--accent), var(--shadow-card);
  }

  .step-card.drop-after {
    box-shadow: 0 2.5px 0 0 var(--accent), var(--shadow-card);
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
    width: 24px;
    height: 24px;
    border: none;
    background: transparent;
    border-radius: 6px;
    display: grid;
    place-items: center;
    color: var(--text-muted);
    cursor: grab;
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
    margin-left: -6px;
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

  /* macOS switch */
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
