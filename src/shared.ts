import { invoke } from "@tauri-apps/api/core";

export interface Config {
  padEnabled: boolean;
  trigger: string;
  holdDelayMs: number;
  notchEnabled: boolean;
}

export const DEFAULT_CONFIG: Config = {
  padEnabled: true,
  trigger: "rctrl",
  holdDelayMs: 120,
  notchEnabled: true,
};

export const TRIGGERS: { id: string; label: string }[] = [
  { id: "rctrl", label: "Right Ctrl" },
  { id: "ralt", label: "Right Alt" },
  { id: "lctrl", label: "Left Ctrl" },
  { id: "lalt", label: "Left Alt" },
];

export function triggerLabel(id: string): string {
  return TRIGGERS.find((t) => t.id === id)?.label ?? "Right Ctrl";
}

export interface ActionDef {
  id: string;
  label: string;
  action: string;
  icon: string;
}

export const QUICK_ACTIONS: ActionDef[] = [
  { id: "mute", label: "Mute", action: "mute", icon: "mute" },
  { id: "screenshot", label: "Screenshot", action: "screenshot", icon: "screenshot" },
  { id: "snip", label: "Snip", action: "snip", icon: "snip" },
  { id: "lock", label: "Lock PC", action: "lock", icon: "lock" },
  { id: "desktop", label: "Show desktop", action: "show-desktop", icon: "desktop" },
  { id: "tasks", label: "Task view", action: "task-view", icon: "tasks" },
  { id: "wifi", label: "Wi-Fi", action: "wifi", icon: "wifi" },
  { id: "bluetooth", label: "Bluetooth", action: "bluetooth", icon: "bluetooth" },
  { id: "downloads", label: "Downloads", action: "downloads", icon: "download" },
  { id: "terminal", label: "Terminal", action: "terminal", icon: "terminal" },
  { id: "display", label: "Display", action: "display", icon: "brightness" },
  { id: "settings", label: "Settings", action: "settings", icon: "settings" },
];

const ICONS: Record<string, string> = {
  prev: '<path d="M19 20 9 12l10-8v16Z"/><path d="M5 19V5"/>',
  next: '<path d="M5 4l10 8-10 8V4Z"/><path d="M19 5v14"/>',
  play: '<path d="M7 4l13 8-13 8V4Z" fill="currentColor" stroke="none"/>',
  pause:
    '<rect x="6" y="4" width="4" height="16" rx="1" fill="currentColor" stroke="none"/><rect x="14" y="4" width="4" height="16" rx="1" fill="currentColor" stroke="none"/>',
  volume:
    '<path d="M4 9v6h4l5 4V5L8 9H4Z"/><path d="M16.5 8.5a5 5 0 0 1 0 7"/><path d="M19 6a8 8 0 0 1 0 12"/>',
  mute: '<path d="M4 9v6h4l5 4V5L8 9H4Z"/><path d="m17 9 5 6m0-6-5 6"/>',
  brightness:
    '<circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M4.9 4.9l1.4 1.4m11.4 11.4 1.4 1.4M2 12h2m16 0h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>',
  screenshot:
    '<path d="M4 8V5a1 1 0 0 1 1-1h3m8 0h3a1 1 0 0 1 1 1v3m0 8v3a1 1 0 0 1-1 1h-3m-8 0H5a1 1 0 0 1-1-1v-3"/><rect x="8" y="8" width="8" height="8" rx="1.5"/>',
  snip: '<circle cx="6" cy="6" r="2.5"/><circle cx="6" cy="18" r="2.5"/><path d="M8 8l11 11M8 16 19 5"/>',
  lock: '<rect x="4" y="10" width="16" height="11" rx="2"/><path d="M8 10V7a4 4 0 0 1 8 0v3"/>',
  desktop: '<rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8m-4-4v4"/>',
  tasks:
    '<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M8 9h8M8 13h8M8 17h5"/>',
  settings:
    '<path d="M4 6h8m4 0h4M4 12h4m4 0h8M4 18h10m4 0h2"/><circle cx="14" cy="6" r="2"/><circle cx="10" cy="12" r="2"/><circle cx="16" cy="18" r="2"/>',
  wifi: '<path d="M2.5 9a15 15 0 0 1 19 0M5.5 12.5a10.5 10.5 0 0 1 13 0M8.5 16a6 6 0 0 1 7 0"/><circle cx="12" cy="19.5" r="1" fill="currentColor" stroke="none"/>',
  bluetooth: '<path d="m7 7 10 10-5 4V3l5 4L7 17"/>',
  download: '<path d="M12 3v12m-4-4 4 4 4-4M4 19h16"/>',
  terminal: '<path d="m5 7 5 5-5 5m8 0h6"/>',
  search: '<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>',
  timer: '<circle cx="12" cy="13" r="8"/><path d="M12 9v4l2.5 2.5M9 2h6M12 2v3"/>',
  minus: '<path d="M5 12h14"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  bolt: '<path d="M13 2 4 14h6l-1 8 9-12h-6l1-8Z"/>',
};

export function icon(name: string, size = 18): string {
  return `<svg viewBox="0 0 24 24" width="${size}" height="${size}" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${ICONS[name] ?? ""}</svg>`;
}

export async function loadConfig(): Promise<Config> {
  try {
    const cfg = await invoke<Config>("get_config");
    return { ...DEFAULT_CONFIG, ...cfg };
  } catch {
    return { ...DEFAULT_CONFIG };
  }
}

export async function runAction(action: string, value?: number): Promise<string> {
  return invoke<string>("perform_action", { action, value: value ?? null });
}

export interface Levels {
  volume: number;
  volumeSent: number;
  brightness: number;
  brightnessKnown: boolean;
}

const LEVEL_KEY = "winpad.levels";

export function loadLevels(): Levels {
  const fallback: Levels = {
    volume: 50,
    volumeSent: 50,
    brightness: 50,
    brightnessKnown: false,
  };
  try {
    const raw = localStorage.getItem(LEVEL_KEY);
    if (!raw) return fallback;
    return { ...fallback, ...(JSON.parse(raw) as Partial<Levels>) };
  } catch {
    return fallback;
  }
}

export function saveLevels(levels: Levels): void {
  try {
    localStorage.setItem(LEVEL_KEY, JSON.stringify(levels));
  } catch {
    /* storage is optional */
  }
}

const clamp = (n: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, n));

export async function setVolume(levels: Levels, target: number): Promise<void> {
  target = clamp(Math.round(target), 0, 100);
  if (target === levels.volume) {
    saveLevels(levels);
    return;
  }
  levels.volume = target;
  const steps = Math.round((target - levels.volumeSent) / 2);
  if (steps !== 0) {
    levels.volumeSent = clamp(levels.volumeSent + steps * 2, 0, 100);
    runAction(steps > 0 ? "volume-up" : "volume-down", Math.abs(steps)).catch(() => {});
  }
  saveLevels(levels);
}

let brightnessTimer: number | undefined;

export function setBrightness(levels: Levels, target: number): void {
  target = clamp(Math.round(target), 0, 100);
  levels.brightness = target;
  levels.brightnessKnown = true;
  saveLevels(levels);
  window.clearTimeout(brightnessTimer);
  brightnessTimer = window.setTimeout(() => {
    runAction("brightness-set", target).catch(() => {});
  }, 160);
}

export async function refreshBrightness(levels: Levels): Promise<boolean> {
  try {
    const value = await invoke<number | null>("get_brightness");
    if (typeof value === "number" && Number.isFinite(value)) {
      levels.brightness = clamp(Math.round(value), 0, 100);
      levels.brightnessKnown = true;
      saveLevels(levels);
      return true;
    }
  } catch {
    /* brightness is not available on this machine */
  }
  return false;
}

export function renderTiles(container: HTMLElement, actions: ActionDef[]): void {
  container.innerHTML = "";
  for (const a of actions) {
    const btn = document.createElement("button");
    btn.className = "tile";
    btn.type = "button";
    btn.title = a.label;
    btn.dataset.action = a.action;
    btn.innerHTML = `${icon(a.icon, 20)}<span>${a.label}</span>`;
    btn.addEventListener("click", () => {
      btn.classList.add("flash");
      window.setTimeout(() => btn.classList.remove("flash"), 220);
      runAction(a.action).catch(() => {});
    });
    container.appendChild(btn);
  }
}

export async function copyHint(btn: HTMLElement): Promise<void> {
  btn.classList.add("flash");
  window.setTimeout(() => btn.classList.remove("flash"), 220);
}

export function showToast(message: string): void {
  let toast = document.getElementById("toast");
  if (!toast) {
    toast = document.createElement("div");
    toast.id = "toast";
    toast.className = "toast";
    document.body.appendChild(toast);
  }
  toast.textContent = message;
  toast.classList.add("show");
  window.setTimeout(() => toast?.classList.remove("show"), 1400);
}
