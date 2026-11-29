use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub fn settings_path() -> PathBuf {
    let mut path = dirs_next().unwrap_or_else(|| PathBuf::from("."));
    path.push("TrayTimer");
    fs::create_dir_all(&path).ok();
    path.push("settings.json");
    path
}

fn dirs_next() -> Option<PathBuf> {
    std::env::var("APPDATA")
        .ok()
        .map(PathBuf::from)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub last_time_seconds: u32,
    pub window_x: i32,
    pub window_y: i32,
    pub window_visible: bool,
    #[serde(default)]
    pub color_mode: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        AppSettings {
            last_time_seconds: 25 * 60,
            window_x: 100,
            window_y: 100,
            window_visible: true,
            color_mode: "STATE".to_string(),
        }
    }
}

pub fn load() -> AppSettings {
    let path = settings_path();
    if path.exists() {
        fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    } else {
        AppSettings::default()
    }
}

pub fn save(settings: &AppSettings) -> Result<(), String> {
    let path = settings_path();
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())
}
