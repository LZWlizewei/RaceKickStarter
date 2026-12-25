mod config;
mod icon;
mod launcher;
mod shortcut;

use config::{AppConfig, LaunchProfile, ThemeMode};
use shortcut::GeneratedShortcut;
use std::path::Path;
use tauri::{Theme, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

#[tauri::command]
fn load_config() -> Result<AppConfig, String> {
    config::load()
}

#[tauri::command]
fn save_config(config: AppConfig) -> Result<(), String> {
    config::save(&config)
}

#[tauri::command]
fn preview_runner_command(profile: LaunchProfile) -> String {
    shortcut::preview_runner_command(&profile)
}

#[tauri::command]
fn generate_shortcut(profile: LaunchProfile) -> Result<GeneratedShortcut, String> {
    shortcut::generate(&profile)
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
        .add_filter("Applications & Shortcuts", &["exe", "bat", "cmd", "lnk", "url"])
        .add_filter("All files", &["*"])
        .pick_file()
        .await
        .map(|h| h.path().to_string_lossy().into_owned())
}

#[tauri::command]
async fn pick_icon() -> Option<String> {
    rfd::AsyncFileDialog::new()
        .set_title("Select Custom Icon Source")
        .add_filter("Icons & Applications", &["ico", "png", "exe", "lnk", "url"])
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

/// Extracts an icon from the given `.exe`, `.lnk`, `.url`, `.ico`, or `.png` and returns a clean
/// PNG data URI for display next to the step name.
#[tauri::command]
fn preview_app_icon(path: String) -> Option<String> {
    icon::preview_app_icon_data_uri(&path).ok()
}

/// Extracts an icon from the given `.exe`, `.lnk`, `.url`, `.ico`, or `.png` and returns a PNG data URI
/// composited with the KICKSTARTER base badge underneath.
#[tauri::command]
fn preview_badged_icon(path: String) -> Option<String> {
    icon::preview_badged_data_uri(&path).ok()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let webview_dir = config::webview_data_dir();
            let _ = std::fs::create_dir_all(&webview_dir);

            let mut builder =
                WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                    .title("RaceKickStarter")
                    .inner_size(1100.0, 740.0)
                    .min_inner_size(860.0, 580.0)
                    .resizable(true)
                    .center()
                    .disable_drag_drop_handler()
                    .data_directory(webview_dir);

            if let Some(icon) = app.default_window_icon() {
                builder = builder.icon(icon.clone())?;
            }

            builder.build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load_config,
            save_config,
            preview_runner_command,
            generate_shortcut,
            launch_profile,
            set_window_theme,
            pick_executable,
            pick_icon,
            pick_folder,
            preview_app_icon,
            preview_badged_icon,
        ])
        .run(tauri::generate_context!())
        .expect("Failed to run RaceKickStarter");
}
