//! Fullscreen moire face shader and material setup (macroquad / GLSL 100).

use macroquad::prelude::*;

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
varying highp vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    uv = texcoord;
}
"#;

const FRAGMENT: &str = r#"#version 100
precision highp float;
varying highp vec2 uv;

uniform vec2 uRes;
uniform vec2 uTilt;
uniform vec2 uLight;
uniform vec4 uEye0;
uniform vec4 uEye1;
uniform vec4 uEye2;
uniform vec4 uEye3;
uniform float uEyeCount;
uniform float uSpacing;
uniform float uThick;
uniform float uPhase;
uniform float uFringe;
uniform vec3 uColor;
uniform vec3 uFace;    // brow, smile, open
uniform vec2 uMouth;
uniform vec4 uRipple;  // x, y, age, amplitude

// Tilted-plane unprojection (ray/plane intersection), returns local XY on the plane.
vec2 plane(vec2 q) {
    float D = 1000.0;
    float cx = cos(uTilt.x);
    float sx = sin(uTilt.x);
    float cy = cos(uTilt.y);
    float sy = sin(uTilt.y);
    mat3 Rx = mat3(1.0, 0.0, 0.0, 0.0, cx, sx, 0.0, -sx, cx);
    mat3 Ry = mat3(cy, 0.0, -sy, 0.0, 1.0, 0.0, sy, 0.0, cy);
    mat3 R = Ry * Rx;
    vec3 N = R * vec3(0.0, 0.0, 1.0);
    vec3 r = vec3(q, D);
    float t = D * N.z / dot(r, N);
    vec3 P = t * r - vec3(0.0, 0.0, D);
    // (transpose(R) * P).xy
    return vec2(dot(R[0], P), dot(R[1], P));
}

float lineAt(float d, float sp, float aa) {
    float t = d / sp - uPhase;
    float v = abs(t - floor(t + 0.5)) * sp;
    return clamp((uThick * 0.5 - v) / aa + 0.5, 0.0, 1.0);
}

float browD(vec2 L, vec4 e) {
    float hw = 26.0;
    float s = clamp((L.x - e.x) / hw, -1.0, 1.0);
    float inw = -sign(e.x - uMouth.x);
    float y = e.y - 34.0 - uFace.x * 12.0 - uFace.x * (1.0 - s*s) * 5.0
            - min(uFace.x, 0.0) * s * inw * 11.0;
    vec2 d = vec2(max(abs(L.x - e.x) - hw, 0.0), (L.y - y) * 0.8);
    return length(d);
}

float mouthY(float x) {
    float k = clamp((x - uMouth.x) / 64.0, -1.0, 1.0);
    return uMouth.y + uFace.y * 20.0 * (1.0 - k*k);
}

float mouthD(vec2 L) {
    vec2 d = vec2(max(abs(L.x - uMouth.x) - 64.0, 0.0), (L.y - mouthY(L.x)) * 0.8);
    return length(d);
}

vec4 getEye(int i) {
    if (i == 0) return uEye0;
    if (i == 1) return uEye1;
    if (i == 2) return uEye2;
    return uEye3;
}

float eyeDistance(vec2 p, vec2 center, float openness) {
    vec2 d = p - center;
    d.y /= max(openness, 0.04);
    return length(d);
}

float ring(vec2 L, float scale, float aa) {
    float s = 0.0;
    float sp = uSpacing * scale;
    for (int i = 0; i < 4; i++) {
        if (float(i) >= uEyeCount) break;
        vec4 e = getEye(i);
        s += lineAt(eyeDistance(L, e.xy, e.w), sp, aa);
        float db = browD(L, e);
        s += lineAt(db, sp * 1.15, aa) * (1.0 - smoothstep(30.0, 150.0, db)) * 0.9;
    }
    float dm = mouthD(L);
    s += lineAt(dm, sp * 1.15, aa) * (1.0 - smoothstep(30.0, 190.0, dm)) * 1.1;
    return s;
}

void main() {
    // uv is top-left based (0..1), so this maps to top-down pixel coordinates.
    vec2 frag = vec2(uv.x * uRes.x, uv.y * uRes.y);
    vec2 q = vec2(frag.x - uRes.x * 0.5, frag.y - uRes.y * 0.5) * (720.0 / uRes.y);
    vec2 L = plane(q);

    // shockwave ripple distortion
    vec2 rv = L - uRipple.xy;
    float rd = length(rv) + 0.001;
    float rx = (rd - uRipple.z * 820.0) / 55.0;
    L -= (rv / rd) * exp(-rx * rx) * uRipple.w * 16.0;

    float aa = max(0.65, 720.0 / uRes.y * 1.1);

    // three slightly detuned ring fields (R/G/B) create the chromatic moire fringe
    vec3 sCol = vec3(
        ring(L, 1.0 - uFringe, aa),
        ring(L, 1.0, aa),
        ring(L, 1.0 + uFringe, aa)
    );
    vec3 v = 1.0 - exp(-1.1 * sCol);

    // soft directional shading (no derivative instructions required)
    vec2 dh = (L - uMouth) / 900.0;
    vec3 LD = normalize(vec3(uLight, 0.8));
    vec3 N = normalize(vec3(-dh * 0.6, 1.0));
    v += (dot(N, LD) - LD.z) * 0.35;

    // pupils, rims, highlights
    float pup = 0.0;
    float rim = 0.0;
    float hi = 0.0;
    for (int i = 0; i < 4; i++) {
        if (float(i) >= uEyeCount) break;
        vec4 e = getEye(i);
        vec2 c = e.xy;
        float r = e.z;
        float d = eyeDistance(L, c, e.w);
        float disk = clamp((r - d) / aa + 0.5, 0.0, 1.0)
                   * smoothstep(0.04, 0.36, e.w);
        pup = max(pup, disk);
        float k = (d - r - 1.6) / 1.5;
        rim += exp(-k * k) * 0.55;
        hi += clamp((r * 0.2 - eyeDistance(L, c + uLight * 0.35 * r, e.w)) / aa + 0.5, 0.0, 1.0) * disk;
    }

    // feature cores (mouth / brows)
    float core = clamp((2.4 - mouthD(L)) / aa + 0.5, 0.0, 1.0);
    for (int i = 0; i < 4; i++) {
        if (float(i) >= uEyeCount) break;
        core = max(core, clamp((2.4 - browD(L, getEye(i))) / aa + 0.5, 0.0, 1.0));
    }

    // open mouth interior
    float mk = clamp((L.x - uMouth.x) / 64.0, -1.0, 1.0);
    float mh = max(uFace.z - 0.1, 0.0) * 44.0 * (1.0 - mk * mk);
    float mo = clamp((mh * 0.5 - abs(L.y - mouthY(L.x) - mh * 0.5)) / aa + 0.5, 0.0, 1.0)
             * clamp((64.0 - abs(L.x - uMouth.x)) / aa + 0.5, 0.0, 1.0);
    float hole = max(pup, mo);

    vec3 col = v * (1.0 - hole) + vec3(rim) * (1.0 - hole) + vec3(core) * 0.85 + vec3(hi) * 0.7;
    vec2 qn = uv * 2.0 - 1.0;
    col *= uColor * clamp(1.0 - 0.28 * dot(qn, qn), 0.45, 1.0);

    gl_FragColor = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;

/// Build the moire material. Must be called after the macroquad window/GL context is up.
pub fn make_material() -> Material {
    load_material(
        ShaderSource::Glsl {
            vertex: VERTEX,
            fragment: FRAGMENT,
        },
        MaterialParams {
            uniforms: vec![
                UniformDesc::new("uRes", UniformType::Float2),
                UniformDesc::new("uTilt", UniformType::Float2),
                UniformDesc::new("uLight", UniformType::Float2),
                UniformDesc::new("uEye0", UniformType::Float4),
                UniformDesc::new("uEye1", UniformType::Float4),
                UniformDesc::new("uEye2", UniformType::Float4),
                UniformDesc::new("uEye3", UniformType::Float4),
                UniformDesc::new("uEyeCount", UniformType::Float1),
                UniformDesc::new("uSpacing", UniformType::Float1),
                UniformDesc::new("uThick", UniformType::Float1),
                UniformDesc::new("uPhase", UniformType::Float1),
                UniformDesc::new("uFringe", UniformType::Float1),
                UniformDesc::new("uColor", UniformType::Float3),
                UniformDesc::new("uFace", UniformType::Float3),
                UniformDesc::new("uMouth", UniformType::Float2),
                UniformDesc::new("uRipple", UniformType::Float4),
            ],
            ..Default::default()
        },
    )
    .expect("failed to build moire shader material")
}
