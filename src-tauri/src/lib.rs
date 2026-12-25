mod config;
mod launcher;
mod shortcut;

use base64::Engine;
use config::{AppConfig, LaunchProfile};
use shortcut::GeneratedShortcut;
use std::path::Path;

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
        .set_title("Select Shortcut Icon")
        .add_filter("Windows Icons & Executables", &["ico", "exe"])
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

#[tauri::command]
fn read_icon_preview(path: String) -> Option<String> {
    let trimmed = path.trim();
    if !trimmed.to_ascii_lowercase().ends_with(".ico") {
        return None;
    }
    let bytes = std::fs::read(trimmed).ok()?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    Some(format!("data:image/x-icon;base64,{encoded}"))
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
            pick_executable,
            pick_icon,
            pick_folder,
            read_icon_preview,
            open_folder,
        ])
        .run(tauri::generate_context!())
        .expect("Failed to run RaceKickStarter");
}
