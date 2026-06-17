---
name: extend-volume-guard
description: Use when adding or changing a user-facing setting, a tray action, or a Windows API call in the Don't Be So Loud volume-guard app. Covers the exact files/order to wire a setting through the persisted/shared/UI/guard layers, the COM-thread rule, and the windows-crate feature-flag gotcha.
---

# Extending Don't Be So Loud

A repo-specific recipe so changes stay consistent with the guard-thread vs
UI-thread split. Read `AGENTS.md` first for the architecture; this is the
how-to. Keep changes surgical (careful-coding).

## Add or change a user-facing setting

A setting almost always touches these in order:

1. **`settings.rs` — `Settings` struct.** Add the field. Update `Default`
   (a sensible default; auto-start-style "on" is fine if it's the point) and
   `sanitized()` if the value has a valid range. `#[serde(default)]` already
   covers missing fields in old `settings.json`, so loading stays
   backward-compatible.
2. **`ui/app.rs` — the layout.** Add the control. Decide its weight:
   - Core to the one primary task? It goes near the slider.
   - A normal on/off? A `checkbox` in `secondary_controls`.
   - Rare/advanced? Inside the `advanced` collapsing section.
   On change, call `self.apply_settings()` (writes to `Shared`, persists, sends
   `AppEvent::SettingsChanged`). Don't write to disk or to `Shared` by hand.
3. **`guard.rs` — `handle_event`.** If the guard's behavior depends on the new
   field, read it from `shared.settings.lock()` at the top (where `limit`,
   `guard_enabled`, `notifications_enabled` are read) and branch on it. The
   guard already re-runs on `SettingsChanged`, so live changes apply at once.
4. **Side effects** (registry, files, …): put them in their own module and call
   from the UI on change (see `update_autostart()` calling `autostart::set`).

Transient, session-only state (like pause/allowance) is **not** a `Settings`
field — model it in `PauseState`/`Shared` and don't persist it.

## Add a tray action

In `ui/tray.rs`: add a `MenuItem`, append it to the menu, store its `MenuId`,
match it in `poll()` → push a new `TrayCommand` variant. Handle that variant in
`VolumeGuardApp::handle_tray` (`ui/app.rs`). Tray polling runs in `App::logic`
so it works while the window is hidden.

## Call a new Windows API

- **Stay on the guard thread for anything COM/audio.** The UI must not touch
  `windows` audio objects; route intent through `Shared` + `AppEvent`.
- Most `windows` functions are behind a **Cargo feature**. If it won't resolve,
  add the feature to the `windows` dependency in `Cargo.toml` (e.g. registry
  needed `Win32_Security` for `RegCreateKeyExW`). The compiler error names the
  gating feature.
- Wrap raw handles in an RAII guard that closes them on drop (see
  `reg.rs::OwnedKey`, `audio.rs::ComGuard`).
- Background failures should be logged via `report_debug_error`, not panicked —
  the guard thread must keep running.

## Validate

```powershell
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all
cargo build --release
```

For runtime checks, remember the app mutates real machine state (HKCU `Run`
key, `%APPDATA%`, and your actual volume). Seed a `settings.json` with
`guard_enabled:false` / `start_with_windows:false`, run with `--minimized`, then
clean up. The live "clamp + toast" path changes system volume, so verify it
interactively and say so — don't claim it works untested.

## Don't

- Don't move COM/audio off the guard thread or block the UI thread on it.
- Don't add a second primary action or over-card the window (see `ui-complexity`).
- Don't persist transient pause/allowance state.
- Don't re-enable the wgpu renderer or tray-icon's Linux features without cause.
