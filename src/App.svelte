<script>
  import { onMount } from "svelte";
  import Sidebar from "./components/Sidebar.svelte";
  import ProfileHeader from "./components/ProfileHeader.svelte";
  import StepCard from "./components/StepCard.svelte";
  import DelayConnector from "./components/DelayConnector.svelte";
  import ScriptPreview from "./components/ScriptPreview.svelte";
  import {
    makeId,
    resolveIconSource,
    sanitisePreviewFilename,
    stemName,
  } from "./lib/helpers.js";

  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;

  let config = $state({ scriptsDir: "", theme: "system", profiles: [] });
  let activeProfileId = $state(null);
  let iconPreviews = $state({});
  let stepStatuses = $state({});
  let launchingProfileId = $state(null);
  let isGenerating = $state(false);
  let saveStatus = $state("Saved");
  let previewExpanded = $state(false);
  let scriptPreview = $state("");
  let toasts = $state([]);

  // Drag-and-drop transient state
  let draggedStepId = $state(null);
  let dropTargetId = $state(null);
  let dropPosition = $state(null);

  let saveTimer = null;

  let activeProfile = $derived(
    config.profiles.find((p) => p.id === activeProfileId) || null
  );

  function applyTheme(mode) {
    const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
    const effective = mode === "system" ? (prefersDark ? "dark" : "light") : mode;
    document.documentElement.dataset.theme = effective;
    invoke("set_window_theme", { theme: mode }).catch(() => {});
  }

  function showToast(title, body, { isError = false, actionLabel = null, onAction = null } = {}) {
    const id = makeId("toast");
    toasts = [...toasts, { id, title, body, isError, actionLabel, onAction }];
    setTimeout(() => {
      toasts = toasts.filter((t) => t.id !== id);
    }, isError ? 6000 : 5000);
  }

  async function ensureIconPreview(path) {
    const key = (path || "").trim();
    if (!key || key in iconPreviews) return;
    iconPreviews = { ...iconPreviews, [key]: null };
    const uri = await invoke("preview_badged_icon", { path: key }).catch(() => null);
    iconPreviews = { ...iconPreviews, [key]: uri || null };
  }

  async function refreshScriptPreview() {
    if (!previewExpanded || !activeProfile) return;
    scriptPreview = await invoke("preview_script", { profile: activeProfile });
  }

  function scheduleSave() {
    saveStatus = "Saving…";
    clearTimeout(saveTimer);
    saveTimer = setTimeout(async () => {
      try {
        await invoke("save_config", { config });
        saveStatus = "Saved";
      } catch (err) {
        saveStatus = "Save failed";
        showToast("Could not save configuration", String(err), { isError: true });
      }
    }, 240);
    refreshScriptPreview();
  }

  function createProfile() {
    const index = config.profiles.length + 1;
    const profile = {
      id: makeId("profile"),
      name: index === 1 ? "iRacing Rig" : `Launch Suite ${index}`,
      iconPath: "",
      primaryStepId: null,
      steps: [],
    };
    config.profiles.push(profile);
    activeProfileId = profile.id;
    scheduleSave();
  }

  function deleteActiveProfile() {
    if (!activeProfile) return;
    config.profiles = config.profiles.filter((p) => p.id !== activeProfile.id);
    activeProfileId = config.profiles[0]?.id || null;
    scheduleSave();
  }

  function addStep(executable = "") {
    if (!activeProfile) return;
    const step = {
      id: makeId("step"),
      name: executable ? stemName(executable) : "New Application",
      executable,
      arguments: "",
      workingDir: "",
      delayAfterMs: 1000,
      enabled: true,
    };
    activeProfile.steps.push(step);
    // Automatically set the first added executable as the primary icon source if none is selected.
    if (executable && !activeProfile.primaryStepId && !activeProfile.iconPath) {
      activeProfile.primaryStepId = step.id;
      ensureIconPreview(executable);
    }
    scheduleSave();
  }

  function updateStep(stepId, patch) {
    if (!activeProfile) return;
    const step = activeProfile.steps.find((s) => s.id === stepId);
    if (!step) return;
    Object.assign(step, patch);
    if (patch.executable && activeProfile.primaryStepId === stepId) {
      ensureIconPreview(patch.executable);
    }
    scheduleSave();
  }

  function togglePrimaryStep(stepId) {
    if (!activeProfile) return;
    if (activeProfile.primaryStepId === stepId) {
      activeProfile.primaryStepId = null;
    } else {
      activeProfile.primaryStepId = stepId;
      const step = activeProfile.steps.find((s) => s.id === stepId);
      if (step?.executable) {
        ensureIconPreview(step.executable);
      }
    }
    scheduleSave();
  }

  function removeStep(stepId) {
    if (!activeProfile) return;
    activeProfile.steps = activeProfile.steps.filter((s) => s.id !== stepId);
    if (activeProfile.primaryStepId === stepId) {
      activeProfile.primaryStepId = null;
    }
    scheduleSave();
  }

  async function browseStepExe(stepId) {
    if (!activeProfile) return;
    const picked = await invoke("pick_executable");
    if (!picked) return;
    const step = activeProfile.steps.find((s) => s.id === stepId);
    if (!step) return;
    const patch = { executable: picked };
    if (!step.name.trim() || step.name === "New Application") {
      patch.name = stemName(picked);
    }
    updateStep(stepId, patch);
    if (activeProfile.primaryStepId === stepId) {
      ensureIconPreview(picked);
    }
  }

  async function browseStepDir(stepId) {
    if (!activeProfile) return;
    const step = activeProfile.steps.find((s) => s.id === stepId);
    const picked = await invoke("pick_folder", { initialDir: step?.workingDir || null });
    if (picked) updateStep(stepId, { workingDir: picked });
  }

  async function pickCustomIcon() {
    if (!activeProfile) return;
    const picked = await invoke("pick_icon");
    if (!picked) return;
    activeProfile.iconPath = picked;
    // Clear primary step override when the user explicitly selects a custom icon file.
    activeProfile.primaryStepId = null;
    await ensureIconPreview(picked);
    scheduleSave();
  }

  function clearCustomIcon() {
    if (!activeProfile) return;
    activeProfile.iconPath = "";
    scheduleSave();
  }

  async function handleGenerateShortcut() {
    if (!activeProfile) return;
    isGenerating = true;
    try {
      await invoke("save_config", { config });
      const res = await invoke("generate_shortcut", {
        profile: activeProfile,
        scriptsDir: config.scriptsDir,
      });
      const lines = [`Shortcut: ${res.shortcutPath}`, `Script: ${res.scriptPath}`];
      if (res.iconPath) lines.push(`Icon: ${res.iconPath}`);
      showToast("Desktop shortcut created", lines.join("\n"), {
        actionLabel: "Open Scripts Folder",
        onAction: () => invoke("open_folder", { path: config.scriptsDir }),
      });
    } catch (err) {
      showToast("Shortcut generation failed", String(err), { isError: true });
    } finally {
      isGenerating = false;
    }
  }

  async function handleLaunchNow() {
    if (!activeProfile) return;
    stepStatuses = {};
    launchingProfileId = activeProfile.id;
    try {
      await invoke("launch_profile", { profile: activeProfile });
    } catch (err) {
      launchingProfileId = null;
      showToast("Launch failed", String(err), { isError: true });
    }
  }

  /* Drag-and-drop handlers */
  function handleDragStart(e, stepId) {
    draggedStepId = stepId;
    e.dataTransfer.effectAllowed = "move";
    e.dataTransfer.setData("text/plain", stepId);
  }

  function handleDragOver(e, stepId) {
    if (!draggedStepId || draggedStepId === stepId) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = "move";
    const rect = e.currentTarget.getBoundingClientRect();
    dropTargetId = stepId;
    dropPosition = e.clientY < rect.top + rect.height / 2 ? "before" : "after";
  }

  function handleDragLeave() {
    dropTargetId = null;
    dropPosition = null;
  }

  function handleDrop(e, targetId) {
    e.preventDefault();
    if (!activeProfile || !draggedStepId || draggedStepId === targetId) return;
    const rect = e.currentTarget.getBoundingClientRect();
    const insertBefore = e.clientY < rect.top + rect.height / 2;

    const fromIdx = activeProfile.steps.findIndex((s) => s.id === draggedStepId);
    if (fromIdx === -1) return;
    const [moved] = activeProfile.steps.splice(fromIdx, 1);
    let targetIdx = activeProfile.steps.findIndex((s) => s.id === targetId);
    if (targetIdx === -1) return;
    if (!insertBefore) targetIdx += 1;
    activeProfile.steps.splice(targetIdx, 0, moved);

    draggedStepId = null;
    dropTargetId = null;
    dropPosition = null;
    scheduleSave();
  }

  function handleDragEnd() {
    draggedStepId = null;
    dropTargetId = null;
    dropPosition = null;
  }

  onMount(() => {
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const onSystemChange = () => {
      if (config.theme === "system") applyTheme("system");
    };
    media.addEventListener("change", onSystemChange);

    let unlisten = null;
    (async () => {
      unlisten = await listen("launch-progress", ({ payload }) => {
        if (payload.stepId) {
          stepStatuses = {
            ...stepStatuses,
            [payload.stepId]: { status: payload.status, detail: payload.detail },
          };
        }
        if (payload.status === "finished") {
          launchingProfileId = null;
          showToast("Launch sequence complete", "All enabled applications have been started.");
        } else if (payload.status === "failed") {
          showToast("Step failed to start", payload.detail, { isError: true });
        }
      });

      try {
        config = await invoke("load_config");
        applyTheme(config.theme || "system");
        activeProfileId = config.profiles[0]?.id || null;
        await Promise.all(
          config.profiles.map((p) => {
            const src = resolveIconSource(p);
            return src.path ? ensureIconPreview(src.path) : Promise.resolve();
          })
        );
      } catch (err) {
        showToast("Failed to load configuration", String(err), { isError: true });
      }
    })();

    return () => {
      media.removeEventListener("change", onSystemChange);
      if (unlisten) unlisten();
    };
  });
</script>

<div class="app-shell">
  <Sidebar
    profiles={config.profiles}
    {activeProfileId}
    scriptsDir={config.scriptsDir}
    theme={config.theme}
    {iconPreviews}
    onSelectProfile={(id) => {
      activeProfileId = id;
      refreshScriptPreview();
    }}
    onCreateProfile={createProfile}
    onChangeTheme={(mode) => {
      config.theme = mode;
      applyTheme(mode);
      scheduleSave();
    }}
    onPickScriptsDir={async () => {
      const picked = await invoke("pick_folder", { initialDir: config.scriptsDir || null });
      if (picked) {
        config.scriptsDir = picked;
        scheduleSave();
      }
    }}
    onOpenScriptsDir={async () => {
      try {
        await invoke("open_folder", { path: config.scriptsDir });
      } catch (err) {
        showToast("Failed to open folder", String(err), { isError: true });
      }
    }}
  />

  <main class="workspace">
    {#if !activeProfile}
      <div class="empty-state">
        <h2>No Launch Profile Selected</h2>
        <p>Create a profile to arrange your drivers, overlays, plugins, and game.</p>
        <button type="button" class="btn btn-primary" onclick={createProfile}>Create Profile</button>
      </div>
    {:else}
      <ProfileHeader
        profile={activeProfile}
        {iconPreviews}
        {saveStatus}
        isLaunching={launchingProfileId === activeProfile.id}
        {isGenerating}
        onNameInput={(val) => {
          activeProfile.name = val;
          scheduleSave();
        }}
        onPickCustomIcon={pickCustomIcon}
        onClearCustomIcon={clearCustomIcon}
        onGenerateShortcut={handleGenerateShortcut}
        onLaunchNow={handleLaunchNow}
        onDeleteProfile={deleteActiveProfile}
      />

      <section class="sequence-scroll">
        <div class="sequence-toolbar">
          <div>
            <h2>Launch Sequence</h2>
            <p class="hint">
              Drag cards to reorder. Mark one app as <strong>Primary Icon</strong> to badge its icon with Kickstarter.
            </p>
          </div>
          <div class="toolbar-buttons">
            <button
              type="button"
              class="btn btn-secondary"
              onclick={async () => {
                const picked = await invoke("pick_executable");
                if (picked) addStep(picked);
              }}
            >
              <svg viewBox="0 0 16 16" fill="none">
                <path d="M8 3v10M3 8h10" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />
              </svg>
              Browse &amp; Add App
            </button>
            <button type="button" class="btn btn-ghost" onclick={() => addStep("")}>
              Add Blank Step
            </button>
          </div>
        </div>

        {#if activeProfile.steps.length === 0}
          <div class="sequence-empty">
            <p>No applications in this sequence yet.</p>
            <button
              type="button"
              class="btn btn-secondary"
              onclick={async () => {
                const picked = await invoke("pick_executable");
                if (picked) addStep(picked);
              }}
            >
              Browse for First Application
            </button>
          </div>
        {:else}
          <div class="sequence-list" role="list">
            {#each activeProfile.steps as step, idx (step.id)}
              <div class="step-wrapper">
                <StepCard
                  {step}
                  index={idx}
                  isPrimary={activeProfile.primaryStepId === step.id}
                  statusInfo={stepStatuses[step.id] || null}
                  isDragged={draggedStepId === step.id}
                  dropPosition={dropTargetId === step.id ? dropPosition : null}
                  onUpdate={(patch) => updateStep(step.id, patch)}
                  onTogglePrimary={() => togglePrimaryStep(step.id)}
                  onRemove={() => removeStep(step.id)}
                  onBrowseExe={() => browseStepExe(step.id)}
                  onBrowseDir={() => browseStepDir(step.id)}
                  onDragStart={handleDragStart}
                  onDragOver={handleDragOver}
                  onDragLeave={handleDragLeave}
                  onDrop={handleDrop}
                  onDragEnd={handleDragEnd}
                />
                {#if idx < activeProfile.steps.length - 1}
                  <DelayConnector
                    delayAfterMs={step.delayAfterMs}
                    onChange={(ms) => updateStep(step.id, { delayAfterMs: ms })}
                  />
                {/if}
              </div>
            {/each}
          </div>
        {/if}
      </section>

      <ScriptPreview
        filename={sanitisePreviewFilename(activeProfile.name)}
        script={scriptPreview}
        expanded={previewExpanded}
        onToggle={async () => {
          previewExpanded = !previewExpanded;
          if (previewExpanded) await refreshScriptPreview();
        }}
      />
    {/if}
  </main>
</div>

<div class="toast-container" aria-live="polite">
  {#each toasts as toast (toast.id)}
    <div class={["toast", toast.isError && "error"]}>
      <div class="toast-title">{toast.title}</div>
      {#if toast.body}
        <div class="toast-body">{toast.body}</div>
      {/if}
      {#if toast.actionLabel && toast.onAction}
        <button
          type="button"
          class="toast-action"
          onclick={() => {
            toast.onAction();
            toasts = toasts.filter((t) => t.id !== toast.id);
          }}
        >
          {toast.actionLabel}
        </button>
      {/if}
    </div>
  {/each}
</div>

<style>
  .app-shell {
    display: grid;
    grid-template-columns: 256px 1fr;
    height: 100vh;
  }

  .workspace {
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 0;
    background: var(--bg-canvas);
  }

  .empty-state {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    color: var(--text-secondary);
  }

  .sequence-scroll {
    flex: 1;
    overflow-y: auto;
    padding: 20px 26px 28px;
  }

  .sequence-toolbar {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 16px;
    margin-bottom: 16px;
    max-width: 900px;
  }

  .sequence-toolbar h2 {
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.01em;
  }

  .hint {
    font-size: 12px;
    color: var(--text-muted);
    margin-top: 2px;
  }

  .hint strong {
    color: var(--text-secondary);
    font-weight: 600;
  }

  .toolbar-buttons {
    display: flex;
    gap: 8px;
    flex-shrink: 0;
  }

  .sequence-list {
    display: flex;
    flex-direction: column;
    max-width: 900px;
  }

  .step-wrapper {
    display: flex;
    flex-direction: column;
  }

  .sequence-empty {
    border: 1px dashed var(--border-strong);
    border-radius: var(--radius-lg);
    padding: 40px 20px;
    text-align: center;
    color: var(--text-secondary);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    max-width: 900px;
  }

  .toast-container {
    position: fixed;
    right: 20px;
    bottom: 20px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    z-index: 100;
    max-width: 440px;
  }

  .toast {
    background: var(--bg-toast);
    border-left: 3px solid var(--green);
    border-radius: var(--radius-md);
    padding: 11px 14px;
    box-shadow: var(--shadow-toast);
    animation: toast-in 0.18s ease-out;
  }

  .toast.error {
    border-left-color: var(--red);
  }

  .toast-title {
    font-size: 12.5px;
    font-weight: 600;
    margin-bottom: 3px;
  }

  .toast-body {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--text-secondary);
    word-break: break-all;
    white-space: pre-line;
  }

  .toast-action {
    margin-top: 7px;
    background: none;
    border: none;
    color: var(--accent);
    font-family: var(--font-ui);
    font-size: 11.5px;
    font-weight: 600;
    cursor: pointer;
  }

  .toast-action:hover {
    text-decoration: underline;
  }

  @keyframes toast-in {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }
</style>
