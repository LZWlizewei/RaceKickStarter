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
async fn pick_executable(window: WebviewWindow) -> Option<String> {
    #[cfg(windows)]
    {
        let owner_hwnd = window.hwnd().ok().map(|h| h.0 as isize);
        tauri::async_runtime::spawn_blocking(move || {
            pick_file_on_virtual_desktop(
                owner_hwnd,
                "Select Application",
                &[
                    ("Applications & Shortcuts", "*.exe;*.bat;*.cmd;*.lnk;*.url"),
                    ("All files", "*.*"),
                ],
            )
        })
        .await
        .ok()
        .flatten()
    }

    #[cfg(not(windows))]
    {
        let _ = window;
        rfd::AsyncFileDialog::new()
            .set_title("Select Application")
            .add_filter("Applications & Shortcuts", &["exe", "bat", "cmd", "lnk", "url"])
            .add_filter("All files", &["*"])
            .pick_file()
            .await
            .map(|h| h.path().to_string_lossy().into_owned())
    }
}

#[tauri::command]
async fn pick_icon(window: WebviewWindow) -> Option<String> {
    #[cfg(windows)]
    {
        let owner_hwnd = window.hwnd().ok().map(|h| h.0 as isize);
        tauri::async_runtime::spawn_blocking(move || {
            pick_file_on_virtual_desktop(
                owner_hwnd,
                "Select Custom Icon Source",
                &[
                    ("Icons & Applications", "*.ico;*.png;*.exe;*.lnk;*.url"),
                    ("Icon files (*.ico)", "*.ico"),
                ],
            )
        })
        .await
        .ok()
        .flatten()
    }

    #[cfg(not(windows))]
    {
        let _ = window;
        rfd::AsyncFileDialog::new()
            .set_title("Select Custom Icon Source")
            .add_filter("Icons & Applications", &["ico", "png", "exe", "lnk", "url"])
            .add_filter("Icon files (*.ico)", &["ico"])
            .pick_file()
            .await
            .map(|h| h.path().to_string_lossy().into_owned())
    }
}

/// Opens a native Windows `IFileOpenDialog` rooted at the virtual Desktop namespace node
/// (`FOLDERID_Desktop`), which merges both the current user's Desktop and `C:\Users\Public\Desktop`.
#[cfg(windows)]
fn pick_file_on_virtual_desktop(
    owner_hwnd: Option<isize>,
    title: &str,
    filters: &[(&str, &str)],
) -> Option<String> {
    use std::ffi::c_void;
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{
        FileOpenDialog, IFileOpenDialog, IShellItem, SHCreateItemFromIDList,
        SHGetKnownFolderIDList, FOLDERID_Desktop, FOS_FILEMUSTEXIST, FOS_NODEREFERENCELINKS,
        KF_FLAG_DEFAULT, SIGDN_FILESYSPATH,
    };

    unsafe {
        let com_hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let needs_uninit = com_hr.is_ok();

        let selected = (|| -> Option<String> {
            let dialogue: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;

            let _ = dialogue.SetTitle(&HSTRING::from(title));

            if let Ok(mut opts) = dialogue.GetOptions() {
                opts |= FOS_FILEMUSTEXIST | FOS_NODEREFERENCELINKS;
                let _ = dialogue.SetOptions(opts);
            }

            let wide_filters: Vec<(HSTRING, HSTRING)> = filters
                .iter()
                .map(|(name, spec)| (HSTRING::from(*name), HSTRING::from(*spec)))
                .collect();
            let filter_specs: Vec<COMDLG_FILTERSPEC> = wide_filters
                .iter()
                .map(|(name, spec)| COMDLG_FILTERSPEC {
                    pszName: PCWSTR(name.as_ptr()),
                    pszSpec: PCWSTR(spec.as_ptr()),
                })
                .collect();
            let _ = dialogue.SetFileTypes(&filter_specs);

            // Use the virtual Desktop PIDL (not a physical filesystem path) so Public Desktop
            // shortcuts are merged alongside the current user's Desktop shortcuts.
            if let Ok(pidl) = SHGetKnownFolderIDList(&FOLDERID_Desktop, KF_FLAG_DEFAULT.0 as u32, None) {
                let desktop_item: Result<IShellItem, _> = SHCreateItemFromIDList(pidl);
                CoTaskMemFree(Some(pidl as *const c_void));
                if let Ok(item) = desktop_item {
                    let _ = dialogue.SetFolder(&item);
                }
            }

            let hwnd = owner_hwnd
                .filter(|&h| h != 0)
                .map(|h| HWND(h as *mut c_void));
            dialogue.Show(hwnd).ok()?;

            let item = dialogue.GetResult().ok()?;
            let raw_path = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
            let path = raw_path.to_string().ok();
            CoTaskMemFree(Some(raw_path.0 as *const c_void));
            path
        })();

        if needs_uninit {
            CoUninitialize();
        }
        selected
    }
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

#[cfg(all(test, windows))]
mod tests {
    use std::ffi::c_void;
    use windows::Win32::System::Com::{
        CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{
        BHID_EnumItems, IEnumShellItems, IShellItem, SHCreateItemFromIDList,
        SHGetKnownFolderIDList, FOLDERID_Desktop, KF_FLAG_DEFAULT, SIGDN_FILESYSPATH,
    };

    #[test]
    fn virtual_desktop_item_merges_public_and_user_desktop() {
        unsafe {
            let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let pidl =
                SHGetKnownFolderIDList(&FOLDERID_Desktop, KF_FLAG_DEFAULT.0 as u32, None).unwrap();
            let desktop: IShellItem = SHCreateItemFromIDList(pidl).unwrap();
            CoTaskMemFree(Some(pidl as *const c_void));

            let enumerator: IEnumShellItems = desktop.BindToHandler(None, &BHID_EnumItems).unwrap();
            let mut has_public = false;
            let mut has_user = false;
            let mut batch = [None; 1];
            let mut fetched = 0;

            while enumerator.Next(&mut batch, Some(&mut fetched)).is_ok() && fetched == 1 {
                if let Some(item) = batch[0].take() {
                    if let Ok(raw) = item.GetDisplayName(SIGDN_FILESYSPATH) {
                        if let Ok(path) = raw.to_string() {
                            let lower = path.to_ascii_lowercase();
                            if lower.contains(r"\public\desktop\") {
                                has_public = true;
                            } else if lower.contains(r"\desktop\") {
                                has_user = true;
                            }
                        }
                        CoTaskMemFree(Some(raw.0 as *const c_void));
                    }
                }
            }

            if hr.is_ok() {
                CoUninitialize();
            }

            // Assert merged visibility whenever the respective physical folder has visible files
            // (CI runners may start with an empty per-user Desktop).
            let has_real_files = |dir: &std::path::Path| {
                std::fs::read_dir(dir)
                    .ok()
                    .into_iter()
                    .flatten()
                    .flatten()
                    .any(|e| !e.file_name().eq_ignore_ascii_case("desktop.ini"))
            };
            if has_real_files(std::path::Path::new(r"C:\Users\Public\Desktop")) {
                assert!(has_public, "virtual Desktop item must include Public Desktop entries");
            }
            if let Some(profile) = std::env::var_os("USERPROFILE") {
                if has_real_files(&std::path::PathBuf::from(profile).join("Desktop")) {
                    assert!(has_user, "virtual Desktop item must include current user Desktop entries");
                }
            }
        }
    }
}
