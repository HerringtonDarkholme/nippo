//! Image effects. Decoding a frame collects its effect scopes; `run` then
//! draws them, deepest nesting first: every scope of one depth is packed
//! into a shared atlas and drawn by one Vello render, then each is blurred
//! and composited by two compute passes (`effects.wgsl`) into its own
//! texture, which Vello draws as an image under the scope's transform.
//! Textures are pooled by size, rounded up to 64 pixels, so a scope that
//! grows a little from frame to frame reuses its textures.

use vello::kurbo::{Affine, Rect};
use vello::peniko::{Fill, ImageBrush, ImageData};
use vello::wgpu;
use vello::{AaConfig, RenderParams, Renderer, Scene};

/// What `pkg.display.encode` writes for an effect: `kind radius strength
/// ox oy has_tint r g b a`, sizes in pixels.
#[derive(Clone, Copy)]
pub struct Effect {
    pub kind: u32,
    pub radius: f32,
    pub strength: f32,
    pub offset: (f32, f32),
    pub tint: Option<[f32; 4]>,
}

/// Rounds a side up to the pool's step.
pub fn bucket(side: u32) -> u32 {
    side.max(1).div_ceil(64) * 64
}

/// One scope's own textures: the horizontal pass's output and the result.
struct Slot {
    width: u32,
    height: u32,
    across: wgpu::TextureView,
    result: wgpu::TextureView,
    params: wgpu::Buffer,
    image: ImageData,
    used: bool,
}

struct Atlas {
    width: u32,
    height: u32,
    view: wgpu::TextureView,
}

/// A scope waiting to be drawn: its depth, its scene in its own pixels,
/// and the slot its result goes to.
struct Pending {
    depth: u32,
    scene: Scene,
    slot: usize,
    effect: Effect,
}

pub struct Effects {
    horizontal: wgpu::ComputePipeline,
    vertical: wgpu::ComputePipeline,
    layout_h: wgpu::BindGroupLayout,
    layout_v: wgpu::BindGroupLayout,
    slots: Vec<Slot>,
    atlases: Vec<Atlas>,
    pending: Vec<Pending>,
    /// The longest side a texture may have.
    limit: u32,
}

/// The uniform: 64 bytes of settings, then the weights.
const PARAMS: usize = 64 + 4 * MAX_TAPS_PADDED;
/// Taps on each side, and the center: a radius past about 125 pixels
/// blurs no further.
const MAX_TAPS: usize = 191;
const MAX_TAPS_PADDED: usize = 192;

/// More slots than this, and unused ones are dropped.
const MAX_SLOTS: usize = 24;

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::COMPUTE, ty, count: None }
}

fn uniform() -> wgpu::BindingType {
    wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }
}

fn sampled() -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: false },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

fn storage(format: wgpu::TextureFormat) -> wgpu::BindingType {
    wgpu::BindingType::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format, view_dimension: wgpu::TextureViewDimension::D2 }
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
    /// Compiles the passes; `None` if the device rejects them, so a bad
    /// shader fails the frame instead of aborting the process.
    pub fn new(device: &wgpu::Device) -> Option<Effects> {
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let effects = Effects::build(device);
        match pollster::block_on(scope.pop()) {
            None => Some(effects),
            Some(error) => {
                eprintln!("nippo: the effect shaders failed to build: {error}");
                None
            }
        }
    }

    fn build(device: &wgpu::Device) -> Effects {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("effects"),
            source: wgpu::ShaderSource::Wgsl(include_str!("effects.wgsl").into()),
        });
        let layout_h = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("effects across"),
            entries: &[entry(0, uniform()), entry(1, sampled()), entry(2, storage(wgpu::TextureFormat::Rgba16Float))],
        });
        let layout_v = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("effects down"),
            entries: &[entry(0, uniform()), entry(1, sampled()), entry(2, sampled()), entry(3, storage(wgpu::TextureFormat::Rgba8Unorm))],
        });
        let pipeline = |layouts: &[Option<&wgpu::BindGroupLayout>], entry_point: &str| {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(entry_point),
                bind_group_layouts: layouts,
                immediate_size: 0,
            });
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry_point),
                layout: Some(&layout),
                module: &module,
                entry_point: Some(entry_point),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        let horizontal = pipeline(&[Some(&layout_h)], "horizontal");
        let vertical = pipeline(&[None, Some(&layout_v)], "vertical");
        let limit = device.limits().max_texture_dimension_2d.min(8192);
        Effects { horizontal, vertical, layout_h, layout_v, slots: Vec::new(), atlases: Vec::new(), pending: Vec::new(), limit }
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
        if self.slots.len() >= MAX_SLOTS {
            // Dropping slots renumbers them: only before any scope of this frame holds one.
            if self.slots.iter().all(|s| !s.used) {
                for slot in self.slots.drain(..) {
                    renderer.unregister_texture(slot.image);
                }
            }
        }
        use wgpu::TextureUsages as U;
        let across = texture(device, "effect across", width, height, wgpu::TextureFormat::Rgba16Float, U::STORAGE_BINDING | U::TEXTURE_BINDING);
        let result = texture(device, "effect result", width, height, wgpu::TextureFormat::Rgba8Unorm, U::STORAGE_BINDING | U::COPY_SRC);
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("effect params"),
            size: PARAMS as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let (across, result_view) = (view(&across), view(&result));
        let image = renderer.register_texture(result);
        self.slots.push(Slot { width, height, across, result: result_view, params, image, used: true });
        self.slots.len() - 1
    }

    /// Takes a scope whose `scene` is in its own pixels, `width` by `height`,
    /// at nesting `depth`; returns the image its result will be. The result
    /// is drawn by `run`, before the frame that shows it.
    pub fn scope(
        &mut self,
        device: &wgpu::Device,
        renderer: &mut Renderer,
        depth: u32,
        scene: Scene,
        width: u32,
        height: u32,
        effect: Effect,
    ) -> ImageBrush {
        let slot = self.slot(device, renderer, width.min(self.limit), height.min(self.limit));
        self.pending.push(Pending { depth, scene, slot, effect });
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

    /// Draws every pending scope, deepest first, one Vello render per
    /// depth (more if a depth outgrows one atlas).
    pub fn run(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, renderer: &mut Renderer) -> Option<()> {
        let mut pending = std::mem::take(&mut self.pending);
        pending.sort_by_key(|p| std::cmp::Reverse(p.depth));
        let mut start = 0;
        while start < pending.len() {
            let depth = pending[start].depth;
            let mut end = start;
            while end < pending.len() && pending[end].depth == depth {
                end += 1;
            }
            // Take as many of this depth as fit in one atlas.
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
        let atlas = &self.atlases[a].view;
        let mut commands = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("effects") });
        let mut groups = Vec::with_capacity(group.len());
        for (p, &(x, y)) in group.iter().zip(&corners) {
            let slot = &self.slots[p.slot];
            queue.write_buffer(&slot.params, 0, &params_bytes(slot.width, slot.height, (x, y), p.effect));
            let bind = |i: u32, resource| wgpu::BindGroupEntry { binding: i, resource };
            let horizontal = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("effect across"),
                layout: &self.layout_h,
                entries: &[
                    bind(0, slot.params.as_entire_binding()),
                    bind(1, wgpu::BindingResource::TextureView(atlas)),
                    bind(2, wgpu::BindingResource::TextureView(&slot.across)),
                ],
            });
            let vertical = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("effect down"),
                layout: &self.layout_v,
                entries: &[
                    bind(0, slot.params.as_entire_binding()),
                    bind(1, wgpu::BindingResource::TextureView(atlas)),
                    bind(2, wgpu::BindingResource::TextureView(&slot.across)),
                    bind(3, wgpu::BindingResource::TextureView(&slot.result)),
                ],
            });
            groups.push((horizontal, vertical, slot.width.div_ceil(16), slot.height.div_ceil(16)));
        }
        {
            let mut pass = commands.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("effects"), timestamp_writes: None });
            pass.set_pipeline(&self.horizontal);
            for (horizontal, _, x, y) in &groups {
                pass.set_bind_group(0, horizontal, &[]);
                pass.dispatch_workgroups(*x, *y, 1);
            }
            pass.set_pipeline(&self.vertical);
            for (_, vertical, x, y) in &groups {
                pass.set_bind_group(1, vertical, &[]);
                pass.dispatch_workgroups(*x, *y, 1);
            }
        }
        queue.submit([commands.finish()]);
        Some(())
    }
}

/// The uniform for one scope: its size, taps, mode, offset, strength,
/// tint, atlas corner and normalized weights.
fn params_bytes(width: u32, height: u32, origin: (u32, u32), effect: Effect) -> [u8; PARAMS] {
    // A radius is about two standard deviations; taps reach three.
    let taps = if effect.radius <= 0.0 { 0 } else { ((effect.radius * 1.5).ceil() as usize).min(MAX_TAPS) };
    let sigma = (taps as f32 / 3.0).max(0.01);
    let mut weights = [0f32; MAX_TAPS_PADDED];
    let mut total = 0.0;
    for k in 0..=taps {
        weights[k] = (-((k * k) as f32) / (2.0 * sigma * sigma)).exp();
        total += if k == 0 { weights[k] } else { 2.0 * weights[k] };
    }
    let tint = effect.tint.unwrap_or([0.0; 4]);
    let mut data = [0u8; PARAMS];
    let mut put = |at: usize, bytes: [u8; 4]| data[at..at + 4].copy_from_slice(&bytes);
    put(0, width.to_le_bytes());
    put(4, height.to_le_bytes());
    put(8, (taps as i32).to_le_bytes());
    put(12, effect.kind.to_le_bytes());
    put(16, (effect.offset.0.round() as i32).to_le_bytes());
    put(20, (effect.offset.1.round() as i32).to_le_bytes());
    put(24, effect.strength.to_le_bytes());
    put(28, (effect.tint.is_some() as u32).to_le_bytes());
    for (k, c) in tint.iter().enumerate() {
        put(32 + 4 * k, c.to_le_bytes());
    }
    put(48, (origin.0 as i32).to_le_bytes());
    put(52, (origin.1 as i32).to_le_bytes());
    for (k, w) in weights.iter().enumerate() {
        put(64 + 4 * k, (w / total).to_le_bytes());
    }
    data
}
