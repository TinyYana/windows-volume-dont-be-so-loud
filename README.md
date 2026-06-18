<div align="center">
  <img src="assets/icon.png" alt="Don't Be So Loud" width="120" height="120" style="border-radius:50%" />
  <h1>Don't Be So Loud</h1>
  <p><em>A tiny Windows tray guard that keeps your volume from blasting you.</em></p>
  <p><strong>English</strong> · <a href="README.zh-TW.md">繁體中文</a></p>
</div>

---

Windows sometimes resets the default playback device to **100%** — after waking from sleep,
switching audio devices, or re-enumerating endpoints. If that happens at 2 a.m. with
headphones on, it hurts. **Don't Be So Loud** sits quietly in the tray and snaps the volume
back down whenever it creeps above a limit you choose.

## Features

- **Set-and-forget volume ceiling.** Keeps the default render device at or below your limit.
- **Reacts to the dangerous moments.** Re-applies the limit on resume from sleep, default-device
  changes, and device state changes — not just on a timer.
- **A real settings window.** A small, themed GUI (no editing text files required) to adjust
  everything live.
- **Live threshold.** Drag the slider and the new limit takes effect immediately — no restart.
- **Pause & temporary allowance.** Pause guarding indefinitely, or "Allow louder for N minutes"
  when you actually want it loud — from the window *or* the tray menu, without quitting.
- **Quiet, once-per-spike notifications.** A toast (with the app's icon) tells you when the volume
  was turned down — once per spike, not on every check while you sit above the limit. Falls back to
  a dialog if toasts are unavailable.
- **Bilingual UI.** English and Traditional Chinese (繁體中文). Defaults to your Windows language;
  switch it any time under **Advanced → Language**.
- **Resizable window.** Drag the edges or scroll — an expanded **Advanced** section always stays
  reachable.
- **Single instance.** Launching it again doesn't pile up background copies; it just brings the
  existing window to the front.
- **Starts with Windows.** Enabled by default so the guard is always there; toggle it off anytime.
- **Self-contained.** A single `.exe` with the icon embedded. Settings live in `%APPDATA%`.

## Install & run

Grab a release build (or build it yourself, below) and **double-click the `.exe`**. The settings
window opens; configure it, then close the window — the app keeps running in the system tray.

- **Left-click the tray icon** to show/hide the window.
- **Right-click the tray icon** for Pause/Resume, "Allow louder", and Quit.
- Closing the window **hides to the tray**; it does *not* quit. Quit from the tray menu.

The auto-start entry launches the app with `--minimized`, so on login it starts straight into the
tray without popping a window.

## Build from source

Requires a recent Rust toolchain (Rust 2024 edition, tested on 1.96) on Windows (MSVC).

```powershell
# Debug build — keeps a console attached for logs:
cargo run

# Release build — no console, smaller binary, Windows subsystem:
cargo build --release
# -> target\release\windows-volume-dont-be-so-loud.exe
```

The build script generates a multi-size `.ico` from `assets/icon.png` and embeds it as the
executable icon, so the produced `.exe` shows the app icon in Explorer and the taskbar.

## Settings & data

Settings are stored as JSON at:

```
%APPDATA%\windows-volume-dont-be-so-loud\settings.json
```

Use **Advanced → Open settings folder** in the window to jump there. Fields:

| Field | Meaning |
| --- | --- |
| `limit` | Volume ceiling, `0.0`–`1.0` (e.g. `0.1` = 10%). |
| `guard_enabled` | Master on/off for enforcement. |
| `notifications_enabled` | Show a Windows notification when the volume is clamped. |
| `start_with_windows` | Launch with Windows (per-user `Run` key). |
| `theme` | `Light` or `Dark`. |
| `allowance_minutes` | Minutes granted by "Allow louder". |
| `language` | UI language: `Auto` (follow Windows), `English`, or `ChineseTraditional`. |

On a fresh install the starting limit is seeded from the legacy `volume-limit.txt`
(or the `WINDOWS_VOLUME_DONT_BE_SO_LOUD_LIMIT` environment variable) if present; after that the
GUI is the source of truth.

## How it works

- Reads and clamps the default render endpoint via `IMMDeviceEnumerator` and
  `IAudioEndpointVolume`.
- Registers `IMMNotificationClient` (default-device / device-state changes) and
  `PowerRegisterSuspendResumeNotification` (resume events), and also polls periodically.
- A background COM thread does all enforcement and publishes live status; the
  [egui](https://github.com/emilk/egui) settings window and the tray icon run on the main thread.
  They share state through an `Arc<Mutex<…>>`, so the slider and pause controls take effect at once.
- Toast notifications use a per-user AppUserModelID registration so they show the app's name and
  icon without requiring an installer.

## Notes & limitations

- **Windows only.** It is built on Windows audio, power, and shell APIs.
- "Allow louder" is a deliberate, manual action. The guard can't reliably tell whether *you* or
  the *system* raised the volume, so it never auto-allows a spike — that's the whole point.
- Force-killing the process (instead of using **Quit**) can leave a ghost tray icon until you
  hover over it; this is normal Windows behavior.

## Icon

The app icon (`assets/icon.png`) was **generated with AI image tools**. It ships under the same
license as the code, but its origin is disclosed here in case that matters for your use.

## License

[MIT](LICENSE) © TinyYana.
