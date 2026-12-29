# MICROMUNDOS STUDIO v3 — Native Rust Android APK

Versión **100% nativa en Rust** (sin WebView, sin JavaScript, sin Kotlin UI) de [**micromundos-studio**](https://github.com/bry-idk/micromundos-studio), construida sobre **`wgpu 30` (Vulkan / GLES3)**, **`egui 0.38`**, **`winit 0.30`** y **`android-native-activity`**.

## Qué incluye la v1

- **18 shaders de fondo WGSL** portados desde `micromundos-studio` a WGSL estándar (`naga`-validado en tests):
  `01 Caustics` · `02 Clean` · `03 Grain` · `04 Dither` · `05 Halftone` · `06 Smoke` · `07 Ribbed Glass` · `08 Silk` · `09 Pixel` · `10 Liquid Metal` · `11 Thread` · `12 Contour` · `13 Prism` · `14 Aurora Glass` · `15 Mesh Glow` · `16 Nebula` · `17 Cyber Grid` · `18 Chrome Fluid`
- **Pipeline GPU HDR Dual-Mip Bloom** (`rgba16float` con fallback automático a `rgba8unorm`), desenfoque de fondo real (**Cristal Esmerilado Real**) y pases dedicados de bevel/sombra.
- **10 shaders de tipografía GPU 3D**: Editorial Pro, Cromo 3D, Cristal 3D, Holo Prisma, Extrusión 3D, Metal Fundido, Neón Gas, Dispersión RGB, Risografía y Glitch CRT.
- **11 fuentes SIL-OFL embebidas offline** (1.1 MB total): `Syne`, `Unbounded`, `Bricolage Grotesque`, `Archivo Black`, `Anton`, `Bebas Neue`, `Bodoni Moda`, `Space Grotesk`, `Orbitron`, `JetBrains Mono`, `Silkscreen`.
- **Rasterizador de texto puro en Rust** (`ab_glyph`): kicker/título/subtítulo, tracking, auto-wrap, alineación, rotación y *bounds* exactos para cristal esmerilado.
- **UI responsive Mint Styleguide** (modo claro y oscuro) con soporte táctil: arrastre directo del texto con *snap* magnético al centro, guías (`OFF / SAFE / 3x3 / CTR`), onda táctil sobre el shader y vista previa fullscreen.
- **Color, armonías, combos y Undo/Redo** (30 pasos), 8 paletas y 8 combos de fábrica, estilos guardados en JSON (`presets.json`) y exportación JSON.
- **Exportación PNG offscreen directa desde GPU**: completo, solo texto (α transparente) y solo fondo en `1080p`, `2K` o `4K*` (guardado en `Pictures/Micromundos/`).

## Descargar el APK

Cada push a `main` ejecuta [`.github/workflows/android-apk.yml`](.github/workflows/android-apk.yml), valida los shaders y compila/firma **`micromundos-studio-v3-arm64.apk`** listo para instalar en Android (pestaña **Actions → Artifacts**).

## Desarrollo local (Linux / macOS / Windows)

```bash
# Validar shaders WGSL, fuentes y tests
cargo test --lib

# Ejecutar la app en escritorio
cargo run --release
```

## Compilar APK localmente

```bash
rustup target add aarch64-linux-android
cargo install cargo-apk
export ANDROID_NDK_ROOT="$ANDROID_HOME/ndk/27.2.12479018"
cargo apk build --release --target aarch64-linux-android
```

## Hoja de ruta v2

- Exportación de video **MP4 H.264/HEVC por hardware** (Android `MediaCodec` + `MediaMuxer` / render offline frame a frame).
- **Live Wallpaper** nativo (`WallpaperService`).
- Las 10 fuentes restantes para completar las 21 del estudio web.
- Gestos pinch-to-zoom y rotación con dos dedos sobre el texto.

## Licencia

MIT
