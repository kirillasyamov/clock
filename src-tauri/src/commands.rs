use crate::settings::{self, AppSettings};
use tauri::AppHandle;

#[tauri::command]
pub fn play_alarm() {
    crate::alarm::trigger();
}

#[tauri::command]
pub fn save_settings(settings: AppSettings) -> Result<(), String> {
    settings::save(&settings)
}

#[tauri::command]
pub fn load_settings() -> Result<AppSettings, String> {
    Ok(settings::load())
}

#[tauri::command]
pub fn set_tray_icon(app: AppHandle, state: String) {
    let icon = match state.as_str() {
        "active" => include_bytes!("../icons/icon_active.ico"),
        "paused" => include_bytes!("../icons/icon_paused.ico"),
        "done" => include_bytes!("../icons/icon_done.ico"),
        _ => include_bytes!("../icons/icon.ico"),
    };

    if let Some(tray) = app.tray_by_id("main") {
        let img = tauri::image::Image::from_bytes(icon).unwrap_or_else(|_| {
            tauri::image::Image::from_bytes(include_bytes!("../icons/icon.ico")).unwrap()
        });
        tray.set_icon(Some(img)).ok();
    }
}

#[tauri::command]
pub fn set_tray_tooltip(app: AppHandle, text: String) {
    if let Some(tray) = app.tray_by_id("main") {
        tray.set_tooltip(Some(&text)).ok();
    }
}
