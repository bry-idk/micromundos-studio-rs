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

// --- bloom.wgsl ---
struct BlurUniforms {
  dirExtract: vec4f, // xy: texel dir, z: extract bright (0/1), w: spread
};

@group(0) @binding(0) var<uniform> u: BlurUniforms;
@group(0) @binding(1) var uSrcTex: texture_2d<f32>;
@group(0) @binding(2) var uSamp: sampler;

fn extractBright(c: vec3f) -> vec3f {
  let lum = dot(c, vec3f(0.2126, 0.7152, 0.0722));
  let threshold = 0.88;
  let knee = 0.38;
  let soft = clamp((lum - threshold + knee) / (2.0 * knee), 0.0, 1.0);
  let contrib = max(lum - threshold, soft * soft * knee) / max(lum, 0.0001);
  return c * contrib;
}

@fragment
fn fs_main(@location(0) uv: vec2f) -> @location(0) vec4f {
  let dir = u.dirExtract.xy;
  let ex = u.dirExtract.z;
  let sp = u.dirExtract.w;

  let w0 = 0.227027;
  let w1 = 0.1945946;
  let w2 = 0.1216216;
  let w3 = 0.054054;
  let w4 = 0.016216;

  let c0 = textureSampleLevel(uSrcTex, uSamp, clamp(uv, vec2f(0.0), vec2f(1.0)), 0.0).rgb;
  var acc = mix(c0, extractBright(c0), ex) * w0;

  let d1 = dir * (1.8 * sp);
  let d2 = dir * (3.6 * sp);
  let d3 = dir * (5.4 * sp);
  let d4 = dir * (7.2 * sp);

  let p1 = textureSampleLevel(uSrcTex, uSamp, clamp(uv + d1, vec2f(0.0), vec2f(1.0)), 0.0).rgb;
  let m1 = textureSampleLevel(uSrcTex, uSamp, clamp(uv - d1, vec2f(0.0), vec2f(1.0)), 0.0).rgb;
  acc += (mix(p1, extractBright(p1), ex) + mix(m1, extractBright(m1), ex)) * w1;

  let p2 = textureSampleLevel(uSrcTex, uSamp, clamp(uv + d2, vec2f(0.0), vec2f(1.0)), 0.0).rgb;
  let m2 = textureSampleLevel(uSrcTex, uSamp, clamp(uv - d2, vec2f(0.0), vec2f(1.0)), 0.0).rgb;
  acc += (mix(p2, extractBright(p2), ex) + mix(m2, extractBright(m2), ex)) * w2;

  let p3 = textureSampleLevel(uSrcTex, uSamp, clamp(uv + d3, vec2f(0.0), vec2f(1.0)), 0.0).rgb;
  let m3 = textureSampleLevel(uSrcTex, uSamp, clamp(uv - d3, vec2f(0.0), vec2f(1.0)), 0.0).rgb;
  acc += (mix(p3, extractBright(p3), ex) + mix(m3, extractBright(m3), ex)) * w3;

  let p4 = textureSampleLevel(uSrcTex, uSamp, clamp(uv + d4, vec2f(0.0), vec2f(1.0)), 0.0).rgb;
  let m4 = textureSampleLevel(uSrcTex, uSamp, clamp(uv - d4, vec2f(0.0), vec2f(1.0)), 0.0).rgb;
  acc += (mix(p4, extractBright(p4), ex) + mix(m4, extractBright(m4), ex)) * w4;

  return vec4f(acc, 1.0);
}
