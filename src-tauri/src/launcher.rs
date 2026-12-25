use crate::config::{LaunchProfile, LaunchStep};
use crate::shortcut::resolve_working_dir;
use serde::Serialize;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchProgressEvent {
    pub profile_id: String,
    pub step_id: Option<String>,
    /// One of: "launching", "waiting", "launched", "failed", "finished".
    pub status: String,
    pub detail: String,
}

fn emit_progress(
    app: &AppHandle,
    profile_id: &str,
    step_id: Option<&str>,
    status: &str,
    detail: impl Into<String>,
) {
    let _ = app.emit(
        "launch-progress",
        LaunchProgressEvent {
            profile_id: profile_id.to_owned(),
            step_id: step_id.map(str::to_owned),
            status: status.to_owned(),
            detail: detail.into(),
        },
    );
}

/// Launches every enabled step in sequence directly from the GUI, emitting live progress events.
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
            let label = if step.name.trim().is_empty() {
                step.executable.trim().to_owned()
            } else {
                step.name.trim().to_owned()
            };

            emit_progress(
                &app,
                &profile_id,
                Some(&step.id),
                "launching",
                format!("Starting {label}..."),
            );

            match spawn_step(&step) {
                Ok(()) => {
                    emit_progress(
                        &app,
                        &profile_id,
                        Some(&step.id),
                        "launched",
                        format!("Started {label}"),
                    );
                }
                Err(err) => {
                    emit_progress(&app, &profile_id, Some(&step.id), "failed", err);
                }
            }

            let is_last = idx + 1 == total;
            if !is_last && step.delay_after_ms > 0 {
                let secs = step.delay_after_ms as f64 / 1000.0;
                emit_progress(
                    &app,
                    &profile_id,
                    Some(&step.id),
                    "waiting",
                    format!("Waiting {secs:.1} s..."),
                );
                tokio::time::sleep(Duration::from_millis(u64::from(step.delay_after_ms))).await;
            }
        }

        emit_progress(&app, &profile_id, None, "finished", "Launch sequence complete");
    });

    Ok(())
}

#[cfg(windows)]
fn spawn_step(step: &LaunchStep) -> Result<(), String> {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let file = HSTRING::from(step.executable.trim());
    let params = (!step.arguments.trim().is_empty()).then(|| HSTRING::from(step.arguments.trim()));
    let dir = resolve_working_dir(step).map(HSTRING::from);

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
