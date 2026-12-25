export function makeId(prefix) {
  return `${prefix}-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 6)}`;
}

export function monogram(name) {
  const words = (name || "RK").trim().split(/\s+/).filter(Boolean);
  if (words.length >= 2) return (words[0][0] + words[1][0]).toUpperCase();
  return (words[0] || "RK").slice(0, 2).toUpperCase();
}

export function basename(path) {
  const clean = (path || "").trim();
  if (!clean) return "";
  const parts = clean.split(/[\\/]/);
  return parts[parts.length - 1] || clean;
}

export function stemName(path) {
  return basename(path).replace(/\.[^.]+$/, "");
}

export function profileStats(profile, t) {
  const active = profile.steps.filter((s) => s.enabled && s.executable.trim());
  const totalDelayMs = active
    .slice(0, -1)
    .reduce((sum, s) => sum + (Number(s.delayAfterMs) || 0), 0);
  const secs = totalDelayMs > 0 ? (totalDelayMs / 1000).toFixed(1).replace(/\.0$/, "") : null;
  return t.statsSummary(active.length, secs);
}

/**
 * Resolves the effective icon source path for a profile:
 * primary application step first, otherwise any manually selected icon file.
 */
export function resolveIconSource(profile, t) {
  if (!profile) return { path: "", label: t.iconLabelNone, fromPrimary: false };
  if (profile.primaryStepId) {
    const primary = profile.steps.find((s) => s.id === profile.primaryStepId);
    if (primary && primary.executable.trim()) {
      const appName = primary.name.trim() || stemName(primary.executable);
      return {
        path: primary.executable.trim(),
        label: t.iconLabelPrimary(appName),
        fromPrimary: true,
      };
    }
  }
  const manual = (profile.iconPath || "").trim();
  if (manual) {
    return {
      path: manual,
      label: t.iconLabelCustom(basename(manual)),
      fromPrimary: false,
    };
  }
  return {
    path: "",
    label: t.iconLabelNone,
    fromPrimary: false,
  };
}
