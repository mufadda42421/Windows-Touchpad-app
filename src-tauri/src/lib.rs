mod actions;
mod hook;

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Position, Size, State, WindowEvent,
};

const NOTCH_COLLAPSED_W: f64 = 260.0;
const NOTCH_COLLAPSED_H: f64 = 36.0;
const NOTCH_EXPANDED_W: f64 = 560.0;
const PAD_W: f64 = 720.0;
const PAD_H: f64 = 476.0;

static PAD_OPEN: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    pub pad_enabled: bool,
    pub trigger: String,
    pub hold_delay_ms: u32,
    pub notch_enabled: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            pad_enabled: true,
            trigger: "rctrl".into(),
            hold_delay_ms: 120,
            notch_enabled: true,
        }
    }
}

impl Config {
    fn sanitized(mut self) -> Self {
        self.hold_delay_ms = self.hold_delay_ms.min(2000);
        if trigger_vk(&self.trigger).is_none() {
            self.trigger = "rctrl".into();
        }
        self
    }
}

struct AppState {
    config: Mutex<Config>,
    path: PathBuf,
}

fn trigger_vk(trigger: &str) -> Option<u32> {
    match trigger {
        "rctrl" => Some(0xA3),
        "ralt" => Some(0xA5),
        "lctrl" => Some(0xA2),
        "lalt" => Some(0xA4),
        _ => None,
    }
}

fn read_config(path: &PathBuf) -> Config {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Config>(&text).ok())
        .unwrap_or_default()
        .sanitized()
}

fn write_config(path: &PathBuf, cfg: &Config) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(path, json);
    }
}

fn monitor_size(win: &tauri::WebviewWindow) -> (f64, f64) {
    match win.primary_monitor() {
        Ok(Some(monitor)) => {
            let scale = monitor.scale_factor();
            let size = monitor.size();
            (size.width as f64 / scale, size.height as f64 / scale)
        }
        _ => (1920.0, 1080.0),
    }
}

fn place_notch(app: &AppHandle, width: f64, height: f64) {
    if let Some(win) = app.get_webview_window("notch") {
        let (screen_w, _) = monitor_size(&win);
        let x = ((screen_w - width) / 2.0).max(0.0);
        let _ = win.set_size(Size::Logical(LogicalSize::new(width, height)));
        let _ = win.set_position(Position::Logical(LogicalPosition::new(x, 0.0)));
    }
}

fn place_pad(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("pad") {
        let (screen_w, screen_h) = monitor_size(&win);
        let x = ((screen_w - PAD_W) / 2.0).max(0.0);
        let y = ((screen_h - PAD_H) / 2.0 - 40.0).max(0.0);
        let _ = win.set_size(Size::Logical(LogicalSize::new(PAD_W, PAD_H)));
        let _ = win.set_position(Position::Logical(LogicalPosition::new(x, y)));
    }
}

fn apply_config(app: &AppHandle, cfg: &Config) {
    let vk = trigger_vk(&cfg.trigger).unwrap_or(0xA3);
    hook::configure(vk, cfg.hold_delay_ms, cfg.pad_enabled);

    if let Some(notch) = app.get_webview_window("notch") {
        if cfg.notch_enabled {
            place_notch(app, NOTCH_COLLAPSED_W, NOTCH_COLLAPSED_H);
            let _ = notch.show();
        } else {
            let _ = notch.hide();
        }
    }
    if !cfg.pad_enabled {
        close_pad(app);
    }
}

fn update_config(app: &AppHandle, change: impl FnOnce(&mut Config)) {
    let state = app.state::<AppState>();
    let cfg = {
        let mut guard = match state.config.lock() {
            Ok(guard) => guard,
            Err(_) => return,
        };
        change(&mut guard);
        *guard = (*guard).clone().sanitized();
        let cfg = (*guard).clone();
        write_config(&state.path, &cfg);
        cfg
    };
    apply_config(app, &cfg);
}

pub(crate) fn open_pad(app: &AppHandle) {
    let state = app.state::<AppState>();
    if !state.config.lock().map(|c| c.pad_enabled).unwrap_or(true) {
        return;
    }
    PAD_OPEN.store(true, Ordering::SeqCst);
    place_pad(app);
    if let Some(win) = app.get_webview_window("pad") {
        let _ = win.show();
        let _ = win.set_focus();
        let _ = win.emit("pad-open", ());
    }
}

pub(crate) fn close_pad(app: &AppHandle) {
    if !PAD_OPEN.swap(false, Ordering::SeqCst) {
        return;
    }
    if let Some(win) = app.get_webview_window("pad") {
        let _ = win.emit("pad-close", ());
        let _ = win.hide();
    }
}

fn show_main(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

fn preview_pad_timed(app: &AppHandle) {
    open_pad(app);
    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(5));
        close_pad(&handle);
    });
}

fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let settings = MenuItem::with_id(app, "settings", "Open Settings", true, None::<&str>)?;
    let notch = MenuItem::with_id(app, "notch", "Toggle Notch", true, None::<&str>)?;
    let pad = MenuItem::with_id(app, "pad", "Preview Control Pad", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit WinPad", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&settings, &notch, &pad, &sep, &quit])?;

    let mut builder = TrayIconBuilder::with_id("winpad-tray")
        .tooltip("WinPad")
        .menu(&menu);
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder
        .on_menu_event(|app, event| match event.id().as_ref() {
            "settings" => show_main(app),
            "notch" => {
                update_config(app, |cfg| cfg.notch_enabled = !cfg.notch_enabled);
                let handle = app.clone();
                let enabled = handle
                    .state::<AppState>()
                    .config
                    .lock()
                    .map(|c| c.notch_enabled)
                    .unwrap_or(true);
                if enabled {
                    let _ = handle.emit("config-changed", ());
                }
            }
            "pad" => preview_pad_timed(app),
            "quit" => {
                close_pad(app);
                app.exit(0);
            }
            _ => {}
        })
        .build(app)?;
    Ok(())
}

#[tauri::command]
fn get_config(state: State<AppState>) -> Config {
    state
        .config
        .lock()
        .map(|cfg| cfg.clone())
        .unwrap_or_default()
}

#[tauri::command]
fn save_config(app: AppHandle, state: State<AppState>, config: Config) -> Result<(), String> {
    let cfg = config.sanitized();
    {
        let mut guard = state.config.lock().map_err(|_| "config lock failed")?;
        *guard = cfg.clone();
    }
    write_config(&state.path, &cfg);
    apply_config(&app, &cfg);
    Ok(())
}

#[tauri::command]
fn notch_resize(app: AppHandle, expanded: bool, height: f64) -> Result<(), String> {
    let (width, h) = if expanded {
        (NOTCH_EXPANDED_W, height.clamp(120.0, 700.0))
    } else {
        (NOTCH_COLLAPSED_W, NOTCH_COLLAPSED_H)
    };
    if let Some(win) = app.get_webview_window("notch") {
        if expanded && !win.is_visible().unwrap_or(true) {
            let _ = win.show();
        }
    }
    place_notch(&app, width, h);
    Ok(())
}

#[tauri::command]
fn preview_pad(app: AppHandle) {
    preview_pad_timed(&app);
}

#[tauri::command]
fn preview_notch(app: AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("notch") {
        place_notch(&app, NOTCH_COLLAPSED_W, NOTCH_COLLAPSED_H);
        win.show().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn is_pad_open() -> bool {
    PAD_OPEN.load(Ordering::SeqCst)
}

#[tauri::command]
fn perform_action(action: String, value: Option<f64>) -> Result<String, String> {
    actions::run(&action, value)
}

#[tauri::command]
fn get_brightness() -> Option<u8> {
    actions::get_brightness()
}

#[tauri::command]
fn get_system_info() -> actions::SystemInfo {
    actions::system_info()
}

#[tauri::command]
fn launch_query(query: String) -> Result<(), String> {
    actions::launch_query(&query)
}

#[tauri::command]
fn get_autostart() -> bool {
    actions::get_autostart()
}

#[tauri::command]
fn set_autostart(enabled: bool) -> Result<bool, String> {
    actions::set_autostart(enabled)
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();
            let dir = handle
                .path()
                .app_config_dir()
                .unwrap_or_else(|_| PathBuf::from("."));
            let path = dir.join("winpad.json");
            let cfg = read_config(&path);
            handle.manage(AppState {
                config: Mutex::new(cfg.clone()),
                path,
            });
            apply_config(&handle, &cfg);
            hook::spawn(handle.clone());
            setup_tray(&handle)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config,
            notch_resize,
            preview_pad,
            preview_notch,
            is_pad_open,
            perform_action,
            get_brightness,
            get_system_info,
            launch_query,
            get_autostart,
            set_autostart,
        ])
        .run(tauri::generate_context!())
        .expect("error while running WinPad");
}
