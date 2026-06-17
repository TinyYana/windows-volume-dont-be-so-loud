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

use crate::{branding, events::AppEvent};

/// Collapse bursts of clamp events (a resume can fire several) into one toast.
const DEBOUNCE: Duration = Duration::from_secs(5);

#[derive(Clone)]
pub(crate) struct UserNotifier {
    last_notified: Arc<Mutex<Option<Instant>>>,
}

impl UserNotifier {
    pub(crate) fn new() -> Self {
        Self {
            last_notified: Arc::new(Mutex::new(None)),
        }
    }

    /// Notifies the user that the volume was clamped, as a Windows toast with a
    /// `MessageBox` fallback. No-op when notifications are disabled.
    pub(crate) fn volume_clamped(
        &self,
        previous: f32,
        limit: f32,
        reason: AppEvent,
        enabled: bool,
    ) {
        report_debug_message(&format!(
            "volume {:.0}% exceeded limit {:.0}% during {}; clamped",
            previous * 100.0,
            limit * 100.0,
            reason.label()
        ));

        if !enabled {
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

        let title = "Volume turned down".to_string();
        let body = format!(
            "It reached {:.0}% during {} and was reset to {:.0}%.",
            previous * 100.0,
            reason.label(),
            limit * 100.0
        );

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
