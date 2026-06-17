use std::{fs, path::PathBuf};

const APP_DIR_NAME: &str = "windows-volume-dont-be-so-loud";

/// Per-user data directory (`%APPDATA%\windows-volume-dont-be-so-loud`).
///
/// Falls back to the executable's directory if `%APPDATA%` is somehow unset,
/// so the app still works from a portable folder.
pub(crate) fn app_data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(|parent| parent.to_path_buf()))
        })
        .unwrap_or_else(|| PathBuf::from("."));

    let dir = base.join(APP_DIR_NAME);
    // Best effort: if creation fails we still return the path and let the
    // caller surface the real I/O error when it reads or writes.
    let _ = fs::create_dir_all(&dir);
    dir
}

/// Path to the persisted settings file.
pub(crate) fn settings_file() -> PathBuf {
    app_data_dir().join("settings.json")
}

/// Path to the icon copied to disk for toast notifications.
///
/// Toasts reference their app icon by file path, so the embedded icon is
/// written here once and pointed at from the notification registration.
pub(crate) fn icon_file() -> PathBuf {
    app_data_dir().join("icon.png")
}
