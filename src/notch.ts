import "./notch.css";
import { invoke } from "@tauri-apps/api/core";
import {
  QUICK_ACTIONS,
  icon,
  loadLevels,
  refreshBrightness,
  renderTiles,
  runAction,
  setBrightness,
  setVolume,
  showToast,
} from "./shared";

interface SystemInfo {
  battery: number | null;
  charging: boolean;
  memory: number | null;
}

const $ = <T extends HTMLElement>(id: string): T => document.getElementById(id) as T;

const levels = loadLevels();
const notch = $("notch");
let expanded = false;
let collapseTimer: number | undefined;
let infoTimer: number | undefined;

function setText(id: string, text: string): void {
  const el = document.getElementById(id);
  if (el) el.textContent = text;
}

function updateClock(): void {
  const now = new Date();
  const time = now.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  setText("bar-time", time);
  setText("clock", time);
  setText("date", now.toLocaleDateString([], { weekday: "long", month: "long", day: "numeric" }));
}

function renderVolume(): void {
  const slider = $<HTMLInputElement>("volume");
  slider.value = String(levels.volume);
  setText("val-volume", `${levels.volume}%`);
}

function renderBrightness(): void {
  const slider = $<HTMLInputElement>("brightness");
  const label = levels.brightnessKnown ? `${levels.brightness}%` : "--";
  slider.value = String(levels.brightness);
  setText("val-brightness", label);
}

function renderInfo(info: SystemInfo): void {
  if (typeof info.battery === "number") {
    const charge = `${info.battery}%`;
    setText("bar-battery", info.charging ? `⚡ ${charge}` : charge);
    setText("chip-battery", `Battery ${charge}${info.charging ? " · charging" : ""}`);
  } else {
    setText("bar-battery", "");
    setText("chip-battery", "Battery · AC");
  }
  setText("chip-memory", typeof info.memory === "number" ? `RAM ${info.memory}%` : "RAM --");
}

async function pollInfo(): Promise<void> {
  try {
    renderInfo(await invoke<SystemInfo>("get_system_info"));
  } catch {
    renderInfo({ battery: null, charging: false, memory: null });
  }
}

async function expand(): Promise<void> {
  window.clearTimeout(collapseTimer);
  if (expanded) return;
  expanded = true;
  notch.classList.add("expanded");
  try {
    await invoke("notch_resize", { expanded: true, height: 500 });
  } catch {
    /* ignore */
  }
  if (await refreshBrightness(levels)) renderBrightness();
}

function collapse(): void {
  if (!expanded) return;
  expanded = false;
  notch.classList.remove("expanded");
  invoke("notch_resize", { expanded: false, height: 0 }).catch(() => {});
}

function setupTimer(): void {
  const total = 25 * 60;
  let left = total;
  let running = false;
  let handle: number | undefined;

  const display = $("timer-display");
  const toggle = $<HTMLButtonElement>("timer-toggle");

  const render = () => {
    const m = Math.floor(left / 60);
    const s = left % 60;
    display.textContent = `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  };
  const tick = () => {
    left -= 1;
    if (left <= 0) {
      left = 0;
      running = false;
      window.clearInterval(handle);
      toggle.textContent = "Start";
      display.textContent = "Done!";
      return;
    }
    render();
  };

  toggle.addEventListener("click", () => {
    if (running) {
      running = false;
      window.clearInterval(handle);
      toggle.textContent = "Start";
    } else {
      if (left === 0) left = total;
      running = true;
      toggle.textContent = "Pause";
      render();
      handle = window.setInterval(tick, 1000);
    }
  });

  $("timer-reset").addEventListener("click", () => {
    running = false;
    window.clearInterval(handle);
    left = total;
    toggle.textContent = "Start";
    render();
  });

  render();
}

function setupSearch(): void {
  const form = $<HTMLFormElement>("search-form");
  const input = $<HTMLInputElement>("search-input");
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const query = input.value.trim();
    if (!query) return;
    input.value = "";
    input.blur();
    invoke("launch_query", { query }).catch(() => {});
    showToast("Opening…");
  });
}

async function init(): Promise<void> {
  setText("ic-volume", "");
  for (const id of ["ic-volume", "ic-brightness", "ic-timer", "ic-search"]) {
    const el = document.getElementById(id);
    if (el) el.innerHTML = icon(id.replace("ic-", ""), 15);
  }
  const iconMap: Record<string, string> = {
    "vol-down": "minus",
    "vol-up": "plus",
    "br-down": "minus",
    "br-up": "plus",
  };
  for (const [id, name] of Object.entries(iconMap)) {
    const el = document.getElementById(id);
    if (el) el.innerHTML = icon(name, 15);
  }
  const mediaIcons: Record<string, string> = {
    "media-prev": "prev",
    "media-play": "play",
    "media-next": "next",
    mute: "mute",
  };
  document.querySelectorAll<HTMLElement>(".media-btn").forEach((btn) => {
    const action = btn.dataset.action ?? "";
    const key = action === "mute" ? "mute" : action;
    btn.innerHTML = icon(mediaIcons[key] ?? "play", 17);
    btn.addEventListener("click", () => {
      runAction(action).catch(() => {});
    });
  });

  renderTiles($("tiles"), QUICK_ACTIONS);
  updateClock();
  window.setInterval(updateClock, 1000);
  renderVolume();
  renderBrightness();
  refreshBrightness(levels).then((ok) => {
    if (ok) renderBrightness();
  });
  pollInfo();
  infoTimer = window.setInterval(pollInfo, 20000);
  setupTimer();
  setupSearch();

  $<HTMLInputElement>("volume").addEventListener("input", (e) => {
    setVolume(levels, Number((e.target as HTMLInputElement).value));
    renderVolume();
  });
  $<HTMLInputElement>("brightness").addEventListener("input", (e) => {
    setBrightness(levels, Number((e.target as HTMLInputElement).value));
    renderBrightness();
  });

  $("vol-down").addEventListener("click", () => {
    setVolume(levels, levels.volume - 2);
    renderVolume();
  });
  $("vol-up").addEventListener("click", () => {
    setVolume(levels, levels.volume + 2);
    renderVolume();
  });
  $("br-down").addEventListener("click", () => {
    setBrightness(levels, levels.brightness - 5);
    renderBrightness();
  });
  $("br-up").addEventListener("click", () => {
    setBrightness(levels, levels.brightness + 5);
    renderBrightness();
  });

  notch.addEventListener("mouseenter", () => {
    expand();
  });
  notch.addEventListener("mouseleave", () => {
    window.clearTimeout(collapseTimer);
    collapseTimer = window.setTimeout(collapse, 350);
  });
}

void init();

window.addEventListener("beforeunload", () => {
  window.clearInterval(infoTimer);
});
