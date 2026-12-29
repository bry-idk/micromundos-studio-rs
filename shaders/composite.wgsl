struct VsOut {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
};

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> VsOut {
  let x = f32((idx & 1u) << 2u) - 1.0;
  let y = f32((idx & 2u) << 1u) - 1.0;
  var out: VsOut;
  out.pos = vec4f(x, y, 0.0, 1.0);
  out.uv = vec2f(x * 0.5 + 0.5, 0.5 - y * 0.5);
  return out;
}

// --- comp_helpers.wgsl ---
// Shared composite & post-FX helpers for Micromundos Studio v3 (vgpu)
struct CompUniforms {
  timeRes: vec4f,         // x: time, y: resX, z: resY, w: textTime
  post: vec4f,            // x: brightness, y: bloomAmt, z: sharpen, w: aberration
  grade: vec4f,           // x: contrast, y: saturation, z: vignette, w: grain
  textFlags: vec4f,       // x: enabled, y: intensity, z: shadowMode, w: protectMode
  textColor: vec4f,       // rgb
  textAccent: vec4f,      // rgb
  shadowColor: vec4f,     // rgb, a: opacity
  shadowParams: vec4f,    // xy: offsetUV, z: protectAmt, w: transparentOnly
  textBounds: vec4f,      // xy: center (top-origin), zw: halfSize
  glassParams: vec4f,     // x: radius, y: opacity, z: rotationRad, w: unused
};

struct BaseFrame {
  col: vec3f,
  a: f32,
  shMask: f32,
  haloMask: f32,
  N: vec3f,
  diff: f32,
  spec: f32,
  fresnel: f32,
  L: vec3f,
  V: vec3f,
  H: vec3f,
};

fn hash12c(p: vec2f) -> f32 {
  var p3 = fract(vec3f(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

fn acesToneMap(x: vec3f) -> vec3f {
  return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), vec3f(0.0), vec3f(1.0));
}

fn sdRoundBox(p: vec2f, b: vec2f, r: f32) -> f32 {
  let q = abs(p) - b + vec2f(r);
  return min(max(q.x, q.y), 0.0) + length(max(q, vec2f(0.0))) - r;
}

fn thinFilmSpectrum(phase: f32) -> vec3f {
  return 0.5 + 0.5 * cos(6.28318 * (phase + vec3f(0.0, 0.33, 0.67)));
}

fn applyColorGrading(colIn: vec3f, contrast: f32, saturation: f32) -> vec3f {
  var c = (colIn - 0.5) * contrast + 0.5;
  let lum = dot(max(c, vec3f(0.0)), vec3f(0.2126, 0.7152, 0.0722));
  c = mix(vec3f(lum), c, saturation);
  return clamp(c, vec3f(0.0), vec3f(1.0));
}

fn finalizeOutput(
  colIn: vec3f,
  uv: vec2f,
  fragPos: vec4f,
  u: CompUniforms,
  outAlpha: f32
) -> vec4f {
  if (u.shadowParams.w > 0.5) {
    return vec4f(clamp(colIn, vec3f(0.0), vec3f(1.0)), clamp(outAlpha, 0.0, 1.0));
  }
  let resY = max(u.timeRes.z, 1.0);
  let refScale = 1080.0 / resY;
  let t = u.timeRes.x;
  let gSeed = floor(t * 24.0) * 0.73;
  let fc = floor(fragPos.xy * refScale);
  var col = colIn + vec3f((hash12c(fc + vec2f(gSeed * 19.1, gSeed * 37.3)) - 0.5) * u.grade.w);
  let vig = clamp(1.0 - dot(uv - 0.5, uv - 0.5) * (u.grade.z * 1.45), 0.35, 1.0);
  col *= vig;
  return vec4f(clamp(col, vec3f(0.0), vec3f(1.0)), 1.0);
}

// --- composite.wgsl ---
@group(0) @binding(0) var<uniform> u: CompUniforms;
@group(0) @binding(1) var uSceneTex: texture_2d<f32>;
@group(0) @binding(2) var uBloomTex: texture_2d<f32>;
@group(0) @binding(3) var uBloomWideTex: texture_2d<f32>;
@group(0) @binding(4) var uBgBlurTex: texture_2d<f32>;
@group(0) @binding(5) var uTextTex: texture_2d<f32>;
@group(0) @binding(6) var uTextBevelTex: texture_2d<f32>;
@group(0) @binding(7) var uTextShadowTex: texture_2d<f32>;
@group(0) @binding(8) var uSamp: sampler;

fn sScene(uv: vec2f) -> vec3f {
  return textureSampleLevel(uSceneTex, uSamp, clamp(uv, vec2f(0.0), vec2f(1.0)), 0.0).rgb;
}

fn sText(uv: vec2f) -> f32 {
  return textureSampleLevel(uTextTex, uSamp, clamp(uv, vec2f(0.0), vec2f(1.0)), 0.0).a;
}

fn sBevel(uv: vec2f) -> f32 {
  return textureSampleLevel(uTextBevelTex, uSamp, clamp(uv, vec2f(0.0), vec2f(1.0)), 0.0).a;
}

fn sShadow(uv: vec2f) -> f32 {
  return textureSampleLevel(uTextShadowTex, uSamp, clamp(uv, vec2f(0.0), vec2f(1.0)), 0.0).a;
}

fn getTextNormal3D(tUv: vec2f, px: vec2f, strength: f32) -> vec3f {
  let s = px * 2.2;
  let tl = sBevel(tUv + vec2f(-s.x, -s.y));
  let tt = sBevel(tUv + vec2f( 0.0, -s.y));
  let tr = sBevel(tUv + vec2f( s.x, -s.y));
  let ll = sBevel(tUv + vec2f(-s.x,  0.0));
  let rr = sBevel(tUv + vec2f( s.x,  0.0));
  let bl = sBevel(tUv + vec2f(-s.x,  s.y));
  let bb = sBevel(tUv + vec2f( 0.0,  s.y));
  let br = sBevel(tUv + vec2f( s.x,  s.y));
  let dx = (tr + 2.0 * rr + br) - (tl + 2.0 * ll + bl);
  let dy = (bl + 2.0 * bb + br) - (tl + 2.0 * tt + tr);
  return normalize(vec3f(-dx * strength, -dy * strength, 1.0));
}

@fragment
fn fs_main(@location(0) uv: vec2f, @builtin(position) fragPos: vec4f) -> @location(0) vec4f {
  let res = max(vec2f(u.timeRes.y, u.timeRes.z), vec2f(1.0));
  let px = 1.0 / res;
  let refPx = vec2f(1.0 / (1080.0 * (res.x / res.y)), 1.0 / 1080.0);
  let aspect = res.x / res.y;
  let t = u.timeRes.w;
  let bright = u.post.x;
  let bloomAmt = u.post.y;
  let sharpen = u.post.z;
  let aberration = u.post.w;
  let transOnly = u.shadowParams.w > 0.5;

  let abDir = (uv - 0.5) * aberration * 0.015;
  var rawScene = vec3f(sScene(uv + abDir).r, sScene(uv).g, sScene(uv - abDir).b);
  let blur4 = (sScene(uv + vec2f(px.x, 0.0)) + sScene(uv - vec2f(px.x, 0.0))
             + sScene(uv + vec2f(0.0, px.y)) + sScene(uv - vec2f(0.0, px.y))) * 0.25;
  rawScene = max(rawScene + (rawScene - blur4) * (sharpen * 1.45), vec3f(0.0));

  let bloomTight = textureSampleLevel(uBloomTex, uSamp, uv, 0.0).rgb;
  let bloomWide = textureSampleLevel(uBloomWideTex, uSamp, uv, 0.0).rgb;
  let bloom = bloomTight * 0.65 + bloomWide * 0.85;

  var col = vec3f(0.0);
  if (!transOnly) {
    col = acesToneMap((rawScene + bloom * bloomAmt) * bright);
    col = applyColorGrading(col, u.grade.x, u.grade.y);
  }
  var outAlpha = select(1.0, 0.0, transOnly);

  if (u.textFlags.x > 0.5) {
    let a = sText(uv);
    let shOff = u.shadowParams.xy;
    let shMask = sShadow(uv - shOff);
    let haloMask = sShadow(uv);
    let pAmt = clamp(u.shadowParams.z, 0.0, 1.0);
    let sMode = i32(round(u.textFlags.z));
    let pMode = i32(round(u.textFlags.w));
    let shCol = u.shadowColor.rgb;
    let shOp = u.shadowColor.a;
    let textCol = u.textColor.rgb;
    let accent = u.textAccent.rgb;
    let inten = u.textFlags.y;
    let shaderId = i32(round(u.glassParams.w));

    // Background protection (skipped for transparent text-only PNG except outline/glass)
    if (!transOnly) {
      if (pMode == 1 && pAmt > 0.01) {
        let calmBg = mix(col, acesToneMap(bloom * 0.85), 0.32 * pAmt);
        col = mix(col, calmBg * (1.0 - 0.65 * pAmt), haloMask * 0.90);
      } else if (pMode == 2 && pAmt > 0.01) {
        let asp = vec2f(aspect, 1.0);
        let center = u.textBounds.xy;
        let rot = u.glassParams.z;
        let cs = cos(-rot);
        let sn = sin(-rot);
        var rel = (uv - center) * asp;
        rel = vec2f(rel.x * cs - rel.y * sn, rel.x * sn + rel.y * cs);
        let halfSz = u.textBounds.zw * asp;
        let d = sdRoundBox(rel, halfSz, u.glassParams.x);
        let cardMask = 1.0 - smoothstep(-0.002, 0.0025, d);
        let borderMask = (1.0 - smoothstep(0.0, 0.003, abs(d))) * 0.65;
        let bgBlurred = acesToneMap((textureSampleLevel(uBgBlurTex, uSamp, uv, 0.0).rgb + bloomWide * 0.45) * bright);
        let frosted = mix(bgBlurred * (0.62 - 0.18 * pAmt), vec3f(0.02, 0.08, 0.12), u.glassParams.y * 0.55);
        col *= (1.0 - exp(-max(d, 0.0) * 28.0) * 0.38 * (1.0 - cardMask) * pAmt);
        col = mix(col, frosted, cardMask * (0.45 + 0.50 * pAmt));
        col += mix(vec3f(1.0), accent, 0.45) * borderMask * (0.25 + 0.55 * pAmt);
      }
    }

    if (pMode == 3 && pAmt > 0.01) {
      var stroke = 0.0;
      let r = mix(1.6, 3.6, pAmt);
      for (var i = 0; i < 8; i++) {
        let ang = f32(i) * 0.78539816;
        stroke = max(stroke, sText(uv + vec2f(cos(ang), sin(ang)) * refPx * r));
      }
      let sA = clamp(stroke - a, 0.0, 1.0) * 0.92 * pAmt;
      col = mix(col, vec3f(0.01, 0.03, 0.05), sA);
      outAlpha = max(outAlpha, sA);
    }

    // Shadows (2-pass GPU)
    if (sMode == 1 && shOp > 0.01) {
      let tight = sBevel(uv - shOff * 0.45);
      let s1 = shMask * shOp * 0.45 * (1.0 - a);
      let s2 = tight * shOp * 0.85 * (1.0 - a);
      col = mix(col, shCol, s1);
      col = mix(col, shCol, s2);
      outAlpha = max(outAlpha, max(s1, s2));
    } else if (sMode == 2 && shOp > 0.01) {
      let s = shMask * shOp * (1.0 - a);
      col = mix(col, shCol, s);
      outAlpha = max(outAlpha, s);
    } else if (sMode == 3 && shOp > 0.01) {
      let hardSh = sText(uv - shOff);
      let s = hardSh * shOp * (1.0 - a);
      col = mix(col, mix(shCol, accent * 0.35, 0.25), s);
      outAlpha = max(outAlpha, s);
    } else if (sMode == 4 && shOp > 0.01) {
      let g = shMask * shOp * 1.15 * (1.0 - a * 0.45);
      col += accent * g;
      outAlpha = max(outAlpha, clamp(g * 0.85, 0.0, 1.0));
    }

    let N = getTextNormal3D(uv, refPx, 3.2 * inten);
    let V = vec3f(0.0, 0.0, 1.0);
    let L = normalize(vec3f(sin(t * 0.7) * 0.65, cos(t * 0.55) * 0.55 + 0.3, 0.85));
    let H = normalize(L + V);
    let fresnel = pow(1.0 - max(dot(N, V), 0.0), 3.0);
    let spec = pow(max(dot(N, H), 0.0), 42.0);
    let diff = max(dot(N, L), 0.0);

    let aspScale = vec2f(1.0 / aspect, 1.0);

    if (shaderId == 0) {
      // Editorial Pro
      if (a > 0.002) {
        let crisp = textCol * (0.92 + 0.14 * diff) + vec3f(1.0) * spec * 0.25 * inten;
        col = mix(col, clamp(crisp, vec3f(0.0), vec3f(1.0)), a);
        outAlpha = max(outAlpha, a);
      }
    } else if (shaderId == 1) {
      // Cromo 3D
      if (a > 0.002) {
        let env = acesToneMap(sScene(uv + N.xy * (0.06 * inten)) * bright);
        let horizon = smoothstep(-0.35, 0.35, N.y + sin(uv.x * 4.0 - t * 1.6) * 0.18);
        var metal = mix(mix(vec3f(0.08, 0.10, 0.14), vec3f(0.92, 0.96, 1.0), horizon), env * 1.35 + vec3f(0.22), 0.45);
        metal = metal * mix(vec3f(1.0), textCol, 0.35) + mix(vec3f(1.0), accent, 0.50) * fresnel * 1.15 * inten + vec3f(1.0) * spec * 1.45 * inten;
        col = mix(col, clamp(metal, vec3f(0.0), vec3f(1.0)), a);
        outAlpha = max(outAlpha, a);
      }
    } else if (shaderId == 2) {
      // Cristal 3D
      if (a > 0.002) {
        let refr = N.xy * (0.045 * inten);
        var glass = acesToneMap(vec3f(
          sScene(uv + refr * 1.25).r,
          sScene(uv + refr).g,
          sScene(uv + refr * 0.75).b
        ) * bright * 1.15);
        glass = mix(glass, textCol, 0.18) + mix(vec3f(1.0), accent, 0.52) * fresnel * 1.25 * inten + vec3f(1.0) * spec * 1.35 * inten;
        col = mix(col, clamp(glass, vec3f(0.0), vec3f(1.0)), a);
        outAlpha = max(outAlpha, a);
      }
    } else if (shaderId == 3) {
      // Holo Prisma
      if (a > 0.002) {
        let holo = thinFilmSpectrum((dot(N, V) * 2.2 + uv.x * 1.4 - (1.0 - uv.y) * 0.8 + t * 0.35) * inten);
        let sp = pow(hash12c(floor(fragPos.xy * (540.0 / res.y)) + vec2f(floor(t * 16.0) * 11.3, 5.7)), 18.0) * 2.2;
        let foil = mix(textCol * 0.35, holo * 1.15, 0.78) * (0.55 + 0.55 * diff) + vec3f(1.0) * (spec * 1.3 + fresnel * 0.8 + sp * inten);
        col = mix(col, clamp(foil, vec3f(0.0), vec3f(1.0)), a);
        outAlpha = max(outAlpha, a);
      }
    } else if (shaderId == 4) {
      // Extrusión 3D (aspect-corrected)
      let extDir = normalize(shOff + vec2f(0.0001)) * 0.0034 * inten * aspScale;
      var extAlpha = 0.0;
      var extDepth = 0.0;
      for (var i = 1; i <= 10; i++) {
        let sa = sText(uv - extDir * f32(i));
        if (sa > extAlpha) {
          extAlpha = sa;
          extDepth = f32(i) / 10.0;
        }
      }
      if (extAlpha > 0.01 && a < 0.99) {
        col = mix(col, mix(accent * 0.85, vec3f(0.04, 0.08, 0.12), extDepth * 0.82), extAlpha * (1.0 - a));
        outAlpha = max(outAlpha, extAlpha);
      }
      if (a > 0.002) {
        col = mix(col, clamp(textCol * (0.85 + 0.22 * diff) + vec3f(1.0) * spec * 0.55, vec3f(0.0), vec3f(1.0)), a);
        outAlpha = max(outAlpha, a);
      }
    } else if (shaderId == 5) {
      // Metal Fundido
      var meltUv = uv;
      let wave = sin(uv.x * 22.0 + t * 2.4) * cos((1.0 - uv.y) * 16.0 - t * 1.8);
      meltUv.y += abs(wave) * 0.012 * inten;
      meltUv.x += sin(uv.y * 28.0 + t * 2.0) * 0.004 * inten * (1.0 / aspect);
      let sharpMa = smoothstep(0.38, 0.55, sText(meltUv));
      if (sharpMa > 0.002) {
        let mN = getTextNormal3D(meltUv, refPx, 4.2 * inten);
        let acid = mix(accent, textCol, 0.45 + 0.45 * sin(wave * 3.0 + t)) * (0.55 + 0.55 * max(dot(mN, L), 0.0))
          + vec3f(1.0) * (pow(max(dot(mN, H), 0.0), 48.0) * 1.4 + pow(1.0 - max(dot(mN, V), 0.0), 2.8) * 0.8);
        col = mix(col, clamp(acid, vec3f(0.0), vec3f(1.0)), sharpMa);
        outAlpha = max(outAlpha, sharpMa);
      }
    } else if (shaderId == 6) {
      // Neón Gas
      let flicker = 0.94 + 0.06 * sin(t * 28.0) * sin(t * 7.3);
      let outerGlow = sShadow(uv);
      let innerGlow = sBevel(uv);
      let glowAdd = outerGlow * (1.25 * inten * flicker) + innerGlow * (0.75 * inten * flicker);
      col += accent * outerGlow * (1.25 * inten * flicker) + mix(accent, vec3f(1.0), 0.55) * innerGlow * (0.75 * inten * flicker);
      outAlpha = max(outAlpha, clamp(glowAdd * 0.72, 0.0, 1.0));
      if (a > 0.002) {
        let tube = mix(accent * 1.2, mix(textCol, vec3f(1.0), 0.85), smoothstep(0.35, 0.85, innerGlow)) * flicker;
        col = mix(col, clamp(tube, vec3f(0.0), vec3f(1.0)), a);
        outAlpha = max(outAlpha, a);
      }
    } else if (shaderId == 7) {
      // Dispersión RGB (aspect-corrected)
      let shift = 0.0065 * inten * (0.7 + 0.3 * sin(uv.y * 14.0 + t * 2.2)) * (1.0 / aspect);
      let aR = sText(uv + vec2f(shift, 0.0));
      let aB = sText(uv - vec2f(shift, 0.0));
      let maxA = max(aR, max(a, aB));
      col = mix(col, clamp(col * 0.25 + vec3f(aR, a, aB) * mix(vec3f(1.0), textCol, 0.5) * 1.15, vec3f(0.0), vec3f(1.0)), maxA);
      col = mix(col, textCol, a * 0.65);
      outAlpha = max(outAlpha, maxA);
    } else if (shaderId == 8) {
      // Risografía (resolution independent)
      let aInk2 = sText(uv + vec2f(refPx.x * 3.5, refPx.y * 2.5) * inten);
      let dotMask = 1.0 - smoothstep(0.28, 0.36, length(fract((fragPos.xy * (1080.0 / res.y)) / 5.0) - 0.5));
      if (aInk2 > 0.01) {
        col = mix(col, accent, aInk2 * 0.78 * (0.55 + 0.45 * dotMask));
        outAlpha = max(outAlpha, aInk2 * 0.9);
      }
      if (a > 0.002) {
        col = mix(col, mix(textCol * 0.88, textCol, dotMask), a * 0.94);
        outAlpha = max(outAlpha, a);
      }
    } else if (shaderId == 9) {
      // Glitch CRT (resolution & aspect independent)
      let rowId = floor((1.0 - uv.y) * 38.0);
      let rnd = hash12c(vec2f(rowId, floor(t * 12.0) * 1.7));
      let slice = step(0.86, rnd) * (rnd - 0.86) * 0.16 * inten * sign(sin(t * 19.0 + rowId)) * (1.0 / aspect);
      let gUv = vec2f(uv.x + slice, uv.y);
      let chOff = 0.0045 * inten * (1.0 / aspect);
      let gR = sText(gUv + vec2f(chOff, 0.0));
      let gG = sText(gUv);
      let gB = sText(gUv - vec2f(chOff, 0.0));
      let maxG = max(gR, max(gG, gB));
      let crt = vec3f(gR, gG, gB) * textCol * (0.86 + 0.14 * sin((fragPos.y * (1080.0 / res.y)) * 1.8));
      col = mix(col, clamp(crt + accent * abs(gR - gB) * 0.6, vec3f(0.0), vec3f(1.0)), maxG);
      outAlpha = max(outAlpha, maxG);
    }
  }

  return finalizeOutput(col, uv, fragPos, u, outAlpha);
}
