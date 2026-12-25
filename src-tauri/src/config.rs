use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Colour appearance preference persisted across sessions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

/// Root application configuration persisted in `%LOCALAPPDATA%\RaceKickStarter\config.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub scripts_dir: String,
    #[serde(default)]
    pub theme: ThemeMode,
    pub profiles: Vec<LaunchProfile>,
}

/// A named game or sim-racing launch suite.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchProfile {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub icon_path: String,
    /// Optional ID of the primary application step whose icon is used for the shortcut.
    #[serde(default)]
    pub primary_step_id: Option<String>,
    pub steps: Vec<LaunchStep>,
}

/// One application entry inside a launch sequence.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchStep {
    pub id: String,
    pub name: String,
    pub executable: String,
    pub arguments: String,
    pub working_dir: String,
    pub delay_after_ms: u32,
    pub enabled: bool,
}

fn app_data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("RaceKickStarter")
}

pub fn config_file_path() -> PathBuf {
    app_data_dir().join("config.json")
}

pub fn default_scripts_dir() -> String {
    app_data_dir()
        .join("scripts")
        .to_string_lossy()
        .into_owned()
}

pub fn generated_icons_dir() -> PathBuf {
    app_data_dir().join("icons")
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            scripts_dir: default_scripts_dir(),
            theme: ThemeMode::System,
            profiles: vec![LaunchProfile {
                id: "iracing-rig".into(),
                name: "iRacing Rig".into(),
                icon_path: String::new(),
                primary_step_id: Some("step-iracing".into()),
                steps: vec![
                    LaunchStep {
                        id: "step-driver".into(),
                        name: "Wheelbase Driver".into(),
                        executable: r"C:\Program Files\Simucube\True Drive\True Drive.exe".into(),
                        arguments: String::new(),
                        working_dir: String::new(),
                        delay_after_ms: 2000,
                        enabled: true,
                    },
                    LaunchStep {
                        id: "step-simhub".into(),
                        name: "SimHub".into(),
                        executable: r"C:\Program Files (x86)\SimHub\SimHubWPF.exe".into(),
                        arguments: String::new(),
                        working_dir: String::new(),
                        delay_after_ms: 1500,
                        enabled: true,
                    },
                    LaunchStep {
                        id: "step-iracing".into(),
                        name: "iRacing UI".into(),
                        executable: r"C:\Program Files (x86)\iRacing\ui\iRacingUI.exe".into(),
                        arguments: String::new(),
                        working_dir: String::new(),
                        delay_after_ms: 0,
                        enabled: true,
                    },
                ],
            }],
        }
    }
}

pub fn load() -> Result<AppConfig, String> {
    let path = config_file_path();
    if !path.exists() {
        return Ok(AppConfig::default());
    }
    let raw = fs::read_to_string(&path).map_err(|e| format!("Failed to read config: {e}"))?;
    let mut cfg: AppConfig =
        serde_json::from_str(&raw).map_err(|e| format!("Failed to parse config: {e}"))?;
    if cfg.scripts_dir.trim().is_empty() {
        cfg.scripts_dir = default_scripts_dir();
    }
    Ok(cfg)
}

pub fn save(config: &AppConfig) -> Result<(), String> {
    let path = config_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create config directory: {e}"))?;
    }
    let json = serde_json::to_string_pretty(config)
        .map_err(|e| format!("Failed to serialise config: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Failed to write config: {e}"))
}
