use tauri::WebviewWindow;

struct Capture {
    x0: f64,
    y0: f64,
    scale: f64,
    pw: i32,
    ph: i32,
    buf: Vec<u8>, // top-down 32bpp BGRA
}

/// Captures the screen region covering `points` (logical px relative to the
/// client top-left) plus `margin`, excluding our own window.
#[cfg(windows)]
fn capture_around(
    window: &WebviewWindow,
    points: &[(f64, f64)],
    margin: f64,
) -> Result<Capture, String> {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    let (mut x0, mut y0, mut x1, mut y1) =
        (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for &(x, y) in points {
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x);
        y1 = y1.max(y);
    }
    x0 -= margin;
    y0 -= margin;
    x1 += margin;
    y1 += margin;

    let pos = window.inner_position().map_err(|e| e.to_string())?;
    let scale = window.scale_factor().map_err(|e| e.to_string())?;
    let hwnd = window.hwnd().map_err(|e| e.to_string())?.0 as HWND;

    let sx = (pos.x as f64 + x0 * scale).round() as i32;
    let sy = (pos.y as f64 + y0 * scale).round() as i32;
    let pw = ((x1 - x0) * scale).round().max(1.0) as i32;
    let ph = ((y1 - y0) * scale).round().max(1.0) as i32;

    unsafe {
        SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);

        let hdc_screen = GetDC(core::ptr::null_mut());
        let hdc_mem = CreateCompatibleDC(hdc_screen);
        let bmp = CreateCompatibleBitmap(hdc_screen, pw, ph);
        let old_obj = SelectObject(hdc_mem, bmp as HGDIOBJ);
        BitBlt(hdc_mem, 0, 0, pw, ph, hdc_screen, sx, sy, SRCCOPY);

        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = pw;
        bmi.bmiHeader.biHeight = -ph; // top-down rows
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;

        let mut buf = vec![0u8; (pw * ph * 4) as usize];
        GetDIBits(
            hdc_mem,
            bmp,
            0,
            ph as u32,
            buf.as_mut_ptr() as *mut core::ffi::c_void,
            &mut bmi,
            DIB_RGB_COLORS,
        );

        SelectObject(hdc_mem, old_obj);
        DeleteObject(bmp as HGDIOBJ);
        DeleteDC(hdc_mem);
        ReleaseDC(core::ptr::null_mut(), hdc_screen);
        SetWindowDisplayAffinity(hwnd, WDA_NONE);

        Ok(Capture { x0, y0, scale, pw, ph, buf })
    }
}

impl Capture {
    /// Average RGB of a small patch around a logical point.
    fn rgb_at(&self, x: f64, y: f64) -> (u32, u32, u32) {
        let px = ((x - self.x0) * self.scale).round() as i32;
        let py = ((y - self.y0) * self.scale).round() as i32;
        let r = 2i32; // ~5x5 physical px patch
        let (mut rs, mut gs, mut bs, mut n) = (0u64, 0u64, 0u64, 0u64);
        for dy in -r..=r {
            for dx in -r..=r {
                let qx = px + dx;
                let qy = py + dy;
                if qx < 0 || qy < 0 || qx >= self.pw || qy >= self.ph {
                    continue;
                }
                let i = ((qy * self.pw + qx) * 4) as usize;
                bs += self.buf[i] as u64;
                gs += self.buf[i + 1] as u64;
                rs += self.buf[i + 2] as u64;
                n += 1;
            }
        }
        if n == 0 {
            return (128, 128, 128);
        }
        ((rs / n) as u32, (gs / n) as u32, (bs / n) as u32)
    }
}

/// For each point, returns the inverted RGB color of the screen behind it —
/// the true per-channel opposite of whatever is under the widget.
#[cfg(windows)]
#[tauri::command]
pub fn sample_colors(
    window: WebviewWindow,
    points: Vec<(f64, f64)>,
) -> Result<Vec<[u8; 3]>, String> {
    if points.is_empty() {
        return Ok(Vec::new());
    }
    let cap = capture_around(&window, &points, 4.0)?;
    Ok(points
        .iter()
        .map(|&(x, y)| {
            let (r, g, b) = cap.rgb_at(x, y);
            [
                (255 - r).min(255) as u8,
                (255 - g).min(255) as u8,
                (255 - b).min(255) as u8,
            ]
        })
        .collect())
}

#[cfg(not(windows))]
#[tauri::command]
pub fn sample_colors(
    _window: WebviewWindow,
    points: Vec<(f64, f64)>,
) -> Result<Vec<[u8; 3]>, String> {
    Ok(vec![[255, 255, 255]; points.len()])
}
