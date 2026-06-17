use std::{thread, time::Duration};

use windows::Win32::{
    Media::Audio::{
        Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender,
    },
    System::Com::{
        CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
    },
};

use crate::AppResult;

const RETRY_COUNT: usize = 8;
const RETRY_DELAY: Duration = Duration::from_millis(500);

/// Result of inspecting (and possibly clamping) the default render endpoint.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ClampOutcome {
    /// The volume read before any clamp was applied.
    pub current_before: f32,
    /// Whether the volume was above the limit and got reset.
    pub clamped: bool,
}

pub(crate) fn create_device_enumerator() -> windows_core::Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

fn endpoint_volume(
    enumerator: &IMMDeviceEnumerator,
) -> windows_core::Result<IAudioEndpointVolume> {
    let endpoint = unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eConsole)? };
    unsafe { endpoint.Activate(CLSCTX_ALL, None) }
}

/// Reads the current master volume of the default render endpoint (0.0..=1.0).
pub(crate) fn read_volume(enumerator: &IMMDeviceEnumerator) -> AppResult<f32> {
    let volume = endpoint_volume(enumerator)?;
    Ok(unsafe { volume.GetMasterVolumeLevelScalar()? })
}

/// Clamps the endpoint to `limit` if it is currently louder.
pub(crate) fn apply_limit(
    enumerator: &IMMDeviceEnumerator,
    limit: f32,
) -> AppResult<ClampOutcome> {
    let volume = endpoint_volume(enumerator)?;
    let current = unsafe { volume.GetMasterVolumeLevelScalar()? };

    if current > limit {
        unsafe {
            volume.SetMasterVolumeLevelScalar(limit, std::ptr::null())?;
        }
        Ok(ClampOutcome {
            current_before: current,
            clamped: true,
        })
    } else {
        Ok(ClampOutcome {
            current_before: current,
            clamped: false,
        })
    }
}

/// Like [`apply_limit`] but retries, because the endpoint can be briefly
/// unavailable right after device or power events.
pub(crate) fn apply_limit_with_retries(
    enumerator: &IMMDeviceEnumerator,
    limit: f32,
) -> AppResult<ClampOutcome> {
    let mut last_error = None;

    for _ in 0..RETRY_COUNT {
        match apply_limit(enumerator, limit) {
            Ok(outcome) => return Ok(outcome),
            Err(error) => {
                last_error = Some(error.to_string());
                thread::sleep(RETRY_DELAY);
            }
        }
    }

    let message = last_error.unwrap_or_else(|| "audio endpoint was not ready".to_string());
    Err(format!("could not apply volume limit after {RETRY_COUNT} attempts: {message}").into())
}

pub(crate) struct ComGuard;

impl ComGuard {
    pub(crate) fn new() -> windows_core::Result<Self> {
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        }

        Ok(Self)
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}
