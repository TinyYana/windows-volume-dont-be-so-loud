//! Bilingual (English / Traditional Chinese) UI strings.
//!
//! All user-facing text lives here so the window, tray menu, and toasts stay in
//! sync. Static labels are fields on [`Strings`] (one table per language); the
//! few strings that interpolate runtime values are methods on [`Language`].
//! The product name "Don't Be So Loud" is a brand and is left untranslated.

use crate::events::AppEvent;

/// The user's stored language preference. `Auto` follows the OS UI language.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum LanguagePref {
    #[default]
    Auto,
    English,
    ChineseTraditional,
}

impl LanguagePref {
    /// Resolves the preference to a concrete language, detecting the OS UI
    /// language when set to `Auto`.
    pub(crate) fn resolve(self) -> Language {
        match self {
            LanguagePref::Auto => detect(),
            LanguagePref::English => Language::English,
            LanguagePref::ChineseTraditional => Language::ChineseTraditional,
        }
    }
}

/// A concrete, resolved UI language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Language {
    English,
    ChineseTraditional,
}

impl Language {
    /// The static label table for this language.
    pub(crate) fn strings(self) -> &'static Strings {
        match self {
            Language::English => &EN,
            Language::ChineseTraditional => &ZH,
        }
    }

    pub(crate) fn now_percent(self, current: f32) -> String {
        let pct = current * 100.0;
        match self {
            Language::English => format!("Now {pct:.0}%"),
            Language::ChineseTraditional => format!("目前 {pct:.0}%"),
        }
    }

    pub(crate) fn allowing_countdown(self, secs: u64) -> String {
        let (m, s) = (secs / 60, secs % 60);
        match self {
            Language::English => format!("Allowing louder · {m:02}:{s:02}"),
            Language::ChineseTraditional => format!("放行中 · {m:02}:{s:02}"),
        }
    }

    pub(crate) fn allow_minutes_button(self, minutes: u64) -> String {
        match self {
            Language::English => format!("☕  Allow {minutes} min"),
            Language::ChineseTraditional => format!("☕  放行 {minutes} 分鐘"),
        }
    }

    pub(crate) fn toast_title(self) -> &'static str {
        match self {
            Language::English => "Volume turned down",
            Language::ChineseTraditional => "音量已調低",
        }
    }

    pub(crate) fn toast_body(self, previous: f32, reason: AppEvent, limit: f32) -> String {
        let (prev, lim) = (previous * 100.0, limit * 100.0);
        let reason = self.reason(reason);
        match self {
            Language::English => {
                format!("It reached {prev:.0}% during {reason} and was reset to {lim:.0}%.")
            }
            Language::ChineseTraditional => {
                format!("在{reason}時衝到 {prev:.0}%，已壓回 {lim:.0}%。")
            }
        }
    }

    /// Localized name for the trigger that caused a clamp (used in the toast).
    fn reason(self, event: AppEvent) -> &'static str {
        match self {
            Language::English => event.label(),
            Language::ChineseTraditional => match event {
                AppEvent::Startup => "啟動",
                AppEvent::Poll => "音量監看",
                AppEvent::PowerResume => "睡眠喚醒",
                AppEvent::DefaultDeviceChanged => "預設音訊裝置變更",
                AppEvent::DeviceStateChanged => "音訊裝置狀態變更",
                AppEvent::SettingsChanged => "設定變更",
                AppEvent::Shutdown => "關閉",
            },
        }
    }
}

/// Static UI labels for one language.
pub(crate) struct Strings {
    pub tagline: &'static str,
    pub volume_limit: &'static str,
    pub guarding_off: &'static str,
    pub guarding_on: &'static str,
    pub paused: &'static str,
    pub guard_my_volume: &'static str,
    pub windows_notifications: &'static str,
    pub start_with_windows: &'static str,
    pub resume_button: &'static str,
    pub pause_button: &'static str,
    pub advanced: &'static str,
    pub theme: &'static str,
    pub theme_light: &'static str,
    pub theme_dark: &'static str,
    pub language: &'static str,
    pub language_auto: &'static str,
    pub allowance: &'static str,
    pub minutes_suffix: &'static str,
    pub open_settings_folder: &'static str,
    pub quit_app: &'static str,
    pub footer_hint: &'static str,
    pub tray_open: &'static str,
    pub tray_pause: &'static str,
    pub tray_resume: &'static str,
    pub tray_allow: &'static str,
    pub tray_quit: &'static str,
}

const EN: Strings = Strings {
    tagline: "keeping your ears safe ♡",
    volume_limit: "Volume limit",
    guarding_off: "Guarding off",
    guarding_on: "Guarding ✓",
    paused: "Paused",
    guard_my_volume: "Guard my volume",
    windows_notifications: "Windows notifications",
    start_with_windows: "Start with Windows",
    resume_button: "▶  Resume",
    pause_button: "⏸  Pause",
    advanced: "Advanced",
    theme: "Theme",
    theme_light: "Light",
    theme_dark: "Dark",
    language: "Language",
    language_auto: "Auto",
    allowance: "Allowance",
    minutes_suffix: " min",
    open_settings_folder: "Open settings folder",
    quit_app: "Quit Don't Be So Loud",
    footer_hint: "Closing the window keeps me running in the tray.",
    tray_open: "Open settings",
    tray_pause: "Pause guarding",
    tray_resume: "Resume guarding",
    tray_allow: "Allow louder for a while",
    tray_quit: "Quit",
};

const ZH: Strings = Strings {
    tagline: "守住你的耳朵 ♡",
    volume_limit: "音量上限",
    guarding_off: "防護關閉",
    guarding_on: "防護中 ✓",
    paused: "已暫停",
    guard_my_volume: "幫我守住音量",
    windows_notifications: "Windows 通知",
    start_with_windows: "跟著 Windows 啟動",
    resume_button: "▶  恢復",
    pause_button: "⏸  暫停",
    advanced: "進階",
    theme: "主題",
    theme_light: "亮色",
    theme_dark: "暗色",
    language: "語言",
    language_auto: "自動",
    allowance: "放行時間",
    minutes_suffix: " 分鐘",
    open_settings_folder: "開啟設定資料夾",
    quit_app: "結束 Don't Be So Loud",
    footer_hint: "關掉視窗我會繼續待在系統匣。",
    tray_open: "開啟設定",
    tray_pause: "暫停防護",
    tray_resume: "恢復防護",
    tray_allow: "臨時放行一下",
    tray_quit: "結束",
};

/// Detects whether the OS UI language is Chinese; everything else falls back to
/// English. The product offers only EN / Traditional Chinese, and the choice is
/// user-overridable, so any Chinese locale maps to Traditional Chinese.
fn detect() -> Language {
    const LANG_CHINESE: u16 = 0x04;
    let langid = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
    if (langid & 0x3ff) == LANG_CHINESE {
        Language::ChineseTraditional
    } else {
        Language::English
    }
}
