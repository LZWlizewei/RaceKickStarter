<script>
  import { onMount } from "svelte";
  import Sidebar from "./components/Sidebar.svelte";
  import ProfileHeader from "./components/ProfileHeader.svelte";
  import StepCard from "./components/StepCard.svelte";
  import DelayConnector from "./components/DelayConnector.svelte";
  import CommandPreview from "./components/CommandPreview.svelte";
  import { getTranslator } from "./lib/i18n.js";
  import { makeId, resolveIconSource, stemName } from "./lib/helpers.js";

  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;

  let config = $state({ theme: "system", language: "en-GB", profiles: [] });
  let activeProfileId = $state(null);
  let iconPreviews = $state({});
  let appIcons = $state({});
  let stepStatuses = $state({});
  let launchingProfileId = $state(null);
  let isGenerating = $state(false);
  let saveState = $state("saved");
  let previewExpanded = $state(false);
  let runnerCommand = $state("");
  let toasts = $state([]);

  // Pointer-based drag-and-drop state (immune to WebView2 HTML5 drag interception)
  let draggedStepId = $state(null);
  let dropTargetId = $state(null);
  let dropPosition = $state(null);
  let dragGhostY = $state(0);
  let dragGhostLabel = $state("");
  let sequenceListEl = $state(null);
  let sequenceScrollEl = $state(null);

  let saveTimer = null;

  let t = $derived(getTranslator(config.language));
  let activeProfile = $derived(
    config.profiles.find((p) => p.id === activeProfileId) || null
  );

  function applyTheme(mode) {
    const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
    const effective = mode === "system" ? (prefersDark ? "dark" : "light") : mode;
    document.documentElement.dataset.theme = effective;
    invoke("set_window_theme", { theme: mode }).catch(() => {});
  }

  function showToast(title, body, { isError = false } = {}) {
    const id = makeId("toast");
    toasts = [...toasts, { id, title, body, isError }];
    setTimeout(() => {
      toasts = toasts.filter((item) => item.id !== id);
    }, isError ? 6000 : 5000);
  }

  async function ensureIconPreview(path) {
    const key = (path || "").trim();
    if (!key || key in iconPreviews) return;
    iconPreviews = { ...iconPreviews, [key]: null };
    const uri = await invoke("preview_badged_icon", { path: key }).catch(() => null);
    iconPreviews = { ...iconPreviews, [key]: uri || null };
  }

  async function ensureAppIcon(path) {
    const key = (path || "").trim();
    if (!key || key in appIcons) return;
    appIcons = { ...appIcons, [key]: null };
    const uri = await invoke("preview_app_icon", { path: key }).catch(() => null);
    appIcons = { ...appIcons, [key]: uri || null };
  }

  function preloadProfileStepIcons(profile) {
    if (!profile) return;
    for (const step of profile.steps) {
      if (step.executable?.trim()) ensureAppIcon(step.executable);
    }
  }

  async function refreshCommandPreview() {
    if (!previewExpanded || !activeProfile) return;
    runnerCommand = await invoke("preview_runner_command", { profile: activeProfile });
  }

  function scheduleSave() {
    saveState = "saving";
    clearTimeout(saveTimer);
    saveTimer = setTimeout(async () => {
      try {
        await invoke("save_config", { config });
        saveState = "saved";
      } catch (err) {
        saveState = "failed";
        showToast(t.toastSaveFailed, String(err), { isError: true });
      }
    }, 240);
    refreshCommandPreview();
  }

  function createProfile() {
    const index = config.profiles.length + 1;
    const profile = {
      id: makeId("profile"),
      name: t.defaultNewProfile(index),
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
      name: executable ? stemName(executable) : t.defaultNewStep,
      executable,
      arguments: "",
      workingDir: "",
      delayAfterMs: 1000,
      enabled: true,
    };
    activeProfile.steps.push(step);
    if (executable) ensureAppIcon(executable);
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
      if (step?.executable) ensureIconPreview(step.executable);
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
    if (!step.name.trim() || step.name === t.defaultNewStep) {
      patch.name = stemName(picked);
    }
    updateStep(stepId, patch);
    ensureAppIcon(picked);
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
      const res = await invoke("generate_shortcut", { profile: activeProfile });
      const lines = [t.shortcutLine(res.shortcutPath), t.commandLine(res.runnerCommand)];
      if (res.iconPath) lines.push(t.iconLine(res.iconPath));
      showToast(t.toastShortcutCreated, lines.join("\n"));
    } catch (err) {
      showToast(t.toastShortcutFailed, String(err), { isError: true });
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
      showToast(t.toastLaunchFailed, String(err), { isError: true });
    }
  }

  /* Pointer Events drag-and-drop sorting */
  function startPointerDrag(e, stepId) {
    if (e.button !== 0 || !activeProfile || activeProfile.steps.length < 2) return;
    e.preventDefault();

    const step = activeProfile.steps.find((s) => s.id === stepId);
    draggedStepId = stepId;
    dragGhostLabel = step?.name.trim() || stemName(step?.executable || "") || t.defaultNewStep;
    dragGhostY = e.clientY;
    document.body.style.cursor = "grabbing";

    const updateDropTarget = (clientY) => {
      dragGhostY = clientY;

      // Gently scroll container when dragging close to its top or bottom edge.
      if (sequenceScrollEl) {
        const sr = sequenceScrollEl.getBoundingClientRect();
        if (clientY < sr.top + 48) sequenceScrollEl.scrollTop -= 12;
        else if (clientY > sr.bottom - 48) sequenceScrollEl.scrollTop += 12;
      }

      if (!sequenceListEl) return;
      const cards = Array.from(sequenceListEl.querySelectorAll("[data-step-id]"));
      let bestId = null;
      let bestPos = null;
      let bestDist = Infinity;

      for (const card of cards) {
        const id = card.dataset.stepId;
        if (id === draggedStepId) continue;
        const rect = card.getBoundingClientRect();
        const mid = rect.top + rect.height / 2;
        const dist = Math.abs(clientY - mid);
        if (dist < bestDist) {
          bestDist = dist;
          bestId = id;
          bestPos = clientY < mid ? "before" : "after";
        }
      }

      dropTargetId = bestId;
      dropPosition = bestPos;
    };

    const finishDrag = (commit) => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onCancel);
      document.body.style.cursor = "";

      if (commit && activeProfile && draggedStepId && dropTargetId && draggedStepId !== dropTargetId) {
        const fromIdx = activeProfile.steps.findIndex((s) => s.id === draggedStepId);
        if (fromIdx !== -1) {
          const [moved] = activeProfile.steps.splice(fromIdx, 1);
          let targetIdx = activeProfile.steps.findIndex((s) => s.id === dropTargetId);
          if (targetIdx !== -1) {
            if (dropPosition === "after") targetIdx += 1;
            activeProfile.steps.splice(targetIdx, 0, moved);
            scheduleSave();
          }
        }
      }

      draggedStepId = null;
      dropTargetId = null;
      dropPosition = null;
    };

    const onMove = (ev) => updateDropTarget(ev.clientY);
    const onUp = () => finishDrag(true);
    const onCancel = () => finishDrag(false);

    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", onCancel);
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
            [payload.stepId]: {
              status: payload.status,
              delayMs: payload.delayMs ?? null,
              error: payload.error ?? null,
            },
          };
        }
        if (payload.status === "finished") {
          launchingProfileId = null;
          showToast(t.toastLaunchComplete, t.toastLaunchCompleteBody);
        } else if (payload.status === "failed") {
          showToast(t.toastStepFailed, payload.error || "", { isError: true });
        }
      });

      try {
        config = await invoke("load_config");
        if (!config.language) config.language = "en-GB";
        applyTheme(config.theme || "system");
        document.documentElement.lang = config.language;
        activeProfileId = config.profiles[0]?.id || null;
        await Promise.all(
          config.profiles.map((p) => {
            const src = resolveIconSource(p, getTranslator(config.language));
            return src.path ? ensureIconPreview(src.path) : Promise.resolve();
          })
        );
        preloadProfileStepIcons(config.profiles[0]);
      } catch (err) {
        showToast(t.toastLoadFailed, String(err), { isError: true });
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
    {t}
    profiles={config.profiles}
    {activeProfileId}
    theme={config.theme}
    language={config.language}
    {iconPreviews}
    onSelectProfile={(id) => {
      activeProfileId = id;
      preloadProfileStepIcons(config.profiles.find((p) => p.id === id));
      refreshCommandPreview();
    }}
    onCreateProfile={createProfile}
    onChangeTheme={(mode) => {
      config.theme = mode;
      applyTheme(mode);
      scheduleSave();
    }}
    onChangeLanguage={(lang) => {
      config.language = lang;
      document.documentElement.lang = lang;
      scheduleSave();
    }}
  />

  <main class="workspace">
    {#if !activeProfile}
      <div class="empty-state">
        <h2>{t.noProfileTitle}</h2>
        <p>{t.noProfileBody}</p>
        <button type="button" class="btn btn-primary" onclick={createProfile}>
          {t.createProfile}
        </button>
      </div>
    {:else}
      <ProfileHeader
        {t}
        profile={activeProfile}
        {iconPreviews}
        {saveState}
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

      <section class="sequence-scroll" bind:this={sequenceScrollEl}>
        <div class="sequence-toolbar">
          <div>
            <h2>{t.launchSequence}</h2>
            <p class="hint">
              {t.sequenceHintPrefix} <strong>{t.sequenceHintHighlight}</strong> {t.sequenceHintSuffix}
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
              {t.browseAndAdd}
            </button>
            <button type="button" class="btn btn-ghost" onclick={() => addStep("")}>
              {t.addBlankStep}
            </button>
          </div>
        </div>

        {#if activeProfile.steps.length === 0}
          <div class="sequence-empty">
            <p>{t.sequenceEmptyText}</p>
            <button
              type="button"
              class="btn btn-secondary"
              onclick={async () => {
                const picked = await invoke("pick_executable");
                if (picked) addStep(picked);
              }}
            >
              {t.browseFirstApp}
            </button>
          </div>
        {:else}
          <div class="sequence-list" role="list" bind:this={sequenceListEl}>
            {#each activeProfile.steps as step, idx (step.id)}
              <div class="step-wrapper">
                <StepCard
                  {t}
                  {step}
                  index={idx}
                  appIcon={appIcons[(step.executable || "").trim()] || null}
                  isPrimary={activeProfile.primaryStepId === step.id}
                  statusInfo={stepStatuses[step.id] || null}
                  isDragged={draggedStepId === step.id}
                  dropPosition={dropTargetId === step.id ? dropPosition : null}
                  onUpdate={(patch) => updateStep(step.id, patch)}
                  onExeBlur={() => ensureAppIcon(step.executable)}
                  onTogglePrimary={() => togglePrimaryStep(step.id)}
                  onRemove={() => removeStep(step.id)}
                  onBrowseExe={() => browseStepExe(step.id)}
                  onBrowseDir={() => browseStepDir(step.id)}
                  onStartPointerDrag={startPointerDrag}
                />
                {#if idx < activeProfile.steps.length - 1}
                  <DelayConnector
                    {t}
                    delayAfterMs={step.delayAfterMs}
                    onChange={(ms) => updateStep(step.id, { delayAfterMs: ms })}
                  />
                {/if}
              </div>
            {/each}
          </div>
        {/if}
      </section>

      <CommandPreview
        {t}
        command={runnerCommand}
        expanded={previewExpanded}
        onToggle={async () => {
          previewExpanded = !previewExpanded;
          if (previewExpanded) await refreshCommandPreview();
        }}
      />
    {/if}
  </main>
</div>

{#if draggedStepId}
  <div class="drag-ghost" style={`top: ${dragGhostY - 18}px;`}>
    <svg width="13" height="13" viewBox="0 0 16 16" fill="currentColor">
      <circle cx="5.5" cy="4" r="1.25" />
      <circle cx="10.5" cy="4" r="1.25" />
      <circle cx="5.5" cy="8" r="1.25" />
      <circle cx="10.5" cy="8" r="1.25" />
      <circle cx="5.5" cy="12" r="1.25" />
      <circle cx="10.5" cy="12" r="1.25" />
    </svg>
    <span>{dragGhostLabel}</span>
  </div>
{/if}

<div class="toast-container" aria-live="polite">
  {#each toasts as toast (toast.id)}
    <div class={["toast", toast.isError && "error"]}>
      <div class="toast-title">{toast.title}</div>
      {#if toast.body}
        <div class="toast-body">{toast.body}</div>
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

  .drag-ghost {
    position: fixed;
    left: 290px;
    z-index: 90;
    pointer-events: none;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 7px 14px;
    border-radius: 99px;
    background: var(--accent);
    color: #ffffff;
    font-size: 12.5px;
    font-weight: 600;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.28);
  }

  .toast-container {
    position: fixed;
    right: 20px;
    bottom: 20px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    z-index: 100;
    max-width: 460px;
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
