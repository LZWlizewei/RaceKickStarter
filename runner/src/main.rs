#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AppConfig {
    profiles: Vec<LaunchProfile>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LaunchProfile {
    id: String,
    steps: Vec<LaunchStep>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LaunchStep {
    executable: String,
    #[serde(default)]
    arguments: String,
    #[serde(default)]
    working_dir: String,
    #[serde(default)]
    delay_after_ms: u32,
    #[serde(default = "default_enabled")]
    enabled: bool,
}

fn default_enabled() -> bool {
    true
}

fn default_config_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("data")
        .join("config.json")
}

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
fn spawn_step(step: &LaunchStep) {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let file = HSTRING::from(step.executable.trim());
    let params = (!step.arguments.trim().is_empty()).then(|| HSTRING::from(step.arguments.trim()));
    let dir = effective_working_dir(&step.executable, &step.working_dir).map(HSTRING::from);

    let params_ptr = params.as_ref().map_or(PCWSTR::null(), |s| PCWSTR(s.as_ptr()));
    let dir_ptr = dir.as_ref().map_or(PCWSTR::null(), |s| PCWSTR(s.as_ptr()));

    unsafe {
        let _ = ShellExecuteW(
            None,
            PCWSTR::null(),
            PCWSTR(file.as_ptr()),
            params_ptr,
            dir_ptr,
            SW_SHOWNORMAL,
        );
    }
}

#[cfg(not(windows))]
fn spawn_step(_step: &LaunchStep) {}

fn parse_args() -> (Option<String>, PathBuf) {
    let mut profile_id = None;
    let mut config_path = default_config_path();
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--profile" | "-p" => profile_id = args.next(),
            "--config" | "-c" => {
                if let Some(path) = args.next() {
                    config_path = PathBuf::from(path);
                }
            }
            _ => {}
        }
    }

    (profile_id, config_path)
}

fn run_profile(profile_id: &str, config_path: &Path) -> Result<(), String> {
    let raw = fs::read_to_string(config_path)
        .map_err(|e| format!("Failed to read '{}': {e}", config_path.display()))?;
    let cfg: AppConfig =
        serde_json::from_str(&raw).map_err(|e| format!("Failed to parse config: {e}"))?;

    let profile = cfg
        .profiles
        .into_iter()
        .find(|p| p.id == profile_id)
        .ok_or_else(|| format!("Profile '{profile_id}' not found."))?;

    let active_steps: Vec<LaunchStep> = profile
        .steps
        .into_iter()
        .filter(|s| s.enabled && !s.executable.trim().is_empty())
        .collect();

    let total = active_steps.len();
    for (idx, step) in active_steps.into_iter().enumerate() {
        spawn_step(&step);
        let is_last = idx + 1 == total;
        if !is_last && step.delay_after_ms > 0 {
            thread::sleep(Duration::from_millis(u64::from(step.delay_after_ms)));
        }
    }

    Ok(())
}

fn main() {
    let (Some(profile_id), config_path) = parse_args() else {
        std::process::exit(2);
    };

    if run_profile(&profile_id, &config_path).is_err() {
        std::process::exit(1);
    }
}
