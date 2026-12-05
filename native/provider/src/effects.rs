//! Image effects: an isolated scope is drawn by Vello into its own texture,
//! blurred by two compute passes (`effects.wgsl`), composited with the
//! source, and handed back to Vello as an image to draw under the scope's
//! transform. Textures are pooled by size, rounded up to 64 pixels, so a
//! scope that grows a little from frame to frame reuses its textures.

use vello::peniko::{ImageBrush, ImageData};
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

struct Slot {
    width: u32,
    height: u32,
    source: wgpu::TextureView,
    params: wgpu::Buffer,
    horizontal: wgpu::BindGroup,
    vertical: wgpu::BindGroup,
    image: ImageData,
    used: bool,
}

pub struct Effects {
    horizontal: wgpu::ComputePipeline,
    vertical: wgpu::ComputePipeline,
    layout_h: wgpu::BindGroupLayout,
    layout_v: wgpu::BindGroupLayout,
    slots: Vec<Slot>,
}

/// The uniform: 32 bytes of settings, 16 of tint, then the weights.
const PARAMS: usize = 48 + 4 * MAX_TAPS_PADDED;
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
        Effects { horizontal, vertical, layout_h, layout_v, slots: Vec::new() }
    }

    /// Marks every slot free: called at the start of a frame.
    pub fn reset(&mut self) {
        for slot in &mut self.slots {
            slot.used = false;
        }
    }

    fn slot(&mut self, device: &wgpu::Device, renderer: &mut Renderer, width: u32, height: u32) -> usize {
        if let Some(i) = self.slots.iter().position(|s| !s.used && s.width == width && s.height == height) {
            self.slots[i].used = true;
            renderer.mark_override_image_dirty(&self.slots[i].image);
            return i;
        }
        if self.slots.len() >= MAX_SLOTS {
            let mut kept = Vec::new();
            for slot in self.slots.drain(..) {
                if slot.used { kept.push(slot) } else { renderer.unregister_texture(slot.image) }
            }
            self.slots = kept;
        }
        let texture = |label, format, usage| {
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
        };
        use wgpu::TextureUsages as U;
        let source = texture("effect source", wgpu::TextureFormat::Rgba8Unorm, U::STORAGE_BINDING | U::TEXTURE_BINDING);
        let across = texture("effect across", wgpu::TextureFormat::Rgba16Float, U::STORAGE_BINDING | U::TEXTURE_BINDING);
        let result = texture("effect result", wgpu::TextureFormat::Rgba8Unorm, U::STORAGE_BINDING | U::COPY_SRC);
        let view = |t: &wgpu::Texture| t.create_view(&wgpu::TextureViewDescriptor::default());
        let (source_view, across_view, result_view) = (view(&source), view(&across), view(&result));
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("effect params"),
            size: PARAMS as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = |i: u32, resource| wgpu::BindGroupEntry { binding: i, resource };
        let horizontal = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("effect across"),
            layout: &self.layout_h,
            entries: &[
                bind(0, params.as_entire_binding()),
                bind(1, wgpu::BindingResource::TextureView(&source_view)),
                bind(2, wgpu::BindingResource::TextureView(&across_view)),
            ],
        });
        let vertical = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("effect down"),
            layout: &self.layout_v,
            entries: &[
                bind(0, params.as_entire_binding()),
                bind(1, wgpu::BindingResource::TextureView(&source_view)),
                bind(2, wgpu::BindingResource::TextureView(&across_view)),
                bind(3, wgpu::BindingResource::TextureView(&result_view)),
            ],
        });
        let image = renderer.register_texture(result);
        self.slots.push(Slot { width, height, source: source_view, params, horizontal, vertical, image, used: true });
        self.slots.len() - 1
    }

    /// Draws `scene` (already in the scope's pixels) into a `width` by
    /// `height` texture, applies `effect`, and returns the image to draw.
    pub fn apply(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        renderer: &mut Renderer,
        scene: &Scene,
        width: u32,
        height: u32,
        effect: Effect,
    ) -> Option<ImageBrush> {
        let i = self.slot(device, renderer, width, height);
        let slot = &self.slots[i];
        let params = RenderParams {
            base_color: vello::peniko::Color::TRANSPARENT,
            width,
            height,
            antialiasing_method: AaConfig::Area,
        };
        renderer.render_to_texture(device, queue, scene, &slot.source, &params).ok()?;
        // A radius is about two standard deviations; taps reach three.
        let taps = if effect.radius <= 0.0 { 0 } else { ((effect.radius * 1.5).ceil() as usize).min(MAX_TAPS) };
        let sigma = (taps as f32 / 3.0).max(0.01);
        let mut weights = [0f32; MAX_TAPS_PADDED];
        let mut total = 0.0;
        for k in 0..=taps {
            weights[k] = (-((k * k) as f32) / (2.0 * sigma * sigma)).exp();
            total += if k == 0 { weights[k] } else { 2.0 * weights[k] };
        }
        for w in weights.iter_mut() {
            *w /= total;
        }
        let taps = taps as i32;
        let tint = effect.tint.unwrap_or([0.0; 4]);
        let mut data = [0u8; PARAMS];
        let mut put = |at: usize, bytes: [u8; 4]| data[at..at + 4].copy_from_slice(&bytes);
        put(0, width.to_le_bytes());
        put(4, height.to_le_bytes());
        put(8, taps.to_le_bytes());
        put(12, effect.kind.to_le_bytes());
        put(16, (effect.offset.0.round() as i32).to_le_bytes());
        put(20, (effect.offset.1.round() as i32).to_le_bytes());
        put(24, effect.strength.to_le_bytes());
        put(28, (effect.tint.is_some() as u32).to_le_bytes());
        for (k, c) in tint.iter().enumerate() {
            put(32 + 4 * k, c.to_le_bytes());
        }
        for (k, w) in weights.iter().enumerate() {
            put(48 + 4 * k, w.to_le_bytes());
        }
        queue.write_buffer(&slot.params, 0, &data);
        let mut commands = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("effect") });
        {
            let mut pass = commands.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("effect"), timestamp_writes: None });
            let groups = (width.div_ceil(16), height.div_ceil(16));
            pass.set_pipeline(&self.horizontal);
            pass.set_bind_group(0, &slot.horizontal, &[]);
            pass.dispatch_workgroups(groups.0, groups.1, 1);
            pass.set_pipeline(&self.vertical);
            pass.set_bind_group(1, &slot.vertical, &[]);
            pass.dispatch_workgroups(groups.0, groups.1, 1);
        }
        queue.submit([commands.finish()]);
        Some(ImageBrush::new(slot.image.clone()))
    }
}
