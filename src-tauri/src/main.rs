#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod alarm;
mod commands;
mod settings;
mod tray;

use tauri::{Manager, WindowEvent};

fn main() {
    alarm::init();

    tauri::Builder::default()
        .setup(|app| {
            tray::build(app.handle())?;

            let settings = settings::load();
            let window = app.get_webview_window("timer").unwrap();

            if settings.window_visible {
                let _ = window.set_position(tauri::PhysicalPosition::new(
                    settings.window_x,
                    settings.window_y,
                ));
                let _ = window.show();
                let _ = window.set_focus();
            }

            window.on_window_event(move |event| {
                if let WindowEvent::Moved(position) = event {
                    let mut s = settings::load();
                    s.window_x = position.x;
                    s.window_y = position.y;
                    settings::save(&s).ok();
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::play_alarm,
            commands::save_settings,
            commands::load_settings,
            commands::set_tray_icon,
            commands::set_tray_tooltip,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
