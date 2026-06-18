#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod autostart;
mod branding;
mod config;
mod events;
mod guard;
mod i18n;
mod instance;
mod notify;
mod paths;
mod reg;
mod settings;
mod ui;

use std::{
    error::Error,
    sync::{Arc, atomic::AtomicBool, mpsc},
    thread,
};

use eframe::egui;

use crate::{
    events::AppEvent,
    notify::{report_debug_error, show_message_box},
    settings::Shared,
    ui::VolumeGuardApp,
};

pub(crate) type AppResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

/// The app icon, embedded so the executable is self-contained.
pub(crate) const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

fn main() {
    if let Err(error) = run() {
        report_debug_error("fatal error", &error);
        show_message_box(
            "Don't Be So Loud",
            &format!("The volume guard could not start:\n\n{error}"),
        );
    }
}

fn run() -> AppResult<()> {
    // The auto-start entry launches with this flag so boot is quiet.
    let start_minimized = std::env::args().any(|arg| arg == "--minimized");

    // Single instance: if one is already running, ask it to show its window and
    // bow out. Otherwise hold the guard for the whole process.
    let show_requested = Arc::new(AtomicBool::new(false));
    let _instance = match instance::acquire(show_requested.clone())? {
        Some(guard) => guard,
        None => return Ok(()),
    };

    // Toast branding is best-effort; the guard still runs without it.
    if let Err(error) = branding::init() {
        report_debug_error("notification branding setup failed", &error);
    }

    let settings = settings::load();

    // Reconcile auto-start with the saved preference (refreshes the stored exe
    // path too, in case the app was moved).
    if let Err(error) = autostart::set(settings.start_with_windows) {
        report_debug_error("auto-start reconcile failed", &error);
    }

    let shared = Shared::new(settings);
    let (event_tx, event_rx) = mpsc::channel::<AppEvent>();

    // Background volume guard on its own COM thread.
    {
        let shared = shared.clone();
        let guard_tx = event_tx.clone();
        thread::Builder::new()
            .name("volume-guard".to_string())
            .spawn(move || guard::run(shared, guard_tx, event_rx))?;
    }

    // Decode the icon once, shared by the window, tray, and header avatar.
    let (icon_rgba, icon_w, icon_h) = decode_icon()?;

    let viewport = egui::ViewportBuilder::default()
        .with_title("Don't Be So Loud")
        .with_inner_size([360.0, 480.0])
        .with_min_inner_size([320.0, 320.0])
        .with_resizable(true)
        .with_visible(!start_minimized)
        .with_icon(egui::IconData {
            rgba: icon_rgba.clone(),
            width: icon_w,
            height: icon_h,
        });

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let ui_tx = event_tx.clone();
    eframe::run_native(
        "Don't Be So Loud",
        native_options,
        Box::new(move |cc| {
            let app = VolumeGuardApp::new(
                cc,
                shared,
                ui_tx,
                icon_rgba,
                (icon_w, icon_h),
                !start_minimized,
                show_requested,
            )?;
            Ok(Box::new(app))
        }),
    )
    .map_err(|error| -> Box<dyn Error + Send + Sync> { format!("GUI failed: {error}").into() })?;

    Ok(())
}

fn decode_icon() -> AppResult<(Vec<u8>, u32, u32)> {
    let image = image::load_from_memory(APP_ICON_PNG)?.to_rgba8();
    let (width, height) = image.dimensions();
    Ok((image.into_raw(), width, height))
}
