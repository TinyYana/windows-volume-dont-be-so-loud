//! "Start with Windows" via the per-user `Run` registry key.

use windows::Win32::System::Registry::HKEY_CURRENT_USER;

use crate::{AppResult, reg};

const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "DontBeSoLoud";

/// Enables or disables launching the guard at user logon.
///
/// When enabled the entry points at the current executable with `--minimized`
/// so it starts quietly in the tray. Re-running with `true` also refreshes the
/// stored path if the executable has moved.
pub(crate) fn set(enabled: bool) -> AppResult<()> {
    if enabled {
        let exe = std::env::current_exe()?;
        let command = format!("\"{}\" --minimized", exe.display());
        reg::set_string(HKEY_CURRENT_USER, RUN_SUBKEY, Some(RUN_VALUE), &command)
    } else {
        reg::delete_value(HKEY_CURRENT_USER, RUN_SUBKEY, RUN_VALUE)
    }
}
