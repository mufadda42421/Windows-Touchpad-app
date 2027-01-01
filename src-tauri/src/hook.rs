// Hold-to-open trigger for the control pad.
//
// We poll GetAsyncKeyState instead of using a low-level keyboard hook.
// Polling is simpler and more reliable across Windows setups: a
// WH_KEYBOARD_LL hook depends on a message pump in the installing thread,
// which is easy to break. GetAsyncKeyState reflects the global key state
// regardless of which window has focus.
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

// Map a configured trigger to the virtual keys we actually poll.
// We poll both sides of a key family so that "hold Ctrl" works whether the
// user presses the left or the right key, which is what most people expect.
fn polled_keys(trigger: u32) -> &'static [i32] {
    match trigger {
        0xA2 | 0xA3 => &[0xA2, 0xA3], // VK_LCONTROL, VK_RCONTROL
        0xA4 | 0xA5 => &[0xA4, 0xA5], // VK_LMENU, VK_RMENU
        _ => {
            // Single key (fallback). Stored in a one-element slice via a
            // static so the lifetime is 'static.
            // We handle the common single keys below; unknown keys poll
            // themselves.
            &[]
        }
    }
}

fn is_down(vk: i32) -> bool {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
        (GetAsyncKeyState(vk) as u16 & 0x8000) != 0
    }
    #[cfg(not(windows))]
    {
        let _ = vk;
        false
    }
}

fn trigger_down(trigger: u32) -> bool {
    let keys = polled_keys(trigger);
    if keys.is_empty() {
        is_down(trigger as i32)
    } else {
        keys.iter().any(|&k| is_down(k))
    }
}

fn worker(app: AppHandle) {
    let mut was_down = false;
    let mut down_since: Option<Instant> = None;
    let mut opened = false;

    loop {
        let enabled = ENABLED.load(Ordering::SeqCst);
        let trigger = TRIGGER_VK.load(Ordering::SeqCst);
        let delay = HOLD_DELAY.load(Ordering::SeqCst) as u64;

        let down = enabled && trigger_down(trigger);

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
