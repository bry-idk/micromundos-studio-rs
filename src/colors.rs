use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColorSet {
    pub bg: String,
    pub c1: String,
    pub c2: String,
    pub c3: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarmonyMode {
    Analogous,
    Complementary,
    Triadic,
    Monochromatic,
}

impl HarmonyMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Analogous => "Análoga",
            Self::Complementary => "Complem.",
            Self::Triadic => "Triádica",
            Self::Monochromatic => "Mono",
        }
    }
}

pub fn hex_to_vec3(hex: &str) -> [f32; 3] {
    let clean = hex.trim().trim_start_matches('#');
    let full: String = if clean.len() == 3 {
        clean.chars().flat_map(|c| [c, c]).collect()
    } else {
        format!("{:0<6}", clean).chars().take(6).collect()
    };
    let n = u32::from_str_radix(&full, 16).unwrap_or(0);
    [
        ((n >> 16) & 255) as f32 / 255.0,
        ((n >> 8) & 255) as f32 / 255.0,
        (n & 255) as f32 / 255.0,
    ]
}

pub fn hex_to_rgb8(hex: &str) -> [u8; 3] {
    let v = hex_to_vec3(hex);
    [
        (v[0].clamp(0.0, 1.0) * 255.0).round() as u8,
        (v[1].clamp(0.0, 1.0) * 255.0).round() as u8,
        (v[2].clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

pub fn rgb8_to_hex(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}

pub fn hsl_to_hex(h: f32, s: f32, l: f32) -> String {
    let hue = ((h % 360.0) + 360.0) % 360.0;
    let sat = s.clamp(0.0, 100.0) / 100.0;
    let lig = l.clamp(0.0, 100.0) / 100.0;
    let a = sat * lig.min(1.0 - lig);
    let f = |n: f32| -> u8 {
        let k = (n + hue / 30.0) % 12.0;
        let c = lig - a * (k - 3.0).min(9.0 - k).min(1.0).max(-1.0);
        (c * 255.0).round().clamp(0.0, 255.0) as u8
    };
    rgb8_to_hex([f(0.0), f(8.0), f(4.0)])
}

pub fn hex_to_hsl(hex: &str) -> (f32, f32, f32) {
    let [r, g, b] = hex_to_vec3(hex);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) * 0.5;
    if (max - min).abs() < 1e-6 {
        return (0.0, 0.0, l * 100.0);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if (max - r).abs() < 1e-6 {
        ((g - b) / d + if g < b { 6.0 } else { 0.0 }) * 60.0
    } else if (max - g).abs() < 1e-6 {
        ((b - r) / d + 2.0) * 60.0
    } else {
        ((r - g) / d + 4.0) * 60.0
    };
    (h, s * 100.0, l * 100.0)
}

pub fn generate_harmony_palette(mode: HarmonyMode, base_hue: f32) -> ColorSet {
    let h = base_hue;
    match mode {
        HarmonyMode::Analogous => ColorSet {
            bg: hsl_to_hex(h - 15.0, 58.0, 5.0),
            c1: hsl_to_hex(h - 24.0, 72.0, 26.0),
            c2: hsl_to_hex(h + 8.0, 92.0, 48.0),
            c3: hsl_to_hex(h + 34.0, 88.0, 72.0),
        },
        HarmonyMode::Complementary => ColorSet {
            bg: hsl_to_hex(h, 52.0, 4.0),
            c1: hsl_to_hex(h, 76.0, 28.0),
            c2: hsl_to_hex(h + 180.0, 88.0, 52.0),
            c3: hsl_to_hex(h + 170.0, 92.0, 74.0),
        },
        HarmonyMode::Triadic => ColorSet {
            bg: hsl_to_hex(h, 48.0, 4.0),
            c1: hsl_to_hex(h, 78.0, 34.0),
            c2: hsl_to_hex(h + 120.0, 85.0, 50.0),
            c3: hsl_to_hex(h + 240.0, 92.0, 68.0),
        },
        HarmonyMode::Monochromatic => ColorSet {
            bg: hsl_to_hex(h, 55.0, 4.0),
            c1: hsl_to_hex(h, 68.0, 22.0),
            c2: hsl_to_hex(h, 88.0, 46.0),
            c3: hsl_to_hex(h, 90.0, 82.0),
        },
    }
}

pub fn rotate_colors(colors: &ColorSet) -> ColorSet {
    ColorSet {
        bg: colors.bg.clone(),
        c1: colors.c2.clone(),
        c2: colors.c3.clone(),
        c3: colors.c1.clone(),
    }
}

pub fn invert_palette_luminance(colors: &ColorSet) -> ColorSet {
    let flip = |hex: &str| {
        let (h, s, l) = hex_to_hsl(hex);
        hsl_to_hex(h, (s * 0.85).max(12.0), (100.0 - l).clamp(4.0, 96.0))
    };
    ColorSet {
        bg: flip(&colors.bg),
        c1: flip(&colors.c1),
        c2: flip(&colors.c2),
        c3: flip(&colors.c3),
    }
}
