use std::{
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

use tauri_winrt_notification::{Duration as ToastDuration, Toast};
use windows::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{MB_ICONWARNING, MB_OK, MessageBoxW},
};
use windows_core::PCWSTR;

use crate::{branding, events::AppEvent, i18n::Language};

/// Burst floor: even on the rare repeated rising edge, never toast more than
/// once per this window (a resume can fire several clamps in a row).
const DEBOUNCE: Duration = Duration::from_secs(5);

#[derive(Clone)]
pub(crate) struct UserNotifier {
    last_notified: Arc<Mutex<Option<Instant>>>,
    /// Whether the most recent guard check found the volume still clamped.
    /// Notifications fire only on the rising edge (not-clamped → clamped).
    was_clamping: Arc<Mutex<bool>>,
}

impl UserNotifier {
    pub(crate) fn new() -> Self {
        Self {
            last_notified: Arc::new(Mutex::new(None)),
            was_clamping: Arc::new(Mutex::new(false)),
        }
    }

    /// Re-arms the notifier: the next clamp counts as a fresh rising edge.
    /// Called by the guard whenever the volume is observed at or below the limit.
    pub(crate) fn cleared(&self) {
        *self.was_clamping.lock().unwrap() = false;
    }

    /// Notifies the user that the volume was clamped, as a Windows toast with a
    /// `MessageBox` fallback. Fires only on the rising edge so sitting above the
    /// limit (or repeated clamps during one episode) does not re-toast. No-op
    /// when notifications are disabled.
    pub(crate) fn volume_clamped(
        &self,
        previous: f32,
        limit: f32,
        reason: AppEvent,
        enabled: bool,
        lang: Language,
    ) {
        report_debug_message(&format!(
            "volume {:.0}% exceeded limit {:.0}% during {}; clamped",
            previous * 100.0,
            limit * 100.0,
            reason.label()
        ));

        let rising_edge = {
            let mut clamping = self.was_clamping.lock().unwrap();
            let edge = !*clamping;
            *clamping = true;
            edge
        };

        if !enabled || !rising_edge {
            return;
        }

        {
            let mut last = self.last_notified.lock().unwrap();
            let now = Instant::now();
            if last.is_some_and(|t| now.duration_since(t) < DEBOUNCE) {
                return;
            }
            *last = Some(now);
        }

        let title = lang.toast_title().to_string();
        let body = lang.toast_body(previous, reason, limit);

        let spawn_result = thread::Builder::new()
            .name("volume-limit-notification".to_string())
            .spawn(move || {
                if !show_toast(&title, &body) {
                    show_message_box(&title, &body);
                }
            });

        if let Err(error) = spawn_result {
            report_debug_error("could not show notification", &error);
        }
    }
}

/// Shows a Windows toast. Returns `false` if it could not be displayed.
fn show_toast(title: &str, body: &str) -> bool {
    Toast::new(branding::AUMID)
        .title(title)
        .text1(body)
        .duration(ToastDuration::Short)
        .show()
        .is_ok()
}

pub(crate) fn show_message_box(title: &str, message: &str) {
    let title = wide_null(title);
    let message = wide_null(message);

    unsafe {
        let _ = MessageBoxW(
            HWND::default(),
            PCWSTR(message.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONWARNING,
        );
    }
}

fn wide_null(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn report_debug_message(_message: &str) {
    #[cfg(debug_assertions)]
    eprintln!("{_message}");
}

pub(crate) fn report_debug_error(_context: &str, _error: &(impl std::fmt::Display + ?Sized)) {
    #[cfg(debug_assertions)]
    eprintln!("{_context}: {_error}");
}
