//! The settings window (eframe app) and its tray integration.
//!
//! Layout discipline (one primary task = set the limit): the volume-limit
//! slider is the visual focus; the on/off switches are quieter secondary
//! controls; rarely-touched options live under a collapsed "Advanced" section.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::Sender,
    },
    time::{Duration, Instant},
};

use eframe::egui::{self, Color32, RichText};
use image::imageops::FilterType;

use crate::{
    autostart,
    events::AppEvent,
    i18n::{Language, LanguagePref},
    notify::report_debug_error,
    settings::{self, PauseState, Settings, SharedHandle, ThemeMode},
    ui::{
        theme::{self, Palette},
        tray::{Tray, TrayCommand},
    },
};

/// How often to repaint so the live status stays current even while idle or
/// hidden in the tray.
const TICK: Duration = Duration::from_millis(250);

pub(crate) struct VolumeGuardApp {
    shared: SharedHandle,
    event_tx: Sender<AppEvent>,
    /// Editable mirror of the persisted settings.
    settings: Settings,
    palette: Palette,
    /// Resolved UI language (recomputed when the preference changes).
    lang: Language,
    avatar: Option<egui::TextureHandle>,
    tray: Tray,
    /// Set by the single-instance waiter when a second launch asks us to surface.
    show_requested: Arc<AtomicBool>,
    window_visible: bool,
    quitting: bool,
}

impl VolumeGuardApp {
    pub(crate) fn new(
        cc: &eframe::CreationContext<'_>,
        shared: SharedHandle,
        event_tx: Sender<AppEvent>,
        icon_rgba: Vec<u8>,
        icon_size: (u32, u32),
        start_visible: bool,
        show_requested: Arc<AtomicBool>,
    ) -> crate::AppResult<Self> {
        let settings = shared.settings.lock().unwrap().clone();
        // Load a CJK-capable system font before theming so Chinese text renders.
        theme::install_fonts(&cc.egui_ctx);
        let palette = theme::apply(&cc.egui_ctx, settings.theme);
        let lang = settings.language.resolve();

        let (icon_w, icon_h) = icon_size;
        let source = image::RgbaImage::from_raw(icon_w, icon_h, icon_rgba)
            .ok_or("icon buffer did not match its dimensions")?;

        // A crisp small avatar for the header.
        let avatar_img = image::imageops::resize(&source, 128, 128, FilterType::Lanczos3);
        let color_image = egui::ColorImage::from_rgba_unmultiplied([128, 128], avatar_img.as_raw());
        let avatar =
            cc.egui_ctx
                .load_texture("app-avatar", color_image, egui::TextureOptions::LINEAR);

        // A 32px icon for the tray.
        let tray_img = image::imageops::resize(&source, 32, 32, FilterType::Lanczos3);
        let tray_icon = tray_icon::Icon::from_rgba(tray_img.into_raw(), 32, 32)?;
        let tray = Tray::new(tray_icon, "Don't Be So Loud", lang)?;

        // Drive repaints from a background tick so the tray stays responsive and
        // the status keeps refreshing even when the window is hidden.
        let ctx = cc.egui_ctx.clone();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(TICK);
                ctx.request_repaint();
            }
        });

        Ok(Self {
            shared,
            event_tx,
            settings,
            palette,
            lang,
            avatar: Some(avatar),
            tray,
            show_requested,
            window_visible: start_visible,
            quitting: false,
        })
    }

    /// Pushes the edited settings to the shared state, persists them, and wakes
    /// the guard so changes take effect immediately.
    fn apply_settings(&self) {
        {
            let mut shared = self.shared.settings.lock().unwrap();
            *shared = self.settings.clone();
        }
        if let Err(error) = settings::save(&self.settings) {
            report_debug_error("could not save settings", &error);
        }
        let _ = self.event_tx.send(AppEvent::SettingsChanged);
    }

    fn set_pause(&self, state: PauseState) {
        {
            let mut pause = self.shared.pause.lock().unwrap();
            *pause = state;
        }
        self.tray.set_paused(matches!(state, PauseState::Paused));
        let _ = self.event_tx.send(AppEvent::SettingsChanged);
    }

    fn toggle_pause(&self) {
        let paused = matches!(*self.shared.pause.lock().unwrap(), PauseState::Paused);
        self.set_pause(if paused {
            PauseState::Active
        } else {
            PauseState::Paused
        });
    }

    fn allow_louder(&self) {
        let until = Instant::now() + Duration::from_secs(self.settings.allowance_minutes * 60);
        self.set_pause(PauseState::Allowing { until });
    }

    fn update_autostart(&self) {
        if let Err(error) = autostart::set(self.settings.start_with_windows) {
            report_debug_error("could not update auto-start", &error);
        }
    }

    fn set_theme(&mut self, ctx: &egui::Context, mode: ThemeMode) {
        self.settings.theme = mode;
        self.palette = theme::apply(ctx, mode);
        self.apply_settings();
    }

    fn set_language(&mut self, pref: LanguagePref) {
        self.settings.language = pref;
        self.lang = pref.resolve();
        self.tray.set_language(self.lang);
        self.apply_settings();
    }

    fn show_window(&mut self, ctx: &egui::Context) {
        self.window_visible = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    fn handle_tray(&mut self, command: TrayCommand, ctx: &egui::Context) {
        match command {
            TrayCommand::ToggleWindow => {
                if self.window_visible {
                    self.window_visible = false;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                } else {
                    self.show_window(ctx);
                }
            }
            TrayCommand::OpenWindow => self.show_window(ctx),
            TrayCommand::TogglePause => self.toggle_pause(),
            TrayCommand::AllowLouder => self.allow_louder(),
            TrayCommand::Quit => self.begin_quit(),
        }
    }

    fn begin_quit(&mut self) {
        self.quitting = true;
        if let Err(error) = settings::save(&self.settings) {
            report_debug_error("could not save settings on quit", &error);
        }
        let _ = self.event_tx.send(AppEvent::Shutdown);
    }

    /// Status label and color, derived from the durable + transient state.
    fn status_descriptor(&self) -> (String, Color32) {
        let s = self.lang.strings();
        if !self.settings.guard_enabled {
            return (s.guarding_off.to_string(), self.palette.weak);
        }
        match *self.shared.pause.lock().unwrap() {
            PauseState::Active => (s.guarding_on.to_string(), self.palette.accent_strong),
            PauseState::Paused => (s.paused.to_string(), self.palette.weak),
            PauseState::Allowing { until } => {
                let now = Instant::now();
                if now >= until {
                    (s.guarding_on.to_string(), self.palette.accent_strong)
                } else {
                    let secs = (until - now).as_secs();
                    (self.lang.allowing_countdown(secs), self.palette.accent)
                }
            }
        }
    }

    fn header(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if let Some(avatar) = &self.avatar {
                let image =
                    egui::Image::from_texture(egui::load::SizedTexture::from_handle(avatar))
                        .fit_to_exact_size(egui::vec2(46.0, 46.0))
                        .corner_radius(egui::CornerRadius::same(23));
                ui.add(image);
            }
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.add_space(2.0);
                ui.label(
                    RichText::new("Don't Be So Loud")
                        .size(20.0)
                        .strong()
                        .color(self.palette.text),
                );
                ui.label(
                    RichText::new(self.lang.strings().tagline)
                        .size(12.0)
                        .color(self.palette.weak),
                );
            });
        });
    }

    fn primary_control(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new(self.lang.strings().volume_limit)
                .size(15.0)
                .strong()
                .color(self.palette.text),
        );
        let mut percent = (self.settings.limit * 100.0).round();
        let response = ui.add(
            egui::Slider::new(&mut percent, 0.0..=100.0)
                .suffix(" %")
                .step_by(1.0)
                .trailing_fill(true),
        );
        if response.changed() {
            self.settings.limit = (percent / 100.0).clamp(0.0, 1.0);
            self.apply_settings();
        }

        let (current, _) = {
            let status = self.shared.status.lock().unwrap();
            (status.current_volume, status.enforcing)
        };
        let (label, color) = self.status_descriptor();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(self.lang.now_percent(current)).color(self.palette.weak));
            ui.label(RichText::new("•").color(self.palette.weak));
            ui.label(RichText::new(label).strong().color(color));
        });
    }

    fn secondary_controls(&mut self, ui: &mut egui::Ui) {
        let s = self.lang.strings();
        if ui
            .checkbox(&mut self.settings.guard_enabled, s.guard_my_volume)
            .changed()
        {
            self.apply_settings();
        }
        if ui
            .checkbox(
                &mut self.settings.notifications_enabled,
                s.windows_notifications,
            )
            .changed()
        {
            self.apply_settings();
        }
        if ui
            .checkbox(&mut self.settings.start_with_windows, s.start_with_windows)
            .changed()
        {
            self.update_autostart();
            self.apply_settings();
        }

        ui.add_space(6.0);
        ui.add_enabled_ui(self.settings.guard_enabled, |ui| {
            ui.horizontal(|ui| {
                let paused = matches!(*self.shared.pause.lock().unwrap(), PauseState::Paused);
                if ui
                    .button(if paused {
                        s.resume_button
                    } else {
                        s.pause_button
                    })
                    .clicked()
                {
                    self.toggle_pause();
                }
                if ui
                    .button(
                        self.lang
                            .allow_minutes_button(self.settings.allowance_minutes),
                    )
                    .clicked()
                {
                    self.allow_louder();
                }
            });
        });
    }

    fn advanced(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let s = self.lang.strings();
        egui::CollapsingHeader::new(s.advanced)
            .default_open(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(s.theme);
                    if ui
                        .selectable_label(self.settings.theme == ThemeMode::Light, s.theme_light)
                        .clicked()
                    {
                        self.set_theme(ctx, ThemeMode::Light);
                    }
                    if ui
                        .selectable_label(self.settings.theme == ThemeMode::Dark, s.theme_dark)
                        .clicked()
                    {
                        self.set_theme(ctx, ThemeMode::Dark);
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(s.language);
                    let pref = self.settings.language;
                    if ui
                        .selectable_label(pref == LanguagePref::Auto, s.language_auto)
                        .clicked()
                    {
                        self.set_language(LanguagePref::Auto);
                    }
                    if ui
                        .selectable_label(pref == LanguagePref::English, "English")
                        .clicked()
                    {
                        self.set_language(LanguagePref::English);
                    }
                    if ui
                        .selectable_label(pref == LanguagePref::ChineseTraditional, "中文")
                        .clicked()
                    {
                        self.set_language(LanguagePref::ChineseTraditional);
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(s.allowance);
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.settings.allowance_minutes)
                                .speed(1.0)
                                .range(1..=240)
                                .suffix(s.minutes_suffix),
                        )
                        .changed()
                    {
                        self.apply_settings();
                    }
                });

                if ui.button(s.open_settings_folder).clicked() {
                    let _ = std::process::Command::new("explorer")
                        .arg(crate::paths::app_data_dir())
                        .spawn();
                }
                ui.add_space(2.0);
                if ui.button(s.quit_app).clicked() {
                    self.begin_quit();
                }
            });
    }
}

impl eframe::App for VolumeGuardApp {
    // Runs before each `ui`, and also while the window is hidden whenever a
    // repaint is requested, so the tray stays responsive in the background.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // A second launch asked us to surface (single-instance focus).
        if self.show_requested.swap(false, Ordering::SeqCst) {
            self.show_window(ctx);
        }

        for command in self.tray.poll() {
            self.handle_tray(command, ctx);
        }

        // Closing the window hides to the tray instead of quitting, unless the
        // user explicitly chose Quit.
        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            self.window_visible = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        if self.quitting {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default().show_inside(ui, |ui| {
            // Scroll so an expanded "Advanced" section (or a shrunk window) can
            // always reach every control.
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(4.0);
                    self.header(ui);
                    ui.add_space(12.0);
                    self.primary_control(ui);
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(8.0);
                    self.secondary_controls(ui);
                    ui.add_space(8.0);
                    self.advanced(ui, &ctx);
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(self.lang.strings().footer_hint)
                            .size(11.0)
                            .color(self.palette.weak),
                    );
                });
        });
    }
}
