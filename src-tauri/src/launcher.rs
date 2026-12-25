use crate::config::{LaunchProfile, LaunchStep};
use serde::Serialize;
use std::path::Path;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchProgressEvent {
    pub profile_id: String,
    pub step_id: Option<String>,
    /// One of: "launching", "waiting", "launched", "failed", "finished".
    pub status: String,
    pub delay_ms: Option<u32>,
    pub error: Option<String>,
}

fn emit_progress(
    app: &AppHandle,
    profile_id: &str,
    step_id: Option<&str>,
    status: &str,
    delay_ms: Option<u32>,
    error: Option<String>,
) {
    let _ = app.emit(
        "launch-progress",
        LaunchProgressEvent {
            profile_id: profile_id.to_owned(),
            step_id: step_id.map(str::to_owned),
            status: status.to_owned(),
            delay_ms,
            error,
        },
    );
}

/// Launches every enabled step in sequence directly from the GUI, emitting structured progress events.
pub fn launch_in_background(app: AppHandle, profile: LaunchProfile) -> Result<(), String> {
    let active_steps: Vec<LaunchStep> = profile
        .steps
        .into_iter()
        .filter(|s| s.enabled && !s.executable.trim().is_empty())
        .collect();

    if active_steps.is_empty() {
        return Err("Add at least one enabled application before launching.".into());
    }

    let profile_id = profile.id;
    tauri::async_runtime::spawn(async move {
        let total = active_steps.len();
        for (idx, step) in active_steps.into_iter().enumerate() {
            emit_progress(&app, &profile_id, Some(&step.id), "launching", None, None);

            match spawn_step(&step) {
                Ok(()) => {
                    emit_progress(&app, &profile_id, Some(&step.id), "launched", None, None);
                }
                Err(err) => {
                    emit_progress(
                        &app,
                        &profile_id,
                        Some(&step.id),
                        "failed",
                        None,
                        Some(err),
                    );
                }
            }

            let is_last = idx + 1 == total;
            if !is_last && step.delay_after_ms > 0 {
                emit_progress(
                    &app,
                    &profile_id,
                    Some(&step.id),
                    "waiting",
                    Some(step.delay_after_ms),
                    None,
                );
                tokio::time::sleep(Duration::from_millis(u64::from(step.delay_after_ms))).await;
            }
        }

        emit_progress(&app, &profile_id, None, "finished", None, None);
    });

    Ok(())
}

/// Resolves the working directory to match Windows Explorer launch behaviour:
/// explicit override first; `None` for shortcuts/URIs (preserving `.lnk` Start-In);
/// otherwise the executable's parent directory.
fn effective_working_dir(executable: &str, working_dir: &str) -> Option<String> {
    let explicit = working_dir.trim();
    if !explicit.is_empty() {
        return Some(explicit.to_owned());
    }
    let exe = executable.trim();
    if exe.contains("://") {
        return None;
    }
    let path = Path::new(exe);
    let is_shortcut = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("lnk") || e.eq_ignore_ascii_case("url"));
    if is_shortcut {
        return None;
    }
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.to_string_lossy().into_owned())
}

#[cfg(windows)]
fn spawn_step(step: &LaunchStep) -> Result<(), String> {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let file = HSTRING::from(step.executable.trim());
    let params = (!step.arguments.trim().is_empty()).then(|| HSTRING::from(step.arguments.trim()));
    let dir = effective_working_dir(&step.executable, &step.working_dir).map(HSTRING::from);

    let params_ptr = params.as_ref().map_or(PCWSTR::null(), |s| PCWSTR(s.as_ptr()));
    let dir_ptr = dir.as_ref().map_or(PCWSTR::null(), |s| PCWSTR(s.as_ptr()));

    let res = unsafe {
        ShellExecuteW(
            None,
            PCWSTR::null(),
            PCWSTR(file.as_ptr()),
            params_ptr,
            dir_ptr,
            SW_SHOWNORMAL,
        )
    };

    let code = res.0 as isize;
    if code <= 32 {
        return Err(format!(
            "Failed to start '{}' (ShellExecute error code {code})",
            step.executable.trim()
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::effective_working_dir;

    #[test]
    fn matches_windows_explorer_working_directory_rules() {
        assert_eq!(
            effective_working_dir(r"E:\Games\obs-studio\bin\64bit\obs64.exe", ""),
            Some(r"E:\Games\obs-studio\bin\64bit".into())
        );
        assert_eq!(
            effective_working_dir(r"E:\Games\obs-studio\bin\64bit\obs64.exe", r"D:\Custom"),
            Some(r"D:\Custom".into())
        );
        assert_eq!(
            effective_working_dir(r"C:\Users\Public\Desktop\OBS Studio.lnk", ""),
            None
        );
        assert_eq!(
            effective_working_dir(r"C:\Users\lizew\Desktop\Le Mans Ultimate.url", ""),
            None
        );
        assert_eq!(effective_working_dir("steam://rungameid/2399420", ""), None);
    }
}
