//! Image effects. Decoding a frame collects its effect scopes; `run` then
//! draws them by height, leaves first (a scope's height is one more than
//! the tallest scope inside it): every scope of one height is packed into
//! a shared atlas and drawn by one Vello render. Height depends only on a
//! scope's contents, so identical scopes share it and can share a result. Each scope then runs
//! its passes on the GPU: a load from the atlas into premultiplied half
//! floats, its blurs and kernels in order (ping-ponging between two
//! textures), and a store into an 8-bit straight-alpha texture that Vello
//! draws as an image under the scope's transform.
//!
//! Kernels are user WGSL (see `kernel.wgsl` for what they may call),
//! compiled once by `compile` and named by id after that. Textures are
//! pooled by size, rounded up to 64 pixels, so a scope that grows a little
//! from frame to frame reuses its textures.

use std::collections::HashMap;

use vello::kurbo::{Affine, Rect};
use vello::peniko::{Fill, ImageBrush, ImageData};
use vello::wgpu;
use vello::{AaConfig, RenderParams, Renderer, Scene};

/// One pass over a scope, sizes already in pixels.
#[derive(Clone, Copy)]
pub enum Pass {
    Blur(f32),
    Kernel(usize, [f32; 16]),
}

/// A scope's facts the passes need: its region in units, and pixels per unit.
#[derive(Clone, Copy)]
pub struct Scope {
    pub region: [f32; 4],
    pub scale: f32,
}

/// Rounds a side up to the pool's step.
pub fn bucket(side: u32) -> u32 {
    side.max(1).div_ceil(64) * 64
}

/// One scope's own textures: two to ping-pong between, and the result.
struct Slot {
    width: u32,
    height: u32,
    ping: wgpu::TextureView,
    pong: wgpu::TextureView,
    result: wgpu::TextureView,
    image: ImageData,
    used: bool,
}

struct Atlas {
    width: u32,
    height: u32,
    view: wgpu::TextureView,
}

/// A scope waiting to be drawn.
struct Pending {
    height: u32,
    scene: Scene,
    slot: usize,
    scope: Scope,
    passes: Vec<Pass>,
}

pub struct Effects {
    load: wgpu::ComputePipeline,
    horizontal: wgpu::ComputePipeline,
    vertical: wgpu::ComputePipeline,
    store: wgpu::ComputePipeline,
    kernels: Vec<wgpu::ComputePipeline>,
    by_source: HashMap<String, usize>,
    /// Bind group layouts: writing half floats, and writing the 8-bit result.
    layout16: wgpu::BindGroupLayout,
    layout8: wgpu::BindGroupLayout,
    pipeline_layout16: wgpu::PipelineLayout,
    slots: Vec<Slot>,
    atlases: Vec<Atlas>,
    pending: Vec<Pending>,
    /// One record of uniforms per pass of a height, at `RECORD` steps.
    uniforms: Option<wgpu::Buffer>,
    uniform_records: usize,
    /// The longest side a texture may have.
    limit: u32,
}

/// The uniform record: 48 bytes of settings, 64 of params, then weights.
const RECORD: usize = 1024;
/// Taps on each side, and the center: a radius past about 125 pixels
/// blurs no further.
const MAX_TAPS: usize = 191;
/// More slots than this, and unused ones are dropped.
const MAX_SLOTS: usize = 24;

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::COMPUTE, ty, count: None }
}

fn layout(device: &wgpu::Device, format: wgpu::TextureFormat) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("effect pass"),
        entries: &[
            entry(
                0,
                wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(RECORD as u64),
                },
            ),
            entry(
                1,
                wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
            ),
            entry(2, wgpu::BindingType::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format, view_dimension: wgpu::TextureViewDimension::D2 }),
        ],
    })
}

fn texture(device: &wgpu::Device, label: &str, width: u32, height: u32, format: wgpu::TextureFormat, usage: wgpu::TextureUsages) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

fn view(t: &wgpu::Texture) -> wgpu::TextureView {
    t.create_view(&wgpu::TextureViewDescriptor::default())
}

fn pipeline(device: &wgpu::Device, layout: &wgpu::PipelineLayout, module: &wgpu::ShaderModule, entry_point: &str) -> wgpu::ComputePipeline {
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(entry_point),
        layout: Some(layout),
        module,
        entry_point: Some(entry_point),
        compilation_options: Default::default(),
        cache: None,
    })
}

/// Runs `build` in a validation scope: its value, or the device's message.
fn checked<T>(device: &wgpu::Device, build: impl FnOnce() -> T) -> Result<T, String> {
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let value = build();
    match pollster::block_on(scope.pop()) {
        None => Ok(value),
        Some(error) => Err(error.to_string()),
    }
}

/// Places rectangles in rows no wider than `limit`, tallest first. Returns
/// each one's corner, by input order, and the atlas size; `None` when they
/// don't fit in `limit` by `limit`.
fn pack(sizes: &[(u32, u32)], limit: u32) -> Option<(Vec<(u32, u32)>, u32, u32)> {
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(sizes[i].1));
    let mut corners = vec![(0, 0); sizes.len()];
    let (mut x, mut y, mut row, mut width) = (0u32, 0u32, 0u32, 0u32);
    for i in order {
        let (w, h) = sizes[i];
        if x + w > limit {
            y += row;
            x = 0;
            row = 0;
        }
        if y + h > limit || w > limit {
            return None;
        }
        corners[i] = (x, y);
        x += w;
        row = row.max(h);
        width = width.max(x);
    }
    Some((corners, bucket(width), bucket(y + row)))
}

impl Effects {
    /// Compiles the built-in passes; the device's message if it rejects them.
    pub fn new(device: &wgpu::Device) -> Result<Effects, String> {
        checked(device, || Effects::build(device))
    }

    fn build(device: &wgpu::Device) -> Effects {
        let layout16 = layout(device, wgpu::TextureFormat::Rgba16Float);
        let layout8 = layout(device, wgpu::TextureFormat::Rgba8Unorm);
        let pipeline_layout = |l: &wgpu::BindGroupLayout| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("effect pass"), bind_group_layouts: &[Some(l)], immediate_size: 0 })
        };
        let (pipeline_layout16, pipeline_layout8) = (pipeline_layout(&layout16), pipeline_layout(&layout8));
        let module = |label, source: &str| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(source.into()) })
        };
        let passes = module("effects", include_str!("effects.wgsl"));
        let store = module("store", include_str!("store.wgsl"));
        Effects {
            load: pipeline(device, &pipeline_layout16, &passes, "load"),
            horizontal: pipeline(device, &pipeline_layout16, &passes, "horizontal"),
            vertical: pipeline(device, &pipeline_layout16, &passes, "vertical"),
            store: pipeline(device, &pipeline_layout8, &store, "store"),
            kernels: Vec::new(),
            by_source: HashMap::new(),
            layout16,
            layout8,
            pipeline_layout16,
            slots: Vec::new(),
            atlases: Vec::new(),
            pending: Vec::new(),
            uniforms: None,
            uniform_records: 0,
            limit: device.limits().max_texture_dimension_2d.min(8192),
        }
    }

    /// Compiles a user kernel inside `kernel.wgsl`'s frame; its id, or the
    /// compiler's message.
    pub fn compile(&mut self, device: &wgpu::Device, wgsl: &str) -> Result<usize, String> {
        if let Some(&id) = self.by_source.get(wgsl) {
            return Ok(id);
        }
        let source = include_str!("kernel.wgsl").replacen("// ---- kernel ----", wgsl, 1);
        let layout = &self.pipeline_layout16;
        let built = checked(device, || {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("kernel"),
                source: wgpu::ShaderSource::Wgsl(source.as_str().into()),
            });
            pipeline(device, layout, &module, "nippo_main")
        })?;
        self.kernels.push(built);
        let id = self.kernels.len() - 1;
        self.by_source.insert(wgsl.to_string(), id);
        Ok(id)
    }

    pub fn has_kernel(&self, id: usize) -> bool {
        id < self.kernels.len()
    }

    /// Marks every slot free: called at the start of a frame.
    pub fn reset(&mut self) {
        for slot in &mut self.slots {
            slot.used = false;
        }
        self.pending.clear();
    }

    fn slot(&mut self, device: &wgpu::Device, renderer: &mut Renderer, width: u32, height: u32) -> usize {
        if let Some(i) = self.slots.iter().position(|s| !s.used && s.width == width && s.height == height) {
            self.slots[i].used = true;
            renderer.mark_override_image_dirty(&self.slots[i].image);
            return i;
        }
        // Dropping slots renumbers them: only before any scope of this frame holds one.
        if self.slots.len() >= MAX_SLOTS && self.slots.iter().all(|s| !s.used) {
            for slot in self.slots.drain(..) {
                renderer.unregister_texture(slot.image);
            }
        }
        use wgpu::TextureUsages as U;
        let half = |label| view(&texture(device, label, width, height, wgpu::TextureFormat::Rgba16Float, U::STORAGE_BINDING | U::TEXTURE_BINDING));
        let (ping, pong) = (half("effect ping"), half("effect pong"));
        let result = texture(device, "effect result", width, height, wgpu::TextureFormat::Rgba8Unorm, U::STORAGE_BINDING | U::COPY_SRC);
        let result_view = view(&result);
        let image = renderer.register_texture(result);
        self.slots.push(Slot { width, height, ping, pong, result: result_view, image, used: true });
        self.slots.len() - 1
    }

    /// Takes a scope whose `scene` is in its own pixels, `width` by `height`,
    /// of height `level`; returns the image its result will be. `run` draws
    /// it, before the frame that shows it.
    pub fn scope(
        &mut self,
        device: &wgpu::Device,
        renderer: &mut Renderer,
        level: u32,
        scene: Scene,
        (width, height): (u32, u32),
        scope: Scope,
        passes: Vec<Pass>,
    ) -> ImageBrush {
        let slot = self.slot(device, renderer, width.min(self.limit), height.min(self.limit));
        self.pending.push(Pending { height: level, scene, slot, scope, passes });
        ImageBrush::new(self.slots[slot].image.clone())
    }

    fn atlas(&mut self, device: &wgpu::Device, width: u32, height: u32) -> usize {
        if let Some(i) = self.atlases.iter().position(|a| a.width == width && a.height == height) {
            return i;
        }
        if self.atlases.len() >= 4 {
            self.atlases.remove(0);
        }
        use wgpu::TextureUsages as U;
        let t = texture(device, "effect atlas", width, height, wgpu::TextureFormat::Rgba8Unorm, U::STORAGE_BINDING | U::TEXTURE_BINDING);
        self.atlases.push(Atlas { width, height, view: view(&t) });
        self.atlases.len() - 1
    }

    /// How many scopes are pending: a mark for `discard`.
    pub fn pending(&self) -> usize {
        self.pending.len()
    }

    /// Drops the scopes queued since `mark`, freeing their slots: a scope
    /// turned out to repeat one already queued.
    pub fn discard(&mut self, mark: usize) {
        for p in self.pending.drain(mark..) {
            self.slots[p.slot].used = false;
        }
    }

    /// Draws every pending scope, lowest height first, one Vello render per
    /// height (more if a height outgrows one atlas).
    pub fn run(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, renderer: &mut Renderer) -> Option<()> {
        let mut pending = std::mem::take(&mut self.pending);
        pending.sort_by_key(|p| p.height);
        let mut start = 0;
        while start < pending.len() {
            let height = pending[start].height;
            let mut end = start;
            while end < pending.len() && pending[end].height == height {
                end += 1;
            }
            // Take as many of this height as fit in one atlas.
            let mut take = end - start;
            let packed = loop {
                let sizes: Vec<(u32, u32)> = pending[start..start + take].iter().map(|p| (self.slots[p.slot].width, self.slots[p.slot].height)).collect();
                if let Some(packed) = pack(&sizes, self.limit) {
                    break packed;
                }
                if take == 1 {
                    return None;
                }
                take = take.div_ceil(2);
            };
            self.draw(device, queue, renderer, &pending[start..start + take], packed)?;
            start += take;
        }
        Some(())
    }

    fn uniforms(&mut self, device: &wgpu::Device, records: usize) -> wgpu::Buffer {
        if self.uniform_records < records || self.uniforms.is_none() {
            self.uniform_records = records.next_power_of_two().max(16);
            self.uniforms = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("effect uniforms"),
                size: (self.uniform_records * RECORD) as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        self.uniforms.clone().unwrap()
    }

    fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        renderer: &mut Renderer,
        group: &[Pending],
        (corners, width, height): (Vec<(u32, u32)>, u32, u32),
    ) -> Option<()> {
        let mut scene = Scene::new();
        for (p, &(x, y)) in group.iter().zip(&corners) {
            let slot = &self.slots[p.slot];
            let place = Affine::translate((x as f64, y as f64));
            let own = Rect::new(0.0, 0.0, slot.width as f64, slot.height as f64);
            scene.push_clip_layer(Fill::NonZero, place, &own);
            scene.append(&p.scene, Some(place));
            scene.pop_layer();
        }
        let a = self.atlas(device, width, height);
        let params = RenderParams { base_color: vello::peniko::Color::TRANSPARENT, width, height, antialiasing_method: AaConfig::Area };
        renderer.render_to_texture(device, queue, &scene, &self.atlases[a].view, &params).ok()?;

        // Every pass of every scope: its pipeline, input, output and uniforms.
        enum Out {
            Half,
            Result,
        }
        let count: usize = group
            .iter()
            .map(|p| 2 + p.passes.iter().map(|pass| if let Pass::Blur(_) = pass { 2 } else { 1 }).sum::<usize>())
            .sum();
        let uniforms = self.uniforms(device, count);
        let mut steps: Vec<(&wgpu::ComputePipeline, &wgpu::TextureView, &wgpu::TextureView, Out, [u8; RECORD], (u32, u32))> = Vec::new();
        let atlas = &self.atlases[a].view;
        for (p, &(x, y)) in group.iter().zip(&corners) {
            let slot = &self.slots[p.slot];
            let groups = (slot.width.div_ceil(16), slot.height.div_ceil(16));
            let record = |taps: usize, origin: (u32, u32), params: [f32; 16], weights: &[f32]| {
                record(slot.width, slot.height, origin, taps, p.scope, params, weights)
            };
            let (mut current, mut spare) = (&slot.ping, &slot.pong);
            steps.push((&self.load, atlas, current, Out::Half, record(0, (x, y), [0.0; 16], &[]), groups));
            for pass in &p.passes {
                match *pass {
                    Pass::Blur(radius) => {
                        let (taps, weights) = gaussian(radius);
                        steps.push((&self.horizontal, current, spare, Out::Half, record(taps, (0, 0), [0.0; 16], &weights), groups));
                        steps.push((&self.vertical, spare, current, Out::Half, record(taps, (0, 0), [0.0; 16], &weights), groups));
                    }
                    Pass::Kernel(id, params) => {
                        steps.push((self.kernels.get(id)?, current, spare, Out::Half, record(0, (0, 0), params, &[]), groups));
                        std::mem::swap(&mut current, &mut spare);
                    }
                }
            }
            steps.push((&self.store, current, &slot.result, Out::Result, record(0, (0, 0), [0.0; 16], &[]), groups));
        }
        for (i, step) in steps.iter().enumerate() {
            queue.write_buffer(&uniforms, (i * RECORD) as u64, &step.4);
        }
        let binds: Vec<wgpu::BindGroup> = steps
            .iter()
            .map(|(_, input, output, out, _, _)| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("effect pass"),
                    layout: match out {
                        Out::Half => &self.layout16,
                        Out::Result => &self.layout8,
                    },
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &uniforms, offset: 0, size: wgpu::BufferSize::new(RECORD as u64) }),
                        },
                        wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(input) },
                        wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(output) },
                    ],
                })
            })
            .collect();
        let mut commands = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("effects") });
        {
            let mut pass = commands.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("effects"), timestamp_writes: None });
            for (i, step) in steps.iter().enumerate() {
                pass.set_pipeline(step.0);
                pass.set_bind_group(0, &binds[i], &[(i * RECORD) as u32]);
                pass.dispatch_workgroups(step.5 .0, step.5 .1, 1);
            }
        }
        queue.submit([commands.finish()]);
        Some(())
    }
}

/// Taps and normalized weights for a gaussian of `radius` pixels: a radius
/// is about two standard deviations, and taps reach three.
fn gaussian(radius: f32) -> (usize, Vec<f32>) {
    let taps = if radius <= 0.0 { 0 } else { ((radius * 1.5).ceil() as usize).min(MAX_TAPS) };
    let sigma = (taps as f32 / 3.0).max(0.01);
    let mut weights: Vec<f32> = (0..=taps).map(|k| (-((k * k) as f32) / (2.0 * sigma * sigma)).exp()).collect();
    let total: f32 = weights[0] + 2.0 * weights[1..].iter().sum::<f32>();
    for w in weights.iter_mut() {
        *w /= total;
    }
    (taps, weights)
}

/// One pass's uniforms, laid out as `Nippo` in the WGSL files.
fn record(width: u32, height: u32, origin: (u32, u32), taps: usize, scope: Scope, params: [f32; 16], weights: &[f32]) -> [u8; RECORD] {
    let mut data = [0u8; RECORD];
    let mut put = |at: usize, bytes: [u8; 4]| data[at..at + 4].copy_from_slice(&bytes);
    put(0, width.to_le_bytes());
    put(4, height.to_le_bytes());
    put(8, (origin.0 as i32).to_le_bytes());
    put(12, (origin.1 as i32).to_le_bytes());
    put(16, (taps as i32).to_le_bytes());
    put(20, scope.scale.to_le_bytes());
    for (k, v) in scope.region.iter().enumerate() {
        put(32 + 4 * k, v.to_le_bytes());
    }
    for (k, v) in params.iter().enumerate() {
        put(48 + 4 * k, v.to_le_bytes());
    }
    for (k, w) in weights.iter().enumerate() {
        put(112 + 4 * k, w.to_le_bytes());
    }
    data
}
