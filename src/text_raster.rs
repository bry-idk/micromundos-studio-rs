use ab_glyph::{Font, FontRef, PxScale, ScaleFont};

use crate::catalogs::{find_font, JETBRAINS_MONO_BYTES};
use crate::state::{TextAlignMode, TextState};

/// Pure-Rust equivalent of `src/core/textRasterizer.ts`.
/// Outputs an RGBA8 bitmap (white ink, alpha coverage) matching top-left UV origin.
pub struct TextRasterizer {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    mono_font: FontRef<'static>,
}

impl Default for TextRasterizer {
    fn default() -> Self {
        Self::new()
    }
}

impl TextRasterizer {
    pub fn new() -> Self {
        let mono_font = FontRef::try_from_slice(JETBRAINS_MONO_BYTES)
            .expect("embedded JetBrains Mono TTF must be valid");
        Self {
            width: 1,
            height: 1,
            pixels: vec![0, 0, 0, 0],
            mono_font,
        }
    }

    fn measure_tracked(font: &FontRef<'_>, scale: PxScale, s: &str, tracking_px: f32) -> f32 {
        if s.is_empty() {
            return 0.0;
        }
        let sf = font.as_scaled(scale);
        let mut w = 0.0f32;
        let mut count = 0usize;
        for ch in s.chars() {
            w += sf.h_advance(sf.glyph_id(ch));
            count += 1;
        }
        w + tracking_px * (count.saturating_sub(1) as f32)
    }

    fn wrap_lines(
        font: &FontRef<'_>,
        scale: PxScale,
        raw: &str,
        max_px_width: f32,
        tracking_px: f32,
    ) -> Vec<String> {
        let mut out = Vec::new();
        for line_raw in raw.split('\n') {
            if line_raw.trim().is_empty() {
                out.push(String::new());
                continue;
            }
            if Self::measure_tracked(font, scale, line_raw, tracking_px) <= max_px_width {
                out.push(line_raw.to_string());
                continue;
            }
            let mut line = String::new();
            for word in line_raw.split_whitespace() {
                let candidate = if line.is_empty() {
                    word.to_string()
                } else {
                    format!("{line} {word}")
                };
                if Self::measure_tracked(font, scale, &candidate, tracking_px) <= max_px_width
                    || line.is_empty()
                {
                    line = candidate;
                } else {
                    out.push(line);
                    line = word.to_string();
                }
            }
            if !line.is_empty() {
                out.push(line);
            }
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tracked(
        &mut self,
        font: &FontRef<'_>,
        scale: PxScale,
        s: &str,
        center_y: f32,
        tracking_px: f32,
        align: TextAlignMode,
        anchor_x: f32,
        anchor_y: f32,
        cos_r: f32,
        sin_r: f32,
    ) -> f32 {
        if s.is_empty() {
            return 0.0;
        }
        let sf = font.as_scaled(scale);
        let total_w = Self::measure_tracked(font, scale, s, tracking_px);
        let mut cur_x = match align {
            TextAlignMode::Left => 0.0,
            TextAlignMode::Center => -total_w * 0.5,
            TextAlignMode::Right => -total_w,
        };
        let baseline_y = center_y + (sf.ascent() + sf.descent()) * 0.5;
        let w_i = self.width as i32;
        let h_i = self.height as i32;
        let rotate = sin_r.abs() > 1e-4;

        for ch in s.chars() {
            let gid = sf.glyph_id(ch);
            let adv = sf.h_advance(gid);
            let glyph = gid.with_scale_and_position(scale, ab_glyph::point(cur_x, baseline_y));
            if let Some(outlined) = font.outline_glyph(glyph) {
                let bounds = outlined.px_bounds();
                outlined.draw(|gx, gy, cov| {
                    if cov <= 0.002 {
                        return;
                    }
                    let lx = bounds.min.x + gx as f32;
                    let ly = bounds.min.y + gy as f32;
                    let (px_f, py_f) = if rotate {
                        (
                            anchor_x + lx * cos_r - ly * sin_r,
                            anchor_y + lx * sin_r + ly * cos_r,
                        )
                    } else {
                        (anchor_x + lx, anchor_y + ly)
                    };
                    // Bilinear splat for crisp rotated strokes
                    let px = px_f.round() as i32;
                    let py = py_f.round() as i32;
                    if px >= 0 && py >= 0 && px < w_i && py < h_i {
                        let idx = ((py as usize) * (self.width as usize) + (px as usize)) * 4;
                        let a_new = (cov.clamp(0.0, 1.0) * 255.0).round() as u8;
                        let a_prev = self.pixels[idx + 3];
                        let a_out = a_prev.max(a_new);
                        self.pixels[idx] = 255;
                        self.pixels[idx + 1] = 255;
                        self.pixels[idx + 2] = 255;
                        self.pixels[idx + 3] = a_out;
                    }
                });
            }
            cur_x += adv + tracking_px;
        }
        total_w
    }

    pub fn rasterize(&mut self, text: &mut TextState, width: u32, height: u32) {
        let w = width.max(1);
        let h = height.max(1);
        if self.width != w || self.height != h {
            self.width = w;
            self.height = h;
            self.pixels.resize((w as usize) * (h as usize) * 4, 0);
        }
        self.pixels.fill(0);

        if !text.enabled {
            return;
        }

        let wf = w as f32;
        let hf = h as f32;
        let min_dim = wf.min(hf);
        let anchor_x = wf * text.pos_x;
        let anchor_y = hf * text.pos_y;
        let max_px_width = wf * (text.max_width / 100.0).clamp(0.25, 0.96);

        let fmt = |s: &str| {
            if text.uppercase {
                s.to_uppercase()
            } else {
                s.to_string()
            }
        };

        let kicker_str = if text.kicker_enabled {
            fmt(text.kicker.trim()).to_uppercase()
        } else {
            String::new()
        };
        let title_raw = if text.title_enabled {
            fmt(&text.title)
        } else {
            String::new()
        };
        let sub_str = if text.sub_enabled {
            fmt(text.sub.trim())
        } else {
            String::new()
        };

        let sec_mul = text.size.clamp(0.75, 1.45) * text.secondary_scale;
        let kicker_size = (min_dim * 0.024 * sec_mul).max(6.0);
        let main_size = (min_dim * 0.11 * text.size).max(10.0);
        let sub_size = (min_dim * 0.026 * sec_mul).max(6.0);
        let line_step = main_size * text.line_height;
        let gap_px = min_dim * 0.018 * text.gap;

        let font_meta = find_font(&text.font);
        let main_font = FontRef::try_from_slice(font_meta.bytes)
            .unwrap_or_else(|_| self.mono_font.clone());
        let mono_font = self.mono_font.clone();

        let main_scale = PxScale::from(main_size);
        let kicker_scale = PxScale::from(kicker_size);
        let sub_scale = PxScale::from(sub_size);
        let main_tracking = main_size * text.tracking;

        let title_lines = if !title_raw.is_empty() {
            Self::wrap_lines(&main_font, main_scale, &title_raw, max_px_width, main_tracking)
        } else {
            Vec::new()
        };

        let kicker_h = if !kicker_str.is_empty() { kicker_size * 1.25 } else { 0.0 };
        let title_h = (title_lines.len() as f32) * line_step;
        let sub_h = if !sub_str.is_empty() { sub_size * 1.25 } else { 0.0 };

        let mut total_h = title_h;
        if kicker_h > 0.0 {
            total_h += kicker_h + if title_h > 0.0 || sub_h > 0.0 { gap_px } else { 0.0 };
        }
        if sub_h > 0.0 {
            total_h += sub_h + if title_h > 0.0 { gap_px } else { 0.0 };
        }

        let rad = text.rotation.to_radians();
        let cos_r = rad.cos();
        let sin_r = rad.sin();
        let mut max_w = 0.0f32;
        let mut cursor_y = -total_h * 0.5;

        if !kicker_str.is_empty() {
            max_w = max_w.max(self.draw_tracked(
                &mono_font,
                kicker_scale,
                &kicker_str,
                cursor_y + kicker_h * 0.5,
                kicker_size * 0.16,
                text.align,
                anchor_x,
                anchor_y,
                cos_r,
                sin_r,
            ));
            cursor_y += kicker_h + if title_h > 0.0 || sub_h > 0.0 { gap_px } else { 0.0 };
        }

        if !title_lines.is_empty() {
            for line in &title_lines {
                max_w = max_w.max(self.draw_tracked(
                    &main_font,
                    main_scale,
                    line,
                    cursor_y + line_step * 0.5,
                    main_tracking,
                    text.align,
                    anchor_x,
                    anchor_y,
                    cos_r,
                    sin_r,
                ));
                cursor_y += line_step;
            }
            if sub_h > 0.0 {
                cursor_y += gap_px;
            }
        }

        if !sub_str.is_empty() {
            max_w = max_w.max(self.draw_tracked(
                &mono_font,
                sub_scale,
                &sub_str,
                cursor_y + sub_h * 0.5,
                sub_size * 0.06,
                text.align,
                anchor_x,
                anchor_y,
                cos_r,
                sin_r,
            ));
        }

        let pad_x = min_dim * 0.055;
        let pad_y = min_dim * 0.042;
        let box_w = (max_w + pad_x * 2.0).min(wf * 0.94);
        let box_h = (total_h.max(min_dim * 0.08) + pad_y * 2.0).min(hf * 0.88);
        let local_cx = match text.align {
            TextAlignMode::Left => max_w * 0.5,
            TextAlignMode::Center => 0.0,
            TextAlignMode::Right => -max_w * 0.5,
        };
        let box_cx = anchor_x + local_cx * cos_r;
        let box_cy = anchor_y + local_cx * sin_r;
        text.bounds = [
            box_cx / wf,
            box_cy / hf,
            (box_w * 0.5) / wf,
            (box_h * 0.5) / hf,
        ];
    }
}
