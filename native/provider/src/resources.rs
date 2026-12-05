//! GPU resources hd asks for by number: textures, and compute pipelines
//! built from WGSL that hd supplies whole. This file decides nothing about
//! effects; hd plans every texture, render and dispatch (see `pkg.plan`).

use std::collections::{HashMap, HashSet};

use vello::peniko::{ImageBrush, ImageData};
use vello::wgpu;
use vello::Renderer;

/// Bytes of uniforms each dispatch gets: 64 floats, at the offset
/// alignment every backend accepts.
const RECORD: usize = 256;

struct Texture {
    width: u32,
    height: u32,
    format: u32,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    /// Set once the texture is drawn as an image.
    image: Option<ImageData>,
}

/// A dispatch waiting to be submitted with the ones after it.
struct Dispatch {
    pipeline: usize,
    groups: (u32, u32),
    textures: Vec<u32>,
    uniforms: [u8; RECORD],
}

pub struct Resources {
    textures: HashMap<u32, Texture>,
    pipelines: Vec<wgpu::ComputePipeline>,
    by_source: HashMap<String, usize>,
    pending: Vec<Dispatch>,
    uniforms: Option<wgpu::Buffer>,
    uniform_records: usize,
    /// Pipelines and texture formats whose bindings validated once; after
    /// that, bind groups for them skip the (blocking) validation scope.
    validated: HashSet<(usize, Vec<u32>)>,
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

impl Resources {
    pub fn new() -> Resources {
        Resources { textures: HashMap::new(), pipelines: Vec::new(), by_source: HashMap::new(), pending: Vec::new(), uniforms: None, uniform_records: 0, validated: HashSet::new() }
    }

    /// Builds a compute pipeline from complete WGSL with one entry point,
    /// its layout taken from the shader; its id, or the compiler's message.
    pub fn compile(&mut self, device: &wgpu::Device, wgsl: &str) -> Result<usize, String> {
        if let Some(&id) = self.by_source.get(wgsl) {
            return Ok(id);
        }
        let built = checked(device, || {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("hd shader"), source: wgpu::ShaderSource::Wgsl(wgsl.into()) });
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("hd shader"),
                layout: None,
                module: &module,
                entry_point: None,
                compilation_options: Default::default(),
                cache: None,
            })
        })?;
        self.pipelines.push(built);
        self.by_source.insert(wgsl.to_string(), self.pipelines.len() - 1);
        Ok(self.pipelines.len() - 1)
    }

    /// Makes sure texture `id` exists at this size and format: 0 is 8-bit
    /// RGBA (a Vello target, drawable as an image), 1 is half-float RGBA.
    pub fn texture(&mut self, device: &wgpu::Device, renderer: &mut Renderer, id: u32, width: u32, height: u32, format: u32) -> Option<()> {
        if let Some(t) = self.textures.get(&id) {
            if (t.width, t.height, t.format) == (width, height, format) {
                return Some(());
            }
        }
        self.free(renderer, id);
        use wgpu::TextureUsages as U;
        let (wgpu_format, usage) = match format {
            0 => (wgpu::TextureFormat::Rgba8Unorm, U::STORAGE_BINDING | U::TEXTURE_BINDING | U::COPY_SRC),
            1 => (wgpu::TextureFormat::Rgba16Float, U::STORAGE_BINDING | U::TEXTURE_BINDING),
            _ => return None,
        };
        if width == 0 || height == 0 || width > device.limits().max_texture_dimension_2d || height > device.limits().max_texture_dimension_2d {
            return None;
        }
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("hd texture"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu_format,
            usage,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.textures.insert(id, Texture { width, height, format, texture, view, image: None });
        Some(())
    }

    pub fn free(&mut self, renderer: &mut Renderer, id: u32) {
        if let Some(t) = self.textures.remove(&id) {
            if let Some(image) = t.image {
                renderer.unregister_texture(image);
            }
        }
    }

    pub fn view(&self, id: u32) -> Option<(&wgpu::TextureView, u32, u32)> {
        let t = self.textures.get(&id)?;
        (t.format == 0).then_some((&t.view, t.width, t.height))
    }

    /// The texture as an image Vello can draw; 8-bit textures only.
    pub fn image(&mut self, renderer: &mut Renderer, id: u32) -> Option<ImageBrush> {
        let t = self.textures.get_mut(&id)?;
        if t.format != 0 {
            return None;
        }
        if t.image.is_none() {
            t.image = Some(renderer.register_texture(t.texture.clone()));
        }
        Some(ImageBrush::new(t.image.clone()?))
    }

    /// Tells Vello a texture it draws as an image has new pixels.
    pub fn touched(&self, renderer: &mut Renderer, id: u32) {
        if let Some(image) = self.textures.get(&id).and_then(|t| t.image.as_ref()) {
            renderer.mark_override_image_dirty(image);
        }
    }

    /// Queues a dispatch; `flush` submits the queue. Binding 0 is the
    /// uniforms, then `textures` in order.
    pub fn dispatch(&mut self, pipeline: usize, groups: (u32, u32), textures: Vec<u32>, values: &[f32]) -> Option<()> {
        if pipeline >= self.pipelines.len() || values.len() * 4 > RECORD || textures.iter().any(|id| !self.textures.contains_key(id)) {
            return None;
        }
        let mut uniforms = [0u8; RECORD];
        for (k, v) in values.iter().enumerate() {
            uniforms[4 * k..4 * k + 4].copy_from_slice(&v.to_le_bytes());
        }
        self.pending.push(Dispatch { pipeline, groups, textures, uniforms });
        Some(())
    }

    /// Submits the queued dispatches, in order, in one compute pass.
    pub fn flush(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, renderer: &mut Renderer) -> Option<()> {
        if self.pending.is_empty() {
            return Some(());
        }
        let pending = std::mem::take(&mut self.pending);
        if self.uniform_records < pending.len() || self.uniforms.is_none() {
            self.uniform_records = pending.len().next_power_of_two().max(16);
            self.uniforms = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("hd uniforms"),
                size: (self.uniform_records * RECORD) as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        let uniforms = self.uniforms.clone()?;
        for (i, d) in pending.iter().enumerate() {
            queue.write_buffer(&uniforms, (i * RECORD) as u64, &d.uniforms);
        }
        let bind = |i: usize, d: &Dispatch| {
            let mut entries = vec![wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &uniforms, offset: (i * RECORD) as u64, size: wgpu::BufferSize::new(RECORD as u64) }),
            }];
            for (k, id) in d.textures.iter().enumerate() {
                entries.push(wgpu::BindGroupEntry { binding: k as u32 + 1, resource: wgpu::BindingResource::TextureView(&self.textures[id].view) });
            }
            device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("hd dispatch"), layout: &self.pipelines[d.pipeline].get_bind_group_layout(0), entries: &entries })
        };
        let mut binds = Vec::with_capacity(pending.len());
        let mut fresh = Vec::new();
        for (i, d) in pending.iter().enumerate() {
            let signature = (d.pipeline, d.textures.iter().map(|id| self.textures[id].format).collect::<Vec<u32>>());
            if self.validated.contains(&signature) {
                binds.push(bind(i, d));
            } else {
                // A shader whose bindings don't match what hd binds is an error, not a crash.
                binds.push(checked(device, || bind(i, d)).ok()?);
                fresh.push(signature);
            }
        }
        self.validated.extend(fresh);
        let mut commands = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("hd dispatches") });
        {
            let mut pass = commands.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("hd dispatches"), timestamp_writes: None });
            for (d, bind) in pending.iter().zip(&binds) {
                pass.set_pipeline(&self.pipelines[d.pipeline]);
                pass.set_bind_group(0, bind, &[]);
                pass.dispatch_workgroups(d.groups.0, d.groups.1, 1);
            }
        }
        queue.submit([commands.finish()]);
        for d in &pending {
            for &id in &d.textures {
                self.touched(renderer, id);
            }
        }
        Some(())
    }
}
