import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { LogicalSize } from "@tauri-apps/api/dpi";

const appWindow = getCurrentWebviewWindow();

let secondsLeft = 1500;
let initialSeconds = 1500;
let timerId = null;
let state = "IDLE";
let mode = "TIMER"; // "TIMER" or "CLOCK"
let clockTimerId = null;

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
  let hours = now.getHours();
  const minutes = now.getMinutes();
  const seconds = now.getSeconds();
  hours = hours % 12;
  if (hours === 0) hours = 12;
  return `${pad(hours)}:${pad(minutes)}:${pad(seconds)}`;
}

function updateDisplay() {
  timerEl.textContent = mode === "CLOCK" ? formatClockTime() : formatTime(secondsLeft);
}

function toggleMode() {
  if (mode === "TIMER") {
    mode = "CLOCK";
    timerEl.classList.add("clock");
    if (state === "RUNNING") {
      pauseTimer();
    }
    clockTimerId = setInterval(updateDisplay, 1000);
  } else {
    mode = "TIMER";
    timerEl.classList.remove("clock");
    if (clockTimerId) {
      clearInterval(clockTimerId);
      clockTimerId = null;
    }
  }
  updateDisplay();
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
  } else if (state === "RUNNING") {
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
  secondsLeft = initialSeconds;
  updateDisplay();
  setState("IDLE");
  invoke("set_tray_tooltip", { text: "TrayTimer" });
}

async function setTime() {
  try {
    // Temporarily enlarge the window so the prompt dialog is fully visible
    await appWindow.setSize(new LogicalSize(500, 200));
    await appWindow.center();

    const result = window.prompt("Enter time (MM:SS or HH:MM:SS):", formatTime(initialSeconds));

    // Restore window size before processing (in case user cancels)
    await appWindow.setSize(new LogicalSize(220, 90));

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
    try { await appWindow.setSize(new LogicalSize(220, 90)); } catch (_) {}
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
    if (settings.last_time_seconds > 0) {
      initialSeconds = settings.last_time_seconds;
      secondsLeft = settings.last_time_seconds;
      updateDisplay();
    }
  } catch (e) {
    console.error("load settings error:", e);
  }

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
      case "change-mode":
        toggleMode();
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
    invoke("show_popup_menu", { currentMode: mode });
  });

}

init();
