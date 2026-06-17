//! Minimal Windows registry string helpers, shared by the auto-start and
//! notification-branding modules so neither has to repeat the unsafe FFI.

use windows::Win32::System::Registry::{
    HKEY, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey, RegCreateKeyExW,
    RegDeleteValueW, RegOpenKeyExW, RegSetValueExW,
};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows_core::PCWSTR;

use crate::AppResult;

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn check(error: WIN32_ERROR, context: &str) -> AppResult<()> {
    if error == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(format!("{context} failed (Windows error {})", error.0).into())
    }
}

/// Closes an opened/created registry key on drop. Never used for predefined
/// roots such as `HKEY_CURRENT_USER`, which must not be closed.
struct OwnedKey(HKEY);

impl Drop for OwnedKey {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

/// Creates `root\subkey` if needed and writes a `REG_SZ` value.
///
/// Pass `value_name = None` to write the key's default value.
pub(crate) fn set_string(
    root: HKEY,
    subkey: &str,
    value_name: Option<&str>,
    data: &str,
) -> AppResult<()> {
    let subkey_w = wide(subkey);
    let mut handle = HKEY::default();

    unsafe {
        check(
            RegCreateKeyExW(
                root,
                PCWSTR(subkey_w.as_ptr()),
                0,
                PCWSTR::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                None,
                &mut handle,
                None,
            ),
            "RegCreateKeyExW",
        )?;
    }
    let key = OwnedKey(handle);

    let name_w = value_name.map(wide);
    let name_ptr = name_w
        .as_ref()
        .map_or(PCWSTR::null(), |w| PCWSTR(w.as_ptr()));

    // REG_SZ stores the UTF-16 string including its terminating null.
    let data_w = wide(data);
    let data_bytes =
        unsafe { std::slice::from_raw_parts(data_w.as_ptr().cast::<u8>(), data_w.len() * 2) };

    unsafe { check(RegSetValueExW(key.0, name_ptr, 0, REG_SZ, Some(data_bytes)), "RegSetValueExW") }
}

/// Deletes a value under `root\subkey`. Missing key/value is treated as success.
pub(crate) fn delete_value(root: HKEY, subkey: &str, value_name: &str) -> AppResult<()> {
    let subkey_w = wide(subkey);
    let mut handle = HKEY::default();

    let open = unsafe {
        RegOpenKeyExW(
            root,
            PCWSTR(subkey_w.as_ptr()),
            0,
            KEY_WRITE,
            &mut handle,
        )
    };
    if open == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    check(open, "RegOpenKeyExW")?;
    let key = OwnedKey(handle);

    let name_w = wide(value_name);
    let result = unsafe { RegDeleteValueW(key.0, PCWSTR(name_w.as_ptr())) };
    if result == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    check(result, "RegDeleteValueW")
}
