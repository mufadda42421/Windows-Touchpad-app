use serde::Serialize;

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub battery: Option<u8>,
    pub charging: bool,
    pub memory: Option<u8>,
}

#[cfg(windows)]
mod imp {
    use super::SystemInfo;
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        keybd_event, KEYEVENTF_KEYUP, VK_LWIN, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE,
        VK_MEDIA_PREV_TRACK, VK_SNAPSHOT, VK_TAB, VK_VOLUME_DOWN, VK_VOLUME_MUTE, VK_VOLUME_UP,
    };
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn tap_vk(vk: u16, times: u32) {
        for _ in 0..times {
            unsafe {
                keybd_event(vk as u8, 0, 0, 0);
                keybd_event(vk as u8, 0, KEYEVENTF_KEYUP, 0);
            }
        }
    }

    fn combo(mods: &[u16], vk: u16) {
        unsafe {
            for m in mods {
                keybd_event(*m as u8, 0, 0, 0);
            }
            keybd_event(vk as u8, 0, 0, 0);
            keybd_event(vk as u8, 0, KEYEVENTF_KEYUP, 0);
            for m in mods.iter().rev() {
                keybd_event(*m as u8, 0, KEYEVENTF_KEYUP, 0);
            }
        }
    }

    fn open_uri(target: &str) {
        let op: Vec<u16> = "open\0".encode_utf16().collect();
        let file: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                op.as_ptr(),
                file.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            );
        }
    }

    fn hidden_command(program: &str, args: &[&str]) {
        let _ = Command::new(program)
            .args(args)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }

    fn powershell(script: &str) -> Option<String> {
        let out = Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                script,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }

    pub fn get_brightness() -> Option<u8> {
        let out = powershell(
            "(Get-CimInstance -Namespace root/wmi -ClassName WmiMonitorBrightness -ErrorAction SilentlyContinue | Select-Object -First 1).CurrentBrightness",
        )?;
        out.lines().next()?.trim().parse::<u8>().ok()
    }

    fn set_brightness(level: i32) {
        let value = level.clamp(0, 100);
        let script = format!(
            "$b=[Math]::Max(0,[Math]::Min(100,{value})); try {{ (Get-CimInstance -Namespace root/wmi -ClassName WmiMonitorBrightnessMethods -ErrorAction Stop).WmiSetBrightness(1,$b) }} catch {{ }}"
        );
        let _ = powershell(&script);
    }

    fn step_brightness(delta: i32) {
        let current = get_brightness().map(|v| v as i32).unwrap_or(50);
        set_brightness(current + delta);
    }

    fn url_encode(input: &str) -> String {
        let mut out = String::new();
        for b in input.bytes() {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
                out.push(b as char);
            } else {
                out.push_str(&format!("%{b:02X}"));
            }
        }
        out
    }

    pub fn run(action: &str, value: Option<f64>) -> Result<String, String> {
        let count = value.unwrap_or(1.0).round().clamp(1.0, 50.0) as u32;
        match action {
            "volume-up" => tap_vk(VK_VOLUME_UP, count),
            "volume-down" => tap_vk(VK_VOLUME_DOWN, count),
            "mute" => tap_vk(VK_VOLUME_MUTE, 1),
            "media-play" => tap_vk(VK_MEDIA_PLAY_PAUSE, 1),
            "media-next" => tap_vk(VK_MEDIA_NEXT_TRACK, 1),
            "media-prev" => tap_vk(VK_MEDIA_PREV_TRACK, 1),
            "brightness-set" => set_brightness(value.unwrap_or(50.0).round() as i32),
            "brightness-up" => step_brightness(10),
            "brightness-down" => step_brightness(-10),
            "screenshot" => combo(&[VK_LWIN], VK_SNAPSHOT),
            "show-desktop" => combo(&[VK_LWIN], b'D' as u16),
            "task-view" => combo(&[VK_LWIN], VK_TAB),
            "run" => combo(&[VK_LWIN], b'R' as u16),
            "snip" => open_uri("ms-screenclip:"),
            "settings" => open_uri("ms-settings:"),
            "display" => open_uri("ms-settings:display"),
            "sound" => open_uri("ms-settings:sound"),
            "bluetooth" => open_uri("ms-settings:bluetooth"),
            "wifi" => open_uri("ms-settings:network-wifi"),
            "downloads" => {
                let profile = std::env::var("USERPROFILE").unwrap_or_default();
                open_uri(&format!(r"{profile}\Downloads"));
            }
            "terminal" => open_uri("cmd.exe"),
            "lock" => hidden_command("rundll32.exe", &["user32.dll,LockWorkStation"]),
            _ => return Err(format!("Unknown action: {action}")),
        }
        Ok(action.to_string())
    }

    pub fn system_info() -> SystemInfo {
        use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
        use windows_sys::Win32::System::SystemInformation::{
            GlobalMemoryStatusEx, MEMORYSTATUSEX,
        };

        let mut info = SystemInfo::default();
        unsafe {
            let mut status: SYSTEM_POWER_STATUS = std::mem::zeroed();
            if GetSystemPowerStatus(&mut status) != 0 {
                if status.BatteryLifePercent <= 100 {
                    info.battery = Some(status.BatteryLifePercent);
                }
                info.charging = status.ACLineStatus == 1;
            }
            let mut mem: MEMORYSTATUSEX = std::mem::zeroed();
            mem.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
            if GlobalMemoryStatusEx(&mut mem) != 0 {
                info.memory = Some(mem.dwMemoryLoad as u8);
            }
        }
        info
    }

    pub fn launch_query(query: &str) -> Result<(), String> {
        let q = query.trim();
        if q.is_empty() {
            return Ok(());
        }
        let lower = q.to_ascii_lowercase();
        let looks_like_domain = q
            .split('.')
            .last()
            .map(|tld| tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic()))
            .unwrap_or(false);
        let target = if lower.starts_with("http://") || lower.starts_with("https://") {
            q.to_string()
        } else if lower.starts_with("www.") {
            format!("https://{q}")
        } else if looks_like_domain && !q.contains(' ') {
            format!("https://{q}")
        } else {
            format!("https://www.bing.com/search?q={}", url_encode(q))
        };
        open_uri(&target);
        Ok(())
    }

    pub fn get_autostart() -> bool {
        Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                "/v",
                "WinPad",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    pub fn set_autostart(enabled: bool) -> Result<bool, String> {
        if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let exe_str = format!("\"{}\"", exe.display());
            let out = Command::new("reg")
                .args([
                    "add",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                    "/v",
                    "WinPad",
                    "/t",
                    "REG_SZ",
                    "/d",
                    &exe_str,
                    "/f",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .map_err(|e| e.to_string())?;
            if !out.status.success() {
                return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
            }
        } else {
            let _ = Command::new("reg")
                .args([
                    "delete",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                    "/v",
                    "WinPad",
                    "/f",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
        }
        Ok(enabled)
    }
}

#[cfg(not(windows))]
mod imp {
    use super::SystemInfo;

    pub fn run(action: &str, _value: Option<f64>) -> Result<String, String> {
        Ok(format!("{action} (unavailable on this OS)"))
    }

    pub fn get_brightness() -> Option<u8> {
        None
    }

    pub fn system_info() -> SystemInfo {
        SystemInfo::default()
    }

    pub fn launch_query(_query: &str) -> Result<(), String> {
        Ok(())
    }

    pub fn get_autostart() -> bool {
        false
    }

    pub fn set_autostart(_enabled: bool) -> Result<bool, String> {
        Ok(false)
    }
}

pub use imp::{get_autostart, get_brightness, launch_query, run, set_autostart, system_info};
