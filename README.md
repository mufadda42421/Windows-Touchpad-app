# WinPad

A small Windows app made with **Tauri 2** (not Electron). It brings two Mac-style features to Windows:

1. **Control Pad** — hold the trigger key (Right Ctrl by default) and a control pad appears on screen. Slide the side strips for volume and brightness, tap media controls, or click quick action tiles. Release the key and the pad hides.
2. **Notch** — a black notch sits at the top center of the screen. Hover over it to open clock, date, battery, memory, volume, brightness, media keys, quick actions, a focus timer and a search/URL bar.

![WinPad icon](src-tauri/icons/128x128@2x.png)

| Settings | Control Pad | Notch |
| --- | --- | --- |
| ![Settings](docs/settings.png) | ![Control Pad](docs/pad.png) | ![Notch](docs/notch.png) |

## Features

### Control Pad

- Hold **Right Ctrl** for 120 ms (configurable) → the pad opens at the center of the primary screen.
- Release the key → the pad closes, and focus returns to your app.
- Left strip: **brightness**. Right strip: **volume**. Drag with the mouse or touchpad, or scroll over the strip.
- Media buttons: previous, play/pause, next.
- 12 quick action tiles: mute, screenshot, snip, lock PC, show desktop, task view, Wi-Fi, Bluetooth, Downloads, terminal, display settings, settings.
- The trigger key can be changed to Right Alt, Left Ctrl or Left Alt. Hold delay can be set from 0 to 600 ms.
- Right Ctrl is the default because the left Ctrl key is used by normal shortcuts like Ctrl+C.

### Notch

- Collapsed state: a small pill with the time, a camera dot and battery level.
- Hover to expand: clock, date, battery, memory, volume and brightness sliders, media row, quick action tiles, Pomodoro-style 25 minute focus timer, and a search box. Type a URL or domain to open it, or type words to search the web.
- Lives in the system tray. Close the settings window to keep WinPad in the tray. Right-click the tray icon to open settings, toggle the notch, preview the pad or quit.
- Optional **Start with Windows** toggle (writes `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`).

### Low size

- Tauri 2 + Rust + the Windows WebView2 runtime. No Chromium bundle, no Electron.
- Frontend is plain TypeScript, HTML and CSS with Vite. No UI framework.
- Release profile uses `opt-level = "s"`, LTO, one codegen unit, `panic = "abort"` and symbol stripping.
- The NSIS installer uses the WebView2 download bootstrapper (small installer; WebView2 is already present on Windows 10/11 in most cases).
- Only extra Rust dependencies are `serde`, `serde_json` and `windows-sys` (Windows only).

## Download and install

Get `WinPad_1.0.0_x64-setup.exe` from the GitHub Actions build artifact (or the Releases page if published). Run the installer; it installs for the current user and adds a Start Menu shortcut.

The app needs Windows 10/11 and the WebView2 runtime. The installer downloads WebView2 when it is missing.

## Build from source

Prerequisites on Windows:

- Node.js 20 or newer
- Rust (stable) with the MSVC toolchain
- Visual Studio Build Tools (Desktop development with C++)
- WebView2 runtime

Then run:

```powershell
npm install
npm run tauri build
```

The executable and the NSIS installer are written to:

```
src-tauri\target\release\winpad.exe
src-tauri\target\release\bundle\nsis\WinPad_1.0.0_x64-setup.exe
```

For development:

```powershell
npm run tauri dev
```

A GitHub Actions workflow (`.github/workflows/build.yml`) builds the Windows installer on every push and uploads it as an artifact.

## How it works

| Part | File | Notes |
| --- | --- | --- |
| Settings UI | `index.html`, `src/main.ts`, `src/style.css` | Writes `winpad.json` to the app config folder |
| Notch UI | `notch.html`, `src/notch.ts`, `src/notch.css` | Transparent, always-on-top window. Resizes from 260×36 to 560×500 on hover |
| Control Pad UI | `pad.html`, `src/pad.ts`, `src/pad.css` | Transparent, always-on-top window shown while the trigger key is held |
| Shared UI helpers | `src/shared.ts` | Icons, quick actions, volume/brightness state, tile rendering |
| Rust backend | `src-tauri/src/lib.rs` | Tauri commands, window placement, tray menu, config |
| Keyboard hook | `src-tauri/src/hook.rs` | Low-level Windows keyboard hook for key down/up and hold delay |
| Windows actions | `src-tauri/src/actions.rs` | Media and volume keys, brightness through WMI, screenshot, URI opening, power status, autostart |

### Notes

- Volume changes are sent as Windows volume key presses, so the displayed percentage is a virtual level kept by the app. Dragging to the ends reaches the real minimum and maximum.
- Brightness uses the built-in WMI brightness interface. It works on most laptops and handhelds with an internal display; desktops with external monitors may report no brightness control, and the slider shows `--`.
- Screenshot uses `Win + Print Screen` (saves to `Pictures\Screenshots`). Snip opens the Windows snipping overlay.
- The app was compiled and pushed from a Linux environment. The Windows installer is produced by the GitHub Actions workflow, not on a Linux machine.

## License

MIT. See [LICENSE](LICENSE).
