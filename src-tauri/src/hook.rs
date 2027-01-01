// Hold-to-open trigger for the control pad.
//
// We poll GetAsyncKeyState instead of using a low-level keyboard hook.
// Polling is simpler and more reliable across Windows setups: a
// WH_KEYBOARD_LL hook depends on a message pump in the installing thread,
// which is easy to break. GetAsyncKeyState reflects the global key state
// regardless of which window has focus.
//
// Only the configured trigger key opens the pad. If the trigger is set to
// Right Ctrl, only Right Ctrl opens it (not Left Ctrl).
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use tauri::AppHandle;

static TRIGGER_VK: AtomicU32 = AtomicU32::new(0xA3); // VK_RCONTROL
static HOLD_DELAY: AtomicU32 = AtomicU32::new(120);
static ENABLED: AtomicBool = AtomicBool::new(true);

pub fn configure(vk: u32, delay_ms: u32, enabled: bool) {
    TRIGGER_VK.store(vk, Ordering::SeqCst);
    HOLD_DELAY.store(delay_ms.min(2000), Ordering::SeqCst);
    ENABLED.store(enabled, Ordering::SeqCst);
}

pub fn spawn(app: AppHandle) {
    thread::spawn(move || worker(app));
}

#[cfg(windows)]
fn is_down(vk: i32) -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

#[cfg(not(windows))]
fn is_down(_vk: i32) -> bool {
    false
}

fn worker(app: AppHandle) {
    let mut was_down = false;
    let mut down_since: Option<Instant> = None;
    let mut opened = false;

    loop {
        let enabled = ENABLED.load(Ordering::SeqCst);
        let trigger = TRIGGER_VK.load(Ordering::SeqCst);
        let delay = HOLD_DELAY.load(Ordering::SeqCst) as u64;

        let down = enabled && is_down(trigger as i32);

        if down {
            if !was_down {
                was_down = true;
                down_since = Some(Instant::now());
            }
            if !opened {
                if let Some(start) = down_since {
                    if start.elapsed() >= Duration::from_millis(delay) {
                        opened = true;
                        crate::open_pad(&app);
                    }
                }
            }
        } else if was_down {
            was_down = false;
            down_since = None;
            if opened {
                opened = false;
                crate::close_pad(&app);
            }
        }

        thread::sleep(Duration::from_millis(12));
    }
}
