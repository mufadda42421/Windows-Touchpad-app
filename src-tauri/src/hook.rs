// Global keyboard listener for the hold-to-open control pad.
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use tauri::AppHandle;

static TRIGGER_VK: AtomicU32 = AtomicU32::new(0xA3);
static HOLD_DELAY: AtomicU32 = AtomicU32::new(120);
static ENABLED: AtomicBool = AtomicBool::new(true);

#[derive(Clone, Copy)]
enum Ev {
    Down,
    Up,
}

static TX: OnceLock<Mutex<Sender<Ev>>> = OnceLock::new();

pub fn configure(vk: u32, delay_ms: u32, enabled: bool) {
    TRIGGER_VK.store(vk, Ordering::SeqCst);
    HOLD_DELAY.store(delay_ms.min(2000), Ordering::SeqCst);
    ENABLED.store(enabled, Ordering::SeqCst);
}

pub fn spawn(app: AppHandle) {
    let (tx, rx) = mpsc::channel::<Ev>();
    if TX.set(Mutex::new(tx)).is_err() {
        return;
    }
    thread::spawn(|| unsafe { keyboard_loop() });
    thread::spawn(move || worker(app, rx));
}

fn worker(app: AppHandle, rx: mpsc::Receiver<Ev>) {
    loop {
        match rx.recv() {
            Ok(Ev::Down) => {
                if !ENABLED.load(Ordering::SeqCst) {
                    continue;
                }
                // Wait for the hold delay. A key-up cancels the open.
                let delay = HOLD_DELAY.load(Ordering::SeqCst) as u64;
                let deadline = Instant::now() + Duration::from_millis(delay);
                let mut cancelled = false;
                loop {
                    let now = Instant::now();
                    if now >= deadline {
                        break;
                    }
                    match rx.recv_timeout(deadline - now) {
                        Ok(Ev::Up) => {
                            cancelled = true;
                            break;
                        }
                        Ok(Ev::Down) => continue,
                        Err(mpsc::RecvTimeoutError::Timeout) => break,
                        Err(mpsc::RecvTimeoutError::Disconnected) => return,
                    }
                }
                if cancelled || !ENABLED.load(Ordering::SeqCst) {
                    continue;
                }
                crate::open_pad(&app);
                // Keep the pad on screen until the key is released.
                loop {
                    match rx.recv() {
                        Ok(Ev::Up) => break,
                        Ok(Ev::Down) => continue,
                        Err(_) => return,
                    }
                }
                crate::close_pad(&app);
            }
            Ok(Ev::Up) => {}
            Err(_) => return,
        }
    }
}

#[cfg(windows)]
unsafe fn keyboard_loop() {
    use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
        KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
    };

    unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code >= 0 && lparam != 0 {
            let kb = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
            if kb.vkCode == TRIGGER_VK.load(Ordering::SeqCst) {
                let down = wparam as u32 == WM_KEYDOWN || wparam as u32 == WM_SYSKEYDOWN;
                let up = wparam as u32 == WM_KEYUP || wparam as u32 == WM_SYSKEYUP;
                if down || up {
                    if let Some(lock) = TX.get() {
                        if let Ok(tx) = lock.lock() {
                            let _ = tx.send(if down { Ev::Down } else { Ev::Up });
                        }
                    }
                }
            }
        }
        unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
    }

    let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), std::ptr::null_mut(), 0);
    if hook.is_null() {
        return;
    }
    let mut msg: MSG = std::mem::zeroed();
    while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
}

#[cfg(not(windows))]
unsafe fn keyboard_loop() {}
