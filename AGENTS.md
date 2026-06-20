# TrayTimer — AGENTS.md

## Quick start

```bash
npm install
npm run tauri dev     # starts Vite on :1420 + Tauri app
npm run tauri build   # production build (Windows .exe/.msi via NSIS/MSI)
```

- Vite root is `src/`, outDir is `../dist`.
- Dev server runs on **port 1420** (`strictPort: true`) — configured in `vite.config.js`.
- Window is hidden by default — click the tray icon to show it. For dev, toggle `visible: true` / `focusable: true` in `tauri.conf.json` `app.windows[0]`.
- No test, lint, typecheck, or formatter scripts. No CI.

## Architecture

| Directory | Purpose |
|-----------|---------|
| `src/` | Vanilla JS frontend: 1 HTML, 1 CSS, 1 JS (no framework) |
| `src-tauri/src/` | Rust backend — 5 modules |
| `src-tauri/capabilities/` | Tauri v2 capability permissions (`default.json`) |
| `src-tauri/assets/` | Bundled resources (`alarm.wav` + 4 PNG tray icon sources) |
| `src-tauri/icons/` | App + tray icons (`.ico` for tray; PNGs for installer) |

### Rust modules

| Module | Responsibility |
|--------|---------------|
| `main.rs` | App setup, window position restore, invoke handler registration, popup menu event routing |
| `tray.rs` | System tray icon + context menu, left-click → window toggle |
| `commands.rs` | 6 `#[tauri::command]` functions — `play_alarm`, `save_settings`, `load_settings`, `set_tray_icon`, `set_tray_tooltip`, `show_popup_menu` |
| `settings.rs` | Persist settings to `%APPDATA%/TrayTimer/settings.json` (Windows only) |
| `alarm.rs` | Background thread via `rodio`; plays `assets/alarm.wav` adjacent to exe (or `CARGO_MANIFEST_DIR/assets/alarm.wav` in debug builds), falls back to 880Hz sine wave with harmonics |

### JS ↔ Rust IPC

```js
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

invoke("command_name", args);
listen("tray-event", cb);  // payload: "start" | "pause" | "reset" | "set-time" | "quit"
```

## Window quirks

Configured in `tauri.conf.json` (label `"timer"`):

| Setting | Value | Effect |
|---------|-------|--------|
| `decorations` | `false` | No title bar, no borders |
| `transparent` | `true` | Body background must be `transparent` |
| `alwaysOnTop` | `true` | Always above other windows |
| `skipTaskbar` | `true` | No taskbar entry |
| `resizable` | `false` | Fixed 220×90 (temporarily resized to 500×200 for the `prompt()` dialog when setting time) |

- **Left drag** on the timer text (`mousedown` on `#timer`) calls `appWindow.startDragging()`.
- **Right-click** on the timer text calls `invoke("show_popup_menu")` — duplicates the tray context menu in-window.
- Window position is saved on every `Moved` event to settings.

## Capabilities

`src-tauri/capabilities/default.json` grants window+event permissions and explicit allow-lists for `allow-start-dragging`, `allow-set-size`, `allow-center`. If a new Rust command accesses window/event APIs, the capability must be updated.

## Settings

Stored in `%APPDATA%/TrayTimer/settings.json`. Fields:

```json
{ "last_time_seconds": 1500, "window_x": 100, "window_y": 100, "window_visible": true }
```

- On non-Windows, `dirs_next()` returns `.` so settings won't persist.
- `last_time_seconds` is restored on startup; updated when user sets a new time.

## Fonts

CSS declares two `@font-face` rules:

| Font face | File | Committed? |
|-----------|------|------------|
| `SPORERegular` | `SPORERegular-Regular.ttf` | ✅ Yes |
| `Digital-7` | `digital-7.ttf` | ❌ No — add it or the Digital-7 fallback won't render |

Font stack in `#timer`: `'SPORERegular', 'Digital-7', 'Courier New', monospace`.

## Tray icon

4 `.ico` files in `src-tauri/icons/` — `icon.ico` (idle), `icon_active.ico`, `icon_paused.ico`, `icon_done.ico`. Switched via `invoke("set_tray_icon", { state })`. Tooltip updated via `invoke("set_tray_tooltip", { text })`.

## Alarm audio

1. Debug builds: checks `CARGO_MANIFEST_DIR/assets/alarm.wav` first.
2. Production: looks for `assets/alarm.wav` next to the executable.
3. Fallback: 880Hz bell-like sine wave via `DingSource` (two harmonics + exponential decay, ~300ms).

## Clock mode

Two display modes, toggled via `change-mode` menu item (right-click popup or tray menu):

| Mode | Display | Menu text (popup) | CSS class |
|------|---------|-------------------|-----------|
| `TIMER` (default) | Countdown `MM:SS` or `HH:MM:SS` | `🕐 Clock mode` | _(none)_ |
| `CLOCK` | Local time `HH:MM:SS AM/PM` | `⏱ Timer mode` | `.clock` (blue-tinted, 42px) |

- Switching to clock pauses the timer if running; switching back does **not** auto-resume.
- Clock updates every 1s via a separate `setInterval` (`clockTimerId`).
- Tray tooltip shows clock time (`🕐 HH:MM:SS AM/PM`) when in clock mode.
- `show_popup_menu` Rust command accepts `current_mode: Option<String>` to render dynamic text.
- Tray menu shows a static "🕐 Clock mode" item (does not update — only the popup menu reflects the current mode).

## Bundle

`tauri.conf.json` `bundle.targets` is `["nsis", "msi"]` — Windows-only. No macOS/Linux bundle config.

## Skills

Loaded via `skills-lock.json` — use:

- `skill("tauri-v2")` — Tauri v2 IPC, capabilities, permissions
- `skill("vite")` — Vite 6 config and build quirks
- `skill("frontend-design")` — when styling or improving the UI
