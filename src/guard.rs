//! The resident volume guard. Runs on its own COM thread, owns the device and
//! power notifications, and enforces the live limit from shared settings.

use std::{
    sync::mpsc::{Receiver, RecvTimeoutError, Sender},
    time::{Duration, Instant},
};

use windows::Win32::Media::Audio::IMMDeviceEnumerator;

use crate::{
    AppResult,
    audio::{self, ComGuard},
    events::{AppEvent, EndpointNotificationRegistration, PowerNotificationRegistration},
    notify::{UserNotifier, report_debug_error},
    settings::{PauseState, SharedHandle},
};

const POLL_INTERVAL: Duration = Duration::from_millis(750);

/// Entry point for the guard thread. Returns when a `Shutdown` event arrives or
/// the channel closes.
pub(crate) fn run(shared: SharedHandle, event_tx: Sender<AppEvent>, event_rx: Receiver<AppEvent>) {
    if let Err(error) = run_inner(&shared, &event_tx, &event_rx) {
        report_debug_error("volume guard thread stopped", &error);
    }
}

fn run_inner(
    shared: &SharedHandle,
    event_tx: &Sender<AppEvent>,
    event_rx: &Receiver<AppEvent>,
) -> AppResult<()> {
    let _com = ComGuard::new()?;
    let enumerator = audio::create_device_enumerator()?;
    let _device_notifications =
        EndpointNotificationRegistration::new(enumerator.clone(), event_tx.clone())?;
    let _power_notifications = PowerNotificationRegistration::new(event_tx.clone())?;
    let notifier = UserNotifier::new();

    handle_event(shared, &enumerator, &notifier, AppEvent::Startup);

    loop {
        match event_rx.recv_timeout(POLL_INTERVAL) {
            Ok(AppEvent::Shutdown) => return Ok(()),
            Ok(event) => handle_event(shared, &enumerator, &notifier, event),
            Err(RecvTimeoutError::Timeout) => {
                handle_event(shared, &enumerator, &notifier, AppEvent::Poll);
            }
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}

fn handle_event(
    shared: &SharedHandle,
    enumerator: &IMMDeviceEnumerator,
    notifier: &UserNotifier,
    event: AppEvent,
) {
    let (limit, guard_enabled, notifications_enabled, lang) = {
        let settings = shared.settings.lock().unwrap();
        (
            settings.limit,
            settings.guard_enabled,
            settings.notifications_enabled,
            settings.language.resolve(),
        )
    };

    let now = Instant::now();
    let suspended = {
        let mut pause = shared.pause.lock().unwrap();
        // An expired allowance reverts to active so status and menus update.
        if let PauseState::Allowing { until } = *pause
            && now >= until
        {
            *pause = PauseState::Active;
        }
        pause.is_suspended(now)
    };

    let enforcing = guard_enabled && !suspended;

    let observed = if enforcing {
        let result = if event.wants_retries() {
            audio::apply_limit_with_retries(enumerator, limit)
        } else {
            audio::apply_limit(enumerator, limit)
        };
        match result {
            Ok(outcome) => {
                if outcome.clamped {
                    notifier.volume_clamped(
                        outcome.current_before,
                        limit,
                        event,
                        notifications_enabled,
                        lang,
                    );
                } else {
                    // Volume settled at or below the limit: re-arm for the next
                    // rising edge so a later spike notifies again.
                    notifier.cleared();
                }
                // After a clamp the live volume is the limit itself.
                Some(if outcome.clamped {
                    limit
                } else {
                    outcome.current_before
                })
            }
            Err(error) => {
                report_debug_error("volume enforcement failed", &error);
                None
            }
        }
    } else {
        // Not enforcing: re-arm so re-enabling the guard notifies on the next
        // clamp rather than treating it as a continuation.
        notifier.cleared();
        match audio::read_volume(enumerator) {
            Ok(volume) => Some(volume),
            Err(error) => {
                report_debug_error("volume read failed", &error);
                None
            }
        }
    };

    let mut status = shared.status.lock().unwrap();
    status.enforcing = enforcing;
    if let Some(volume) = observed {
        status.current_volume = volume;
    }
}
