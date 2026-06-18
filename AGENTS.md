# AGENTS.md

Guidance for AI agents (and humans) working on **Don't Be So Loud**, a small
Windows tray app that keeps the default playback device's volume under a
user-set limit. Read this before changing code.

## What this project is (and is not)

- A **single-purpose, resident Windows utility**: watch the default render
  endpoint, clamp it back down when it exceeds the limit, re-apply on resume /
  device changes, and expose a tiny settings GUI + tray.
- **Not** a general audio mixer, not cross-platform, not a service/driver. Keep
  the scope narrow. New ideas usually belong in the GUI as one more small
  control, not as a new subsystem.

## Tech stack

- **Rust 2024 edition** (tested on `rustc` 1.96, MSVC target). Uses let-chains.
- `eframe`/`egui` **with the `glow` (OpenGL) renderer** — chosen over wgpu for a
  smaller, more compatible binary. Do not re-enable wgpu without a reason.
- `tray-icon` (default features off — drops Linux GTK backends).
- `windows` 0.58 for WASAPI, power, registry, and shell APIs.
- `tauri-winrt-notification` for toasts; `image` for icon decode/resize;
  `serde`/`serde_json` for settings; `winresource` + `ico` (build deps) embed
  the exe icon.

## Architecture & threading model (important)

Two long-lived contexts share state through `Arc<Mutex<…>>` (see `settings.rs`,
type `Shared`):

- **Guard thread** (`guard.rs`): owns COM (MTA), the `IMMDeviceEnumerator`, and
  the device/power notification registrations. It is the **only** place that
  touches the Windows audio/COM objects. It loops on an `mpsc` channel with a
  poll timeout, reads the live settings + pause state, clamps when needed, and
  publishes `Status` (current volume, enforcing) for the UI.
- **Main thread** (`ui/app.rs`, `ui/tray.rs`): the eframe app and the tray icon.
  egui's `App::logic` runs even while the window is hidden, so tray polling and
  viewport commands live there; `App::ui` only draws. A background ticker thread
  calls `request_repaint` (~250 ms) so the tray stays responsive when hidden.

Rules that keep this safe:

- **Keep all COM/audio calls on the guard thread.** Don't call `windows` audio
  APIs from the UI. Communicate via `Shared` + `AppEvent`.
- The UI edits a local `Settings` mirror, then `apply_settings()` writes it to
  `Shared`, persists, and sends `AppEvent::SettingsChanged` so the guard
  re-evaluates immediately.
- Pause/allowance is transient (`PauseState`, not persisted). `guard_enabled` is
  the persisted master switch.

## Module map

| File | Responsibility |
| --- | --- |
| `main.rs` | Arg parse (`--minimized`), branding init, settings load, autostart reconcile, spawn guard thread, run eframe. Holds `APP_ICON_PNG`. |
| `settings.rs` | `Settings` (serde) + load/save to `%APPDATA%`; `Shared`, `PauseState`, `Status`. |
| `guard.rs` | The enforcement loop (see above). |
| `instance.rs` | Single-instance named mutex + a named event so a second launch focuses the running window instead of duplicating. |
| `i18n.rs` | Bilingual (EN / 繁中) string table, `Language`/`LanguagePref`, and OS-language detection. Used by `ui/*`, `notify.rs`, `guard.rs`. |
| `audio.rs` | COM enumerator + `read_volume` / `apply_limit` primitives. No UI/notify logic. |
| `events.rs` | `AppEvent` + the `IMMNotificationClient` and power-resume registrations. |
| `notify.rs` | Toast (with `MessageBox` fallback) + debounce; debug logging helpers. |
| `branding.rs` | AppUserModelID registration + icon copy so toasts are branded. |
| `autostart.rs` | HKCU `Run` key add/remove. |
| `reg.rs` | Shared registry string helpers (used by branding + autostart). |
| `paths.rs` | `%APPDATA%` paths. |
| `config.rs` | Legacy `volume-limit.txt` / env parsing — seeds the initial limit only. |
| `ui/app.rs` | eframe `App`: layout, tray integration, hide-to-tray, quit. |
| `ui/theme.rs` | Pastel-goth egui theme (Light/Dark) + `Palette`. |
| `ui/tray.rs` | Tray icon, menu, event draining → `TrayCommand`. |
| `build.rs` | Generates a multi-size `.ico` from `assets/icon.png`, embeds it. |

## Conventions

- Follow the **careful-coding** habits: smallest *correct* change, state
  assumptions, put new code in the module that owns the concern (don't pile into
  `main.rs`), avoid speculative abstractions.
- Errors: fallible app code returns `AppResult<T>` (`Box<dyn Error + Send + Sync>`).
  Best-effort/background failures are logged via `report_debug_error` (a no-op in
  release) — the guard thread must never panic the process.
- Visibility is `pub(crate)`; this is a binary, not a library.
- Adding a new `windows` API? You will likely need to add its **feature** to the
  `windows` dependency in `Cargo.toml` (e.g. registry needed `Win32_Security`).

## UI direction

The window is a Level-1 "utility with character". The look is **pastel-goth**
derived from `assets/icon.png` (soft lavender/pink, dark accents). Per the
`ui-complexity` skill: one primary task (the volume-limit slider) carries the
visual weight; on/off switches are quieter; rare options live under **Advanced**.
Keep it to one screen; do not over-card or add a second primary action.

## Build, run, validate

```powershell
cargo run                  # debug: console attached for logs
cargo build --release      # release: no console, embedded icon
cargo fmt --all --check    # CI gate
cargo clippy --all-targets -- -D warnings   # CI gate
cargo test --all
```

CI (`.github/workflows/ci.yml`) runs fmt + clippy + test + release build on
`windows-latest`. Tagging `v*` triggers `release.yml`, which packages the exe +
READMEs into a zip and publishes a GitHub Release.

Note: running the app writes real machine state — the HKCU `Run` key (auto-start
defaults **on**), the AppUserModelId branding key, `%APPDATA%\windows-volume-dont-be-so-loud\`,
and it will clamp your actual system volume. When smoke-testing, seed a
`settings.json` with `guard_enabled:false` / `start_with_windows:false` first,
and clean up after.

## Gotchas

- Toasts need a registered AUMID; `branding::init()` handles it. If a toast
  fails, `notify.rs` falls back to a dialog — keep that fallback.
- Closing the window **hides to tray** (handled in `App::logic` via
  `CancelClose` + `Visible(false)`); only the tray "Quit" actually exits.
- Force-killing leaves a ghost tray icon until hover — that's Windows, not a bug.

See `agents/skills/extend-volume-guard/SKILL.md` for the step-by-step recipe to
add or change a user-facing setting.
