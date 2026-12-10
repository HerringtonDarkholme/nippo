//! GPU resources hd asks for by number: textures, storage buffers, and
//! pipelines built from WGSL that hd supplies whole. WGSL with a `@vertex`
//! entry builds a render pipeline (premultiplied over, one target, built
//! again for each target format it draws into); otherwise a compute
//! pipeline. Texture formats: 0 straight 8-bit, 1 premultiplied half
//! floats, 2 premultiplied 8-bit; Vello draws 0 and 2 as images. This file decides nothing: hd plans
//! every texture, buffer, render, dispatch and draw (see `pkg.plan`).

use std::collections::{HashMap, HashSet};

use vello::peniko::{ImageBrush, ImageData};
use vello::wgpu;
use vello::Renderer;

/// Bytes of uniforms each dispatch gets: 64 floats, at the offset
/// alignment every backend accepts.
const RECORD: usize = 256;

/// The most passes (dispatches and draws) one command buffer of `flush`
/// holds; more go in further command buffers.
const PASSES_PER_BUFFER: usize = 64;

struct Texture {
    width: u32,
    height: u32,
    format: u32,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    /// Set once the texture is drawn as an image.
    image: Option<ImageData>,
}

enum Pipeline {
    Compute(wgpu::ComputePipeline),
    /// The module, and its pipeline for each target format drawn into.
    Render(wgpu::ShaderModule, HashMap<u32, wgpu::RenderPipeline>),
}

fn wgpu_format(format: u32) -> Option<wgpu::TextureFormat> {
    match format {
        0 | 2 => Some(wgpu::TextureFormat::Rgba8Unorm),
        1 => Some(wgpu::TextureFormat::Rgba16Float),
        _ => None,
    }
}

/// What a binding after the uniforms names: a texture or a buffer, by id.
#[derive(Clone, Copy)]
pub enum Resource {
    Texture(u32),
    Buffer(u32),
    /// A bilinear sampler that clamps to the edge; the id is unused.
    Sampler,
}

enum Work {
    Dispatch { groups: (u32, u32) },
    /// Draws `vertices` per instance into `target`, cleared first when `clear`.
    /// `depth`: test and write a depth buffer cleared for this draw, so
    /// triangles hide the ones behind them whatever their order.
    /// `smooth`: draw 4× multisampled and resolve into the target, which
    /// the draw then replaces (it clears).
    Draw { target: u32, clear: bool, depth: bool, smooth: bool, vertices: u32, instances: u32 },
}

/// A dispatch or draw waiting to be submitted with the ones after it.
struct Dispatch {
    pipeline: usize,
    work: Work,
    resources: Vec<Resource>,
    uniforms: [u8; RECORD],
}

impl Dispatch {
    fn work_groups(&self) -> (u32, u32) {
        match self.work {
            Work::Dispatch { groups } => groups,
            Work::Draw { .. } => (0, 0),
        }
    }
}

pub struct Resources {
    textures: HashMap<u32, Texture>,
    pipelines: Vec<Pipeline>,
    buffers: HashMap<u32, wgpu::Buffer>,
    by_source: HashMap<String, usize>,
    pending: Vec<Dispatch>,
    /// Pipelines and texture formats whose bindings validated once; after
    /// that, bind groups for them skip the (blocking) validation scope.
    validated: HashSet<(usize, Vec<i64>)>,
    /// The bilinear sampler kernels share.
    sampler: Option<wgpu::Sampler>,
    /// Depth buffers by size, for draws that test depth.
    depths: HashMap<(u32, u32, u32), wgpu::TextureView>,
    /// Multisampled color targets by size and format, for smooth draws.
    samples: HashMap<(u32, u32, u32), wgpu::TextureView>,
}

/// Samples per pixel of a smooth draw.
const SAMPLES: u32 = 4;

/// The key of a render pipeline built for a target format, with or
/// without a depth test and multisampling.
fn variant(format: u32, depth: bool, smooth: bool) -> u32 {
    format | if depth { 256 } else { 0 } | if smooth { 512 } else { 0 }
}

/// Runs `build` in a validation scope: its value, or the device's message.
pub(crate) fn checked<T>(device: &wgpu::Device, build: impl FnOnce() -> T) -> Result<T, String> {
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let value = build();
    match pollster::block_on(scope.pop()) {
        None => Ok(value),
        Some(error) => Err(error.to_string()),
    }
}

impl Resources {
    pub fn new() -> Resources {
        Resources { textures: HashMap::new(), pipelines: Vec::new(), buffers: HashMap::new(), by_source: HashMap::new(), depths: HashMap::new(), samples: HashMap::new(), pending: Vec::new(), validated: HashSet::new(), sampler: None }
    }

    /// Builds a compute pipeline from complete WGSL with one entry point,
    /// its layout taken from the shader; its id, or the compiler's message.
    /// The compute pipeline `id` names, if it is one.
    pub fn compute(&self, id: usize) -> Option<&wgpu::ComputePipeline> {
        match self.pipelines.get(id)? {
            Pipeline::Compute(p) => Some(p),
            Pipeline::Render(..) => None,
        }
    }

    pub fn compile(&mut self, device: &wgpu::Device, wgsl: &str) -> Result<usize, String> {
        if let Some(&id) = self.by_source.get(wgsl) {
            return Ok(id);
        }
        let render = wgsl.contains("@vertex");
        let built = checked(device, || {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("hd shader"), source: wgpu::ShaderSource::Wgsl(wgsl.into()) });
            if !render {
                return Pipeline::Compute(device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                    label: Some("hd shader"),
                    layout: None,
                    module: &module,
                    entry_point: None,
                    compilation_options: Default::default(),
                    cache: None,
                }));
            }
            // Built now for half floats, so compile errors surface here.
            let first = render_pipeline(device, &module, 1, false, false);
            Pipeline::Render(module, HashMap::from([(1, first)]))
        })?;
        self.pipelines.push(built);
        self.by_source.insert(wgsl.to_string(), self.pipelines.len() - 1);
        // Profiling: NIPPO_PASS_LABELS names a folder; each pipeline's source
        // goes there as k<id>.wgsl, and each dispatch gets a pass labeled
        // with its pipeline, so a GPU trace times every kernel.
        if let Some(dir) = std::env::var_os("NIPPO_PASS_LABELS") {
            let _ = std::fs::write(std::path::Path::new(&dir).join(format!("k{}.wgsl", self.pipelines.len() - 1)), wgsl);
        }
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
            0 => (wgpu::TextureFormat::Rgba8Unorm, U::STORAGE_BINDING | U::TEXTURE_BINDING | U::COPY_SRC | U::COPY_DST),
            1 => (wgpu::TextureFormat::Rgba16Float, U::STORAGE_BINDING | U::TEXTURE_BINDING | U::RENDER_ATTACHMENT),
            2 => (wgpu::TextureFormat::Rgba8Unorm, U::STORAGE_BINDING | U::TEXTURE_BINDING | U::COPY_SRC | U::RENDER_ATTACHMENT),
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

    /// Writes straight RGBA pixels into 8-bit texture `id`, made to fit.
    pub fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, renderer: &mut Renderer, id: u32, width: u32, height: u32, rgba: &[u8]) -> Option<()> {
        if rgba.len() != (width * height * 4) as usize {
            return None;
        }
        self.texture(device, renderer, id, width, height, 0)?;
        let t = self.textures.get(&id)?;
        queue.write_texture(
            t.texture.as_image_copy(),
            rgba,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width * 4), rows_per_image: None },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
        self.touched(renderer, id);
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

    /// Makes sure storage buffer `id` holds at least `data`, and writes it
    /// there before the next submission.
    pub fn buffer(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, id: u32, data: &[f32]) -> Option<()> {
        let bytes = (data.len() * 4).max(16) as u64;
        if self.buffers.get(&id).is_none_or(|b| b.size() < bytes) {
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("hd buffer"),
                size: bytes.next_power_of_two(),
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.buffers.insert(id, buffer);
        }
        let bytes: Vec<u8> = data.iter().flat_map(|v| v.to_le_bytes()).collect();
        if !bytes.is_empty() {
            queue.write_buffer(self.buffers.get(&id)?, 0, &bytes);
        }
        Some(())
    }

    /// The texture as an image Vello can draw; 8-bit textures only.
    pub fn image(&mut self, renderer: &mut Renderer, id: u32) -> Option<ImageBrush> {
        let t = self.textures.get_mut(&id)?;
        if t.format == 1 {
            return None;
        }
        if t.image.is_none() {
            let mut image = renderer.register_texture(t.texture.clone());
            if t.format == 2 {
                image.alpha_type = vello::peniko::ImageAlphaType::AlphaPremultiplied;
            }
            t.image = Some(image);
        }
        Some(ImageBrush::new(t.image.clone()?))
    }

    /// Tells Vello a texture it draws as an image has new pixels.
    pub fn touched(&self, renderer: &mut Renderer, id: u32) {
        if let Some(image) = self.textures.get(&id).and_then(|t| t.image.as_ref()) {
            renderer.mark_override_image_dirty(image);
        }
    }

    fn has(&self, r: &Resource) -> bool {
        match *r {
            Resource::Texture(id) => self.textures.contains_key(&id),
            Resource::Buffer(id) => self.buffers.contains_key(&id),
            Resource::Sampler => true,
        }
    }

    /// Queues a dispatch or draw; `flush` submits the queue. Binding 0 is
    /// the uniforms, then `resources` in order.
    pub fn queue(&mut self, pipeline: usize, draw: Option<(u32, u32, u32, u32)>, groups: (u32, u32), resources: Vec<Resource>, values: &[f32]) -> Option<()> {
        let render = matches!(self.pipelines.get(pipeline)?, Pipeline::Render(..));
        if render != draw.is_some() || values.len() * 4 > RECORD || !resources.iter().all(|r| self.has(r)) {
            return None;
        }
        let work = match draw {
            Some((target, flags, vertices, instances)) => {
                Work::Draw { target, clear: flags & 1 != 0 || flags & 4 != 0, depth: flags & 2 != 0, smooth: flags & 4 != 0, vertices, instances }
            }
            None => Work::Dispatch { groups },
        };
        let mut uniforms = [0u8; RECORD];
        for (k, v) in values.iter().enumerate() {
            uniforms[4 * k..4 * k + 4].copy_from_slice(&v.to_le_bytes());
        }
        self.pending.push(Dispatch { pipeline, work, resources, uniforms });
        Some(())
    }

    /// Submits the queued work in order: runs of dispatches share a compute
    /// pass, and each draw gets a render pass.
    pub fn flush(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, renderer: &mut Renderer) -> Option<()> {
        if self.pending.is_empty() {
            return Some(());
        }
        let pending = std::mem::take(&mut self.pending);
        // Attachment sizes change as scopes animate: keep a few of each.
        if self.depths.len() > 8 {
            self.depths.clear();
        }
        if self.samples.len() > 8 {
            self.samples.clear();
        }
        for d in &pending {
            if let (Pipeline::Render(module, built), Work::Draw { target, depth, smooth, .. }) = (&mut self.pipelines[d.pipeline], &d.work) {
                let format = self.textures[target].format;
                let key = variant(format, *depth, *smooth);
                if !built.contains_key(&key) {
                    let pipeline = checked(device, || render_pipeline(device, module, format, *depth, *smooth)).ok()?;
                    built.insert(key, pipeline);
                }
                let (width, height) = (self.textures[target].width, self.textures[target].height);
                let count = if *smooth { SAMPLES } else { 1 };
                let attachment = |label, format| {
                    device
                        .create_texture(&wgpu::TextureDescriptor {
                            label: Some(label),
                            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
                            mip_level_count: 1,
                            sample_count: count,
                            dimension: wgpu::TextureDimension::D2,
                            format,
                            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                            view_formats: &[],
                        })
                        .create_view(&Default::default())
                };
                if *depth && !self.depths.contains_key(&(width, height, count)) {
                    self.depths.insert((width, height, count), attachment("hd depth", wgpu::TextureFormat::Depth32Float));
                }
                if *smooth && !self.samples.contains_key(&(width, height, format)) {
                    let color = wgpu_format(format).unwrap_or(wgpu::TextureFormat::Rgba16Float);
                    self.samples.insert((width, height, format), attachment("hd samples", color));
                }
            }
        }
        // Filled at creation, not by a queued write: a frame's work is
        // submitted at once, and queued writes would all land before it.
        let records: Vec<u8> = pending.iter().flat_map(|d| d.uniforms).collect();
        let uniforms = wgpu::util::DeviceExt::create_buffer_init(
            device,
            &wgpu::util::BufferInitDescriptor { label: Some("hd uniforms"), contents: &records, usage: wgpu::BufferUsages::UNIFORM },
        );
        let sampler = self.sampler.get_or_insert_with(|| {
            device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("hd bilinear"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            })
        }).clone();
        let bind = |i: usize, d: &Dispatch| {
            let mut entries = vec![wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &uniforms, offset: (i * RECORD) as u64, size: wgpu::BufferSize::new(RECORD as u64) }),
            }];
            for (k, r) in d.resources.iter().enumerate() {
                let resource = match *r {
                    Resource::Texture(id) => wgpu::BindingResource::TextureView(&self.textures[&id].view),
                    Resource::Buffer(id) => self.buffers[&id].as_entire_binding(),
                    Resource::Sampler => wgpu::BindingResource::Sampler(&sampler),
                };
                entries.push(wgpu::BindGroupEntry { binding: k as u32 + 1, resource });
            }
            let layout = match (&self.pipelines[d.pipeline], &d.work) {
                (Pipeline::Compute(p), _) => p.get_bind_group_layout(0),
                (Pipeline::Render(_, built), Work::Draw { target, depth, smooth, .. }) => built[&variant(self.textures[target].format, *depth, *smooth)].get_bind_group_layout(0),
                (Pipeline::Render(..), _) => unreachable!("queue pairs render pipelines with draws"),
            };
            device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("hd work"), layout: &layout, entries: &entries })
        };
        let mut binds = Vec::with_capacity(pending.len());
        let mut fresh = Vec::new();
        for (i, d) in pending.iter().enumerate() {
            let kinds = d.resources.iter().map(|r| match *r {
                Resource::Texture(id) => self.textures[&id].format as i64,
                Resource::Buffer(_) => -1,
                Resource::Sampler => -2,
            });
            let signature = (d.pipeline, kinds.collect::<Vec<i64>>());
            if self.validated.contains(&signature) {
                binds.push(bind(i, d));
            } else {
                // A shader whose bindings don't match what hd binds is an error, not a crash.
                binds.push(checked(device, || bind(i, d)).ok()?);
                fresh.push(signature);
            }
        }
        self.validated.extend(fresh);
        let mut commands = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("hd work") });
        // Passes in the current command buffer. A frame with hundreds of
        // shader passes in one command buffer can stall a Metal GPU for good
        // (and nothing can cancel committed work), so they go in pieces.
        let mut recorded = 0;
        let mut at = 0;
        while at < pending.len() {
            if recorded >= PASSES_PER_BUFFER {
                let full = std::mem::replace(&mut commands, device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("hd work") }));
                renderer.record(queue, full.finish());
                recorded = 0;
            }
            if let Work::Draw { target, clear, depth, smooth, vertices, instances } = pending[at].work {
                let load = if clear { wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT) } else { wgpu::LoadOp::Load };
                let t = &self.textures[&target];
                let count = if smooth { SAMPLES } else { 1 };
                let depth_view = if depth { self.depths.get(&(t.width, t.height, count)) } else { None };
                // A smooth draw renders into the multisampled texture and
                // resolves into the target; its samples aren't kept.
                let (view, resolve_target, store) = if smooth {
                    (&self.samples[&(t.width, t.height, t.format)], Some(&t.view), wgpu::StoreOp::Discard)
                } else {
                    (&t.view, None, wgpu::StoreOp::Store)
                };
                let mut pass = commands.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("hd draw"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view,
                        depth_slice: None,
                        resolve_target,
                        ops: wgpu::Operations { load, store },
                    })],
                    depth_stencil_attachment: depth_view.map(|view| wgpu::RenderPassDepthStencilAttachment {
                        view,
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                if let Pipeline::Render(_, built) = &self.pipelines[pending[at].pipeline] {
                    pass.set_pipeline(&built[&variant(self.textures[&target].format, depth, smooth)]);
                }
                pass.set_bind_group(0, &binds[at], &[]);
                pass.draw(0..vertices, 0..instances);
                at += 1;
                recorded += 1;
                continue;
            }
            let labeled = std::env::var_os("NIPPO_PASS_LABELS").is_some();
            let label = if labeled { format!("k{} {:?}", pending[at].pipeline, pending[at].work_groups()) } else { "hd dispatches".to_string() };
            let mut pass = commands.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some(&label), timestamp_writes: None });
            let first = at;
            while at < pending.len() {
                let Work::Dispatch { groups } = pending[at].work else { break };
                if (labeled && at > first) || recorded >= PASSES_PER_BUFFER {
                    break;
                }
                if let Pipeline::Compute(p) = &self.pipelines[pending[at].pipeline] {
                    pass.set_pipeline(p);
                }
                pass.set_bind_group(0, &binds[at], &[]);
                pass.dispatch_workgroups(groups.0, groups.1, 1);
                at += 1;
                recorded += 1;
            }
        }
        renderer.record(queue, commands.finish());
        // Vello draws textures as images and keeps its own copy until told
        // they changed: a draw's target changed, as did any bound texture.
        for d in &pending {
            if let Work::Draw { target, .. } = d.work {
                self.touched(renderer, target);
            }
            for r in &d.resources {
                if let Resource::Texture(id) = *r {
                    self.touched(renderer, id);
                }
            }
        }
        Some(())
    }
}

/// A render pipeline over `module` drawing premultiplied over a target of
/// texture `format`.
fn render_pipeline(device: &wgpu::Device, module: &wgpu::ShaderModule, format: u32, depth: bool, smooth: bool) -> wgpu::RenderPipeline {
    let target = wgpu::ColorTargetState {
        format: wgpu_format(format).unwrap_or(wgpu::TextureFormat::Rgba16Float),
        blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
        write_mask: wgpu::ColorWrites::ALL,
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("hd shader"),
        layout: None,
        vertex: wgpu::VertexState { module, entry_point: None, compilation_options: Default::default(), buffers: &[] },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: depth.then(|| wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::LessEqual),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState { count: if smooth { SAMPLES } else { 1 }, ..Default::default() },
        fragment: Some(wgpu::FragmentState { module, entry_point: None, compilation_options: Default::default(), targets: &[Some(target)] }),
        multiview_mask: None,
        cache: None,
    })
}
