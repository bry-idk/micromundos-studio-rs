use serde::{Deserialize, Serialize};

use crate::colors::ColorSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RatioKey {
    #[serde(rename = "16:9")]
    R16x9,
    #[serde(rename = "9:16")]
    R9x16,
    #[serde(rename = "4:5")]
    R4x5,
    #[serde(rename = "1:1")]
    R1x1,
    #[serde(rename = "21:9")]
    R21x9,
}

impl RatioKey {
    pub const ALL: [RatioKey; 5] = [
        Self::R16x9,
        Self::R9x16,
        Self::R4x5,
        Self::R1x1,
        Self::R21x9,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::R16x9 => "16:9",
            Self::R9x16 => "9:16",
            Self::R4x5 => "4:5",
            Self::R1x1 => "1:1",
            Self::R21x9 => "21:9",
        }
    }

    pub fn file_slug(self) -> &'static str {
        match self {
            Self::R16x9 => "16x9",
            Self::R9x16 => "9x16",
            Self::R4x5 => "4x5",
            Self::R1x1 => "1x1",
            Self::R21x9 => "21x9",
        }
    }

    pub fn spec(self) -> RatioSpec {
        match self {
            Self::R16x9 => RatioSpec { w4k: 3840, h4k: 2160, w2k: 2560, h2k: 1440, w1080: 1920, h1080: 1080, aspect: 16.0 / 9.0, desc: "Horizontal • YouTube / Web" },
            Self::R9x16 => RatioSpec { w4k: 2160, h4k: 3840, w2k: 1440, h2k: 2560, w1080: 1080, h1080: 1920, aspect: 9.0 / 16.0, desc: "Vertical • Reels / TikTok / Shorts" },
            Self::R4x5 => RatioSpec { w4k: 2880, h4k: 3600, w2k: 2048, h2k: 2560, w1080: 1080, h1080: 1350, aspect: 4.0 / 5.0, desc: "Retrato • Feed / Portadas" },
            Self::R1x1 => RatioSpec { w4k: 2880, h4k: 2880, w2k: 2048, h2k: 2048, w1080: 1080, h1080: 1080, aspect: 1.0, desc: "Cuadrado • Carruseles / Cover Art" },
            Self::R21x9 => RatioSpec { w4k: 3840, h4k: 1646, w2k: 2560, h2k: 1098, w1080: 1920, h1080: 822, aspect: 21.0 / 9.0, desc: "Ultrawide • Banners / Cine" },
        }
    }

    pub fn export_dims(self, mode: ExportResMode) -> (u32, u32) {
        let s = self.spec();
        match mode {
            ExportResMode::R1080p => (s.w1080, s.h1080),
            ExportResMode::R2k => (s.w2k, s.h2k),
            ExportResMode::R4k => (s.w4k, s.h4k),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RatioSpec {
    pub w4k: u32,
    pub h4k: u32,
    pub w2k: u32,
    pub h2k: u32,
    pub w1080: u32,
    pub h1080: u32,
    pub aspect: f32,
    pub desc: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExportResMode {
    #[serde(rename = "1080p")]
    R1080p,
    #[serde(rename = "2k")]
    R2k,
    #[serde(rename = "4k")]
    R4k,
}

impl ExportResMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::R1080p => "1080p",
            Self::R2k => "2K",
            Self::R4k => "4K*",
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::R1080p => "1080p",
            Self::R2k => "2k",
            Self::R4k => "4k",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderCategory {
    All,
    Smooth,
    Retro,
    Glass,
    New,
}

impl ShaderCategory {
    pub const ALL: [ShaderCategory; 5] = [
        Self::All,
        Self::Smooth,
        Self::Retro,
        Self::Glass,
        Self::New,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Todos",
            Self::Smooth => "Smooth",
            Self::Retro => "Retro",
            Self::Glass => "Glass",
            Self::New => "Nuevos",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ShaderMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub num: &'static str,
    pub categories: &'static [ShaderCategory],
    pub high_freq: bool,
    pub is_new: bool,
    pub wgsl: &'static str,
}

pub const SHADERS: &[ShaderMeta] = &[
    ShaderMeta { id: "caustics",     name: "Caustics",     num: "01", categories: &[ShaderCategory::Glass, ShaderCategory::Smooth],  high_freq: false, is_new: false, wgsl: include_str!("../shaders/bg/caustics.wgsl") },
    ShaderMeta { id: "clean",        name: "Clean",        num: "02", categories: &[ShaderCategory::Smooth],                         high_freq: false, is_new: false, wgsl: include_str!("../shaders/bg/clean.wgsl") },
    ShaderMeta { id: "grain",        name: "Grain",        num: "03", categories: &[ShaderCategory::Smooth, ShaderCategory::Retro],  high_freq: false, is_new: false, wgsl: include_str!("../shaders/bg/grain.wgsl") },
    ShaderMeta { id: "dither",       name: "Dither",       num: "04", categories: &[ShaderCategory::Retro],                          high_freq: true,  is_new: false, wgsl: include_str!("../shaders/bg/dither.wgsl") },
    ShaderMeta { id: "halftone",     name: "Halftone",     num: "05", categories: &[ShaderCategory::Retro],                          high_freq: true,  is_new: false, wgsl: include_str!("../shaders/bg/halftone.wgsl") },
    ShaderMeta { id: "smoke",        name: "Smoke",        num: "06", categories: &[ShaderCategory::Smooth],                         high_freq: false, is_new: false, wgsl: include_str!("../shaders/bg/smoke.wgsl") },
    ShaderMeta { id: "ribbed",       name: "Ribbed Glass", num: "07", categories: &[ShaderCategory::Glass],                          high_freq: false, is_new: false, wgsl: include_str!("../shaders/bg/ribbed.wgsl") },
    ShaderMeta { id: "silk",         name: "Silk",         num: "08", categories: &[ShaderCategory::Smooth],                         high_freq: false, is_new: false, wgsl: include_str!("../shaders/bg/silk.wgsl") },
    ShaderMeta { id: "pixel",        name: "Pixel",        num: "09", categories: &[ShaderCategory::Retro],                          high_freq: true,  is_new: false, wgsl: include_str!("../shaders/bg/pixel.wgsl") },
    ShaderMeta { id: "liquidmetal",  name: "Liquid Metal", num: "10", categories: &[ShaderCategory::Glass],                          high_freq: true,  is_new: false, wgsl: include_str!("../shaders/bg/liquidmetal.wgsl") },
    ShaderMeta { id: "thread",       name: "Thread",       num: "11", categories: &[ShaderCategory::Retro, ShaderCategory::Smooth],  high_freq: false, is_new: false, wgsl: include_str!("../shaders/bg/thread.wgsl") },
    ShaderMeta { id: "contour",      name: "Contour",      num: "12", categories: &[ShaderCategory::Retro],                          high_freq: true,  is_new: false, wgsl: include_str!("../shaders/bg/contour.wgsl") },
    ShaderMeta { id: "prism",        name: "Prism",        num: "13", categories: &[ShaderCategory::Glass],                          high_freq: false, is_new: false, wgsl: include_str!("../shaders/bg/prism.wgsl") },
    ShaderMeta { id: "auroraglass",  name: "Aurora Glass", num: "14", categories: &[ShaderCategory::Glass, ShaderCategory::Smooth],  high_freq: false, is_new: false, wgsl: include_str!("../shaders/bg/auroraglass.wgsl") },
    ShaderMeta { id: "meshgradient", name: "Mesh Glow",    num: "15", categories: &[ShaderCategory::Smooth, ShaderCategory::New],    high_freq: false, is_new: true,  wgsl: include_str!("../shaders/bg/meshgradient.wgsl") },
    ShaderMeta { id: "nebula",       name: "Nebula",       num: "16", categories: &[ShaderCategory::Smooth, ShaderCategory::New],    high_freq: false, is_new: true,  wgsl: include_str!("../shaders/bg/nebula.wgsl") },
    ShaderMeta { id: "kineticgrid",  name: "Cyber Grid",   num: "17", categories: &[ShaderCategory::Retro, ShaderCategory::New],     high_freq: true,  is_new: true,  wgsl: include_str!("../shaders/bg/kineticgrid.wgsl") },
    ShaderMeta { id: "chromefluid",  name: "Chrome Fluid", num: "18", categories: &[ShaderCategory::Glass, ShaderCategory::New],     high_freq: false, is_new: true,  wgsl: include_str!("../shaders/bg/chromefluid.wgsl") },
];

pub fn find_shader(id: &str) -> &'static ShaderMeta {
    SHADERS.iter().find(|s| s.id == id).unwrap_or(&SHADERS[0])
}

pub const BLOOM_WGSL: &str = include_str!("../shaders/bloom.wgsl");
pub const TEXT_BLUR_WGSL: &str = include_str!("../shaders/text_blur.wgsl");
pub const COMPOSITE_WGSL: &str = include_str!("../shaders/composite.wgsl");

#[derive(Debug, Clone, Copy)]
pub struct TextShaderMeta {
    pub id: i32,
    pub name: &'static str,
}

pub const TEXT_SHADERS: &[TextShaderMeta] = &[
    TextShaderMeta { id: 0, name: "Editorial Pro" },
    TextShaderMeta { id: 1, name: "Cromo 3D" },
    TextShaderMeta { id: 2, name: "Cristal 3D" },
    TextShaderMeta { id: 3, name: "Holo Prisma" },
    TextShaderMeta { id: 4, name: "Extrusión 3D" },
    TextShaderMeta { id: 5, name: "Metal Fundido" },
    TextShaderMeta { id: 6, name: "Neón Gas" },
    TextShaderMeta { id: 7, name: "Dispersión RGB" },
    TextShaderMeta { id: 8, name: "Risografía" },
    TextShaderMeta { id: 9, name: "Glitch CRT" },
];

#[derive(Debug, Clone, Copy)]
pub struct PalettePreset {
    pub name: &'static str,
    pub bg: &'static str,
    pub c1: &'static str,
    pub c2: &'static str,
    pub c3: &'static str,
}

impl PalettePreset {
    pub fn to_color_set(self) -> ColorSet {
        ColorSet {
            bg: self.bg.to_string(),
            c1: self.c1.to_string(),
            c2: self.c2.to_string(),
            c3: self.c3.to_string(),
        }
    }
}

pub const PALETTES: &[PalettePreset] = &[
    PalettePreset { name: "Mint Lab",     bg: "#04120F", c1: "#0B5D4B", c2: "#00C49A", c3: "#7CFFE0" },
    PalettePreset { name: "Cyan Lab",     bg: "#030A0E", c1: "#074C66", c2: "#00B8D9", c3: "#5EEAD4" },
    PalettePreset { name: "Spectrum",     bg: "#050508", c1: "#7C3AED", c2: "#EC4899", c3: "#FF6B00" },
    PalettePreset { name: "Ember",        bg: "#060303", c1: "#991B1B", c2: "#EA580C", c3: "#FBBF24" },
    PalettePreset { name: "Aurora",       bg: "#040812", c1: "#312E81", c2: "#10B981", c3: "#22D3EE" },
    PalettePreset { name: "Chrome Acid",  bg: "#05090B", c1: "#155E75", c2: "#06B6D4", c3: "#A3E635" },
    PalettePreset { name: "Arctic Pearl", bg: "#081822", c1: "#0E7490", c2: "#67E8F9", c3: "#E0F2FE" },
    PalettePreset { name: "Mono Ink",     bg: "#060709", c1: "#272C36", c2: "#8A96A8", c3: "#F4F7FC" },
];

#[derive(Debug, Clone, Copy)]
pub struct FontMeta {
    pub name: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub bytes: &'static [u8],
}

pub const FONTS: &[FontMeta] = &[
    FontMeta { name: "Syne",                label: "Syne (Ultra Display)",       group: "Display",   bytes: include_bytes!("../assets/fonts/syne_extrabold.ttf") },
    FontMeta { name: "Unbounded",           label: "Unbounded (Neo Geometric)",  group: "Display",   bytes: include_bytes!("../assets/fonts/unbounded_extrabold.ttf") },
    FontMeta { name: "Bricolage Grotesque", label: "Bricolage Grotesque",        group: "Display",   bytes: include_bytes!("../assets/fonts/bricolage_grotesque_extrabold.ttf") },
    FontMeta { name: "Archivo Black",       label: "Archivo Black",              group: "Display",   bytes: include_bytes!("../assets/fonts/archivo_black.ttf") },
    FontMeta { name: "Anton",               label: "Anton (Póster Bold)",        group: "Display",   bytes: include_bytes!("../assets/fonts/anton.ttf") },
    FontMeta { name: "Bebas Neue",          label: "Bebas Neue",                 group: "Display",   bytes: include_bytes!("../assets/fonts/bebas_neue.ttf") },
    FontMeta { name: "Bodoni Moda",         label: "Bodoni Moda (Alta Moda)",    group: "Editorial", bytes: include_bytes!("../assets/fonts/bodoni_moda_extrabold.ttf") },
    FontMeta { name: "Space Grotesk",       label: "Space Grotesk",              group: "Tech",      bytes: include_bytes!("../assets/fonts/space_grotesk_bold.ttf") },
    FontMeta { name: "Orbitron",            label: "Orbitron (Sci-Fi)",          group: "Tech",      bytes: include_bytes!("../assets/fonts/orbitron_black.ttf") },
    FontMeta { name: "JetBrains Mono",      label: "JetBrains Mono",             group: "Tech",      bytes: include_bytes!("../assets/fonts/jetbrains_mono_semibold.ttf") },
    FontMeta { name: "Silkscreen",          label: "Silkscreen (Pixel Art)",     group: "Pixel",     bytes: include_bytes!("../assets/fonts/silkscreen_bold.ttf") },
];

pub const JETBRAINS_MONO_BYTES: &[u8] = include_bytes!("../assets/fonts/jetbrains_mono_semibold.ttf");
pub const SILKSCREEN_BYTES: &[u8] = include_bytes!("../assets/fonts/silkscreen_bold.ttf");

pub fn find_font(name: &str) -> &'static FontMeta {
    FONTS.iter().find(|f| f.name == name).unwrap_or(&FONTS[0])
}

#[derive(Debug, Clone, Copy)]
pub struct ComboPreset {
    pub name: &'static str,
    pub tag: &'static str,
    pub bg: &'static str,
    pub c1: &'static str,
    pub c2: &'static str,
    pub c3: &'static str,
    pub shader_id: &'static str,
    pub bloom: f32,
    pub sharpen: Option<f32>,
    pub contrast: f32,
    pub saturation: Option<f32>,
    pub aberration: Option<f32>,
    pub grain: Option<f32>,
    pub text_shader: i32,
    pub font: &'static str,
    pub text_color: &'static str,
    pub text_accent: &'static str,
    pub kicker: &'static str,
    pub title: &'static str,
    pub sub: &'static str,
    pub shadow_mode: i32,
    pub shadow_dist: Option<f32>,
    pub shadow_angle: Option<f32>,
    pub protect_mode: i32,
    pub protect_amount: f32,
    pub glass_opacity: Option<f32>,
}

pub const COMBO_PRESETS: &[ComboPreset] = &[
    ComboPreset {
        name: "Mint Blueprint", tag: "Cyber Grid · Neón Gas",
        bg: "#04120F", c1: "#0B5D4B", c2: "#00C49A", c3: "#7CFFE0",
        shader_id: "kineticgrid", bloom: 0.68, sharpen: None, contrast: 1.12, saturation: Some(1.14), aberration: Some(0.14), grain: Some(0.03),
        text_shader: 6, font: "Orbitron", text_color: "#F2FCF8", text_accent: "#2AF5C5",
        kicker: "RUST // WGPU", title: "MINT\nSTUDIO", sub: "NATIVO EN ANDROID · WGSL",
        shadow_mode: 4, shadow_dist: None, shadow_angle: None, protect_mode: 1, protect_amount: 0.55, glass_opacity: None,
    },
    ComboPreset {
        name: "Chrome Fluid", tag: "Liquid · Cromo 3D",
        bg: "#04090D", c1: "#155E75", c2: "#22D3EE", c3: "#F0F9FF",
        shader_id: "chromefluid", bloom: 0.65, sharpen: Some(0.45), contrast: 1.14, saturation: Some(1.05), aberration: Some(0.14), grain: None,
        text_shader: 1, font: "Syne", text_color: "#FFFFFF", text_accent: "#00F0FF",
        kicker: "RENDER 2K", title: "LIQUID\nCHROME", sub: "REFLEJOS ÓPTICOS EN TIEMPO REAL",
        shadow_mode: 1, shadow_dist: None, shadow_angle: None, protect_mode: 1, protect_amount: 0.48, glass_opacity: None,
    },
    ComboPreset {
        name: "Glass Reels", tag: "Mesh Glow · Cristal 3D",
        bg: "#06131C", c1: "#0E7490", c2: "#38BDF8", c3: "#5EEAD4",
        shader_id: "meshgradient", bloom: 0.50, sharpen: None, contrast: 1.04, saturation: Some(1.18), aberration: None, grain: Some(0.04),
        text_shader: 2, font: "Unbounded", text_color: "#FFFFFF", text_accent: "#67E8F9",
        kicker: "REELS EDITION", title: "GLASS\nTYPE", sub: "DESENFOQUE REAL EN GPU",
        shadow_mode: 2, shadow_dist: None, shadow_angle: None, protect_mode: 2, protect_amount: 0.72, glass_opacity: Some(0.42),
    },
    ComboPreset {
        name: "Editorial Vogue", tag: "Silk · Editorial Pro",
        bg: "#07090C", c1: "#1E293B", c2: "#64748B", c3: "#E2E8F0",
        shader_id: "silk", bloom: 0.32, sharpen: None, contrast: 1.08, saturation: Some(0.92), aberration: None, grain: Some(0.06),
        text_shader: 0, font: "Bodoni Moda", text_color: "#F8FAFC", text_accent: "#38BDF8",
        kicker: "ISSUE 09", title: "SILENCE\nIN MOTION", sub: "EDITORIAL DIGITAL CONTEMPORÁNEO",
        shadow_mode: 2, shadow_dist: None, shadow_angle: None, protect_mode: 1, protect_amount: 0.45, glass_opacity: None,
    },
    ComboPreset {
        name: "Cosmic Nebula", tag: "Nebula · Holo Prisma",
        bg: "#030612", c1: "#312E81", c2: "#0891B2", c3: "#67E8F9",
        shader_id: "nebula", bloom: 0.85, sharpen: None, contrast: 1.12, saturation: Some(1.22), aberration: Some(0.18), grain: Some(0.04),
        text_shader: 3, font: "Bricolage Grotesque", text_color: "#FFFFFF", text_accent: "#00F0FF",
        kicker: "DEEP SPACE", title: "NUEVO\nHORIZONTE", sub: "SIMULACIÓN PROCEDURAL",
        shadow_mode: 4, shadow_dist: None, shadow_angle: None, protect_mode: 1, protect_amount: 0.50, glass_opacity: None,
    },
    ComboPreset {
        name: "Retro Riso", tag: "Halftone · Risografía",
        bg: "#081014", c1: "#0F766E", c2: "#F43F5E", c3: "#FDE047",
        shader_id: "halftone", bloom: 0.25, sharpen: None, contrast: 1.10, saturation: Some(1.12), aberration: None, grain: Some(0.08),
        text_shader: 8, font: "Archivo Black", text_color: "#F8FAFC", text_accent: "#00F0FF",
        kicker: "PRINT LAB", title: "TINTA\nDIGITAL", sub: "TRAMA BAYER + SEMITONO",
        shadow_mode: 3, shadow_dist: Some(0.012), shadow_angle: Some(45.0), protect_mode: 3, protect_amount: 0.65, glass_opacity: None,
    },
    ComboPreset {
        name: "CRT Signal", tag: "Dither · Glitch CRT",
        bg: "#02080B", c1: "#004E64", c2: "#00A8C6", c3: "#A5F3FC",
        shader_id: "dither", bloom: 0.58, sharpen: None, contrast: 1.18, saturation: None, aberration: Some(0.30), grain: Some(0.06),
        text_shader: 9, font: "Silkscreen", text_color: "#E6FAFF", text_accent: "#00F0FF",
        kicker: "SIGNAL // 60HZ", title: "SYSTEM\nONLINE", sub: "TRANSMISIÓN ACTIVA",
        shadow_mode: 4, shadow_dist: None, shadow_angle: None, protect_mode: 3, protect_amount: 0.55, glass_opacity: None,
    },
    ComboPreset {
        name: "Ember Cinema", tag: "Smoke · Extrusión 3D",
        bg: "#080303", c1: "#7F1D1D", c2: "#EA580C", c3: "#FCD34D",
        shader_id: "smoke", bloom: 0.72, sharpen: None, contrast: 1.15, saturation: Some(1.10), aberration: None, grain: Some(0.07),
        text_shader: 4, font: "Anton", text_color: "#FFFBEB", text_accent: "#F97316",
        kicker: "PREMIERE 2026", title: "FUEGO\nEN VIVO", sub: "VOLUMETRÍA EN TIEMPO REAL",
        shadow_mode: 2, shadow_dist: None, shadow_angle: Some(120.0), protect_mode: 1, protect_amount: 0.52, glass_opacity: None,
    },
];
