use std::sync::Arc;

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Visuals};

use crate::catalogs::{JETBRAINS_MONO_BYTES, SILKSCREEN_BYTES};

#[derive(Debug, Clone, Copy)]
pub struct MintPalette {
    pub bg_void: Color32,
    pub bg_stage: Color32,
    pub bg_grid: Color32,
    pub surface: Color32,
    pub surface_alt: Color32,
    pub surface_header: Color32,
    pub surface_tint: Color32,
    pub primary: Color32,
    pub accent_mint: Color32,
    pub border_ink: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub primary_ink: Color32,
    pub active_ink: Color32,
    pub alert_danger: Color32,
    pub status_ok: Color32,
    pub status_paused: Color32,
}

pub fn palette(dark: bool) -> MintPalette {
    if dark {
        MintPalette {
            bg_void: Color32::from_rgb(0x06, 0x14, 0x11),
            bg_stage: Color32::from_rgb(0x04, 0x0E, 0x0C),
            bg_grid: Color32::from_rgba_unmultiplied(0x2A, 0xF5, 0xC5, 18),
            surface: Color32::from_rgb(0x0A, 0x1E, 0x1A),
            surface_alt: Color32::from_rgb(0x0E, 0x28, 0x23),
            surface_header: Color32::from_rgb(0x13, 0x36, 0x2F),
            surface_tint: Color32::from_rgb(0x09, 0x1B, 0x17),
            primary: Color32::from_rgb(0x00, 0xA8, 0x80),
            accent_mint: Color32::from_rgb(0x2A, 0xF5, 0xC5),
            border_ink: Color32::from_rgb(0x2C, 0x6E, 0x5F),
            text_primary: Color32::from_rgb(0xE8, 0xFB, 0xF5),
            text_secondary: Color32::from_rgb(0x8C, 0xC4, 0xB6),
            text_muted: Color32::from_rgb(0x56, 0x8A, 0x7D),
            primary_ink: Color32::from_rgb(0x04, 0x13, 0x10),
            active_ink: Color32::from_rgb(0x04, 0x13, 0x10),
            alert_danger: Color32::from_rgb(0xF4, 0x3F, 0x5E),
            status_ok: Color32::from_rgb(0x2A, 0xF5, 0xC5),
            status_paused: Color32::from_rgb(0xFB, 0xBF, 0x24),
        }
    } else {
        MintPalette {
            bg_void: Color32::from_rgb(0xEB, 0xF7, 0xF2),
            bg_stage: Color32::from_rgb(0xDF, 0xEF, 0xE9),
            bg_grid: Color32::from_rgba_unmultiplied(0x0F, 0x2E, 0x28, 20),
            surface: Color32::from_rgb(0xF7, 0xFD, 0xFA),
            surface_alt: Color32::WHITE,
            surface_header: Color32::from_rgb(0xCB, 0xE9, 0xDD),
            surface_tint: Color32::from_rgb(0xDD, 0xF2, 0xEA),
            primary: Color32::from_rgb(0x00, 0x8A, 0x68),
            accent_mint: Color32::from_rgb(0x1C, 0xE2, 0xB3),
            border_ink: Color32::from_rgb(0x0F, 0x2E, 0x28),
            text_primary: Color32::from_rgb(0x0F, 0x2E, 0x28),
            text_secondary: Color32::from_rgb(0x35, 0x5E, 0x54),
            text_muted: Color32::from_rgb(0x58, 0x7D, 0x73),
            primary_ink: Color32::WHITE,
            active_ink: Color32::from_rgb(0x0F, 0x2E, 0x28),
            alert_danger: Color32::from_rgb(0xD9, 0x30, 0x55),
            status_ok: Color32::from_rgb(0x00, 0x9E, 0x77),
            status_paused: Color32::from_rgb(0xD9, 0x8A, 0x00),
        }
    }
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "jetbrains".to_owned(),
        Arc::new(FontData::from_static(JETBRAINS_MONO_BYTES)),
    );
    fonts.font_data.insert(
        "silkscreen".to_owned(),
        Arc::new(FontData::from_static(SILKSCREEN_BYTES)),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "jetbrains".to_owned());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "jetbrains".to_owned());
    fonts.families.insert(
        FontFamily::Name("pixel".into()),
        vec!["silkscreen".to_owned(), "jetbrains".to_owned()],
    );
    ctx.set_fonts(fonts);
}

pub fn apply_theme(ctx: &egui::Context, dark: bool) {
    let p = palette(dark);
    let mut visuals = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    visuals.panel_fill = p.bg_void;
    visuals.window_fill = p.surface;
    visuals.extreme_bg_color = p.surface_alt;
    visuals.faint_bg_color = p.surface_tint;
    visuals.override_text_color = Some(p.text_primary);
    visuals.selection.bg_fill = p.accent_mint;
    visuals.selection.stroke = Stroke::new(1.5, p.border_ink);

    let r = CornerRadius::same(4);
    visuals.widgets.noninteractive.bg_fill = p.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.5, p.border_ink);
    visuals.widgets.noninteractive.corner_radius = r;
    visuals.widgets.inactive.bg_fill = p.surface_tint;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.5, p.border_ink);
    visuals.widgets.inactive.corner_radius = r;
    visuals.widgets.hovered.bg_fill = p.accent_mint;
    visuals.widgets.hovered.bg_stroke = Stroke::new(2.0, p.border_ink);
    visuals.widgets.hovered.corner_radius = r;
    visuals.widgets.active.bg_fill = p.primary;
    visuals.widgets.active.bg_stroke = Stroke::new(2.0, p.border_ink);
    visuals.widgets.active.corner_radius = r;

    ctx.set_visuals(visuals);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(6.0, 6.0);
        s.spacing.button_padding = egui::vec2(8.0, 6.0);
        s.spacing.interact_size = egui::vec2(36.0, 32.0);
        s.spacing.slider_width = 160.0;
    });
}
