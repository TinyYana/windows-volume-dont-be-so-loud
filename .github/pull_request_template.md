# PR 摘要 / Summary

<!--
先用幾句話說這次改了什麼、為什麼要改。
Briefly explain what changed and why.

這個專案很小，所以 review 最需要知道的是：這個改動有沒有守住「Windows tray 音量上限工具」這個範圍。
This project is small, so reviewers need to understand whether the change still fits a Windows tray volume-limit guard.
-->

## 變更內容 / Changes

-

## 類型 / Type

請勾選適合的項目：

Check all that apply:

- [ ] Bug fix
- [ ] Feature / behavior change
- [ ] UI / copy adjustment
- [ ] Documentation
- [ ] CI / release / maintenance

## 影響範圍 / Impact area

請勾選這次有碰到的部分：

Check the areas touched by this PR:

- [ ] Guard thread / audio / COM
- [ ] UI / settings window
- [ ] Tray behavior
- [ ] Notifications / AppUserModelID
- [ ] Autostart / registry
- [ ] Settings load/save
- [ ] Build, CI, release packaging
- [ ] Documentation only

## 驗證 / Validation

請寫你實際跑過的檢查。沒跑的也請保留並寫原因。

List the checks you actually ran. Keep skipped items and explain why.

- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo test --all`
- [ ] `cargo build --release`
- [ ] Manual check:

未驗證或刻意跳過：

Skipped or not verified:

-

## 風險與注意事項 / Risks and notes

<!--
如果這次改動會碰到實際系統音量、HKCU Run key、AppUserModelID registry、%APPDATA% 設定檔，或需要使用者手動 smoke test，請明講。
If this touches real system volume, the HKCU Run key, AppUserModelID registry, %APPDATA% settings, or needs manual smoke testing, call it out.
-->

-

## Reviewer 可以特別看 / Reviewer focus

-
