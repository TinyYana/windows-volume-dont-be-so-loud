//! Persisted user settings plus the runtime state shared between the UI thread
//! and the background volume guard.

use std::{
    fs,
    sync::{Arc, Mutex},
    time::Instant,
};

use serde::{Deserialize, Serialize};

use crate::{AppResult, config, i18n::LanguagePref, paths};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum ThemeMode {
    Light,
    Dark,
}

/// Durable preferences, persisted to `settings.json`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    /// Volume ceiling as a scalar in `0.0..=1.0`.
    pub limit: f32,
    /// Master switch for enforcement.
    pub guard_enabled: bool,
    /// Whether to raise a Windows notification when the volume is clamped.
    pub notifications_enabled: bool,
    /// Whether the guard launches with Windows.
    pub start_with_windows: bool,
    pub theme: ThemeMode,
    /// Minutes granted by the "allow louder" action.
    pub allowance_minutes: u64,
    /// UI language; `Auto` follows the OS UI language.
    pub language: LanguagePref,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            limit: 0.1,
            guard_enabled: true,
            notifications_enabled: true,
            // Auto-start is the point of a resident guard, so it defaults on.
            start_with_windows: true,
            theme: ThemeMode::Light,
            allowance_minutes: 10,
            language: LanguagePref::Auto,
        }
    }
}

impl Settings {
    /// Defaults for a brand-new install, seeding the limit from the legacy
    /// `volume-limit.txt` / env override if present.
    fn seeded() -> Self {
        let mut settings = Self::default();
        if let Ok(limit) = config::load_volume_limit() {
            settings.limit = limit;
        }
        settings
    }

    fn sanitized(mut self) -> Self {
        if !self.limit.is_finite() {
            self.limit = 0.1;
        }
        self.limit = self.limit.clamp(0.0, 1.0);
        self.allowance_minutes = self.allowance_minutes.clamp(1, 24 * 60);
        self
    }
}

/// Loads settings, falling back to seeded defaults when the file is absent or
/// unreadable. Never fails: a fresh install should just work.
pub(crate) fn load() -> Settings {
    match fs::read_to_string(paths::settings_file()) {
        Ok(text) => serde_json::from_str::<Settings>(&text)
            .map(Settings::sanitized)
            .unwrap_or_else(|_| Settings::seeded()),
        Err(_) => Settings::seeded(),
    }
}

pub(crate) fn save(settings: &Settings) -> AppResult<()> {
    let text = serde_json::to_string_pretty(settings)?;
    fs::write(paths::settings_file(), text)?;
    Ok(())
}

/// Transient, session-only override of enforcement. Not persisted.
#[derive(Clone, Copy, Debug)]
pub(crate) enum PauseState {
    /// Enforcing normally.
    Active,
    /// Paused indefinitely by the user.
    Paused,
    /// Temporarily allowing louder volume until the given instant.
    Allowing { until: Instant },
}

impl PauseState {
    /// Whether enforcement is suspended at `now` (an expired allowance counts
    /// as no longer suspended).
    pub(crate) fn is_suspended(self, now: Instant) -> bool {
        match self {
            PauseState::Active => false,
            PauseState::Paused => true,
            PauseState::Allowing { until } => now < until,
        }
    }
}

/// Live status published by the guard for the UI to display.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Status {
    pub current_volume: f32,
    /// Whether the guard actively enforced on its most recent check.
    pub enforcing: bool,
}

impl Default for Status {
    fn default() -> Self {
        Self {
            current_volume: 0.0,
            enforcing: false,
        }
    }
}

/// State shared across threads via an [`Arc`].
pub(crate) struct Shared {
    pub settings: Mutex<Settings>,
    pub pause: Mutex<PauseState>,
    pub status: Mutex<Status>,
}

pub(crate) type SharedHandle = Arc<Shared>;

impl Shared {
    pub(crate) fn new(settings: Settings) -> SharedHandle {
        Arc::new(Self {
            settings: Mutex::new(settings),
            pause: Mutex::new(PauseState::Active),
            status: Mutex::new(Status::default()),
        })
    }
}
