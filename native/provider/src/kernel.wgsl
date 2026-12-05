// The frame around a user kernel: the source, parameters and scope facts
// a kernel may use, then its code (where the marker line is), then the
// entry point that runs it once per pixel. Names starting `nippo` are
// reserved.

struct Nippo {
    size: vec2<u32>,
    origin: vec2<i32>,
    taps: i32,
    scale: f32,
    _a: f32,
    _b: f32,
    region: vec4<f32>,
    params: array<vec4<f32>, 4>,
}

@group(0) @binding(0) var<uniform> nippo: Nippo;
@group(0) @binding(1) var nippo_input: texture_2d<f32>;
@group(0) @binding(2) var nippo_output: texture_storage_2d<rgba16float, write>;

// The scope in pixels (its texture may be a little larger), pixels per unit,
// and the scope in units: x y width height.
var<private> SIZE: vec2<f32>;
var<private> SCALE: f32;
var<private> REGION: vec4<f32>;

fn param(i: i32) -> f32 {
    return nippo.params[i / 4][i % 4];
}

fn nippo_texel(q: vec2<i32>) -> vec4<f32> {
    if q.x < 0 || q.y < 0 || q.x >= i32(nippo.size.x) || q.y >= i32(nippo.size.y) {
        return vec4<f32>(0.0);
    }
    return textureLoad(nippo_input, q, 0);
}

// The scope's pixels at `p` (pixel centers at .5), premultiplied, bilinear,
// transparent outside.
fn source(p: vec2<f32>) -> vec4<f32> {
    let q = p - 0.5;
    let i = vec2<i32>(floor(q));
    let f = fract(q);
    let top = mix(nippo_texel(i), nippo_texel(i + vec2<i32>(1, 0)), f.x);
    let bottom = mix(nippo_texel(i + vec2<i32>(0, 1)), nippo_texel(i + vec2<i32>(1, 1)), f.x);
    return mix(top, bottom, f.y);
}

// `p` in the scope's own units.
fn unit(p: vec2<f32>) -> vec2<f32> {
    return REGION.xy + p / SCALE;
}

// ---- kernel ----

@compute @workgroup_size(16, 16)
fn nippo_main(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= nippo.size.x || id.y >= nippo.size.y { return; }
    SIZE = nippo.region.zw * nippo.scale;
    SCALE = nippo.scale;
    REGION = nippo.region;
    textureStore(nippo_output, vec2<i32>(id.xy), kernel(vec2<f32>(id.xy) + 0.5));
}
