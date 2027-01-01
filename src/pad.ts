import "./pad.css";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  QUICK_ACTIONS,
  icon,
  loadConfig,
  loadLevels,
  refreshBrightness,
  renderTiles,
  runAction,
  setBrightness,
  setVolume,
  triggerLabel,
} from "./shared";

const $ = <T extends HTMLElement>(id: string): T => document.getElementById(id) as T;
const levels = loadLevels();

type SliderKind = "volume" | "brightness";

interface Slider {
  el: HTMLElement;
  track: HTMLElement;
  fill: HTMLElement;
  thumb: HTMLElement;
  value: HTMLElement;
  kind: SliderKind;
  get: () => number;
  set: (value: number) => void;
}

function renderSlider(s: Slider): void {
  const value = Math.max(0, Math.min(100, s.get()));
  s.fill.style.height = `${value}%`;
  s.thumb.style.bottom = `${value}%`;
  s.value.textContent =
    s.kind === "brightness" && !levels.brightnessKnown ? "--" : `${Math.round(value)}%`;
}

function applySlider(s: Slider, value: number): void {
  const v = Math.max(0, Math.min(100, Math.round(value)));
  if (s.kind === "volume") {
    setVolume(levels, v);
  } else {
    setBrightness(levels, v);
  }
  renderSlider(s);
}

function makeSlider(kind: SliderKind): Slider {
  const prefix = kind;
  const s: Slider = {
    el: $(`${prefix}-slider`),
    track: $(`${prefix}-track`),
    fill: $(`${prefix}-fill`),
    thumb: $(`${prefix}-thumb`),
    value: $(`${prefix}-value`),
    kind,
    get: () => (kind === "volume" ? levels.volume : levels.brightness),
    set: () => {},
  };

  const fromEvent = (clientY: number): number => {
    const rect = s.track.getBoundingClientRect();
    const ratio = 1 - (clientY - rect.top) / rect.height;
    return Math.max(0, Math.min(100, ratio * 100));
  };

  let dragging = false;
  const move = (event: PointerEvent) => {
    if (!dragging) return;
    applySlider(s, fromEvent(event.clientY));
  };

  s.track.addEventListener("pointerdown", (event) => {
    dragging = true;
    s.track.setPointerCapture(event.pointerId);
    applySlider(s, fromEvent(event.clientY));
    s.el.classList.add("active");
    event.preventDefault();
  });
  s.track.addEventListener("pointermove", move);
  const end = (event: PointerEvent) => {
    if (!dragging) return;
    dragging = false;
    try {
      s.track.releasePointerCapture(event.pointerId);
    } catch {
      /* already released */
    }
    s.el.classList.remove("active");
  };
  s.track.addEventListener("pointerup", end);
  s.track.addEventListener("pointercancel", end);

  s.track.addEventListener(
    "wheel",
    (event) => {
      event.preventDefault();
      const step = event.deltaY < 0 ? 2 : -2;
      applySlider(s, s.get() + step);
    },
    { passive: false },
  );

  return s;
}

const volumeSlider = makeSlider("volume");
const brightnessSlider = makeSlider("brightness");

function updateHint(trigger: string): void {
  $("pad-hint").innerHTML = `Release <kbd>${triggerLabel(trigger)}</kbd> to close`;
}

async function setOpen(open: boolean): Promise<void> {
  document.body.classList.toggle("open", open);
  if (!open) return;
  renderSlider(volumeSlider);
  renderSlider(brightnessSlider);
  try {
    const cfg = await loadConfig();
    updateHint(cfg.trigger);
  } catch {
    /* keep previous hint */
  }
  if (await refreshBrightness(levels)) renderSlider(brightnessSlider);
}

async function init(): Promise<void> {
  for (const [id, name] of Object.entries({
    "ic-volume": "volume",
    "ic-brightness": "brightness",
  })) {
    const el = document.getElementById(id);
    if (el) el.innerHTML = icon(name, 16);
  }

  const mediaIcons: Record<string, string> = {
    "media-prev": "prev",
    "media-play": "play",
    "media-next": "next",
  };
  document.querySelectorAll<HTMLElement>(".media-btn").forEach((btn) => {
    const action = btn.dataset.action ?? "";
    btn.innerHTML = icon(mediaIcons[action] ?? "play", 18);
    btn.addEventListener("click", () => {
      runAction(action).catch(() => {});
    });
  });

  renderTiles($("tiles"), QUICK_ACTIONS);
  renderSlider(volumeSlider);
  renderSlider(brightnessSlider);

  try {
    const cfg = await loadConfig();
    updateHint(cfg.trigger);
  } catch {
    /* ignore */
  }

  listen("pad-open", () => {
    void setOpen(true);
  }).catch(() => {});
  listen("pad-close", () => {
    void setOpen(false);
  }).catch(() => {});

  // If the Rust side opens the pad before the listener is ready, fetch the state once.
  invoke<boolean>("is_pad_open")
    .then((open) => {
      if (open) void setOpen(true);
    })
    .catch(() => {});
}

void init();
