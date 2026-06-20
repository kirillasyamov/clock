# TrayTimer — AGENTS.md

## Quick start

```bash
npm install
npm run tauri dev     # starts vite dev server + Tauri app (auto-runs `npm run dev`)
npm run tauri build   # production build
```

- Vite root is `src/`, outDir is `dist/`. All static paths (CSS, fonts, JS) are relative to `src/`.
- Window is hidden by default — click the tray icon to show it. For development, toggle `visible: true` in `tauri.conf.json` `app.windows[0]` if you need the window on startup.
- No test, lint, typecheck, or formatter scripts exist. There are no CI workflows.

## Architecture

| Directory | Purpose |
|-----------|---------|
| `src/` | Vanilla JS frontend (1 HTML, 1 CSS, 1 JS) |
| `src-tauri/src/` | Rust backend — 5 modules |
| `src-tauri/assets/` | Bundled resources (alarm.wav, tray icon PNGs) |
| `src-tauri/icons/` | App + tray icons (`.ico` for tray, PNGs for installer) |

Rust modules:

| Module | Responsibility |
|--------|---------------|
| `main.rs` | App setup, window position restore, invoke handler registration |
| `tray.rs` | System tray icon, context menu, tray click → window toggle |
| `commands.rs` | 5 `#[tauri::command]` functions callable from JS via `invoke()` |
| `settings.rs` | Persist settings to `%APPDATA%/TrayTimer/settings.json` (Windows only) |
| `alarm.rs` | Background thread via `rodio`; plays `assets/alarm.wav` or falls back to 880Hz sine wave |

JS ↔ Rust IPC: `invoke("command_name", args)` and `listen("tray-event", cb)`.

## Conventions & quirks

- **Vite config root is `src/`**, not project root. `vite.config.js` sets `root: "src"` and `outDir: "../dist"`.
- **Window starts invisible** (`visible: false`, `focusable: false`). App lives in the system tray.
- **Settings are Windows-only**: stored in `%APPDATA%/TrayTimer/settings.json`. On Linux/macOS, `dirs_next()` returns `.` so settings won't persist.
- **Missing font**: `src/digital-7.ttf` is referenced in CSS but not committed. Add it to `src/` or the timer text won't render in the Digital-7 font.
- **`package-lock.json` may diverge from `package.json`**: lockfile records `vite ^8.0.16` and `@tauri-apps/plugin-dialog` not listed in `package.json`. Reconcile with `npm install` if needed.
- **No CI, no pre-commit hooks, no linters, no tests.** Default `tauri_build::build()` for build.rs — no custom logic.
- **Alarm audio**: tries `assets/alarm.wav` next to the exe (or `CARGO_MANIFEST_DIR/assets/alarm.wav` in debug builds), falls back to 880Hz sine wave.
- **Tray icon states**: 4 `.ico` files in `src-tauri/icons/` — `icon.ico` (idle), `icon_active.ico`, `icon_paused.ico`, `icon_done.ico`.

## Skills available

Loaded via `skills-lock.json` — use `skill("tauri-v2")` or `skill("vite")` for domain-specific guidance on Tauri v2 or Vite.
