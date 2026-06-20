use tauri::{
    menu::{MenuBuilder, MenuItemBuilder},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, Runtime,
};

pub fn build<R: Runtime>(app: &AppHandle<R>) -> Result<(), tauri::Error> {
    let start = MenuItemBuilder::with_id("start", "▶  Start").build(app)?;
    let pause = MenuItemBuilder::with_id("pause", "⏸  Pause").build(app)?;
    let reset = MenuItemBuilder::with_id("reset", "↺  Reset").build(app)?;
    let set_time = MenuItemBuilder::with_id("set-time", "⏱  Set time...").build(app)?;
    let change_mode = MenuItemBuilder::with_id("change-mode", "🕐  Clock mode").build(app)?;
    let separator1 = tauri::menu::PredefinedMenuItem::separator(app)?;
    let toggle = MenuItemBuilder::with_id("toggle", "👁  Show window").build(app)?;
    let separator2 = tauri::menu::PredefinedMenuItem::separator(app)?;
    let quit = MenuItemBuilder::with_id("quit", "✕  Exit").build(app)?;

    let menu = MenuBuilder::new(app)
        .item(&set_time)
        .item(&start)
        .item(&pause)
        .item(&reset)
        .item(&change_mode)
        .item(&separator1)
        .item(&toggle)
        .item(&separator2)
        .item(&quit)
        .build()?;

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
                if let Some(window) = tray.app_handle().get_webview_window("timer") {
                    if window.is_visible().unwrap_or(false) {
                        let _ = window.hide();
                    } else {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
            }
        })
        .build(app)?;

    Ok(())
}
