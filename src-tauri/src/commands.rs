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
pub fn set_mode(app: AppHandle, mode: String) {
    crate::tray::set_current_mode(mode);
    let _ = crate::tray::update_toggle_menu(&app);
}

#[tauri::command]
pub fn set_color_mode(app: AppHandle, color: String) {
    crate::tray::set_current_color(color);
    let _ = crate::tray::update_toggle_menu(&app);
}

#[tauri::command]
pub fn show_popup_menu(
    app: AppHandle,
    current_mode: Option<String>,
    color_mode: Option<String>,
) -> Result<(), String> {
    use tauri::menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem};

    let mode_text = match current_mode.as_deref() {
        Some("CLOCK") => "Mode: Clock",
        Some("POMODORO") => "Mode: Pomodoro",
        _ => "Mode: Timer",
    };
    let mode_label = MenuItemBuilder::with_id("mode-label", mode_text)
        .build(&app)
        .map_err(|e| e.to_string())?;
    mode_label.set_enabled(false).map_err(|e| e.to_string())?;

    let switch_mode = MenuItemBuilder::with_id("switch-mode", "↻  Switch Mode")
        .build(&app)
        .map_err(|e| e.to_string())?;

    let color_text = match color_mode.as_deref() {
        Some("AUTO") => "🎨  Color: Auto",
        _ => "🎨  Color: State",
    };
    let toggle_color = MenuItemBuilder::with_id("toggle-color", color_text)
        .build(&app)
        .map_err(|e| e.to_string())?;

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

    let sep1 = PredefinedMenuItem::separator(&app).map_err(|e| e.to_string())?;
    let is_visible = app.get_webview_window("timer")
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false);
    let toggle_text = if is_visible { "👁  Hide window" } else { "👁  Show window" };
    let toggle = MenuItemBuilder::with_id("toggle", toggle_text)
        .build(&app)
        .map_err(|e| e.to_string())?;
    let sep2 = PredefinedMenuItem::separator(&app).map_err(|e| e.to_string())?;
    let quit = MenuItemBuilder::with_id("quit", "✕  Exit")
        .build(&app)
        .map_err(|e| e.to_string())?;

    let menu = MenuBuilder::new(&app)
        .item(&mode_label)
        .item(&switch_mode)
        .item(&toggle_color)
        .item(&set_time)
        .item(&start)
        .item(&pause)
        .item(&reset)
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
