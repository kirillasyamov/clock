import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { LogicalSize } from "@tauri-apps/api/dpi";

const appWindow = getCurrentWebviewWindow();

let secondsLeft = 1500;
let initialSeconds = 1500;
let timerId = null;
let state = "IDLE";
let mode = "TIMER"; // "TIMER" or "CLOCK" or "POMODORO"
let colorMode = "STATE"; // "STATE" or "AUTO" (auto-contrast)
let clockTimerId = null;
let colorTimerId = null;
let colorSpans = [];

const POMODORO_BREAK_SECONDS = 300;
let pomodoroPhase = "work"; // "work" | "break"

const timerEl = document.getElementById("timer");

function pad(n) {
  return String(n).padStart(2, "0");
}

function formatTime(sec) {
  if (sec <= 0) return "00:00";
  const h = Math.floor(sec / 3600);
  const m = Math.floor((sec % 3600) / 60);
  const s = sec % 60;
  if (h > 0) {
    return `${pad(h)}:${pad(m)}:${pad(s)}`;
  }
  return `${pad(m)}:${pad(s)}`;
}

function formatClockTime() {
  const now = new Date();
  const hours = now.getHours();
  const minutes = now.getMinutes();
  const seconds = now.getSeconds();
  return `${pad(hours)}:${pad(minutes)}:${pad(seconds)}`;
}

const measureCtx = document.createElement("canvas").getContext("2d");
let lastClickArea = "";
let winHeight = 90;
const WIN_WIDTH = 220;
const WIN_PAD_Y = 22;

function inkHeight() {
  const cs = getComputedStyle(timerEl);
  measureCtx.font = `${cs.fontStyle} ${cs.fontWeight} ${cs.fontSize} ${cs.fontFamily}`;
  const m = measureCtx.measureText(timerEl.textContent || "0");
  const ink = m.actualBoundingBoxAscent + m.actualBoundingBoxDescent;
  return ink > 0 ? ink : parseFloat(cs.fontSize);
}

function updateClickArea() {
  const r = timerEl.getBoundingClientRect();
  const pad = 8;
  // The element's line box is much taller than the visible glyphs (large
  // font leading), so measure the real ink height and center it vertically.
  const hotH = inkHeight() + pad * 2;
  const hotY = r.top + r.height / 2 - hotH / 2;
  const key = `${r.left | 0},${hotY | 0},${r.width | 0},${hotH | 0}`;
  if (key === lastClickArea) return;
  lastClickArea = key;
  invoke("set_click_area", {
    x: r.left - pad,
    y: hotY,
    width: r.width + pad * 2,
    height: hotH,
  }).catch(() => {});
}

// Shrink the window height to fit the visible glyphs so the widget can sit
// flush against the top edge of the screen without a dead strip above it.
async function updateWindowSize() {
  const h = Math.ceil(inkHeight() + WIN_PAD_Y);
  if (h === winHeight) return;
  winHeight = h;
  try {
    await appWindow.setSize(new LogicalSize(WIN_WIDTH, h));
  } catch (_) {}
}

function currentText() {
  return mode === "CLOCK" ? formatClockTime() : formatTime(secondsLeft);
}

function renderText() {
  const text = currentText();
  if (colorMode !== "AUTO") {
    timerEl.textContent = text;
    colorSpans = [];
    return;
  }
  // One span per character so each glyph can get its own contrast color —
  // this also handles widgets sitting half on light / half on dark areas.
  const chars = [...text];
  if (colorSpans.length === chars.length) {
    chars.forEach((c, i) => (colorSpans[i].textContent = c));
    return;
  }
  timerEl.textContent = "";
  colorSpans = [];
  for (const ch of chars) {
    const s = document.createElement("span");
    s.textContent = ch;
    timerEl.appendChild(s);
    colorSpans.push(s);
  }
}

async function sampleColors() {
  if (!colorSpans.length || document.visibilityState === "hidden") return;
  const points = colorSpans.map((s) => {
    const r = s.getBoundingClientRect();
    return [r.left + r.width / 2, r.top + r.height / 2];
  });
  try {
    const colors = await invoke("sample_colors", { points });
    colorSpans.forEach((s, i) => {
      const c = colors[i];
      if (c) {
        // Blend the inverted color 50% toward white so it reads lighter,
        // then tint it ~30% toward a soft blue.
        let r = c[0] + (255 - c[0]) * 0.5;
        let g = c[1] + (255 - c[1]) * 0.5;
        let b = c[2] + (255 - c[2]) * 0.5;
        const tint = 0.3;
        const blue = [170, 210, 255];
        r += (blue[0] - r) * tint;
        g += (blue[1] - g) * tint;
        b += (blue[2] - b) * tint;
        // ~2x brighter: mix the result 50/50 with white.
        s.style.color = `color-mix(in srgb, rgb(${r | 0},${g | 0},${b | 0}) 50%, white)`;
      }
    });
  } catch (_) {}
}

function applyColorMode() {
  if (colorTimerId) {
    clearInterval(colorTimerId);
    colorTimerId = null;
  }
  colorSpans = [];
  renderText();
  updateClickArea();
  if (colorMode === "AUTO") {
    sampleColors();
    colorTimerId = setInterval(sampleColors, 700);
  }
}

async function toggleColorMode() {
  colorMode = colorMode === "AUTO" ? "STATE" : "AUTO";
  invoke("set_color_mode", { color: colorMode });
  applyColorMode();
  try {
    const settings = await invoke("load_settings");
    settings.color_mode = colorMode;
    await invoke("save_settings", { settings });
  } catch (_) {}
}

function updateDisplay() {
  renderText();
  updateClickArea();
}

function switchMode() {
  // Pause and reset on any mode change
  if (state === "RUNNING") pauseTimer();
  if (clockTimerId) { clearInterval(clockTimerId); clockTimerId = null; }

  if (mode === "TIMER") {
    mode = "CLOCK";
    timerEl.classList.remove("pomodoro-break");
    timerEl.classList.add("clock");
    secondsLeft = initialSeconds;
    clockTimerId = setInterval(updateDisplay, 1000);
  } else if (mode === "CLOCK") {
    mode = "POMODORO";
    timerEl.classList.remove("clock");
    pomodoroPhase = "break";
    timerEl.classList.add("pomodoro-break");
    secondsLeft = POMODORO_BREAK_SECONDS;
  } else { // POMODORO → TIMER
    mode = "TIMER";
    timerEl.classList.remove("clock", "pomodoro-break");
    pomodoroPhase = "work";
    secondsLeft = initialSeconds;
  }
  invoke("set_mode", { mode });
  updateDisplay();
  updateWindowSize();
  updateTooltip();
}

function setState(newState) {
  state = newState;
  timerEl.classList.remove("done", "paused", "done-blink");

  switch (state) {
    case "RUNNING":
      invoke("set_tray_icon", { state: "active" });
      break;
    case "PAUSED":
      timerEl.classList.add("paused");
      invoke("set_tray_icon", { state: "paused" });
      break;
    case "DONE":
      timerEl.classList.add("done", "done-blink");
      invoke("set_tray_icon", { state: "done" });
      invoke("play_alarm");
      setTimeout(() => {
        timerEl.classList.remove("done-blink");
      }, 1800);
      break;
    case "IDLE":
      invoke("set_tray_icon", { state: "idle" });
      break;
  }
}

function updateTooltip() {
  let text = "TrayTimer";

  if (mode === "CLOCK") {
    text += ` — 🕐 ${formatClockTime()}`;
    invoke("set_tray_tooltip", { text });
    return;
  }

  if (mode === "POMODORO") {
    const phaseEmoji = pomodoroPhase === "work" ? "🍅" : "☕";
    const pauseMark = state === "PAUSED" ? " ⏸" : "";
    text += ` — ${phaseEmoji} ${formatTime(secondsLeft)}${pauseMark}`;
    invoke("set_tray_tooltip", { text });
    return;
  }

  // Normal TIMER mode
  if (state === "RUNNING") {
    text += ` — ${formatTime(secondsLeft)}`;
  } else if (state === "PAUSED") {
    text += ` — ⏸ ${formatTime(secondsLeft)}`;
  } else if (state === "DONE") {
    text += " — Готово!";
  }
  invoke("set_tray_tooltip", { text });
}

function tick() {
  if (secondsLeft <= 0) {
    if (mode === "POMODORO") {
      if (pomodoroPhase === "work") {
        // Switch to break
        pomodoroPhase = "break";
        secondsLeft = POMODORO_BREAK_SECONDS;
        timerEl.classList.add("pomodoro-break");
        updateDisplay();
        updateTooltip();
        invoke("play_alarm");
      } else {
        // Switch to work
        pomodoroPhase = "work";
        secondsLeft = initialSeconds;
        timerEl.classList.remove("pomodoro-break");
        updateDisplay();
        updateTooltip();
        invoke("play_alarm");
      }
      return;
    }
    // Normal timer done
    clearInterval(timerId);
    timerId = null;
    setState("DONE");
    updateTooltip();
    return;
  }
  secondsLeft--;
  updateDisplay();
  updateTooltip();
}

function startTimer() {
  if (state === "DONE") {
    secondsLeft = initialSeconds;
  }
  if (secondsLeft <= 0) return;
  setState("RUNNING");
  timerId = setInterval(tick, 1000);
  updateTooltip();
}

function pauseTimer() {
  if (timerId) {
    clearInterval(timerId);
    timerId = null;
  }
  setState("PAUSED");
  updateTooltip();
}

function resetTimer() {
  if (timerId) {
    clearInterval(timerId);
    timerId = null;
  }
  if (mode === "POMODORO") {
    secondsLeft = POMODORO_BREAK_SECONDS;
    pomodoroPhase = "break";
    timerEl.classList.add("pomodoro-break");
  } else {
    secondsLeft = initialSeconds;
    pomodoroPhase = "work";
    timerEl.classList.remove("pomodoro-break");
  }
  updateDisplay();
  setState("IDLE");
  updateTooltip();
}

async function setTime() {
  try {
    // Temporarily enlarge the window so the prompt dialog is fully visible
    await appWindow.setSize(new LogicalSize(500, 200));
    await appWindow.center();

    const result = window.prompt("Enter time (MM:SS or HH:MM:SS):", formatTime(initialSeconds));

    // Restore window size before processing (in case user cancels)
    await appWindow.setSize(new LogicalSize(WIN_WIDTH, winHeight));

    if (result === null) return;

    let sec = parseTimeString(result);
    if (sec === null || sec > 359999) {
      return;
    }

    initialSeconds = sec;
    secondsLeft = sec;
    resetTimer();
    updateDisplay();

    const settings = await invoke("load_settings");
    settings.last_time_seconds = sec;
    await invoke("save_settings", { settings });
  } catch (e) {
    console.error("setTime error:", e);
    // Ensure window is restored even on error
    try { await appWindow.setSize(new LogicalSize(WIN_WIDTH, winHeight)); } catch (_) {}
  }
}

function parseTimeString(str) {
  const parts = str.trim().split(":");
  if (parts.length === 2) {
    const m = parseInt(parts[0], 10);
    const s = parseInt(parts[1], 10);
    if (isNaN(m) || isNaN(s) || s >= 60) return null;
    return m * 60 + s;
  } else if (parts.length === 3) {
    const h = parseInt(parts[0], 10);
    const m = parseInt(parts[1], 10);
    const s = parseInt(parts[2], 10);
    if (isNaN(h) || isNaN(m) || isNaN(s) || m >= 60 || s >= 60) return null;
    return h * 3600 + m * 60 + s;
  }
  return null;
}

async function init() {
  try {
    const settings = await invoke("load_settings");
    if (settings.color_mode === "AUTO") {
      colorMode = "AUTO";
      invoke("set_color_mode", { color: colorMode });
    }
    if (settings.last_time_seconds > 0) {
      initialSeconds = settings.last_time_seconds;
      secondsLeft = settings.last_time_seconds;
      updateDisplay();
    }
  } catch (e) {
    console.error("load settings error:", e);
  }
  invoke("set_mode", { mode });

  await listen("tray-event", (event) => {
    switch (event.payload) {
      case "start":
        invoke("play_alarm");
        startTimer();
        break;
      case "pause":
        pauseTimer();
        break;
      case "reset":
        resetTimer();
        break;
      case "set-time":
        setTime();
        break;
      case "switch-mode":
        switchMode();
        break;
      case "toggle-color":
        toggleColorMode();
        break;
    }
  });

  // Left mouse drag moves the window
  timerEl.addEventListener("mousedown", (e) => {
    if (e.button === 0) {
      appWindow.startDragging();
    }
  });

  // Right-click opens the same context menu as the tray icon
  timerEl.addEventListener("contextmenu", (e) => {
    e.preventDefault();
    invoke("show_popup_menu", { currentMode: mode, colorMode });
  });

  window.addEventListener("resize", updateClickArea);
  // Re-sample contrast right after the window moves so colors don't lag.
  appWindow.listen("tauri://move", () => {
    updateClickArea();
    sampleColors();
  });
  await updateWindowSize();
  applyColorMode();
  updateClickArea();

}

init();
