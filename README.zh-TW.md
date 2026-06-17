<div align="center">
  <img src="assets/icon.png" alt="Don't Be So Loud" width="120" height="120" style="border-radius:50%" />
  <h1>Don't Be So Loud</h1>
  <p><em>一個常駐在系統匣的小工具，不讓 Windows 把你的音量轟到最大。</em></p>
  <p><a href="README.md">English</a> · <strong>繁體中文</strong></p>
</div>

---

Windows 有時候會把預設播放裝置的音量重設成 **100%**——睡眠喚醒後、切換音訊裝置時，或是重新列舉端點的時候。
如果這發生在半夜、又剛好戴著耳機，那真的會痛。**Don't Be So Loud** 安靜地待在系統匣裡，
只要音量超過你設定的上限，就立刻把它壓回來。

## 功能

- **設定一次就不用管。** 把預設播放裝置維持在你的上限之內。
- **盯住危險時刻。** 不只靠定時檢查，還會在睡眠喚醒、預設裝置變更、裝置狀態變更時重新套用上限。
- **真正的設定視窗。** 一個小巧、有主題風格的 GUI，不需要去改文字檔，所有設定都能即時調整。
- **即時門檻。** 拖動滑桿，新的上限馬上生效——不用重開程式。
- **暫停與臨時放行。** 可以無限期暫停防護，或在你真的想大聲時「臨時放行 N 分鐘」——
  在視窗或系統匣選單都能操作，全程不必關掉程式。
- **Windows 原生通知。** 音量被調低時，會跳出附帶 app 圖示的 toast 通知；若無法顯示 toast，會退而使用對話框。
- **開機自動啟動。** 預設開啟，讓防護隨時都在；當然也可以隨時關掉。
- **單一執行檔。** 圖示已內嵌進 `.exe`，設定檔放在 `%APPDATA%`。

## 安裝與執行

拿到 release 版本（或自行編譯，見下方），**直接雙擊 `.exe`** 就好。設定視窗會打開，
設定完之後把視窗關掉——程式會繼續在系統匣常駐。

- **左鍵點系統匣圖示**：顯示／隱藏視窗。
- **右鍵點系統匣圖示**：暫停／恢復、臨時放行、結束程式。
- 關閉視窗只會**縮到系統匣**，並不會結束程式；要結束請用系統匣選單裡的 Quit。

開機自動啟動的項目會以 `--minimized` 啟動，所以登入時會直接縮在系統匣，不會彈出視窗。

## 從原始碼編譯

需要較新的 Rust 工具鏈（Rust 2024 edition，已在 1.96 測試）與 Windows（MSVC）。

```powershell
# Debug 版本——保留 console 方便看 log：
cargo run

# Release 版本——無 console、體積較小、使用 Windows subsystem：
cargo build --release
# -> target\release\windows-volume-dont-be-so-loud.exe
```

編譯腳本會從 `assets/icon.png` 產生多尺寸的 `.ico` 並內嵌成執行檔圖示，
所以產出的 `.exe` 在檔案總管與工作列都會顯示 app 圖示。

## 設定與資料

設定以 JSON 形式存放在：

```
%APPDATA%\windows-volume-dont-be-so-loud\settings.json
```

可以用視窗裡的 **Advanced → Open settings folder** 直接跳到該資料夾。欄位說明：

| 欄位 | 意義 |
| --- | --- |
| `limit` | 音量上限，`0.0`–`1.0`（例如 `0.1` = 10%）。 |
| `guard_enabled` | 防護的總開關。 |
| `notifications_enabled` | 壓低音量時是否顯示 Windows 通知。 |
| `start_with_windows` | 是否隨 Windows 啟動（寫入使用者層級的 `Run` 機碼）。 |
| `theme` | `Light` 或 `Dark`。 |
| `allowance_minutes` | 「臨時放行」給予的分鐘數。 |

全新安裝時，初始上限會從舊有的 `volume-limit.txt`（或環境變數
`WINDOWS_VOLUME_DONT_BE_SO_LOUD_LIMIT`）讀取（若存在）；之後就以 GUI 為準。

## 運作原理

- 透過 `IMMDeviceEnumerator` 與 `IAudioEndpointVolume` 讀取並限制預設播放端點。
- 註冊 `IMMNotificationClient`（預設裝置／裝置狀態變更）與
  `PowerRegisterSuspendResumeNotification`（喚醒事件），同時也會週期性輪詢。
- 背景的 COM 執行緒負責所有強制動作並回報即時狀態；
  [egui](https://github.com/emilk/egui) 設定視窗與系統匣圖示則跑在主執行緒。
  兩者透過 `Arc<Mutex<…>>` 共享狀態，所以滑桿與暫停控制都能立即生效。
- Toast 通知使用「每位使用者」層級的 AppUserModelID 註冊，因此不需要安裝程式也能顯示 app 名稱與圖示。

## 備註與限制

- **僅支援 Windows**，因為它建立在 Windows 的音訊、電源與 shell API 之上。
- 「臨時放行」是刻意設計成手動的動作。程式無法可靠分辨音量是**你**還是**系統**調高的，
  所以它不會自動放行任何一次飆高——而這正是這個工具存在的意義。
- 若用強制結束（而不是選單裡的 **Quit**）關閉程式，系統匣圖示可能會殘留到你滑過去為止，
  這是 Windows 的正常行為。
