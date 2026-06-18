<div align="center">
  <img src="assets/icon.png" alt="Don't Be So Loud" width="120" height="120" style="border-radius:50%" />
  <h1>Don't Be So Loud</h1>
  <p><em>守在系統匣，幫你的耳膜擋下 Windows 偶爾的突襲。</em></p>
  <p><a href="README.md">English</a> · <strong>繁體中文</strong></p>
</div>

---

## 這是什麼

Windows 偶爾會自己把預設播放裝置打回 **100%**——睡眠喚醒、換音訊裝置、或是重新列舉端點的時候。
半夜戴著耳機被它轟過一次的人就懂那有多痛。它不問你要不要，音量就先到耳朵了。

這個東西就是為了這件事做的。它安靜地待在系統匣，盯著音量，只要超過我設的上限就壓回去。
功能很窄，就一件事，但我每天都會用到。

## 功能

- **設一次就不用再管**：把預設播放裝置壓在上限以內。
- **盯住會出事的時刻**：除了定時檢查，睡眠喚醒、預設裝置變更、裝置狀態變更時也會重新套用上限。
- **有一個真的設定視窗**：小小的、有主題的 GUI，不用去改文字檔，東西都能即時調。
- **即時門檻**：拖滑桿就生效，不用重開程式。
- **暫停跟臨時放行**：可以無限期暫停，也可以「臨時放行 N 分鐘」——想大聲的時候用。視窗跟系統匣選單都能按，全程不用關掉它。
- **通知只在該響的時候響**：音量被壓下來的時候跳一則 toast（帶 app 圖示）。重點是一次飆高只通知一次，你一直頂在上限它不會一直煩你。跳不出來才退回對話框。
- **中英雙語**：英文跟繁體中文。預設跟著你的 Windows 語言走，想換就到 **Advanced → Language** 換。
- **視窗可以縮放、可以捲**：把 Advanced 展開也不會有東西被切在視窗外，拉邊框或捲一下就看得到。
- **只會開一個**：再點一次不會又多一隻背景程式，它只是把原本那個視窗叫到你面前。
- **跟著 Windows 開機**：預設就開著，因為一個會在喚醒時救你的工具，關著就沒意義了。不想要也能關。
- **單一執行檔**：圖示直接內嵌進 `.exe`，設定放在 `%APPDATA%`。

## 安裝與執行

拿到 release 版（或自己編，往下看），**點兩下 `.exe`** 就好。設定視窗會打開，設定完把視窗關掉，
它會繼續在系統匣裡跑。

- **左鍵點系統匣圖示**：開／關視窗。
- **右鍵點系統匣圖示**：暫停／恢復、臨時放行、結束程式。
- 關視窗只是**縮回系統匣**，不會結束程式。要真的結束，用系統匣選單裡的 Quit。
- 已經在跑的時候又點了一次 `.exe`？它不會再開一隻，會把現有視窗叫出來而已。

開機自動啟動那一項是用 `--minimized` 啟動的，所以登入時它會直接縮在系統匣，不會彈視窗出來煩你。

## 自己編譯

需要新一點的 Rust 工具鏈（Rust 2024 edition，我在 1.96 上測的）跟 Windows（MSVC）。

```powershell
# Debug 版——留著 console 方便看 log：
cargo run

# Release 版——沒有 console、體積小一點、用 Windows subsystem：
cargo build --release
# -> target\release\windows-volume-dont-be-so-loud.exe
```

編譯腳本會從 `assets/icon.png` 產生多尺寸的 `.ico` 內嵌成執行檔圖示，所以產出的 `.exe`
在檔案總管跟工作列都會顯示圖示，不會是那個空白的預設方塊。

## 設定與資料

設定是一個 JSON，放在：

```
%APPDATA%\windows-volume-dont-be-so-loud\settings.json
```

視窗裡的 **Advanced → Open settings folder** 會直接帶你過去。欄位：

| 欄位 | 意義 |
| --- | --- |
| `limit` | 音量上限，`0.0`–`1.0`（例如 `0.1` = 10%）。 |
| `guard_enabled` | 防護的總開關。 |
| `notifications_enabled` | 壓低音量時要不要跳 Windows 通知。 |
| `start_with_windows` | 是否跟著 Windows 啟動（寫使用者層級的 `Run` 機碼）。 |
| `theme` | `Light` 或 `Dark`。 |
| `allowance_minutes` | 「臨時放行」給幾分鐘。 |
| `language` | 介面語言：`Auto`（跟著 Windows）、`English`、`ChineseTraditional`。 |

全新安裝時，初始上限會去讀舊的 `volume-limit.txt`（或環境變數 `WINDOWS_VOLUME_DONT_BE_SO_LOUD_LIMIT`）
當種子值；之後就以 GUI 為準。

## 運作原理

- 用 `IMMDeviceEnumerator` 跟 `IAudioEndpointVolume` 讀、限預設播放端點。
- 註冊 `IMMNotificationClient`（預設裝置／裝置狀態變更）跟 `PowerRegisterSuspendResumeNotification`（喚醒），
  同時也週期性輪詢。
- 背景一條 COM 執行緒做所有強制動作、回報即時狀態；[egui](https://github.com/emilk/egui) 設定視窗跟系統匣
  跑在主執行緒，兩邊靠 `Arc<Mutex<…>>` 共享狀態，所以滑桿跟暫停按下去馬上算數。
- Toast 用「每位使用者」層級的 AppUserModelID 註冊，所以不靠安裝程式也能顯示 app 名稱跟圖示。

## 一些雷跟限制

- **只有 Windows**，因為整個東西就是疊在 Windows 的音訊、電源、shell API 上。
- 「臨時放行」我故意做成手動的。程式其實分不出音量是我自己調高、還是系統又在亂搞——
  如果它自動放行任何一次飆高，那喚醒時的那一下也會被放過去，整個工具就白做了。所以這個決定留給人按。
- 用強制結束（不是選單的 **Quit**）關掉的話，系統匣圖示可能會殘留到你滑過去才消失。這是 Windows 的老毛病，不是 bug。

## 圖示

App 圖示（`assets/icon.png`）是用 **AI 工具生成的**。它跟程式碼一樣用同一份授權，但來源放在這邊講清楚，有人在意的話自己斟酌。

## 授權

[MIT](LICENSE) © TinyYana。
