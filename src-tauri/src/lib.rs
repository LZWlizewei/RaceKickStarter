mod config;
mod icon;
mod launcher;
mod shortcut;

use config::{AppConfig, LaunchProfile, ThemeMode};
use shortcut::GeneratedShortcut;
use std::path::Path;
use tauri::{Theme, WebviewWindow};

#[tauri::command]
fn load_config() -> Result<AppConfig, String> {
    config::load()
}

#[tauri::command]
fn save_config(config: AppConfig) -> Result<(), String> {
    config::save(&config)
}

#[tauri::command]
fn preview_script(profile: LaunchProfile) -> String {
    shortcut::render_launch_script(&profile)
}

#[tauri::command]
fn generate_shortcut(
    profile: LaunchProfile,
    scripts_dir: String,
) -> Result<GeneratedShortcut, String> {
    shortcut::generate(&profile, &scripts_dir)
}

#[tauri::command]
fn launch_profile(app: tauri::AppHandle, profile: LaunchProfile) -> Result<(), String> {
    launcher::launch_in_background(app, profile)
}

#[tauri::command]
fn set_window_theme(window: WebviewWindow, theme: ThemeMode) -> Result<(), String> {
    let target = match theme {
        ThemeMode::System => None,
        ThemeMode::Light => Some(Theme::Light),
        ThemeMode::Dark => Some(Theme::Dark),
    };
    window
        .set_theme(target)
        .map_err(|e| format!("Failed to update window theme: {e}"))
}

#[tauri::command]
async fn pick_executable() -> Option<String> {
    rfd::AsyncFileDialog::new()
        .set_title("Select Application")
        .add_filter("Applications", &["exe", "bat", "cmd", "lnk"])
        .add_filter("All files", &["*"])
        .pick_file()
        .await
        .map(|h| h.path().to_string_lossy().into_owned())
}

#[tauri::command]
async fn pick_icon() -> Option<String> {
    rfd::AsyncFileDialog::new()
        .set_title("Select Custom Icon Source")
        .add_filter("Icons & Executables", &["ico", "png", "exe", "lnk"])
        .add_filter("Icon files (*.ico)", &["ico"])
        .pick_file()
        .await
        .map(|h| h.path().to_string_lossy().into_owned())
}

#[tauri::command]
async fn pick_folder(initial_dir: Option<String>) -> Option<String> {
    let mut dialogue = rfd::AsyncFileDialog::new().set_title("Select Directory");
    if let Some(dir) = initial_dir.filter(|d| !d.trim().is_empty()) {
        let p = Path::new(&dir);
        if p.exists() {
            dialogue = dialogue.set_directory(p);
        }
    }
    dialogue
        .pick_folder()
        .await
        .map(|h| h.path().to_string_lossy().into_owned())
}

/// Extracts an icon from the given `.exe`, `.lnk`, `.ico`, or `.png` and returns a PNG data URI
/// composited with the KICKSTARTER base badge underneath.
#[tauri::command]
fn preview_badged_icon(path: String) -> Option<String> {
    icon::preview_badged_data_uri(&path).ok()
}

#[tauri::command]
fn open_folder(path: String) -> Result<(), String> {
    let dir = Path::new(path.trim());
    std::fs::create_dir_all(dir).map_err(|e| format!("Failed to create directory: {e}"))?;
    std::process::Command::new("explorer.exe")
        .arg(dir)
        .spawn()
        .map_err(|e| format!("Failed to open Explorer: {e}"))?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            load_config,
            save_config,
            preview_script,
            generate_shortcut,
            launch_profile,
            set_window_theme,
            pick_executable,
            pick_icon,
            pick_folder,
            preview_badged_icon,
            open_folder,
        ])
        .run(tauri::generate_context!())
        .expect("Failed to run RaceKickStarter");
}
