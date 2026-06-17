//! App identity for Windows toast notifications.
//!
//! Non-packaged desktop apps need a registered AppUserModelID for toasts to
//! show the app's name and icon. We register it in `HKCU\Software\Classes`
//! (no Start Menu shortcut required) and tag the process with the same ID.

use std::fs;

use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
use windows_core::PCWSTR;

use crate::{AppResult, paths, reg};

/// AppUserModelID used for toast notifications and taskbar identity.
pub(crate) const AUMID: &str = "TinyYana.DontBeSoLoud";
/// Name shown as the toast's source app.
pub(crate) const DISPLAY_NAME: &str = "Don't Be So Loud";

const EMBEDDED_ICON: &[u8] = include_bytes!("../assets/icon.png");

/// Registers toast branding and tags the current process with the AUMID.
///
/// Best-effort: any error is returned for logging, but the app keeps running
/// (notifications fall back to a dialog if toasts cannot be branded).
pub(crate) fn init() -> AppResult<()> {
    let icon_path = paths::icon_file();
    if !icon_path.exists() {
        fs::write(&icon_path, EMBEDDED_ICON)?;
    }

    let subkey = format!(r"Software\Classes\AppUserModelId\{AUMID}");
    reg::set_string(
        HKEY_CURRENT_USER,
        &subkey,
        Some("DisplayName"),
        DISPLAY_NAME,
    )?;
    if let Some(icon) = icon_path.to_str() {
        reg::set_string(HKEY_CURRENT_USER, &subkey, Some("IconUri"), icon)?;
    }

    let wide: Vec<u16> = AUMID.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        SetCurrentProcessExplicitAppUserModelID(PCWSTR(wide.as_ptr()))?;
    }

    Ok(())
}
