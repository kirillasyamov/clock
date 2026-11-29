#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod alarm;
mod click_through;
mod commands;
mod contrast;
mod settings;
mod tray;

use tauri::{Emitter, Manager, WindowEvent};

fn main() {
    alarm::init();

    tauri::Builder::default()
        .setup(|app| {
            tray::build(app.handle())?;

            let settings = settings::load();
            let window = app.get_webview_window("timer").unwrap();
            let _ = window.set_shadow(false);
            click_through::spawn_click_through(window.clone());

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

            // Handle popup menu events (from clicking on the timer text)
            app.on_menu_event(|app, event| {
                match event.id().as_ref() {
                    "start" => {
                        let _ = app.emit("tray-event", "start");
                    }
                    "pause" => {
                        let _ = app.emit("tray-event", "pause");
                    }
                    "reset" => {
                        let _ = app.emit("tray-event", "reset");
                    }
                    "switch-mode" => {
                        let _ = app.emit("tray-event", "switch-mode");
                    }
                    "toggle-color" => {
                        let _ = app.emit("tray-event", "toggle-color");
                    }
                    "set-time" => {
                        let _ = app.emit("tray-event", "set-time");
                    }
                    "toggle" => {
                        if let Some(window) = app.get_webview_window("timer") {
                            let visible = window.is_visible().unwrap_or(false);
                            if visible {
                                let _ = window.hide();
                            } else {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                            let _ = crate::tray::update_toggle_menu(app);
                        }
                    }
                    "quit" => {
                        let _ = app.emit("tray-event", "quit");
                        std::process::exit(0);
                    }
                    _ => {}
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
            commands::set_mode,
            commands::set_color_mode,
            commands::show_popup_menu,
            click_through::set_click_area,
            contrast::sample_colors,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
