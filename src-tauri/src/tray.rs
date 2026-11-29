use std::sync::Mutex;
use tauri::{
    menu::{Menu, MenuBuilder, MenuItemBuilder},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, Runtime,
};

static CURRENT_MODE: Mutex<String> = Mutex::new(String::new());
static CURRENT_COLOR: Mutex<String> = Mutex::new(String::new());

pub fn set_current_mode(mode: String) {
    if let Ok(mut m) = CURRENT_MODE.lock() {
        *m = mode;
    }
}

pub fn set_current_color(color: String) {
    if let Ok(mut c) = CURRENT_COLOR.lock() {
        *c = color;
    }
}

fn build_menu<R: Runtime>(app: &AppHandle<R>, window_visible: bool) -> Result<Menu<R>, tauri::Error> {
    let toggle_text = if window_visible {
        "👁  Hide window"
    } else {
        "👁  Show window"
    };

    let mode_text = {
        let mode = CURRENT_MODE.lock().unwrap_or_else(|e| e.into_inner());
        match mode.as_str() {
            "CLOCK" => "Mode: Clock",
            "POMODORO" => "Mode: Pomodoro",
            _ => "Mode: Timer",
        }
    };
    let mode_label = MenuItemBuilder::with_id("mode-label", mode_text).build(app)?;
    mode_label.set_enabled(false)?;
    let switch_mode = MenuItemBuilder::with_id("switch-mode", "↻  Switch Mode").build(app)?;
    let start = MenuItemBuilder::with_id("start", "▶  Start").build(app)?;
    let pause = MenuItemBuilder::with_id("pause", "⏸  Pause").build(app)?;
    let reset = MenuItemBuilder::with_id("reset", "↺  Reset").build(app)?;
    let color_text = {
        let color = CURRENT_COLOR.lock().unwrap_or_else(|e| e.into_inner());
        match color.as_str() {
            "AUTO" => "🎨 Color: Auto",
            _ => "🎨 Color: State",
        }
    };
    let toggle_color = MenuItemBuilder::with_id("toggle-color", color_text).build(app)?;
    let set_time = MenuItemBuilder::with_id("set-time", "⏱  Set time...").build(app)?;
    let separator1 = tauri::menu::PredefinedMenuItem::separator(app)?;
    let toggle = MenuItemBuilder::with_id("toggle", toggle_text).build(app)?;
    let separator2 = tauri::menu::PredefinedMenuItem::separator(app)?;
    let quit = MenuItemBuilder::with_id("quit", "✕  Exit").build(app)?;

    MenuBuilder::new(app)
        .item(&mode_label)
        .item(&switch_mode)
        .item(&toggle_color)
        .item(&set_time)
        .item(&start)
        .item(&pause)
        .item(&reset)
        .item(&separator1)
        .item(&toggle)
        .item(&separator2)
        .item(&quit)
        .build()
}

pub fn build<R: Runtime>(app: &AppHandle<R>) -> Result<(), tauri::Error> {
    let menu = build_menu(app, false)?;

    let icon_bytes = include_bytes!("../icons/icon.ico");
    let icon = tauri::image::Image::from_bytes(icon_bytes)
        .expect("Failed to load tray icon");

    TrayIconBuilder::with_id("main")
        .icon(icon)
        .tooltip("TrayTimer")
        .menu(&menu)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(window) = app.get_webview_window("timer") {
                    let visible = window.is_visible().unwrap_or(false);
                    if visible {
                        let _ = window.hide();
                    } else {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                    let _ = update_toggle_menu(app);
                }
            }
        })
        .build(app)?;

    Ok(())
}

pub fn update_toggle_menu<R: Runtime>(app: &AppHandle<R>) -> Result<(), tauri::Error> {
    let is_visible = app
        .get_webview_window("timer")
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false);
    let new_menu = build_menu(app, is_visible)?;

    if let Some(tray) = app.tray_by_id("main") {
        tray.set_menu(Some(new_menu))?;
    }

    Ok(())
}
