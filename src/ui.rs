use egui::{
    Align, Align2, Color32, CornerRadius, FontFamily, FontId, Layout, Pos2, Rect, RichText,
    ScrollArea, Sense, Stroke, TextureId, Ui, Vec2,
};

use crate::catalogs::{
    ExportResMode, RatioKey, ShaderCategory, COMBO_PRESETS, FONTS, PALETTES, SHADERS, TEXT_SHADERS,
};
use crate::colors::{
    generate_harmony_palette, hex_to_rgb8, invert_palette_luminance, rgb8_to_hex, rotate_colors,
    HarmonyMode,
};
use crate::presets::SavedPreset;
use crate::state::{AppState, DeckTab, HistoryManager, TextAlignMode};
use crate::theme::palette;

#[derive(Debug, Default)]
pub struct UiActions {
    pub export_png: Option<&'static str>, // "full" | "alpha" | "bg"
    pub save_preset_name: Option<String>,
    pub delete_preset_id: Option<String>,
    pub export_presets_json: bool,
    pub theme_changed: bool,
}

pub struct UiScratch {
    pub preset_name_input: String,
    pub hue_seed: f32,
}

impl Default for UiScratch {
    fn default() -> Self {
        Self {
            preset_name_input: "MI ESTILO".to_string(),
            hue_seed: 165.0,
        }
    }
}

pub fn draw_studio_ui(
    root_ui: &mut Ui,
    state: &mut AppState,
    history: &mut HistoryManager,
    presets: &[SavedPreset],
    scratch: &mut UiScratch,
    preview_tex: Option<TextureId>,
    now_sec: f64,
) -> UiActions {
    let mut actions = UiActions::default();
    let p = palette(state.dark_theme);
    let screen = root_ui.ctx().content_rect();
    let is_wide = screen.width() >= 900.0;

    // Top Header Bar
    if !state.fullscreen_preview {
        egui::Panel::top("mm_topbar")
            .exact_size(50.0)
            .frame(
                egui::Frame::new()
                    .fill(p.surface_header)
                    .stroke(Stroke::new(2.0, p.border_ink))
                    .inner_margin(egui::Margin::symmetric(10, 6)),
            )
            .show(root_ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(
                        RichText::new("MICROMUNDOS")
                            .font(FontId::new(13.0, FontFamily::Name("pixel".into())))
                            .color(p.text_primary),
                    );
                    if is_wide {
                        ui.label(
                            RichText::new("V3 // RUST")
                                .font(FontId::monospace(10.0))
                                .color(p.text_secondary),
                        );
                    }
                    ui.separator();
                    let status_col = if state.playing { p.status_ok } else { p.status_paused };
                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(dot_rect.center(), 4.0, status_col);
                    ui.label(
                        RichText::new(format!("{} · {:.0}fps", state.backend_label, state.last_fps))
                            .font(FontId::monospace(9.5))
                            .color(p.text_secondary),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("FULL").clicked() {
                            state.fullscreen_preview = true;
                        }
                        if ui.button(if state.dark_theme { "SOL" } else { "LUNA" }).clicked() {
                            state.dark_theme = !state.dark_theme;
                            actions.theme_changed = true;
                        }
                        if ui
                            .add_enabled(history.can_redo(), egui::Button::new("RE"))
                            .clicked()
                            && history.redo(state)
                        {
                            state.show_toast("Rehecho", now_sec);
                        }
                        if ui
                            .add_enabled(history.can_undo(), egui::Button::new("UN"))
                            .clicked()
                            && history.undo(state)
                        {
                            state.show_toast("Deshecho", now_sec);
                        }
                        if ui
                            .button(if state.playing { "PAUSA" } else { "PLAY" })
                            .clicked()
                        {
                            state.playing = !state.playing;
                            state.frame_dirty = true;
                        }
                    });
                });
            });
    }

    // Desktop right panel vs Mobile bottom deck
    if !state.fullscreen_preview && is_wide {
        egui::Panel::right("mm_deck_right")
            .exact_size(408.0)
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .stroke(Stroke::new(2.0, p.border_ink))
                    .inner_margin(egui::Margin::same(10)),
            )
            .show(root_ui, |ui| {
                draw_deck(ui, state, history, presets, scratch, &mut actions, now_sec);
            });
    } else if !state.fullscreen_preview {
        let deck_h = (screen.height() * 0.50).clamp(240.0, 520.0);
        egui::Panel::bottom("mm_deck_bottom")
            .exact_size(deck_h)
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .stroke(Stroke::new(2.0, p.border_ink))
                    .inner_margin(egui::Margin::same(8)),
            )
            .show(root_ui, |ui| {
                draw_deck(ui, state, history, presets, scratch, &mut actions, now_sec);
            });
    }

    // Central Stage (Interactive GPU Canvas)
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(p.bg_stage).inner_margin(egui::Margin::same(10)))
        .show(root_ui, |ui| {
            draw_stage(ui, state, history, preview_tex, &mut actions, now_sec);
        });

    // Toast overlay
    if let Some((msg, until)) = &state.toast {
        if now_sec < *until {
            egui::Area::new(egui::Id::unique("mm_toast"))
                .anchor(Align2::CENTER_TOP, Vec2::new(0.0, if state.fullscreen_preview { 18.0 } else { 58.0 }))
                .interactable(false)
                .show(root_ui.ctx(), |ui| {
                    egui::Frame::new()
                        .fill(p.border_ink)
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(egui::Margin::symmetric(12, 6))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(msg)
                                    .font(FontId::monospace(11.0))
                                    .color(Color32::from_rgb(0xF2, 0xFC, 0xF8)),
                            );
                        });
                });
        } else {
            state.toast = None;
        }
    }

    actions
}

fn draw_stage(
    ui: &mut Ui,
    state: &mut AppState,
    history: &mut HistoryManager,
    preview_tex: Option<TextureId>,
    actions: &mut UiActions,
    now_sec: f64,
) {
    let p = palette(state.dark_theme);
    let avail = ui.available_rect_before_wrap();

    // Drafting grid background
    let painter = ui.painter_at(avail);
    let step = 22.0;
    let mut x = avail.left();
    while x < avail.right() {
        painter.line_segment([Pos2::new(x, avail.top()), Pos2::new(x, avail.bottom())], Stroke::new(1.0, p.bg_grid));
        x += step;
    }
    let mut y = avail.top();
    while y < avail.bottom() {
        painter.line_segment([Pos2::new(avail.left(), y), Pos2::new(avail.right(), y)], Stroke::new(1.0, p.bg_grid));
        y += step;
    }

    // Reserve space for compact floating bar below
    let top_pad = 6.0;
    let bar_h = 34.0;
    let stage_box = Rect::from_min_max(
        Pos2::new(avail.left() + 6.0, avail.top() + top_pad),
        Pos2::new(avail.right() - 6.0, (avail.bottom() - bar_h - 8.0).max(avail.top() + 80.0)),
    );

    let aspect = state.ratio.spec().aspect;
    let mut draw_w = stage_box.width();
    let mut draw_h = draw_w / aspect;
    if draw_h > stage_box.height() {
        draw_h = stage_box.height();
        draw_w = draw_h * aspect;
    }
    let frame_rect = Rect::from_center_size(stage_box.center(), Vec2::new(draw_w.max(20.0), draw_h.max(20.0)));

    // Hard retro blueprint shadow
    let shadow_rect = frame_rect.translate(Vec2::new(4.0, 4.0));
    painter.rect_filled(shadow_rect, CornerRadius::ZERO, p.border_ink);

    // Draw GPU render output
    if let Some(tex_id) = preview_tex {
        painter.image(
            tex_id,
            frame_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        painter.rect_filled(frame_rect, CornerRadius::ZERO, Color32::from_rgb(4, 18, 15));
    }
    painter.rect_stroke(frame_rect, CornerRadius::ZERO, Stroke::new(2.0, p.border_ink), egui::StrokeKind::Outside);

    // Interactive touch/pointer area for dragging text or rippling shader
    let resp = ui.interact(frame_rect, ui.scope_id().with("stage_canvas"), Sense::click_and_drag());
    if let Some(pos) = resp.interact_pointer_pos() {
        let ux = ((pos.x - frame_rect.left()) / frame_rect.width()).clamp(0.0, 1.0);
        let uy = ((pos.y - frame_rect.top()) / frame_rect.height()).clamp(0.0, 1.0);
        if resp.dragged() {
            let [bcx, bcy, bhw, bhh] = state.text.bounds;
            let near_text = state.text.enabled
                && (ux - bcx).abs() <= bhw + 0.08
                && (uy - bcy).abs() <= bhh + 0.08;
            if near_text || (state.text.enabled && state.mouse_enabled.not()) {
                let mut nx = ux.clamp(0.08, 0.92);
                let mut ny = uy.clamp(0.08, 0.92);
                state.snap_v = (nx - 0.5).abs() < 0.025;
                state.snap_h = (ny - 0.5).abs() < 0.025;
                if state.snap_v { nx = 0.5; }
                if state.snap_h { ny = 0.5; }
                state.text.pos_x = nx;
                state.text.pos_y = ny;
                state.text_dirty = true;
                state.frame_dirty = true;
            } else if state.mouse_enabled {
                state.mouse_tx = ux;
                state.mouse_ty = 1.0 - uy;
                state.frame_dirty = true;
            }
        } else if state.mouse_enabled {
            state.mouse_tx = ux;
            state.mouse_ty = 1.0 - uy;
            state.frame_dirty = true;
        }
    }
    if resp.drag_stopped() {
        state.snap_v = false;
        state.snap_h = false;
        history.commit(state);
    }

    // Guides overlay
    match state.guide_mode {
        crate::state::GuideMode::Safe => {
            let inset = Rect::from_min_max(
                Pos2::new(frame_rect.left() + frame_rect.width() * 0.1, frame_rect.top() + frame_rect.height() * 0.1),
                Pos2::new(frame_rect.right() - frame_rect.width() * 0.1, frame_rect.bottom() - frame_rect.height() * 0.1),
            );
            painter.rect_stroke(inset, CornerRadius::ZERO, Stroke::new(1.5, Color32::from_rgba_unmultiplied(42, 245, 197, 200)), egui::StrokeKind::Inside);
        }
        crate::state::GuideMode::Thirds => {
            let col = Color32::from_rgba_unmultiplied(42, 245, 197, 190);
            for f in [1.0 / 3.0, 2.0 / 3.0] {
                let gx = frame_rect.left() + frame_rect.width() * f;
                let gy = frame_rect.top() + frame_rect.height() * f;
                painter.line_segment([Pos2::new(gx, frame_rect.top()), Pos2::new(gx, frame_rect.bottom())], Stroke::new(1.2, col));
                painter.line_segment([Pos2::new(frame_rect.left(), gy), Pos2::new(frame_rect.right(), gy)], Stroke::new(1.2, col));
            }
        }
        crate::state::GuideMode::Center => {
            let col = Color32::from_rgba_unmultiplied(255, 255, 255, 150);
            let c = frame_rect.center();
            painter.line_segment([Pos2::new(c.x, frame_rect.top()), Pos2::new(c.x, frame_rect.bottom())], Stroke::new(1.0, col));
            painter.line_segment([Pos2::new(frame_rect.left(), c.y), Pos2::new(frame_rect.right(), c.y)], Stroke::new(1.0, col));
        }
        crate::state::GuideMode::Off => {}
    }

    // Magnetic snap lines
    if state.snap_v {
        let cx = frame_rect.center().x;
        painter.line_segment([Pos2::new(cx, frame_rect.top()), Pos2::new(cx, frame_rect.bottom())], Stroke::new(2.0, Color32::from_rgb(42, 245, 197)));
    }
    if state.snap_h {
        let cy = frame_rect.center().y;
        painter.line_segment([Pos2::new(frame_rect.left(), cy), Pos2::new(frame_rect.right(), cy)], Stroke::new(2.0, Color32::from_rgb(42, 245, 197)));
    }

    // Compact bottom floating stage bar
    let bar_rect = Rect::from_min_max(
        Pos2::new(avail.left(), avail.bottom() - bar_h),
        avail.max,
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(bar_rect), |ui| {
        ui.horizontal_centered(|ui| {
            if state.fullscreen_preview && ui.button("SALIR").clicked() {
                state.fullscreen_preview = false;
            }
            for r in RatioKey::ALL {
                let sel = state.ratio == r;
                if chip_button(ui, r.label(), sel, state.dark_theme).clicked() {
                    state.ratio = r;
                    state.text_dirty = true;
                    state.frame_dirty = true;
                    history.commit(state);
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("PNG").clicked() {
                    actions.export_png = Some("full");
                }
                if ui.button(format!("G:{}", state.guide_mode.label())).clicked() {
                    state.guide_mode = state.guide_mode.next();
                }
                if ui.button(if state.text.enabled { "TXT:ON" } else { "TXT:OFF" }).clicked() {
                    state.text.enabled = !state.text.enabled;
                    state.text_dirty = true;
                    state.frame_dirty = true;
                    state.show_toast(if state.text.enabled { "Texto visible" } else { "Texto oculto" }, now_sec);
                }
            });
        });
    });
}

trait BoolExt {
    fn not(self) -> bool;
}
impl BoolExt for bool {
    fn not(self) -> bool { !self }
}

fn draw_deck(
    ui: &mut Ui,
    state: &mut AppState,
    history: &mut HistoryManager,
    presets: &[SavedPreset],
    scratch: &mut UiScratch,
    actions: &mut UiActions,
    now_sec: f64,
) {
    let p = palette(state.dark_theme);

    // Tab bar
    ui.horizontal(|ui| {
        for (tab, label) in [
            (DeckTab::Fondo, "FONDO"),
            (DeckTab::Texto, "TEXTO"),
            (DeckTab::Color, "COLOR"),
            (DeckTab::Presets, "PRESETS"),
            (DeckTab::Export, "EXPORT"),
        ] {
            let active = state.active_tab == tab;
            if chip_button(ui, label, active, state.dark_theme).clicked() {
                state.active_tab = tab;
            }
        }
    });
    ui.separator();

    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        match state.active_tab {
            DeckTab::Fondo => draw_tab_fondo(ui, state, history, now_sec),
            DeckTab::Texto => draw_tab_texto(ui, state, history, now_sec),
            DeckTab::Color => draw_tab_color(ui, state, history, scratch, now_sec),
            DeckTab::Presets => draw_tab_presets(ui, state, history, presets, scratch, actions, now_sec),
            DeckTab::Export => draw_tab_export(ui, state, actions),
        }
        ui.add_space(12.0);
        ui.label(
            RichText::new(format!("Compilación shader: {} ms · 18 WGSL activos", state.last_compile_ms))
                .font(FontId::monospace(9.5))
                .color(p.text_muted),
        );
    });
}

fn draw_tab_fondo(ui: &mut Ui, state: &mut AppState, history: &mut HistoryManager, now_sec: f64) {
    let p = palette(state.dark_theme);

    // Category filter strip
    ui.horizontal_wrapped(|ui| {
        for cat in ShaderCategory::ALL {
            if chip_button(ui, cat.label(), state.shader_category == cat, state.dark_theme).clicked() {
                state.shader_category = cat;
            }
        }
    });
    ui.add_space(4.0);

    // 18-Shader grid
    ui.horizontal_wrapped(|ui| {
        for sh in SHADERS {
            if state.shader_category != ShaderCategory::All && !sh.categories.contains(&state.shader_category) {
                continue;
            }
            let sel = state.shader_id == sh.id;
            let text = format!("{} {}", sh.num, sh.name);
            if chip_button(ui, &text, sel, state.dark_theme).clicked() {
                state.shader_id = sh.id.to_string();
                state.frame_dirty = true;
                history.commit(state);
                state.show_toast(format!("Shader: {}", sh.name), now_sec);
            }
        }
    });

    ui.add_space(8.0);
    section_heading(ui, "GEOMETRÍA & MOVIMIENTO", p.text_secondary);
    let mut changed = false;
    changed |= mm_slider(ui, "Escala", &mut state.scale, 0.3..=2.8);
    changed |= mm_slider(ui, "Warp / Dist.", &mut state.warp, 0.0..=2.5);
    changed |= mm_slider(ui, "Detalle", &mut state.detail, 0.0..=1.0);
    changed |= mm_slider(ui, "Velocidad", &mut state.speed, 0.0..=3.0);
    changed |= mm_slider(ui, "Semilla", &mut state.seed, 0.0..=25.0);

    ui.add_space(6.0);
    section_heading(ui, "POST-PROCESADO HDR", p.text_secondary);
    changed |= mm_slider(ui, "Bloom", &mut state.bloom, 0.0..=1.8);
    changed |= mm_slider(ui, "Brillo", &mut state.brightness, 0.4..=1.8);
    changed |= mm_slider(ui, "Contraste", &mut state.contrast, 0.6..=1.6);
    changed |= mm_slider(ui, "Saturación", &mut state.saturation, 0.0..=1.8);
    changed |= mm_slider(ui, "Nitidez", &mut state.sharpen, 0.0..=1.2);
    changed |= mm_slider(ui, "Viñeta", &mut state.vignette, 0.0..=0.9);
    changed |= mm_slider(ui, "Aberración", &mut state.aberration, 0.0..=0.6);
    changed |= mm_slider(ui, "Grano Film", &mut state.grain, 0.0..=0.18);

    ui.horizontal(|ui| {
        if ui.checkbox(&mut state.linear_blend, "Mezcla lineal").changed() {
            changed = true;
        }
        if ui.checkbox(&mut state.mouse_enabled, "Onda táctil").changed() {
            changed = true;
        }
    });

    if changed {
        state.frame_dirty = true;
        history.commit(state);
    }
}

fn draw_tab_texto(ui: &mut Ui, state: &mut AppState, history: &mut HistoryManager, now_sec: f64) {
    let p = palette(state.dark_theme);
    let mut dirty = false;

    ui.horizontal(|ui| {
        dirty |= ui.checkbox(&mut state.text.enabled, "Texto activo").changed();
        dirty |= ui.checkbox(&mut state.text.uppercase, "MAYÚS").changed();
        if ui.button("Centrar").clicked() {
            state.text.pos_x = 0.5;
            state.text.pos_y = 0.5;
            dirty = true;
            state.show_toast("Texto centrado", now_sec);
        }
    });

    section_heading(ui, "SHADER DE TEXTO GPU (10)", p.text_secondary);
    ui.horizontal_wrapped(|ui| {
        for ts in TEXT_SHADERS {
            if chip_button(ui, ts.name, state.text.shader == ts.id, state.dark_theme).clicked() {
                state.text.shader = ts.id;
                dirty = true;
            }
        }
    });
    dirty |= mm_slider(ui, "Intensidad", &mut state.text.intensity, 0.1..=1.5);
    dirty |= mm_slider(ui, "Vel. Anim.", &mut state.text.anim_speed, 0.0..=3.0);

    ui.add_space(6.0);
    section_heading(ui, "CAPAS & TIPOGRAFÍA (11 OFL)", p.text_secondary);
    egui::ComboBox::from_label("Fuente")
        .selected_text(&state.text.font)
        .show_ui(ui, |ui| {
            for f in FONTS {
                if ui.selectable_label(state.text.font == f.name, format!("{} [{}]", f.label, f.group)).clicked() {
                    state.text.font = f.name.to_string();
                    dirty = true;
                }
            }
        });

    ui.horizontal(|ui| {
        dirty |= ui.checkbox(&mut state.text.kicker_enabled, "Kicker").changed();
        dirty |= ui.text_edit_singleline(&mut state.text.kicker).changed();
    });
    ui.horizontal(|ui| {
        dirty |= ui.checkbox(&mut state.text.title_enabled, "Título").changed();
    });
    dirty |= ui.add(egui::TextEdit::multiline(&mut state.text.title).desired_rows(2).desired_width(f32::INFINITY)).changed();
    ui.horizontal(|ui| {
        dirty |= ui.checkbox(&mut state.text.sub_enabled, "Subtítulo").changed();
        dirty |= ui.text_edit_singleline(&mut state.text.sub).changed();
    });

    ui.horizontal(|ui| {
        ui.label("Alinear:");
        for al in [TextAlignMode::Left, TextAlignMode::Center, TextAlignMode::Right] {
            if chip_button(ui, al.label(), state.text.align == al, state.dark_theme).clicked() {
                state.text.align = al;
                dirty = true;
            }
        }
    });

    dirty |= color_hex_row(ui, "Color Texto", &mut state.text.color);
    dirty |= color_hex_row(ui, "Acento / Luz", &mut state.text.accent);

    ui.add_space(6.0);
    section_heading(ui, "GEOMETRÍA", p.text_secondary);
    dirty |= mm_slider(ui, "Tamaño", &mut state.text.size, 0.45..=1.8);
    dirty |= mm_slider(ui, "Esc. Sec.", &mut state.text.secondary_scale, 0.6..=1.5);
    dirty |= mm_slider(ui, "Tracking", &mut state.text.tracking, -0.05..=0.28);
    dirty |= mm_slider(ui, "Interlineado", &mut state.text.line_height, 0.8..=1.5);
    dirty |= mm_slider(ui, "Separación", &mut state.text.gap, 0.2..=2.0);
    dirty |= mm_slider(ui, "Ancho Máx %", &mut state.text.max_width, 35.0..=96.0);
    dirty |= mm_slider(ui, "Rotación °", &mut state.text.rotation, -45.0..=45.0);

    ui.add_space(6.0);
    section_heading(ui, "SOMBRA & PROTECCIÓN", p.text_secondary);
    ui.horizontal_wrapped(|ui| {
        for (id, name) in [(0, "Off"), (1, "Soft Pro"), (2, "Drop"), (3, "Hard"), (4, "Neón")] {
            if chip_button(ui, name, state.text.shadow_mode == id, state.dark_theme).clicked() {
                state.text.shadow_mode = id;
                dirty = true;
            }
        }
    });
    dirty |= color_hex_row(ui, "Color Sombra", &mut state.text.shadow_color);
    dirty |= mm_slider(ui, "Blur Sombra", &mut state.text.shadow_blur, 0.05..=1.5);
    dirty |= mm_slider(ui, "Opacidad", &mut state.text.shadow_opacity, 0.0..=1.0);
    dirty |= mm_slider(ui, "Ángulo °", &mut state.text.shadow_angle, 0.0..=360.0);
    dirty |= mm_slider(ui, "Distancia", &mut state.text.shadow_dist, 0.0..=0.04);

    ui.horizontal_wrapped(|ui| {
        for (id, name) in [(0, "Off"), (1, "Halo"), (2, "Cristal Real"), (3, "Contorno")] {
            if chip_button(ui, name, state.text.protect_mode == id, state.dark_theme).clicked() {
                state.text.protect_mode = id;
                dirty = true;
            }
        }
    });
    dirty |= mm_slider(ui, "Prot. Nivel", &mut state.text.protect_amount, 0.0..=1.0);
    if state.text.protect_mode == 2 {
        dirty |= mm_slider(ui, "Radio Cristal", &mut state.text.glass_radius, 0.005..=0.08);
        dirty |= mm_slider(ui, "Tinte Cristal", &mut state.text.glass_opacity, 0.0..=1.0);
    }

    if dirty {
        state.text_dirty = true;
        state.frame_dirty = true;
        history.commit(state);
    }
}

fn draw_tab_color(
    ui: &mut Ui,
    state: &mut AppState,
    history: &mut HistoryManager,
    scratch: &mut UiScratch,
    now_sec: f64,
) {
    let p = palette(state.dark_theme);
    let mut dirty = false;

    section_heading(ui, "CANALES DE PALETA", p.text_secondary);
    dirty |= color_hex_row(ui, "Fondo (BG)", &mut state.colors.bg);
    dirty |= color_hex_row(ui, "Color 1", &mut state.colors.c1);
    dirty |= color_hex_row(ui, "Color 2", &mut state.colors.c2);
    dirty |= color_hex_row(ui, "Color 3", &mut state.colors.c3);

    ui.add_space(6.0);
    section_heading(ui, "ARMONÍAS PROCEDURALES", p.text_secondary);
    mm_slider(ui, "Tono Base °", &mut scratch.hue_seed, 0.0..=360.0);
    ui.horizontal_wrapped(|ui| {
        for mode in [
            HarmonyMode::Analogous,
            HarmonyMode::Complementary,
            HarmonyMode::Triadic,
            HarmonyMode::Monochromatic,
        ] {
            if ui.button(mode.label()).clicked() {
                state.colors = generate_harmony_palette(mode, scratch.hue_seed);
                scratch.hue_seed = (scratch.hue_seed + 47.0) % 360.0;
                dirty = true;
            }
        }
    });
    ui.horizontal(|ui| {
        if ui.button("Rotar").clicked() {
            state.colors = rotate_colors(&state.colors);
            dirty = true;
        }
        if ui.button("Invertir Lum.").clicked() {
            state.colors = invert_palette_luminance(&state.colors);
            dirty = true;
        }
        if ui.button("AUTO (Surprise)").clicked() {
            let t = (now_sec * 137.5) as f32 % 360.0;
            state.colors = generate_harmony_palette(HarmonyMode::Complementary, t);
            let idx = ((now_sec * 17.0) as usize) % SHADERS.len();
            state.shader_id = SHADERS[idx].id.to_string();
            state.seed = ((now_sec * 3.1) as f32) % 20.0;
            dirty = true;
            state.show_toast(format!("AUTO: {}", SHADERS[idx].name), now_sec);
        }
    });

    ui.add_space(6.0);
    section_heading(ui, "8 PALETAS DE FÁBRICA", p.text_secondary);
    ui.horizontal_wrapped(|ui| {
        for pal in PALETTES {
            if ui.button(pal.name).clicked() {
                state.colors = pal.to_color_set();
                dirty = true;
            }
        }
    });

    if dirty {
        state.frame_dirty = true;
        history.commit(state);
    }
}

fn draw_tab_presets(
    ui: &mut Ui,
    state: &mut AppState,
    history: &mut HistoryManager,
    presets: &[SavedPreset],
    scratch: &mut UiScratch,
    actions: &mut UiActions,
    now_sec: f64,
) {
    let p = palette(state.dark_theme);

    section_heading(ui, "8 COMBOS DE FÁBRICA (1 CLIC)", p.text_secondary);
    for combo in COMBO_PRESETS {
        ui.horizontal(|ui| {
            if ui.button(combo.name).clicked() {
                state.apply_combo(combo);
                history.commit(state);
                state.show_toast(format!("Combo: {}", combo.name), now_sec);
            }
            ui.label(RichText::new(combo.tag).font(FontId::monospace(10.0)).color(p.text_muted));
        });
    }

    ui.add_space(8.0);
    section_heading(ui, "MIS ESTILOS GUARDADOS", p.text_secondary);
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut scratch.preset_name_input).desired_width(150.0));
        if ui.button("Guardar").clicked() {
            actions.save_preset_name = Some(scratch.preset_name_input.clone());
        }
        if ui.button("Export JSON").clicked() {
            actions.export_presets_json = true;
        }
    });

    if presets.is_empty() {
        ui.label(RichText::new("Aún no hay estilos guardados.").color(p.text_muted));
    } else {
        for item in presets {
            ui.horizontal(|ui| {
                if ui.button(&item.name).clicked() {
                    state.apply_snapshot(&item.data);
                    history.commit(state);
                    state.show_toast(format!("Cargado: {}", item.name), now_sec);
                }
                if ui.button("X").clicked() {
                    actions.delete_preset_id = Some(item.id.clone());
                }
            });
        }
    }
}

fn draw_tab_export(ui: &mut Ui, state: &mut AppState, actions: &mut UiActions) {
    let p = palette(state.dark_theme);

    section_heading(ui, "ASPECTO & RESOLUCIÓN", p.text_secondary);
    ui.horizontal_wrapped(|ui| {
        for r in RatioKey::ALL {
            if chip_button(ui, r.label(), state.ratio == r, state.dark_theme).clicked() {
                state.ratio = r;
                state.text_dirty = true;
                state.frame_dirty = true;
            }
        }
    });
    ui.label(RichText::new(state.ratio.spec().desc).font(FontId::monospace(10.0)).color(p.text_muted));

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        for mode in [ExportResMode::R1080p, ExportResMode::R2k, ExportResMode::R4k] {
            if chip_button(ui, mode.label(), state.export_res_mode == mode, state.dark_theme).clicked() {
                state.export_res_mode = mode;
            }
        }
    });
    let (ew, eh) = state.ratio.export_dims(state.export_res_mode);
    ui.label(
        RichText::new(format!("Salida exacta: {ew} × {eh} px (PNG RGBA8)"))
            .font(FontId::monospace(10.5))
            .color(p.text_primary),
    );

    ui.add_space(10.0);
    section_heading(ui, "EXPORTAR IMAGEN (OFFSCREEN GPU)", p.text_secondary);
    if ui.add_sized([ui.available_width(), 38.0], egui::Button::new("GUARDAR PNG COMPLETO")).clicked() {
        actions.export_png = Some("full");
    }
    if ui.add_sized([ui.available_width(), 34.0], egui::Button::new("SOLO TEXTO (α transparente)")).clicked() {
        actions.export_png = Some("alpha");
    }
    if ui.add_sized([ui.available_width(), 34.0], egui::Button::new("SOLO FONDO")).clicked() {
        actions.export_png = Some("bg");
    }

    ui.add_space(8.0);
    ui.label(
        RichText::new("v1 Nativa Rust: exporta PNG directo desde GPU sin WebView. Export MP4 por hardware (MediaCodec) planificado para v2.")
            .font(FontId::monospace(9.5))
            .color(p.text_muted),
    );
}

fn section_heading(ui: &mut Ui, label: &str, color: Color32) {
    ui.label(
        RichText::new(label)
            .font(FontId::new(9.5, FontFamily::Name("pixel".into())))
            .color(color),
    );
}

fn chip_button(ui: &mut Ui, label: &str, active: bool, dark: bool) -> egui::Response {
    let p = palette(dark);
    let fill = if active { p.accent_mint } else { p.surface_tint };
    let ink = if active { p.active_ink } else { p.text_primary };
    let btn = egui::Button::new(RichText::new(label).font(FontId::monospace(10.5)).color(ink))
        .fill(fill)
        .stroke(Stroke::new(if active { 2.0 } else { 1.2 }, p.border_ink));
    ui.add(btn)
}

fn mm_slider(ui: &mut Ui, label: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>) -> bool {
    ui.horizontal(|ui| {
        ui.add_sized([102.0, 20.0], egui::Label::new(RichText::new(label).font(FontId::monospace(10.5))));
        ui.add(egui::Slider::new(value, range).max_decimals(2)).changed()
    })
    .inner
}

fn color_hex_row(ui: &mut Ui, label: &str, hex: &mut String) -> bool {
    let mut rgb = hex_to_rgb8(hex);
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.add_sized([102.0, 20.0], egui::Label::new(RichText::new(label).font(FontId::monospace(10.5))));
        if ui.color_edit_button_srgb(&mut rgb).changed() {
            *hex = rgb8_to_hex(rgb);
            changed = true;
        }
        if ui.add(egui::TextEdit::singleline(hex).desired_width(82.0)).changed() {
            changed = true;
        }
    });
    changed
}
