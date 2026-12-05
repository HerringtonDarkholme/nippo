// The last pass of a scope: premultiplied half floats to the straight
// alpha 8-bit texture Vello draws as an image.

struct Nippo {
    size: vec2<u32>,
}

@group(0) @binding(0) var<uniform> nippo: Nippo;
@group(0) @binding(1) var nippo_input: texture_2d<f32>;
@group(0) @binding(2) var nippo_output: texture_storage_2d<rgba8unorm, write>;

@compute @workgroup_size(16, 16)
fn store(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= nippo.size.x || id.y >= nippo.size.y { return; }
    let c = clamp(textureLoad(nippo_input, vec2<i32>(id.xy), 0), vec4<f32>(0.0), vec4<f32>(1.0));
    var out = vec4<f32>(0.0);
    if c.a > 0.0 {
        out = vec4<f32>(min(c.rgb / c.a, vec3<f32>(1.0)), c.a);
    }
    textureStore(nippo_output, vec2<i32>(id.xy), out);
}
