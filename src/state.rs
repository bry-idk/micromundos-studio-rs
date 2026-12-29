use serde::{Deserialize, Serialize};

use crate::catalogs::{ComboPreset, ExportResMode, RatioKey, ShaderCategory};
use crate::colors::ColorSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GuideMode {
    Off,
    Safe,
    Thirds,
    Center,
}

impl GuideMode {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Safe,
            Self::Safe => Self::Thirds,
            Self::Thirds => Self::Center,
            Self::Center => Self::Off,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "OFF",
            Self::Safe => "SAFE",
            Self::Thirds => "3x3",
            Self::Center => "CTR",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextAlignMode {
    #[serde(rename = "left")]
    Left,
    #[serde(rename = "center")]
    Center,
    #[serde(rename = "right")]
    Right,
}

impl TextAlignMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "Izq",
            Self::Center => "Ctr",
            Self::Right => "Der",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeckTab {
    Fondo,
    Texto,
    Color,
    Presets,
    Export,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextState {
    pub enabled: bool,
    pub shader: i32,
    pub intensity: f32,
    pub anim_speed: f32,
    pub kicker_enabled: bool,
    pub kicker: String,
    pub title_enabled: bool,
    pub title: String,
    pub sub_enabled: bool,
    pub sub: String,
    pub uppercase: bool,
    pub font: String,
    pub color: String,
    pub accent: String,
    pub align: TextAlignMode,
    pub size: f32,
    pub secondary_scale: f32,
    pub tracking: f32,
    pub line_height: f32,
    pub gap: f32,
    pub max_width: f32,
    pub rotation: f32,
    pub pos_x: f32,
    pub pos_y: f32,
    pub shadow_mode: i32,
    pub shadow_color: String,
    pub shadow_blur: f32,
    pub shadow_opacity: f32,
    pub shadow_angle: f32,
    pub shadow_dist: f32,
    pub protect_mode: i32,
    pub protect_amount: f32,
    pub glass_radius: f32,
    pub glass_opacity: f32,
    pub bounds: [f32; 4],
}

impl Default for TextState {
    fn default() -> Self {
        Self {
            enabled: true,
            shader: 1,
            intensity: 0.85,
            anim_speed: 1.0,
            kicker_enabled: true,
            kicker: "STYLEGUIDE // V3".to_string(),
            title_enabled: true,
            title: "MINT\nSTUDIO".to_string(),
            sub_enabled: true,
            sub: "RUST + WGPU NATIVO".to_string(),
            uppercase: false,
            font: "Syne".to_string(),
            color: "#F2FCF8".to_string(),
            accent: "#2AF5C5".to_string(),
            align: TextAlignMode::Center,
            size: 1.0,
            secondary_scale: 1.0,
            tracking: 0.04,
            line_height: 1.05,
            gap: 0.9,
            max_width: 88.0,
            rotation: 0.0,
            pos_x: 0.5,
            pos_y: 0.5,
            shadow_mode: 1,
            shadow_color: "#04120F".to_string(),
            shadow_blur: 0.45,
            shadow_opacity: 0.75,
            shadow_angle: 90.0,
            shadow_dist: 0.009,
            protect_mode: 1,
            protect_amount: 0.55,
            glass_radius: 0.028,
            glass_opacity: 0.52,
            bounds: [0.5, 0.5, 0.25, 0.12],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnapshotData {
    pub ratio: RatioKey,
    pub shader_id: String,
    pub seed: f32,
    pub sharpen: f32,
    pub speed: f32,
    pub scale: f32,
    pub warp: f32,
    pub detail: f32,
    pub bloom: f32,
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub vignette: f32,
    pub aberration: f32,
    pub grain: f32,
    pub linear_blend: bool,
    pub mouse_enabled: bool,
    pub colors: ColorSet,
    pub text: TextState,
}

#[derive(Debug, Clone)]
pub struct AppState {
    pub ratio: RatioKey,
    pub export_res_mode: ExportResMode,
    pub shader_id: String,
    pub shader_category: ShaderCategory,
    pub playing: bool,
    pub time: f32,
    pub seed: f32,
    pub sharpen: f32,
    pub speed: f32,
    pub scale: f32,
    pub warp: f32,
    pub detail: f32,
    pub bloom: f32,
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub vignette: f32,
    pub aberration: f32,
    pub grain: f32,
    pub linear_blend: bool,
    pub mouse_enabled: bool,
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub mouse_tx: f32,
    pub mouse_ty: f32,
    pub colors: ColorSet,
    pub text: TextState,
    pub guide_mode: GuideMode,
    pub text_only_transparent: bool,
    pub dark_theme: bool,
    pub fullscreen_preview: bool,
    pub active_tab: DeckTab,
    pub snap_v: bool,
    pub snap_h: bool,
    pub text_dirty: bool,
    pub frame_dirty: bool,
    pub backend_label: String,
    pub is_hdr: bool,
    pub last_compile_ms: u32,
    pub last_fps: f32,
    pub toast: Option<(String, f64)>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            ratio: RatioKey::R9x16,
            export_res_mode: ExportResMode::R1080p,
            shader_id: "caustics".to_string(),
            shader_category: ShaderCategory::All,
            playing: true,
            time: 0.0,
            seed: 0.0,
            sharpen: 0.35,
            speed: 1.0,
            scale: 1.0,
            warp: 1.0,
            detail: 0.62,
            bloom: 0.58,
            brightness: 1.05,
            contrast: 1.06,
            saturation: 1.08,
            vignette: 0.24,
            aberration: 0.12,
            grain: 0.04,
            linear_blend: true,
            mouse_enabled: true,
            mouse_x: 0.5,
            mouse_y: 0.5,
            mouse_tx: 0.5,
            mouse_ty: 0.5,
            colors: ColorSet {
                bg: "#04120F".to_string(),
                c1: "#0B5D4B".to_string(),
                c2: "#00C49A".to_string(),
                c3: "#7CFFE0".to_string(),
            },
            text: TextState::default(),
            guide_mode: GuideMode::Off,
            text_only_transparent: false,
            dark_theme: false,
            fullscreen_preview: false,
            active_tab: DeckTab::Fondo,
            snap_v: false,
            snap_h: false,
            text_dirty: true,
            frame_dirty: true,
            backend_label: "WGPU".to_string(),
            is_hdr: false,
            last_compile_ms: 0,
            last_fps: 60.0,
            toast: None,
        }
    }
}

impl AppState {
    pub fn snapshot(&self) -> SnapshotData {
        SnapshotData {
            ratio: self.ratio,
            shader_id: self.shader_id.clone(),
            seed: self.seed,
            sharpen: self.sharpen,
            speed: self.speed,
            scale: self.scale,
            warp: self.warp,
            detail: self.detail,
            bloom: self.bloom,
            brightness: self.brightness,
            contrast: self.contrast,
            saturation: self.saturation,
            vignette: self.vignette,
            aberration: self.aberration,
            grain: self.grain,
            linear_blend: self.linear_blend,
            mouse_enabled: self.mouse_enabled,
            colors: self.colors.clone(),
            text: self.text.clone(),
        }
    }

    pub fn apply_snapshot(&mut self, snap: &SnapshotData) {
        self.ratio = snap.ratio;
        self.shader_id = snap.shader_id.clone();
        self.seed = snap.seed;
        self.sharpen = snap.sharpen;
        self.speed = snap.speed;
        self.scale = snap.scale;
        self.warp = snap.warp;
        self.detail = snap.detail;
        self.bloom = snap.bloom;
        self.brightness = snap.brightness;
        self.contrast = snap.contrast;
        self.saturation = snap.saturation;
        self.vignette = snap.vignette;
        self.aberration = snap.aberration;
        self.grain = snap.grain;
        self.linear_blend = snap.linear_blend;
        self.mouse_enabled = snap.mouse_enabled;
        self.colors = snap.colors.clone();
        self.text = snap.text.clone();
        self.text_dirty = true;
        self.frame_dirty = true;
    }

    pub fn apply_combo(&mut self, combo: &ComboPreset) {
        self.shader_id = combo.shader_id.to_string();
        self.colors = ColorSet {
            bg: combo.bg.to_string(),
            c1: combo.c1.to_string(),
            c2: combo.c2.to_string(),
            c3: combo.c3.to_string(),
        };
        self.bloom = combo.bloom;
        if let Some(v) = combo.sharpen { self.sharpen = v; }
        self.contrast = combo.contrast;
        if let Some(v) = combo.saturation { self.saturation = v; }
        if let Some(v) = combo.aberration { self.aberration = v; }
        if let Some(v) = combo.grain { self.grain = v; }
        self.text.shader = combo.text_shader;
        self.text.font = combo.font.to_string();
        self.text.color = combo.text_color.to_string();
        self.text.accent = combo.text_accent.to_string();
        self.text.kicker = combo.kicker.to_string();
        self.text.title = combo.title.to_string();
        self.text.sub = combo.sub.to_string();
        self.text.shadow_mode = combo.shadow_mode;
        if let Some(v) = combo.shadow_dist { self.text.shadow_dist = v; }
        if let Some(v) = combo.shadow_angle { self.text.shadow_angle = v; }
        self.text.protect_mode = combo.protect_mode;
        self.text.protect_amount = combo.protect_amount;
        if let Some(v) = combo.glass_opacity { self.text.glass_opacity = v; }
        self.text_dirty = true;
        self.frame_dirty = true;
    }

    pub fn show_toast(&mut self, msg: impl Into<String>, now_sec: f64) {
        self.toast = Some((msg.into(), now_sec + 2.6));
    }
}

pub struct HistoryManager {
    undo_stack: Vec<String>,
    redo_stack: Vec<String>,
    last_serialized: String,
    max_size: usize,
}

impl Default for HistoryManager {
    fn default() -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_serialized: String::new(),
            max_size: 30,
        }
    }
}

impl HistoryManager {
    pub fn seed(&mut self, state: &AppState) {
        self.last_serialized = serde_json::to_string(&state.snapshot()).unwrap_or_default();
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    pub fn commit(&mut self, state: &AppState) {
        let ser = serde_json::to_string(&state.snapshot()).unwrap_or_default();
        if ser.is_empty() || ser == self.last_serialized {
            return;
        }
        if !self.last_serialized.is_empty() {
            self.undo_stack.push(std::mem::replace(&mut self.last_serialized, ser));
            if self.undo_stack.len() > self.max_size {
                self.undo_stack.remove(0);
            }
        } else {
            self.last_serialized = ser;
        }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self, state: &mut AppState) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        let cur = serde_json::to_string(&state.snapshot()).unwrap_or_default();
        self.redo_stack.push(cur);
        self.last_serialized = prev.clone();
        if let Ok(snap) = serde_json::from_str::<SnapshotData>(&prev) {
            state.apply_snapshot(&snap);
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self, state: &mut AppState) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        let cur = serde_json::to_string(&state.snapshot()).unwrap_or_default();
        self.undo_stack.push(cur);
        self.last_serialized = next.clone();
        if let Ok(snap) = serde_json::from_str::<SnapshotData>(&next) {
            state.apply_snapshot(&snap);
            true
        } else {
            false
        }
    }

    pub fn can_undo(&self) -> bool { !self.undo_stack.is_empty() }
    pub fn can_redo(&self) -> bool { !self.redo_stack.is_empty() }
}
