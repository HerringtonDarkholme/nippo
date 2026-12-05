// Image effects on an isolated scope: a separable gaussian, then a
// composite of the blurred halo with the source. Sources of one nesting
// depth share an atlas; each scope reads its own rectangle of it. Vello writes straight
// alpha; blurring happens premultiplied, and the result goes back to
// straight alpha for Vello to draw.

struct Params {
    size: vec2<u32>,
    // Taps on each side of the center.
    taps: i32,
    // 0 blur, 1 glow, 2 shadow.
    mode: u32,
    // Where the halo moves to, in pixels: a shadow's offset.
    offset: vec2<i32>,
    strength: f32,
    has_tint: u32,
    tint: vec4<f32>,
    // Where the scope's source sits in the shared atlas.
    origin: vec2<i32>,
    _pad: vec2<i32>,
    // Weight of tap k is weights[k / 4][k % 4], for k from 0 to taps,
    // already divided by the sum of all taps.
    weights: array<vec4<f32>, 48>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var source: texture_2d<f32>;
@group(0) @binding(2) var across: texture_storage_2d<rgba16float, write>;

@group(1) @binding(0) var<uniform> params_v: Params;
@group(1) @binding(1) var source_v: texture_2d<f32>;
@group(1) @binding(2) var across_v: texture_2d<f32>;
@group(1) @binding(3) var result: texture_storage_2d<rgba8unorm, write>;

fn premultiplied(c: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(c.rgb * c.a, c.a);
}

@compute @workgroup_size(16, 16)
fn horizontal(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= params.size.x || id.y >= params.size.y {
        return;
    }
    let p = vec2<i32>(id.xy);
    let width = i32(params.size.x);
    var sum = vec4<f32>(0.0);
    for (var k = -params.taps; k <= params.taps; k++) {
        let x = p.x - params.offset.x + k;
        if x >= 0 && x < width {
            let i = abs(k);
            sum += params.weights[i / 4][i % 4] * premultiplied(textureLoad(source, params.origin + vec2<i32>(x, p.y), 0));
        }
    }
    textureStore(across, p, sum);
}

@compute @workgroup_size(16, 16)
fn vertical(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= params_v.size.x || id.y >= params_v.size.y {
        return;
    }
    let p = vec2<i32>(id.xy);
    let height = i32(params_v.size.y);
    var halo = vec4<f32>(0.0);
    for (var k = -params_v.taps; k <= params_v.taps; k++) {
        let y = p.y - params_v.offset.y + k;
        if y >= 0 && y < height {
            let i = abs(k);
            halo += params_v.weights[i / 4][i % 4] * textureLoad(across_v, vec2<i32>(p.x, y), 0);
        }
    }
    let src = premultiplied(textureLoad(source_v, params_v.origin + p, 0));
    let tint = vec4<f32>(params_v.tint.rgb * params_v.tint.a, params_v.tint.a);
    var out = halo;
    if params_v.mode == 1u {
        var glow = halo;
        if params_v.has_tint == 1u {
            glow = tint * halo.a;
        }
        out = src + clamp(glow * params_v.strength, vec4<f32>(0.0), vec4<f32>(1.0)) * (1.0 - src.a);
    } else if params_v.mode == 2u {
        out = src + tint * halo.a * (1.0 - src.a);
    }
    out = clamp(out, vec4<f32>(0.0), vec4<f32>(1.0));
    if out.a > 0.0 {
        textureStore(result, p, vec4<f32>(out.rgb / out.a, out.a));
    } else {
        textureStore(result, p, vec4<f32>(0.0));
    }
}
