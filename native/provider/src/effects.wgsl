// The built-in passes over a scope: load (from the shared atlas, to
// premultiplied half floats), and the two halves of a separable gaussian.
// User kernels run between them, built from kernel.wgsl; the store pass
// (store.wgsl) writes the straight-alpha result Vello draws.

struct Nippo {
    size: vec2<u32>,
    origin: vec2<i32>,
    taps: i32,
    scale: f32,
    _a: f32,
    _b: f32,
    region: vec4<f32>,
    params: array<vec4<f32>, 4>,
    // Weight of tap k is weights[k / 4][k % 4], normalized.
    weights: array<vec4<f32>, 48>,
}

@group(0) @binding(0) var<uniform> nippo: Nippo;
@group(0) @binding(1) var nippo_input: texture_2d<f32>;
@group(0) @binding(2) var nippo_output: texture_storage_2d<rgba16float, write>;

fn inside(id: vec3<u32>) -> bool {
    return id.x < nippo.size.x && id.y < nippo.size.y;
}

fn weight(k: i32) -> f32 {
    let i = abs(k);
    return nippo.weights[i / 4][i % 4];
}

@compute @workgroup_size(16, 16)
fn load(@builtin(global_invocation_id) id: vec3<u32>) {
    if !inside(id) { return; }
    let c = textureLoad(nippo_input, nippo.origin + vec2<i32>(id.xy), 0);
    textureStore(nippo_output, vec2<i32>(id.xy), vec4<f32>(c.rgb * c.a, c.a));
}

@compute @workgroup_size(16, 16)
fn horizontal(@builtin(global_invocation_id) id: vec3<u32>) {
    if !inside(id) { return; }
    let p = vec2<i32>(id.xy);
    var sum = vec4<f32>(0.0);
    for (var k = -nippo.taps; k <= nippo.taps; k++) {
        let x = p.x + k;
        if x >= 0 && x < i32(nippo.size.x) {
            sum += weight(k) * textureLoad(nippo_input, vec2<i32>(x, p.y), 0);
        }
    }
    textureStore(nippo_output, p, sum);
}

@compute @workgroup_size(16, 16)
fn vertical(@builtin(global_invocation_id) id: vec3<u32>) {
    if !inside(id) { return; }
    let p = vec2<i32>(id.xy);
    var sum = vec4<f32>(0.0);
    for (var k = -nippo.taps; k <= nippo.taps; k++) {
        let y = p.y + k;
        if y >= 0 && y < i32(nippo.size.y) {
            sum += weight(k) * textureLoad(nippo_input, vec2<i32>(p.x, y), 0);
        }
    }
    textureStore(nippo_output, p, sum);
}
