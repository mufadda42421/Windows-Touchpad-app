import "./style.css";
import { invoke } from "@tauri-apps/api/core";
import {
  DEFAULT_CONFIG,
  QUICK_ACTIONS,
  TRIGGERS,
  copyHint,
  icon,
  loadConfig,
  type Config,
  triggerLabel,
} from "./shared";

const app = document.getElementById("app")!;
let config: Config = { ...DEFAULT_CONFIG };
let saveTimer: number | undefined;

function markup(): string {
  const triggerOptions = TRIGGERS.map(
    (t) => `<option value="${t.id}">${t.label}</option>`,
  ).join("");
  const actionList = QUICK_ACTIONS.map(
    (a) =>
      `<div class="action-ref"><span class="ref-icon">${icon(a.icon, 16)}</span><span>${a.label}</span></div>`,
  ).join("");

  return `
    <header class="top">
      <div class="brand">
        <div class="logo">${icon("bolt", 22)}</div>
        <div>
          <h1>WinPad</h1>
          <p>Mac-style control pad and notch for Windows</p>
        </div>
      </div>
      <span class="badge">Tauri · lightweight</span>
    </header>

    <section class="card">
      <div class="card-head">
        <div>
          <h2>Control Pad</h2>
          <p>Hold the trigger key and the pad appears on screen. Let go and it hides.</p>
        </div>
        <label class="switch" title="Enable the control pad">
          <input type="checkbox" id="pad-enabled" />
          <span></span>
        </label>
      </div>

      <div class="grid-2">
        <label class="field">
          <span>Trigger key</span>
          <select id="trigger">${triggerOptions}</select>
        </label>
        <label class="field">
          <span>Hold delay <em id="delay-value"></em></span>
          <input type="range" id="delay" min="0" max="600" step="20" class="range" />
        </label>
      </div>

      <div class="hint-box">
        <span class="kbd-row"><kbd id="hint-key">Right Ctrl</kbd> hold → pad opens</span>
        <span class="dot-sep">·</span>
        <span>Drag the side strips for brightness and volume</span>
        <span class="dot-sep">·</span>
        <span>Click a tile to run it</span>
      </div>

      <div class="card-actions">
        <button id="preview" class="btn primary">${icon("play", 15)} Preview pad</button>
        <button id="open-notch" class="btn ghost">${icon("desktop", 15)} Show notch</button>
      </div>
    </section>

    <section class="card">
      <div class="card-head">
        <div>
          <h2>Notch</h2>
          <p>Hover over the notch at the top of your screen to open it.</p>
        </div>
        <label class="switch" title="Show the notch">
          <input type="checkbox" id="notch-enabled" />
          <span></span>
        </label>
      </div>
      <div class="notch-features">
        <span class="feature">${icon("timer", 14)} Clock and date</span>
        <span class="feature">${icon("volume", 14)} Volume and brightness</span>
        <span class="feature">${icon("play", 14)} Media keys</span>
        <span class="feature">${icon("screenshot", 14)} Screenshot and snip</span>
        <span class="feature">${icon("lock", 14)} Lock and desktop</span>
        <span class="feature">${icon("wifi", 14)} Wi-Fi, Bluetooth, display</span>
        <span class="feature">${icon("timer", 14)} Focus timer</span>
        <span class="feature">${icon("search", 14)} Search or open a URL</span>
        <span class="feature">${icon("bolt", 14)} Battery and memory</span>
        <span class="feature">${icon("terminal", 14)} Terminal and Downloads</span>
      </div>
    </section>

    <section class="card">
      <div class="card-head">
        <div>
          <h2>Quick actions</h2>
          <p>Every tile is available in the pad and in the notch.</p>
        </div>
      </div>
      <div class="action-grid">${actionList}</div>

      <div class="card-head startup-row">
        <div>
          <h2>Start with Windows</h2>
          <p>Open WinPad in the tray when you sign in.</p>
        </div>
        <label class="switch" title="Start with Windows">
          <input type="checkbox" id="autostart" />
          <span></span>
        </label>
      </div>
    </section>

    <footer class="foot">
      <span>Right-click the tray icon for settings, notch toggle and quit.</span>
      <span class="foot-link" id="copy-hint">v1.0.0 · Tauri + Rust + WebView2</span>
    </footer>
  `;
}

async function persist(immediate = false): Promise<void> {
  window.clearTimeout(saveTimer);
  const save = async () => {
    await invoke("save_config", { config }).catch(() => {});
  };
  if (immediate) {
    await save();
  } else {
    saveTimer = window.setTimeout(save, 180);
  }
}

function syncInputs(): void {
  const padEnabled = document.getElementById("pad-enabled") as HTMLInputElement;
  const notchEnabled = document.getElementById("notch-enabled") as HTMLInputElement;
  const trigger = document.getElementById("trigger") as HTMLSelectElement;
  const delay = document.getElementById("delay") as HTMLInputElement;
  const delayValue = document.getElementById("delay-value")!;
  const hintKey = document.getElementById("hint-key")!;

  padEnabled.checked = config.padEnabled;
  notchEnabled.checked = config.notchEnabled;
  trigger.value = config.trigger;
  delay.value = String(config.holdDelayMs);
  delayValue.textContent = `${config.holdDelayMs} ms`;
  hintKey.textContent = triggerLabel(config.trigger);
}

async function init(): Promise<void> {
  app.innerHTML = markup();
  config = await loadConfig();
  syncInputs();

  const padEnabled = document.getElementById("pad-enabled") as HTMLInputElement;
  const notchEnabled = document.getElementById("notch-enabled") as HTMLInputElement;
  const trigger = document.getElementById("trigger") as HTMLSelectElement;
  const delay = document.getElementById("delay") as HTMLInputElement;
  const delayValue = document.getElementById("delay-value")!;
  const hintKey = document.getElementById("hint-key")!;
  const autostart = document.getElementById("autostart") as HTMLInputElement;

  padEnabled.addEventListener("change", () => {
    config.padEnabled = padEnabled.checked;
    persist();
  });

  notchEnabled.addEventListener("change", () => {
    config.notchEnabled = notchEnabled.checked;
    persist();
  });

  trigger.addEventListener("change", () => {
    config.trigger = trigger.value;
    hintKey.textContent = triggerLabel(config.trigger);
    persist();
  });

  delay.addEventListener("input", () => {
    config.holdDelayMs = Number(delay.value);
    delayValue.textContent = `${config.holdDelayMs} ms`;
    persist();
  });

  document.getElementById("preview")!.addEventListener("click", () => {
    invoke("preview_pad").catch(() => {});
  });

  document.getElementById("open-notch")!.addEventListener("click", async () => {
    if (!config.notchEnabled) {
      config.notchEnabled = true;
      notchEnabled.checked = true;
      await persist(true);
    }
    invoke("preview_notch").catch(() => {});
  });

  invoke<boolean>("get_autostart")
    .then((on) => {
      autostart.checked = on;
    })
    .catch(() => {});

  autostart.addEventListener("change", async () => {
    const on = autostart.checked;
    const result = await invoke<boolean>("set_autostart", { enabled: on }).catch(() => on);
    autostart.checked = result;
  });

  document.getElementById("copy-hint")!.addEventListener("click", (e) => {
    copyHint(e.currentTarget as HTMLElement);
  });
}

void init();
