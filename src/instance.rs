//! Single-instance guard. A named mutex detects an already-running copy; a
//! named auto-reset event lets a second launch ask the first one to surface its
//! window instead of starting a duplicate background process.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

use windows::Win32::{
    Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, WAIT_OBJECT_0},
    System::Threading::{CreateEventW, CreateMutexW, INFINITE, SetEvent, WaitForSingleObject},
};
use windows_core::{PCWSTR, w};

use crate::AppResult;

// Per-session (`Local\`) names so each logged-in user gets one instance.
const MUTEX_NAME: PCWSTR = w!("Local\\windows-volume-dont-be-so-loud-instance");
const EVENT_NAME: PCWSTR = w!("Local\\windows-volume-dont-be-so-loud-show");

/// Closes a Windows handle on drop.
struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

/// Held by the first instance for the lifetime of the process to keep the
/// single-instance mutex owned.
pub(crate) struct InstanceGuard {
    _mutex: OwnedHandle,
}

/// Tries to become the sole instance.
///
/// - If another instance is already running, signals it to show its window and
///   returns `Ok(None)` — the caller should exit quietly.
/// - Otherwise returns `Ok(Some(guard))` and spawns a waiter thread that sets
///   `show_flag` whenever a later launch asks this instance to surface.
pub(crate) fn acquire(show_flag: Arc<AtomicBool>) -> AppResult<Option<InstanceGuard>> {
    let mutex = unsafe { CreateMutexW(None, true, MUTEX_NAME)? };
    // Must be read immediately after CreateMutexW, before any other Win32 call.
    let already_running = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;

    if already_running {
        unsafe {
            let event = CreateEventW(None, false, false, EVENT_NAME)?;
            let _ = SetEvent(event);
            let _ = CloseHandle(event);
            let _ = CloseHandle(mutex);
        }
        return Ok(None);
    }

    // First instance: own the mutex and watch for "please show" signals. The
    // waiter owns its own handle to the shared named event (HANDLE is not Send,
    // so it is created on the thread that uses it).
    thread::Builder::new()
        .name("instance-show-waiter".to_string())
        .spawn(move || {
            let event = match unsafe { CreateEventW(None, false, false, EVENT_NAME) } {
                Ok(handle) => OwnedHandle(handle),
                Err(_) => return,
            };
            loop {
                if unsafe { WaitForSingleObject(event.0, INFINITE) } != WAIT_OBJECT_0 {
                    break; // the object was closed or the wait failed
                }
                show_flag.store(true, Ordering::SeqCst);
            }
        })?;

    Ok(Some(InstanceGuard {
        _mutex: OwnedHandle(mutex),
    }))
}
