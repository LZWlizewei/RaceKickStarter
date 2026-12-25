const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const state = {
  config: { scriptsDir: "", profiles: [] },
  activeProfileId: null,
  iconPreviews: new Map(),
  stepStatuses: new Map(),
  launchingProfileId: null,
  previewExpanded: false,
  saveTimer: null,
  draggedStepId: null,
};

const el = {
  profileList: document.getElementById("profile-list"),
  scriptsDirDisplay: document.getElementById("scripts-dir-display"),
  workspaceEmpty: document.getElementById("workspace-empty"),
  workspaceContent: document.getElementById("workspace-content"),
  profileIconImg: document.getElementById("profile-icon-img"),
  profileIconFallback: document.getElementById("profile-icon-fallback"),
  btnClearIcon: document.getElementById("btn-clear-icon"),
  profileIconLabel: document.getElementById("profile-icon-label"),
  inputProfileName: document.getElementById("input-profile-name"),
  profileSummary: document.getElementById("profile-summary"),
  saveIndicator: document.getElementById("save-indicator"),
  sequenceList: document.getElementById("sequence-list"),
  sequenceEmpty: document.getElementById("sequence-empty"),
  btnGenerateShortcut: document.getElementById("btn-generate-shortcut"),
  btnLaunchNow: document.getElementById("btn-launch-now"),
  btnTogglePreview: document.getElementById("btn-toggle-preview"),
  previewFilename: document.getElementById("preview-filename"),
  scriptPreviewCode: document.getElementById("script-preview-code"),
  toastContainer: document.getElementById("toast-container"),
};

function makeId(prefix) {
  return `${prefix}-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 6)}`;
}

function getActiveProfile() {
  return state.config.profiles.find((p) => p.id === state.activeProfileId) || null;
}

function monogram(name) {
  const words = (name || "RK").trim().split(/\s+/).filter(Boolean);
  if (words.length >= 2) return (words[0][0] + words[1][0]).toUpperCase();
  return (words[0] || "RK").slice(0, 2).toUpperCase();
}

function basename(path) {
  const clean = (path || "").trim();
  if (!clean) return "";
  const parts = clean.split(/[\\/]/);
  return parts[parts.length - 1] || clean;
}

function stemName(path) {
  return basename(path).replace(/\.[^.]+$/, "");
}

function profileStats(profile) {
  const active = profile.steps.filter((s) => s.enabled && s.executable.trim());
  const totalDelayMs = active
    .slice(0, -1)
    .reduce((sum, s) => sum + (Number(s.delayAfterMs) || 0), 0);
  const secs = (totalDelayMs / 1000).toFixed(1).replace(/\.0$/, "");
  const appLabel = active.length === 1 ? "1 active app" : `${active.length} active apps`;
  return totalDelayMs > 0 ? `${appLabel} · ${secs} s delay` : appLabel;
}

function sanitisePreviewFilename(name) {
  const cleaned = (name || "").trim().replace(/[<>:"/\\|?*]/g, "_").replace(/^[. ]+|[. ]+$/g, "");
  return `${cleaned || "RaceKickStarter_Profile"}.ps1`;
}

async function ensureIconPreview(iconPath) {
  const key = (iconPath || "").trim();
  if (!key || state.iconPreviews.has(key)) return;
  const dataUri = await invoke("read_icon_preview", { path: key });
  state.iconPreviews.set(key, dataUri || null);
}

function scheduleSave() {
  el.saveIndicator.textContent = "Saving…";
  el.saveIndicator.classList.add("saving");
  clearTimeout(state.saveTimer);
  state.saveTimer = setTimeout(async () => {
    try {
      await invoke("save_config", { config: state.config });
      el.saveIndicator.textContent = "Saved";
      el.saveIndicator.classList.remove("saving");
    } catch (err) {
      el.saveIndicator.textContent = "Save failed";
      showToast("Could not save configuration", String(err), { isError: true });
    }
  }, 260);
  refreshScriptPreview();
}

async function refreshScriptPreview() {
  const profile = getActiveProfile();
  if (!profile) return;
  el.previewFilename.textContent = sanitisePreviewFilename(profile.name);
  if (!state.previewExpanded) return;
  const script = await invoke("preview_script", { profile });
  el.scriptPreviewCode.textContent = script;
}

function showToast(title, body, { isError = false, actionLabel = null, onAction = null } = {}) {
  const toast = document.createElement("div");
  toast.className = `toast${isError ? " error" : ""}`;

  const titleEl = document.createElement("div");
  titleEl.className = "toast-title";
  titleEl.textContent = title;
  toast.appendChild(titleEl);

  if (body) {
    const bodyEl = document.createElement("div");
    bodyEl.className = "toast-body";
    bodyEl.textContent = body;
    toast.appendChild(bodyEl);
  }

  if (actionLabel && onAction) {
    const actions = document.createElement("div");
    actions.className = "toast-actions";
    const btn = document.createElement("button");
    btn.className = "link-btn";
    btn.textContent = actionLabel;
    btn.addEventListener("click", () => {
      onAction();
      toast.remove();
    });
    actions.appendChild(btn);
    toast.appendChild(actions);
  }

  el.toastContainer.appendChild(toast);
  setTimeout(() => toast.remove(), isError ? 6000 : 5000);
}

/* Rendering */
function renderSidebar() {
  el.scriptsDirDisplay.textContent = state.config.scriptsDir;
  el.scriptsDirDisplay.title = state.config.scriptsDir;

  el.profileList.innerHTML = "";
  for (const profile of state.config.profiles) {
    const item = document.createElement("button");
    item.className = `profile-item${profile.id === state.activeProfileId ? " active" : ""}`;
    item.type = "button";

    const thumb = document.createElement("div");
    thumb.className = "profile-thumb";
    const preview = state.iconPreviews.get((profile.iconPath || "").trim());
    if (preview) {
      const img = document.createElement("img");
      img.src = preview;
      img.alt = "";
      thumb.appendChild(img);
    } else {
      thumb.textContent = monogram(profile.name);
    }

    const info = document.createElement("div");
    info.className = "profile-item-info";
    const nameEl = document.createElement("div");
    nameEl.className = "profile-item-name";
    nameEl.textContent = profile.name.trim() || "Untitled Profile";
    const subEl = document.createElement("div");
    subEl.className = "profile-item-sub";
    subEl.textContent = profileStats(profile);

    info.append(nameEl, subEl);
    item.append(thumb, info);
    item.addEventListener("click", () => {
      state.activeProfileId = profile.id;
      renderAll();
    });
    el.profileList.appendChild(item);
  }
}

function renderProfileHeader(profile) {
  el.inputProfileName.value = profile.name;
  el.profileSummary.textContent = profileStats(profile);

  const iconPath = (profile.iconPath || "").trim();
  const preview = state.iconPreviews.get(iconPath);
  if (preview) {
    el.profileIconImg.src = preview;
    el.profileIconImg.classList.remove("hidden");
    el.profileIconFallback.classList.add("hidden");
  } else {
    el.profileIconImg.classList.add("hidden");
    el.profileIconFallback.classList.remove("hidden");
    el.profileIconFallback.textContent = monogram(profile.name);
  }

  el.btnClearIcon.classList.toggle("hidden", !iconPath);
  el.profileIconLabel.textContent = iconPath
    ? `Icon: ${basename(iconPath)}`
    : "No shortcut icon selected (.ico / .exe)";
  el.profileIconLabel.title = iconPath;

  const isLaunching = state.launchingProfileId === profile.id;
  el.btnLaunchNow.disabled = isLaunching;
  el.btnLaunchNow.innerHTML = isLaunching
    ? `<svg viewBox="0 0 16 16" fill="none"><circle cx="8" cy="8" r="5.5" stroke="currentColor" stroke-width="1.6" stroke-dasharray="22 12"/></svg> Launching…`
    : `<svg viewBox="0 0 16 16" fill="none"><path d="M4.5 3L13 8L4.5 13V3Z" fill="currentColor"/></svg> Launch Now`;
}

function renderSequence(profile) {
  el.sequenceList.innerHTML = "";
  const steps = profile.steps;
  el.sequenceEmpty.classList.toggle("hidden", steps.length > 0);

  steps.forEach((step, idx) => {
    const wrapper = document.createElement("div");
    wrapper.className = "step-wrapper";

    const card = document.createElement("div");
    const statusInfo = state.stepStatuses.get(step.id);
    const statusClass = statusInfo ? ` status-${statusInfo.status}` : "";
    card.className = `step-card${step.enabled ? "" : " is-disabled"}${statusClass}`;
    card.dataset.stepId = step.id;

    // Drag rail
    const rail = document.createElement("div");
    rail.className = "step-rail";

    const handle = document.createElement("div");
    handle.className = "drag-handle";
    handle.title = "Drag to reorder";
    handle.innerHTML = `<svg width="14" height="14" viewBox="0 0 16 16" fill="currentColor"><circle cx="5.5" cy="4" r="1.25"/><circle cx="10.5" cy="4" r="1.25"/><circle cx="5.5" cy="8" r="1.25"/><circle cx="10.5" cy="8" r="1.25"/><circle cx="5.5" cy="12" r="1.25"/><circle cx="10.5" cy="12" r="1.25"/></svg>`;

    // Enable draggable only while grabbing the grip handle so text inputs stay selectable.
    handle.addEventListener("pointerdown", () => {
      card.draggable = true;
    });
    handle.addEventListener("pointerup", () => {
      card.draggable = false;
    });

    const indexBadge = document.createElement("span");
    indexBadge.className = "step-index";
    indexBadge.textContent = String(idx + 1).padStart(2, "0");

    rail.append(handle, indexBadge);

    // Drag events
    card.addEventListener("dragstart", (e) => {
      state.draggedStepId = step.id;
      card.classList.add("is-dragging");
      e.dataTransfer.effectAllowed = "move";
      e.dataTransfer.setData("text/plain", step.id);
    });

    card.addEventListener("dragend", () => {
      card.draggable = false;
      card.classList.remove("is-dragging");
      state.draggedStepId = null;
      document.querySelectorAll(".step-card.drop-before, .step-card.drop-after").forEach((c) => {
        c.classList.remove("drop-before", "drop-after");
      });
    });

    card.addEventListener("dragover", (e) => {
      if (!state.draggedStepId || state.draggedStepId === step.id) return;
      e.preventDefault();
      e.dataTransfer.dropEffect = "move";
      const rect = card.getBoundingClientRect();
      const before = e.clientY < rect.top + rect.height / 2;
      card.classList.toggle("drop-before", before);
      card.classList.toggle("drop-after", !before);
    });

    card.addEventListener("dragleave", () => {
      card.classList.remove("drop-before", "drop-after");
    });

    card.addEventListener("drop", (e) => {
      e.preventDefault();
      const draggedId = state.draggedStepId;
      if (!draggedId || draggedId === step.id) return;
      const rect = card.getBoundingClientRect();
      const insertBefore = e.clientY < rect.top + rect.height / 2;
      reorderStep(profile, draggedId, step.id, insertBefore);
    });

    // Step body
    const body = document.createElement("div");
    body.className = "step-body";

    const topRow = document.createElement("div");
    topRow.className = "step-top-row";

    const nameInput = document.createElement("input");
    nameInput.className = "step-name-input";
    nameInput.type = "text";
    nameInput.value = step.name;
    nameInput.placeholder = "Application label (e.g. SimHub)";
    nameInput.spellcheck = false;
    nameInput.addEventListener("input", () => {
      step.name = nameInput.value;
      scheduleSave();
    });

    topRow.appendChild(nameInput);

    if (statusInfo) {
      const pill = document.createElement("span");
      pill.className = `step-status-pill ${statusInfo.status}`;
      pill.textContent = statusInfo.detail;
      topRow.appendChild(pill);
    }

    const toggleLabel = document.createElement("label");
    toggleLabel.className = "toggle";
    toggleLabel.title = step.enabled ? "Enabled in sequence" : "Skipped during launch";
    const toggleInput = document.createElement("input");
    toggleInput.type = "checkbox";
    toggleInput.checked = step.enabled;
    toggleInput.addEventListener("change", () => {
      step.enabled = toggleInput.checked;
      card.classList.toggle("is-disabled", !step.enabled);
      updateProfileSummary(profile);
      scheduleSave();
    });
    const toggleSlider = document.createElement("span");
    toggleSlider.className = "toggle-slider";
    toggleLabel.append(toggleInput, toggleSlider);

    const removeBtn = document.createElement("button");
    removeBtn.className = "step-remove-btn";
    removeBtn.type = "button";
    removeBtn.title = "Remove application";
    removeBtn.innerHTML = "&times;";
    removeBtn.addEventListener("click", () => {
      profile.steps = profile.steps.filter((s) => s.id !== step.id);
      scheduleSave();
      renderAll();
    });

    topRow.append(toggleLabel, removeBtn);

    // Executable row
    const exeGroup = document.createElement("div");
    exeGroup.className = "field-group";
    const exeLabel = document.createElement("label");
    exeLabel.textContent = "Executable / URI";
    const exeRow = document.createElement("div");
    exeRow.className = "input-with-btn";

    const exeInput = document.createElement("input");
    exeInput.className = "text-input";
    exeInput.type = "text";
    exeInput.value = step.executable;
    exeInput.placeholder = String.raw`C:\Path\To\App.exe or steam://rungameid/...`;
    exeInput.spellcheck = false;
    exeInput.addEventListener("input", () => {
      step.executable = exeInput.value;
      updateProfileSummary(profile);
      scheduleSave();
    });

    const exeBrowseBtn = document.createElement("button");
    exeBrowseBtn.className = "btn-mini";
    exeBrowseBtn.type = "button";
    exeBrowseBtn.textContent = "Browse…";
    exeBrowseBtn.addEventListener("click", async () => {
      const picked = await invoke("pick_executable");
      if (!picked) return;
      step.executable = picked;
      exeInput.value = picked;
      if (!step.name.trim() || step.name === "New Application") {
        step.name = stemName(picked);
        nameInput.value = step.name;
      }
      updateProfileSummary(profile);
      scheduleSave();
    });

    exeRow.append(exeInput, exeBrowseBtn);
    exeGroup.append(exeLabel, exeRow);

    // Arguments + Working directory row
    const detailGrid = document.createElement("div");
    detailGrid.className = "field-grid-2";

    const argsGroup = document.createElement("div");
    argsGroup.className = "field-group";
    const argsLabel = document.createElement("label");
    argsLabel.textContent = "Launch Arguments";
    const argsInput = document.createElement("input");
    argsInput.className = "text-input";
    argsInput.type = "text";
    argsInput.value = step.arguments;
    argsInput.placeholder = "Optional (e.g. --minimised -silent)";
    argsInput.spellcheck = false;
    argsInput.addEventListener("input", () => {
      step.arguments = argsInput.value;
      scheduleSave();
    });
    argsGroup.append(argsLabel, argsInput);

    const dirGroup = document.createElement("div");
    dirGroup.className = "field-group";
    const dirLabel = document.createElement("label");
    dirLabel.textContent = "Working Directory";
    const dirRow = document.createElement("div");
    dirRow.className = "input-with-btn";
    const dirInput = document.createElement("input");
    dirInput.className = "text-input";
    dirInput.type = "text";
    dirInput.value = step.workingDir;
    dirInput.placeholder = "Default: executable folder";
    dirInput.spellcheck = false;
    dirInput.addEventListener("input", () => {
      step.workingDir = dirInput.value;
      scheduleSave();
    });
    const dirBtn = document.createElement("button");
    dirBtn.className = "btn-mini";
    dirBtn.type = "button";
    dirBtn.textContent = "Folder";
    dirBtn.addEventListener("click", async () => {
      const picked = await invoke("pick_folder", { initialDir: step.workingDir || null });
      if (!picked) return;
      step.workingDir = picked;
      dirInput.value = picked;
      scheduleSave();
    });
    dirRow.append(dirInput, dirBtn);
    dirGroup.append(dirLabel, dirRow);

    detailGrid.append(argsGroup, dirGroup);
    body.append(topRow, exeGroup, detailGrid);
    card.append(rail, body);
    wrapper.appendChild(card);

    // Delay connector between consecutive steps
    if (idx < steps.length - 1) {
      wrapper.appendChild(renderDelayConnector(profile, step));
    }

    el.sequenceList.appendChild(wrapper);
  });
}

function renderDelayConnector(profile, step) {
  const connector = document.createElement("div");
  connector.className = "delay-connector";

  const pill = document.createElement("div");
  const updatePillState = () => {
    pill.classList.toggle("has-delay", (Number(step.delayAfterMs) || 0) > 0);
  };
  pill.className = "delay-pill";
  updatePillState();

  pill.innerHTML = `<svg viewBox="0 0 16 16" fill="none"><circle cx="8" cy="8.5" r="5.5" stroke="currentColor" stroke-width="1.35"/><path d="M8 5.5v3l2 1.2M6.2 1.8h3.6" stroke="currentColor" stroke-width="1.35" stroke-linecap="round"/></svg><span>Wait</span>`;

  const minusBtn = document.createElement("button");
  minusBtn.type = "button";
  minusBtn.className = "delay-nudge";
  minusBtn.textContent = "−";
  minusBtn.title = "Decrease delay by 0.5 s";

  const input = document.createElement("input");
  input.type = "number";
  input.className = "delay-input";
  input.min = "0";
  input.max = "300";
  input.step = "0.5";
  input.value = String(((Number(step.delayAfterMs) || 0) / 1000).toFixed(1).replace(/\.0$/, ""));

  const plusBtn = document.createElement("button");
  plusBtn.type = "button";
  plusBtn.className = "delay-nudge";
  plusBtn.textContent = "+";
  plusBtn.title = "Increase delay by 0.5 s";

  const unit = document.createElement("span");
  unit.textContent = "s";

  const applySeconds = (secs) => {
    const clamped = Math.max(0, Math.min(300, Math.round(secs * 10) / 10));
    step.delayAfterMs = Math.round(clamped * 1000);
    input.value = String(clamped.toFixed(1).replace(/\.0$/, ""));
    updatePillState();
    updateProfileSummary(profile);
    scheduleSave();
  };

  minusBtn.addEventListener("click", () => applySeconds((step.delayAfterMs || 0) / 1000 - 0.5));
  plusBtn.addEventListener("click", () => applySeconds((step.delayAfterMs || 0) / 1000 + 0.5));
  input.addEventListener("change", () => {
    const parsed = parseFloat(input.value);
    applySeconds(Number.isFinite(parsed) ? parsed : 0);
  });

  pill.append(minusBtn, input, plusBtn, unit);
  connector.appendChild(pill);
  return connector;
}

function updateProfileSummary(profile) {
  el.profileSummary.textContent = profileStats(profile);
  renderSidebar();
}

function reorderStep(profile, draggedId, targetId, insertBefore) {
  const fromIdx = profile.steps.findIndex((s) => s.id === draggedId);
  if (fromIdx === -1) return;
  const [moved] = profile.steps.splice(fromIdx, 1);
  let targetIdx = profile.steps.findIndex((s) => s.id === targetId);
  if (targetIdx === -1) return;
  if (!insertBefore) targetIdx += 1;
  profile.steps.splice(targetIdx, 0, moved);
  scheduleSave();
  renderAll();
}

function renderAll() {
  renderSidebar();
  const profile = getActiveProfile();
  const hasProfile = Boolean(profile);
  el.workspaceEmpty.classList.toggle("hidden", hasProfile);
  el.workspaceContent.classList.toggle("hidden", !hasProfile);
  if (!profile) return;
  renderProfileHeader(profile);
  renderSequence(profile);
  refreshScriptPreview();
}

/* Actions */
function createNewProfile() {
  const index = state.config.profiles.length + 1;
  const profile = {
    id: makeId("profile"),
    name: index === 1 ? "iRacing Rig" : `Launch Suite ${index}`,
    iconPath: "",
    steps: [],
  };
  state.config.profiles.push(profile);
  state.activeProfileId = profile.id;
  scheduleSave();
  renderAll();
  el.inputProfileName.focus();
  el.inputProfileName.select();
}

function addStep(executable = "") {
  const profile = getActiveProfile();
  if (!profile) return;
  profile.steps.push({
    id: makeId("step"),
    name: executable ? stemName(executable) : "New Application",
    executable,
    arguments: "",
    workingDir: "",
    delayAfterMs: 1000,
    enabled: true,
  });
  scheduleSave();
  renderAll();
}

function bindEvents() {
  document.getElementById("btn-new-profile").addEventListener("click", createNewProfile);
  document.getElementById("btn-empty-new-profile").addEventListener("click", createNewProfile);

  document.getElementById("btn-pick-scripts-dir").addEventListener("click", async () => {
    const picked = await invoke("pick_folder", { initialDir: state.config.scriptsDir || null });
    if (!picked) return;
    state.config.scriptsDir = picked;
    scheduleSave();
    renderSidebar();
  });

  document.getElementById("btn-open-scripts-dir").addEventListener("click", async () => {
    try {
      await invoke("open_folder", { path: state.config.scriptsDir });
    } catch (err) {
      showToast("Failed to open folder", String(err), { isError: true });
    }
  });

  document.getElementById("btn-pick-icon").addEventListener("click", async () => {
    const profile = getActiveProfile();
    if (!profile) return;
    const picked = await invoke("pick_icon");
    if (!picked) return;
    profile.iconPath = picked;
    await ensureIconPreview(picked);
    scheduleSave();
    renderAll();
  });

  el.btnClearIcon.addEventListener("click", () => {
    const profile = getActiveProfile();
    if (!profile) return;
    profile.iconPath = "";
    scheduleSave();
    renderAll();
  });

  el.inputProfileName.addEventListener("input", () => {
    const profile = getActiveProfile();
    if (!profile) return;
    profile.name = el.inputProfileName.value;
    renderSidebar();
    el.profileIconFallback.textContent = monogram(profile.name);
    scheduleSave();
  });

  document.getElementById("btn-delete-profile").addEventListener("click", () => {
    const profile = getActiveProfile();
    if (!profile) return;
    state.config.profiles = state.config.profiles.filter((p) => p.id !== profile.id);
    state.activeProfileId = state.config.profiles[0]?.id || null;
    scheduleSave();
    renderAll();
  });

  document.getElementById("btn-add-browse").addEventListener("click", async () => {
    const picked = await invoke("pick_executable");
    if (picked) addStep(picked);
  });

  document.getElementById("btn-empty-add-app").addEventListener("click", async () => {
    const picked = await invoke("pick_executable");
    if (picked) addStep(picked);
  });

  document.getElementById("btn-add-blank").addEventListener("click", () => addStep(""));

  el.btnGenerateShortcut.addEventListener("click", async () => {
    const profile = getActiveProfile();
    if (!profile) return;
    el.btnGenerateShortcut.disabled = true;
    try {
      await invoke("save_config", { config: state.config });
      const res = await invoke("generate_shortcut", {
        profile,
        scriptsDir: state.config.scriptsDir,
      });
      showToast(
        "Desktop shortcut created",
        `Shortcut: ${res.shortcutPath}\nScript: ${res.scriptPath}`,
        {
          actionLabel: "Open Scripts Folder",
          onAction: () => invoke("open_folder", { path: state.config.scriptsDir }),
        }
      );
    } catch (err) {
      showToast("Shortcut generation failed", String(err), { isError: true });
    } finally {
      el.btnGenerateShortcut.disabled = false;
    }
  });

  el.btnLaunchNow.addEventListener("click", async () => {
    const profile = getActiveProfile();
    if (!profile) return;
    state.stepStatuses.clear();
    state.launchingProfileId = profile.id;
    renderProfileHeader(profile);
    renderSequence(profile);
    try {
      await invoke("launch_profile", { profile });
    } catch (err) {
      state.launchingProfileId = null;
      renderProfileHeader(profile);
      showToast("Launch failed", String(err), { isError: true });
    }
  });

  el.btnTogglePreview.addEventListener("click", async () => {
    state.previewExpanded = !state.previewExpanded;
    el.btnTogglePreview.setAttribute("aria-expanded", String(state.previewExpanded));
    el.scriptPreviewCode.classList.toggle("hidden", !state.previewExpanded);
    if (state.previewExpanded) {
      await refreshScriptPreview();
    }
  });
}

async function initialise() {
  bindEvents();

  await listen("launch-progress", ({ payload }) => {
    if (payload.stepId) {
      state.stepStatuses.set(payload.stepId, {
        status: payload.status,
        detail: payload.detail,
      });
    }
    if (payload.status === "finished") {
      state.launchingProfileId = null;
      showToast("Launch sequence complete", "All enabled applications have been started.");
    } else if (payload.status === "failed") {
      showToast("Step failed to start", payload.detail, { isError: true });
    }
    const active = getActiveProfile();
    if (active && active.id === payload.profileId) {
      renderProfileHeader(active);
      renderSequence(active);
    }
  });

  try {
    state.config = await invoke("load_config");
    state.activeProfileId = state.config.profiles[0]?.id || null;
    await Promise.all(state.config.profiles.map((p) => ensureIconPreview(p.iconPath)));
    renderAll();
  } catch (err) {
    showToast("Failed to load configuration", String(err), { isError: true });
  }
}

initialise();
