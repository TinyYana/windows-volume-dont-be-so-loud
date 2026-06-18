//! Pastel-goth theming for the settings window, derived from the app icon:
//! soft lavender/pink with dark accents. Applied as an egui `Style`.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle,
    Visuals,
};

use crate::settings::ThemeMode;

/// Registers Windows system fonts as fallbacks so non-Latin glyphs render
/// instead of tofu boxes — egui's bundled fonts cover Latin/emoji only, missing
/// both Chinese and several UI symbols (✓ ▶ ⏸ ☕ ♡). Best-effort: whatever isn't
/// found is skipped, and English still works. Call once at startup, before
/// [`apply`].
pub(crate) fn install_fonts(ctx: &egui::Context) {
    let Some(fonts_dir) =
        std::env::var_os("SystemRoot").map(|root| std::path::PathBuf::from(root).join("Fonts"))
    else {
        return;
    };

    let mut fonts = FontDefinitions::default();
    let mut fallbacks: Vec<String> = Vec::new();

    // First available CJK font for Chinese glyphs (Latin keeps the bundled look).
    const CJK: &[&str] = &[
        "msjh.ttc",   // Microsoft JhengHei (Traditional Chinese)
        "msyh.ttc",   // Microsoft YaHei (covers CJK)
        "simsun.ttc", // SimSun (older fallback)
    ];
    for file in CJK {
        if register(&mut fonts, &fonts_dir, file) {
            fallbacks.push((*file).to_string());
            break;
        }
    }
    // Segoe UI Symbol covers the dingbats/symbols (✓ ▶ ⏸ ☕ ♡) the CJK and
    // bundled fonts miss.
    if register(&mut fonts, &fonts_dir, "seguisym.ttf") {
        fallbacks.push("seguisym.ttf".to_string());
    }

    if fallbacks.is_empty() {
        return;
    }
    // Append as last-resort fallbacks; egui resolves each glyph through the
    // first font in the family that has it.
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        let list = fonts.families.entry(family).or_default();
        list.extend(fallbacks.iter().cloned());
    }

    ctx.set_fonts(fonts);
}

/// Reads a font file from `dir` and registers it under its filename. Returns
/// whether it was loaded. Index 0 selects the first face of a `.ttc` collection.
fn register(fonts: &mut FontDefinitions, dir: &std::path::Path, file: &str) -> bool {
    match std::fs::read(dir.join(file)) {
        Ok(bytes) => {
            fonts
                .font_data
                .insert(file.to_string(), Arc::new(FontData::from_owned(bytes)));
            true
        }
        Err(_) => false,
    }
}

/// A small set of named colors the layout reuses for secondary text and accents
/// (egui derives the rest of the widget colors from these).
#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub panel: Color32,
    pub surface: Color32,
    pub faint: Color32,
    pub track: Color32,
    pub border: Color32,
    pub text: Color32,
    pub weak: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub accent_strong: Color32,
    pub on_accent: Color32,
}

impl Palette {
    pub(crate) fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self {
                panel: Color32::from_rgb(246, 241, 251),
                surface: Color32::from_rgb(255, 255, 255),
                faint: Color32::from_rgb(239, 231, 248),
                track: Color32::from_rgb(233, 222, 245),
                border: Color32::from_rgb(217, 201, 236),
                text: Color32::from_rgb(59, 47, 77),
                weak: Color32::from_rgb(137, 123, 158),
                accent: Color32::from_rgb(155, 115, 209),
                accent_soft: Color32::from_rgb(231, 216, 247),
                accent_strong: Color32::from_rgb(126, 85, 188),
                on_accent: Color32::from_rgb(255, 255, 255),
            },
            ThemeMode::Dark => Self {
                panel: Color32::from_rgb(36, 27, 48),
                surface: Color32::from_rgb(52, 40, 67),
                faint: Color32::from_rgb(44, 33, 57),
                track: Color32::from_rgb(30, 22, 41),
                border: Color32::from_rgb(70, 54, 88),
                text: Color32::from_rgb(236, 228, 245),
                weak: Color32::from_rgb(169, 155, 191),
                accent: Color32::from_rgb(185, 143, 230),
                accent_soft: Color32::from_rgb(62, 47, 82),
                accent_strong: Color32::from_rgb(203, 169, 240),
                on_accent: Color32::from_rgb(36, 27, 48),
            },
        }
    }
}

/// Applies the theme to the egui context and returns the palette for layout use.
pub(crate) fn apply(ctx: &egui::Context, mode: ThemeMode) -> Palette {
    let p = Palette::for_mode(mode);

    let mut visuals = match mode {
        ThemeMode::Light => Visuals::light(),
        ThemeMode::Dark => Visuals::dark(),
    };

    visuals.panel_fill = p.panel;
    visuals.window_fill = p.panel;
    visuals.window_stroke = Stroke::new(1.0, p.border);
    visuals.extreme_bg_color = p.track;
    visuals.faint_bg_color = p.faint;
    visuals.selection.bg_fill = p.accent;
    visuals.selection.stroke = Stroke::new(1.0, p.on_accent);
    visuals.hyperlink_color = p.accent_strong;

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = p.panel;
    widgets.noninteractive.weak_bg_fill = p.panel;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);

    widgets.inactive.bg_fill = p.surface;
    widgets.inactive.weak_bg_fill = p.surface;
    widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
    widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);

    widgets.hovered.bg_fill = p.accent_soft;
    widgets.hovered.weak_bg_fill = p.accent_soft;
    widgets.hovered.bg_stroke = Stroke::new(1.0, p.accent);
    widgets.hovered.fg_stroke = Stroke::new(1.5, p.text);

    widgets.active.bg_fill = p.accent;
    widgets.active.weak_bg_fill = p.accent;
    widgets.active.bg_stroke = Stroke::new(1.0, p.accent_strong);
    widgets.active.fg_stroke = Stroke::new(1.5, p.on_accent);

    widgets.open.bg_fill = p.surface;
    widgets.open.weak_bg_fill = p.surface;
    widgets.open.bg_stroke = Stroke::new(1.0, p.border);
    widgets.open.fg_stroke = Stroke::new(1.0, p.text);

    let radius = CornerRadius::same(10);
    widgets.noninteractive.corner_radius = radius;
    widgets.inactive.corner_radius = radius;
    widgets.hovered.corner_radius = radius;
    widgets.active.corner_radius = radius;
    widgets.open.corner_radius = radius;
    visuals.window_corner_radius = CornerRadius::same(12);
    visuals.menu_corner_radius = CornerRadius::same(10);

    let mut style = (*ctx.global_style()).clone();
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.spacing.slider_width = 220.0;
    style.spacing.interact_size.y = 26.0;
    style.text_styles = [
        (
            TextStyle::Heading,
            FontId::new(20.0, FontFamily::Proportional),
        ),
        (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
        (
            TextStyle::Button,
            FontId::new(14.0, FontFamily::Proportional),
        ),
        (
            TextStyle::Small,
            FontId::new(11.5, FontFamily::Proportional),
        ),
        (
            TextStyle::Monospace,
            FontId::new(13.0, FontFamily::Monospace),
        ),
    ]
    .into();

    ctx.set_global_style(style);
    p
}
