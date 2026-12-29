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

// --- common.wgsl ---
// Shared WGSL utilities for Micromundos Studio v3 (vgpu)
struct BgUniforms {
  timeResSeed: vec4f,   // x: time, y: resX, z: resY, w: seed
  params: vec4f,        // x: scale, y: warp, z: detail, w: brightness
  mouse: vec4f,         // x: mx, y: my, z: enabled, w: linearBlend
  bg: vec4f,            // rgb
  c1: vec4f,            // rgb
  c2: vec4f,            // rgb
  c3: vec4f,            // rgb
};

fn hash12(p: vec2f) -> f32 {
  var p3 = fract(vec3f(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

fn hash22(p: vec2f) -> vec2f {
  var p3 = fract(vec3f(p.xyx) * vec3f(0.1031, 0.1030, 0.0973));
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.xx + p3.yz) * p3.zy);
}

fn vnoise(p: vec2f) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let u = f * f * (3.0 - 2.0 * f);
  return mix(
    mix(hash12(i + vec2f(0.0, 0.0)), hash12(i + vec2f(1.0, 0.0)), u.x),
    mix(hash12(i + vec2f(0.0, 1.0)), hash12(i + vec2f(1.0, 1.0)), u.x),
    u.y
  );
}

fn rot2(a: f32) -> mat2x2f {
  let s = sin(a);
  let c = cos(a);
  return mat2x2f(vec2f(c, s), vec2f(-s, c));
}

fn fbm(pIn: vec2f) -> f32 {
  var p = pIn;
  var v = 0.0;
  var a = 0.5;
  let m = rot2(0.5);
  for (var i = 0; i < 4; i++) {
    v += a * vnoise(p);
    p = m * p * 2.02 + vec2f(13.7, 7.3);
    a *= 0.5;
  }
  return v;
}

fn srgbToLinear(c: vec3f) -> vec3f {
  return pow(max(c, vec3f(0.0)), vec3f(2.2));
}

fn linearToSrgb(c: vec3f) -> vec3f {
  return pow(max(c, vec3f(0.0)), vec3f(1.0 / 2.2));
}

fn palette4(tIn: f32, bg: vec3f, c1: vec3f, c2: vec3f, c3: vec3f, useLinear: f32) -> vec3f {
  let t = clamp(tIn, 0.0, 1.0);
  let b0 = mix(bg, srgbToLinear(bg), useLinear);
  let b1 = mix(c1, srgbToLinear(c1), useLinear);
  let b2 = mix(c2, srgbToLinear(c2), useLinear);
  let b3 = mix(c3, srgbToLinear(c3), useLinear);
  let ab = mix(b0, b1, smoothstep(0.0, 0.3333, t));
  let bc = mix(b1, b2, smoothstep(0.3333, 0.6666, t));
  let cd = mix(b2, b3, smoothstep(0.6666, 1.0, t));
  let outCol = mix(mix(ab, bc, step(0.3333, t)), cd, step(0.6666, t));
  return mix(outCol, linearToSrgb(outCol), useLinear);
}

fn getAspectPos(vUv: vec2f, u: BgUniforms) -> vec2f {
  let res = max(vec2f(u.timeResSeed.y, u.timeResSeed.z), vec2f(1.0));
  let aspect = vec2f(res.x / res.y, 1.0);
  var p = (vUv - 0.5) * aspect;
  let mp = (u.mouse.xy - 0.5) * aspect;
  let md = length(p - mp);
  let ripple = sin(md * 14.0 - u.timeResSeed.x * 3.0) * exp(-md * 3.8) * 0.028 * u.mouse.z;
  p += normalize(p - mp + vec2f(0.0001)) * ripple;
  p += vec2f(u.timeResSeed.w * 1.73, u.timeResSeed.w * 0.91);
  return p;
}

fn flowField(p: vec2f, t: f32, warp: f32) -> f32 {
  let q = vec2f(
    fbm(p + t * 0.16),
    fbm(p + vec2f(5.2, 1.3) - t * 0.13)
  );
  return fbm(p + (1.85 * warp) * q + vec2f(1.7, 9.2) + t * 0.10);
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

fn modf_pos(x: f32, y: f32) -> f32 {
  return x - y * floor(x / y);
}

// --- bg/chromefluid.wgsl ---
@group(0) @binding(0) var<uniform> u: BgUniforms;

fn fluidHeight(p: vec2f, t: f32, warp: f32) -> f32 {
  var q = p;
  for (var i = 1; i <= 3; i++) {
    let fi = f32(i);
    q += vec2f(
      (0.32 * warp / fi) * sin(fi * q.y * 1.9 + t * 0.65),
      (0.32 * warp / fi) * cos(fi * q.x * 1.9 - t * 0.55)
    );
  }
  return sin(q.x * 2.2 + q.y * 1.8) * 0.5 + 0.5 + fbm(q * 0.7) * 0.35;
}

@fragment
fn fs_main(@location(0) uv: vec2f) -> @location(0) vec4f {
  let vUv = vec2f(uv.x, 1.0 - uv.y);
  let t = u.timeResSeed.x;
  let p = getAspectPos(vUv, u) * (1.8 * u.params.x);
  let eps = 0.018;
  let h0 = fluidHeight(p, t, u.params.y);
  let hx = fluidHeight(p + vec2f(eps, 0.0), t, u.params.y);
  let hy = fluidHeight(p + vec2f(0.0, eps), t, u.params.y);
  let N = normalize(vec3f((h0 - hx) * 14.0, (h0 - hy) * 14.0, 1.0));
  let V = vec3f(0.0, 0.0, 1.0);
  let L = normalize(vec3f(cos(t * 0.5) * 0.7, sin(t * 0.4) * 0.7, 0.85));
  let fres = pow(1.0 - max(dot(N, V), 0.0), 3.0);
  let spec = pow(max(dot(N, normalize(L + V)), 0.0), mix(26.0, 90.0, u.params.z));
  let irid = thinFilmSpectrum(dot(N, V) * 2.2 + h0 * 0.6 + t * 0.12);
  let tint = mix(mix(u.c1.rgb, u.c2.rgb, clamp(h0 * 0.8, 0.0, 1.0)), u.c3.rgb, fres);
  let col = mix(u.bg.rgb, tint, 0.78) * (0.42 + 0.58 * max(dot(N, L), 0.0))
    + mix(irid * u.c3.rgb, u.c3.rgb, 0.45) * fres * 1.15
    + mix(u.c3.rgb, vec3f(1.0), 0.75) * spec * 1.55;
  return vec4f(col, 1.0);
}
