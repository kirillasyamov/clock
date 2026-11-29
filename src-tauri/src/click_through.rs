use std::sync::Mutex;
use std::time::Duration;
use tauri::WebviewWindow;

// Bounding box of the visible widget content, in logical (CSS) pixels
// relative to the top-left corner of the window's client area.
static HOT_RECT: Mutex<Option<(f64, f64, f64, f64)>> = Mutex::new(None);

#[tauri::command]
pub fn set_click_area(x: f64, y: f64, width: f64, height: f64) {
    *HOT_RECT.lock().unwrap() = Some((x, y, width, height));
}

/// Makes the transparent parts of the window click-through: while the cursor
/// is inside the window but outside the visible content reported via
/// `set_click_area`, mouse events pass to whatever is underneath.
pub fn spawn_click_through(window: WebviewWindow) {
    std::thread::spawn(move || {
        let mut ignoring = false;
        loop {
            std::thread::sleep(Duration::from_millis(40));

            let (Ok(pos), Ok(size), Ok(scale), Ok(cursor)) = (
                window.inner_position(),
                window.inner_size(),
                window.scale_factor(),
                window.cursor_position(),
            ) else {
                continue;
            };

            let left = pos.x as f64;
            let top = pos.y as f64;
            let right = left + size.width as f64;
            let bottom = top + size.height as f64;

            let in_window =
                cursor.x >= left && cursor.x < right && cursor.y >= top && cursor.y < bottom;

            let mut want_ignore = false;
            if in_window {
                if let Some((hx, hy, hw, hh)) = *HOT_RECT.lock().unwrap() {
                    let hl = left + hx * scale;
                    let ht = top + hy * scale;
                    let hr = hl + hw * scale;
                    let hb = ht + hh * scale;
                    let in_hot =
                        cursor.x >= hl && cursor.x < hr && cursor.y >= ht && cursor.y < hb;
                    want_ignore = !in_hot;
                }
            }

            // Keep the window interactive while the left button is held so a
            // drag started on the widget isn't interrupted mid-gesture.
            #[cfg(windows)]
            unsafe {
                if windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0x01) < 0 {
                    want_ignore = false;
                }
            }

            if want_ignore != ignoring && window.set_ignore_cursor_events(want_ignore).is_ok() {
                ignoring = want_ignore;
            }
        }
    });
}
