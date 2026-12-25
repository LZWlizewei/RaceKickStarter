use crate::config::{LaunchProfile, LaunchStep};
use crate::icon;
use serde::Serialize;
use std::path::{Path, PathBuf};

const RUNNER_EXE_NAME: &str = "race-kickstarter-runner.exe";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedShortcut {
    pub shortcut_path: String,
    pub runner_command: String,
    pub icon_path: Option<String>,
}

/// Sanitises a profile name into a safe Windows filename stem.
pub fn sanitise_filename(name: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim_matches(|c| c == '.' || c == ' ');
    if trimmed.is_empty() {
        "RaceKickStarter_Profile".into()
    } else {
        trimmed.into()
    }
}

/// Resolves the effective working directory for a launch step.
pub fn resolve_working_dir(step: &LaunchStep) -> Option<String> {
    let explicit = step.working_dir.trim();
    if !explicit.is_empty() {
        return Some(explicit.to_owned());
    }
    let exe = step.executable.trim();
    // Leave URI schemes (such as steam://rungameid/...) without a working directory.
    if exe.contains("://") {
        return None;
    }
    Path::new(exe)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.to_string_lossy().into_owned())
}

/// Locates the sibling `race-kickstarter-runner.exe` binary next to the GUI executable.
pub fn runner_exe_path() -> Result<PathBuf, String> {
    let current = std::env::current_exe()
        .map_err(|e| format!("Failed to locate current executable: {e}"))?;
    let dir = current
        .parent()
        .ok_or_else(|| "Current executable has no parent directory.".to_owned())?;
    Ok(dir.join(RUNNER_EXE_NAME))
}

/// Formats the exact CLI command line preview executed by the Desktop shortcut.
pub fn preview_runner_command(profile: &LaunchProfile) -> String {
    let runner = runner_exe_path()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| RUNNER_EXE_NAME.to_owned());
    format!(r#""{runner}" --profile "{}""#, profile.id)
}

/// Generates a Desktop `.lnk` shortcut pointing directly to the native `race-kickstarter-runner.exe`
/// CLI executable with the composited KICKSTARTER icon.
pub fn generate(profile: &LaunchProfile) -> Result<GeneratedShortcut, String> {
    let has_enabled = profile
        .steps
        .iter()
        .any(|s| s.enabled && !s.executable.trim().is_empty());
    if !has_enabled {
        return Err("Add at least one enabled application before generating a shortcut.".into());
    }

    let runner = runner_exe_path()?;
    if !runner.exists() {
        return Err(format!(
            "Runner binary not found at '{}'. Build the workspace to produce {RUNNER_EXE_NAME}.",
            runner.display()
        ));
    }

    let stem = sanitise_filename(&profile.name);
    let shortcut_path = desktop_dir()?.join(format!("{stem}.lnk"));
    let generated_icon = icon::generate_profile_ico(profile, &stem)?;
    let fallback_app_icon = std::env::current_exe()
        .ok()
        .map(|p| p.to_string_lossy().into_owned());
    let icon_str = generated_icon
        .as_ref()
        .map(|p| p.to_string_lossy().into_owned())
        .or_else(|| {
            let manual = profile.icon_path.trim();
            (!manual.is_empty()).then(|| manual.to_owned())
        })
        .or(fallback_app_icon);

    let runner_args = format!(r#"--profile "{}""#, profile.id);
    let working_dir = runner.parent().unwrap_or_else(|| Path::new("."));
    let description = format!("Launch {} via RaceKickStarter", profile.name.trim());

    create_windows_shortcut(
        &shortcut_path,
        &runner,
        &runner_args,
        working_dir,
        icon_str.as_deref(),
        &description,
    )?;

    Ok(GeneratedShortcut {
        shortcut_path: shortcut_path.to_string_lossy().into_owned(),
        runner_command: format!(r#""{}" {runner_args}"#, runner.display()),
        icon_path: icon_str,
    })
}

#[cfg(windows)]
fn desktop_dir() -> Result<PathBuf, String> {
    use std::ffi::c_void;
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_Desktop, SHGetKnownFolderPath, KF_FLAG_DEFAULT};

    unsafe {
        let raw = SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None)
            .map_err(|e| format!("Failed to locate Desktop folder: {e}"))?;
        let path_str = raw
            .to_string()
            .map_err(|e| format!("Invalid Desktop path: {e}"))?;
        CoTaskMemFree(Some(raw.0 as *const c_void));
        Ok(PathBuf::from(path_str))
    }
}

#[cfg(windows)]
fn create_windows_shortcut(
    lnk_path: &Path,
    target_exe: &Path,
    arguments: &str,
    working_dir: &Path,
    icon_path: Option<&str>,
    description: &str,
) -> Result<(), String> {
    use std::ffi::c_void;
    use windows::core::{Interface, HSTRING};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{
        IShellLinkW, SHChangeNotify, ShellLink, SHCNE_ASSOCCHANGED, SHCNE_UPDATEITEM, SHCNF_IDLIST,
        SHCNF_PATHW,
    };
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    unsafe {
        let com_hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let needs_uninit = com_hr.is_ok();

        let result = (|| -> Result<(), String> {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
                .map_err(|e| format!("Failed to create IShellLinkW: {e}"))?;

            link.SetPath(&HSTRING::from(target_exe.as_os_str()))
                .map_err(|e| format!("Failed to set shortcut target: {e}"))?;
            link.SetArguments(&HSTRING::from(arguments))
                .map_err(|e| format!("Failed to set shortcut arguments: {e}"))?;
            link.SetWorkingDirectory(&HSTRING::from(working_dir.as_os_str()))
                .map_err(|e| format!("Failed to set working directory: {e}"))?;
            link.SetDescription(&HSTRING::from(description))
                .map_err(|e| format!("Failed to set shortcut description: {e}"))?;
            link.SetShowCmd(SW_SHOWNORMAL)
                .map_err(|e| format!("Failed to set shortcut window style: {e}"))?;

            if let Some(icon) = icon_path {
                link.SetIconLocation(&HSTRING::from(icon), 0)
                    .map_err(|e| format!("Failed to set shortcut icon: {e}"))?;
            }

            let persist: IPersistFile = link
                .cast()
                .map_err(|e| format!("Failed to query IPersistFile: {e}"))?;
            let lnk_hstr = HSTRING::from(lnk_path.as_os_str());
            persist
                .Save(&lnk_hstr, true)
                .map_err(|e| format!("Failed to save desktop shortcut: {e}"))?;

            // Notify Windows Explorer immediately so the Desktop shortcut reflects the new icon.
            SHChangeNotify(
                SHCNE_UPDATEITEM,
                SHCNF_PATHW,
                Some(lnk_hstr.as_ptr() as *const c_void),
                None,
            );
            SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
            Ok(())
        })();

        if needs_uninit {
            CoUninitialize();
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn sanitises_reserved_windows_characters() {
        assert_eq!(sanitise_filename("iRacing: GT3 / Spa?"), "iRacing_ GT3 _ Spa_");
        assert_eq!(sanitise_filename("   ...  "), "RaceKickStarter_Profile");
    }

    #[cfg(windows)]
    #[test]
    fn creates_valid_windows_shortcut_pointing_to_native_runner() {
        let tmp = std::env::temp_dir().join("race_kickstarter_runner_lnk_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let fake_runner = tmp.join(RUNNER_EXE_NAME);
        fs::write(&fake_runner, b"stub").unwrap();
        let lnk = tmp.join("iRacing Rig.lnk");
        let icon = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("icons")
            .join("icon.ico");

        create_windows_shortcut(
            &lnk,
            &fake_runner,
            r#"--profile "iracing-rig""#,
            &tmp,
            Some(&icon.to_string_lossy()),
            "Launch iRacing Rig",
        )
        .unwrap();

        assert!(lnk.exists());

        use windows::core::{Interface, HSTRING};
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
            COINIT_APARTMENTTHREADED, STGM,
        };
        use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};

        unsafe {
            let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let link: IShellLinkW =
                CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            let persist: IPersistFile = link.cast().unwrap();
            persist
                .Load(&HSTRING::from(lnk.as_os_str()), STGM(0))
                .unwrap();

            let mut args_buf = [0u16; 1024];
            link.GetArguments(&mut args_buf).unwrap();
            let args = String::from_utf16_lossy(
                &args_buf[..args_buf.iter().position(|&c| c == 0).unwrap_or(0)],
            );
            assert_eq!(args, r#"--profile "iracing-rig""#);

            let mut icon_buf = [0u16; 512];
            let mut icon_idx = 0;
            link.GetIconLocation(&mut icon_buf, &mut icon_idx).unwrap();
            let saved_icon = String::from_utf16_lossy(
                &icon_buf[..icon_buf.iter().position(|&c| c == 0).unwrap_or(0)],
            );
            assert!(saved_icon.ends_with("icon.ico"));
            assert_eq!(icon_idx, 0);

            if hr.is_ok() {
                CoUninitialize();
            }
        }

        let _ = fs::remove_dir_all(&tmp);
    }
}
