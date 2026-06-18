# Contributing to Don't Be So Loud / 貢獻指南

謝謝你願意幫忙。這個專案很小，方向也很明確：它是一個常駐在 Windows tray 的音量上限守門員，安靜地把預設播放裝置壓回使用者設定的上限。

Thanks for helping. This project is intentionally small: a Windows tray guard that keeps the default playback device at or below the user's chosen volume limit.

所以貢獻時最重要的不是把它變成很多功能，而是不要讓它失去原本的可靠、簡單、可預期。

The main goal is not to make it do everything. The goal is to keep it reliable, understandable, and boring in the best possible way.

## What fits here / 什麼改動適合

適合的改動通常長這樣：

Good contributions usually look like this:

- 修掉會讓音量限制失效、通知亂跳、tray 行為不穩的 bug。
  Fix bugs that break volume clamping, notifications, tray behavior, or startup behavior.
- 讓設定視窗更清楚，但仍然維持一個主要任務：調整音量上限。
  Make the settings window clearer while keeping one primary task: setting the volume ceiling.
- 改善 Windows resume、裝置切換、單一實例、開機啟動這些既有行為。
  Improve existing Windows resume, device-change, single-instance, or autostart behavior.
- 補文件、測試、CI 或 release 包裝流程。
  Improve documentation, tests, CI, or release packaging.
- 加一個真的能降低使用者困擾的小設定。
  Add one small setting that solves a real user problem.

比較不適合直接塞進來的方向：

Changes that usually do not fit:

- 把它做成完整音訊 mixer。
  Turning it into a full audio mixer.
- 做跨平台版本。
  Making it cross-platform.
- 改成 service、driver，或常駐系統層級的大架構。
  Reworking it into a service, driver, or broad system-level platform.
- 加一整套帳號、同步、遙控、profile 管理。
  Adding accounts, sync, remote control, or profile management.
- 只為了技術偏好切換 renderer、tray backend 或 UI 框架。
  Switching renderer, tray backend, or UI framework only because of preference.

如果你不確定，先開 issue 講需求和取捨就好。小工具最怕的是每個功能都合理，最後整體變得不再好懂。

If you are unsure, open an issue first and describe the need plus the tradeoffs. Small utilities can accumulate reasonable features until the whole thing stops being easy to trust.

## Before you start / 開始前

請先看：

Please read:

- `README.md` 或 `README.zh-TW.md`：使用者看見的功能與限制。
  User-facing behavior and limitations.
- `AGENTS.md`：專案範圍、架構、模組責任和驗證方式。
  Project scope, architecture, module ownership, and validation commands.
- `agents/skills/extend-volume-guard/SKILL.md`：如果你要加設定、tray action，或新的 Windows API。
  The recipe for adding settings, tray actions, or new Windows API calls.

這個 repo 有一條很重要的界線：**COM/audio 呼叫都留在 guard thread**。UI 只透過 shared state 和 app event 跟 guard 溝通。這不是風格偏好，是避免 Windows 音訊物件和 UI thread 混在一起之後變難 debug。

One important boundary: **all COM/audio calls stay on the guard thread**. The UI talks to it through shared state and app events. This is not just style; it keeps Windows audio objects away from the UI thread so failures stay easier to reason about.

## Development / 開發環境

需要：

Requirements:

- Windows
- Rust toolchain with MSVC target
- rustfmt and clippy

常用指令：

Common commands:

```powershell
cargo run
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all
cargo build --release
```

`cargo run` 會真的啟動 app。這代表它可能寫入：

`cargo run` starts the real app. That means it may write to:

- HKCU `Run` key
- AppUserModelID registry entries
- `%APPDATA%\windows-volume-dont-be-so-loud\`
- 你的實際系統音量 / your real system volume

如果只是 smoke test，先準備一份設定，讓 `guard_enabled:false` 和 `start_with_windows:false`，再手動確認要測哪一段。不要在 PR 裡說「實際 clamp/toast 已驗證」，除非你真的有用可控方式測過。

For smoke tests, seed settings with `guard_enabled:false` and `start_with_windows:false` before running the app. Do not claim the live clamp/toast path was verified unless you actually tested it in a controlled way.

## Code guidelines / 寫 code 的原則

- 改動要小，讓 review 能看得完。
  Keep changes small enough to review.
- 新邏輯放在擁有該責任的 module，不要順手塞進 `main.rs`。
  Put new logic in the module that owns the concern, not in `main.rs` by convenience.
- 背景錯誤要可見，但不要讓 guard thread panic 掉整個 app。
  Keep background errors visible, but do not let the guard thread panic the app.
- 不要吞錯；能回傳 `AppResult<T>` 的路徑就回傳，背景 best-effort 才用 debug report。
  Do not swallow errors. Return `AppResult<T>` where appropriate; use debug reports for best-effort background paths.
- 新增 `windows` API 時，記得檢查 `Cargo.toml` 的 feature gate。
  When adding a `windows` API, check the required `Cargo.toml` feature.
- 不要為了「看起來比較完整」新增依賴。
  Do not add dependencies just to make the project feel more complete.
- UI 繼續維持一頁、單一主要任務、少量進階設定。
  Keep the UI to one screen, one primary task, and a small Advanced area.

## Issues / 回報 issue

Bug report 請盡量提供：

For bugs, please include:

- Windows 版本。
  Windows version.
- App 版本或 commit。
  App version or commit.
- 音訊裝置情境：耳機、藍牙、HDMI、USB DAC、內建喇叭等。
  Audio context: headphones, Bluetooth, HDMI, USB DAC, built-in speakers, and so on.
- 發生時機：睡眠喚醒、切換裝置、開機啟動、手動拉音量、通知出現後。
  Timing: resume from sleep, device switch, autostart, manual volume change, after notification.
- 預期結果和實際結果。
  Expected and actual behavior.
- 是否有改過 `%APPDATA%\windows-volume-dont-be-so-loud\settings.json`。
  Whether `%APPDATA%\windows-volume-dont-be-so-loud\settings.json` was edited.

Feature request 請多講一點「使用情境」，不要只寫「加 X」。這個專案會比較在意：它是不是能解決一個常見痛點、會不會讓主畫面變吵、會不會讓 guard thread 和 UI 的邊界變模糊。

For feature requests, describe the use case instead of only saying "add X." This project cares about whether the idea solves a real pain, keeps the main window quiet, and preserves the guard-thread/UI boundary.

## Pull requests / PR 準備

開 PR 前請確認：

Before opening a PR, check that:

- 這次改動有貼著 issue 或清楚的需求。
  The change maps to an issue or a clear need.
- 沒有順手重排無關檔案。
  Unrelated files were not reformatted or rearranged.
- 沒有把本機路徑、token、registry dump、個人設定檔放進 commit。
  No local paths, tokens, registry dumps, or personal settings were committed.
- 有跑過跟改動相稱的驗證。
  Validation matches the risk of the change.

建議驗證順序：

Suggested validation order:

1. Targeted test 或手動檢查 / targeted test or manual check.
2. `cargo fmt --all --check`
3. `cargo clippy --all-targets -- -D warnings`
4. `cargo test --all`
5. `cargo build --release`

不是每個 PR 都一定要跑完整套，但 skipped 的部分請在 PR 裡寫清楚原因。這樣 review 的時候才知道風險在哪裡，而不是猜。

Not every PR needs the full suite, but skipped checks should be explained in the PR. Review is much easier when the remaining risk is named instead of hidden.

## Release notes / Release 相關

CI 會在 Windows runner 上跑 fmt、clippy、test 和 release build。Release workflow 會從 `Cargo.toml` version 或 tag 產生 zip，並把 exe 和 README 放進去。

CI runs fmt, clippy, tests, and a release build on Windows. The release workflow derives a zip from the `Cargo.toml` version or a tag, then packages the exe and READMEs.

純 README、`CONTRIBUTION.md`、issue template、PR template 的變更不會觸發 CI 或 release workflow。Tag release 和手動 workflow dispatch 仍然會照常執行。

Changes that only touch README files, `CONTRIBUTION.md`, issue templates, or the PR template do not trigger CI or the release workflow. Tag releases and manual workflow dispatch still run normally.

如果你的改動會影響 release artifact、README、icon、license 或版本號，請在 PR 描述裡明講。這些東西不一定複雜，但很容易在最後一刻才發現漏了。

If your change affects release artifacts, READMEs, icons, license text, or version numbers, call that out in the PR description. These details are not always hard, but they are easy to miss at the end.
