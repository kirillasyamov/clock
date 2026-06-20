use crate::settings::{self, AppSettings};
use tauri::{AppHandle, Manager};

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

#[tauri::command]
pub fn show_popup_menu(app: AppHandle, current_mode: Option<String>) -> Result<(), String> {
    use tauri::menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem};

    let set_time = MenuItemBuilder::with_id("set-time", "⏱  Set time...")
        .build(&app)
        .map_err(|e| e.to_string())?;
    let start = MenuItemBuilder::with_id("start", "▶  Start")
        .build(&app)
        .map_err(|e| e.to_string())?;
    let pause = MenuItemBuilder::with_id("pause", "⏸  Pause")
        .build(&app)
        .map_err(|e| e.to_string())?;
    let reset = MenuItemBuilder::with_id("reset", "↺  Reset")
        .build(&app)
        .map_err(|e| e.to_string())?;

    let is_clock = current_mode.as_deref() == Some("CLOCK");
    let change_mode_text = if is_clock { "⏱  Timer mode" } else { "🕐  Clock mode" };
    let change_mode = MenuItemBuilder::with_id("change-mode", change_mode_text)
        .build(&app)
        .map_err(|e| e.to_string())?;

    let sep1 = PredefinedMenuItem::separator(&app).map_err(|e| e.to_string())?;
    let toggle = MenuItemBuilder::with_id("toggle", "👁  Show window")
        .build(&app)
        .map_err(|e| e.to_string())?;
    let sep2 = PredefinedMenuItem::separator(&app).map_err(|e| e.to_string())?;
    let quit = MenuItemBuilder::with_id("quit", "✕  Exit")
        .build(&app)
        .map_err(|e| e.to_string())?;

    let menu = MenuBuilder::new(&app)
        .item(&set_time)
        .item(&start)
        .item(&pause)
        .item(&reset)
        .item(&change_mode)
        .item(&sep1)
        .item(&toggle)
        .item(&sep2)
        .item(&quit)
        .build()
        .map_err(|e| e.to_string())?;

    if let Some(window) = app.get_webview_window("timer") {
        window.popup_menu(&menu).map_err(|e| e.to_string())?;
    }

    Ok(())
}
