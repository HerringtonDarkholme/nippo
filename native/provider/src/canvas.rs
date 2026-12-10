//! `native.Gpu`: runs the command list hd encodes for a frame, draws the
//! frame with Vello, and writes the pixels into the open output. Offscreen
//! work is hd's plan (`pkg.plan`); this file only executes it, through
//! `resources`: textures, Vello renders into them, and compute dispatches.
//!
//! Drawing is pipelined: `draw` submits its frame, offscreen work and all,
//! as one submission, then reads back the frames older than `IN_FLIGHT`,
//! so the GPU draws while hd builds the next frame. A ring of readback
//! buffers takes turns; `flush` reads back the rest.
//!
//! The encoding is `pkg.display`'s and `pkg.plan`'s: a background `r g b a`,
//! then commands, each an opcode and its numbers.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::mpsc::{sync_channel, SyncSender};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use vello::kurbo::{Affine, BezPath, Cap, Join, Point, Rect, Stroke};
use vello::peniko::{Blob, BlendMode, FontData, Brush, Color, Compose, Fill, Gradient, ImageAlphaType, ImageBrush, ImageData, ImageFormat, Mix};
use vello::wgpu;
use vello::{AaConfig, AaSupport, Glyph, RenderParams, Renderer, RendererOptions, Scene};

use crate::resources::{Resource, Resources};
use crate::{text, BAD_KERNEL, bytes, floats, instance, release, shared, BAD_INPUT, ENCODER_FAILED, GPU_FAILED, NOT_OPEN, NO_GPU, OK};

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer,
}

struct Target {
    width: u32,
    height: u32,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    /// One buffer for each frame in flight.
    readback: Vec<wgpu::Buffer>,
    /// The buffer the next frame is copied into.
    next: usize,
    /// A frame submitted but not yet read back: its buffer and submission.
    pending: std::collections::VecDeque<(usize, wgpu::SubmissionIndex)>,
    padded_row: u32,
    /// The last frame's pixels, kept for `repeat`; the writer shares them.
    pixels: Arc<Vec<u8>>,
    /// The encoder session frames go to.
    session: i32,
    /// Nanoseconds waiting for the GPU to finish frames, and for the encoder to take them.
    gpu_wait: f64,
    encoder_wait: f64,
    /// The conversion every frame goes through before readback, if hd set one.
    convert: Option<Convert>,
}

/// A compute pipeline of hd's that turns the finished frame (binding 0)
/// into the bytes the encoder takes (binding 1, a storage buffer).
struct Convert {
    pipeline: wgpu::ComputePipeline,
    bind: wgpu::BindGroup,
    output: wgpu::Buffer,
    bytes: u32,
    groups: (u32, u32),
}

struct Canvas {
    gpu: Option<Gpu>,
    target: Option<Target>,
    scene: Scene,
    /// Images hd loaded, by the ids `image` returned.
    images: Vec<ImageBrush>,
    /// The shaper's fonts, copied when it has found more.
    fonts: Vec<(FontData, Vec<i16>)>,
    /// Textures and pipelines hd made, by its numbers.
    resources: Resources,
}

/// The canvas runs on a thread of its own, so hd builds the next frames
/// while this one is encoded, drawn and read back. Draws and repeats are
/// posted: hd goes on at once, up to `AHEAD` posts and `DRAWS_AHEAD` draws
/// ahead, and a failure is reported by a later call. Every other call
/// waits for its answer. The canvas is made on its thread and never
/// leaves it.
struct Worker {
    jobs: Option<SyncSender<Job>>,
    thread: Option<std::thread::JoinHandle<()>>,
    /// The first failure of a posted job, `OK` until then.
    failed: Arc<AtomicI32>,
    /// Draws posted and not yet run, and the signal that one has run.
    draws: Arc<(Mutex<usize>, Condvar)>,
    /// Nanoseconds hd spent in canvas calls.
    in_calls: f64,
}

type Job = Box<dyn FnOnce(&mut Canvas) + Send>;

impl Worker {
    fn new() -> Worker {
        let (jobs, inbox) = sync_channel::<Job>(ahead());
        let thread = std::thread::Builder::new()
            .name("nippo canvas".into())
            .spawn(move || {
                let mut canvas = Canvas { gpu: None, target: None, scene: Scene::new(), images: Vec::new(), fonts: Vec::new(), resources: Resources::new() };
                for job in inbox {
                    job(&mut canvas);
                }
            })
            .ok();
        Worker { jobs: Some(jobs), thread, failed: Arc::new(AtomicI32::new(OK)), draws: Arc::new((Mutex::new(0), Condvar::new())), in_calls: 0.0 }
    }

    /// Runs `f` on the canvas's thread and waits for its answer.
    fn call<R: Send + 'static>(&mut self, f: impl FnOnce(&mut Canvas) -> R + Send + 'static) -> Option<R> {
        let started = Instant::now();
        let (answer, answered) = sync_channel(1);
        let sent = self.jobs.as_ref()?.send(Box::new(move |canvas: &mut Canvas| {
            let _ = answer.send(f(canvas));
        }));
        let result = sent.ok().and_then(|_| answered.recv().ok());
        self.in_calls += started.elapsed().as_nanos() as f64;
        result
    }

    /// Queues `f` without waiting; the code of an earlier failure, if any.
    fn post(&mut self, f: impl FnOnce(&mut Canvas) -> i32 + Send + 'static) -> i32 {
        let started = Instant::now();
        let failed = self.failed.load(Ordering::Acquire);
        if failed != OK {
            return failed;
        }
        let flag = Arc::clone(&self.failed);
        let Some(jobs) = self.jobs.as_ref() else { return NOT_OPEN };
        let sent = jobs.send(Box::new(move |canvas: &mut Canvas| {
            let code = f(canvas);
            if code != OK {
                let _ = flag.compare_exchange(OK, code, Ordering::AcqRel, Ordering::Acquire);
            }
        }));
        self.in_calls += started.elapsed().as_nanos() as f64;
        if sent.is_err() { GPU_FAILED } else { OK }
    }

    /// Posts a draw once fewer than `DRAWS_AHEAD` wait to run: a draw
    /// holds its frame's footage until it runs.
    fn post_draw(&mut self, f: impl FnOnce(&mut Canvas) -> i32 + Send + 'static) -> i32 {
        let started = Instant::now();
        {
            let (count, ran) = &*self.draws;
            let mut waiting = count.lock().unwrap_or_else(|e| e.into_inner());
            while *waiting >= DRAWS_AHEAD {
                // A canvas thread that died (a panic) never counts down.
                if self.thread.as_ref().is_none_or(|t| t.is_finished()) {
                    return GPU_FAILED;
                }
                waiting = ran.wait_timeout(waiting, Duration::from_millis(100)).map(|(w, _)| w).unwrap_or_else(|e| e.into_inner().0);
            }
            *waiting += 1;
        }
        self.in_calls += started.elapsed().as_nanos() as f64;
        let draws = Arc::clone(&self.draws);
        self.post(move |canvas| {
            let code = f(canvas);
            let (count, ran) = &*draws;
            *count.lock().unwrap_or_else(|e| e.into_inner()) -= 1;
            ran.notify_one();
            code
        })
    }

    /// The failure of a posted job, if any, else `code`.
    fn or_failed(&self, code: i32) -> i32 {
        let failed = self.failed.load(Ordering::Acquire);
        if failed != OK { failed } else { code }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.jobs = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Frames hd may post before it waits for the canvas. A held frame costs
/// hd a whole frame's build but the canvas almost nothing, and a new one
/// the other way round: with room to run ahead through a hold, hd builds
/// while the GPU and the encoder catch up. A posted repeat holds nothing;
/// a posted draw holds its command list and its footage, so fewer of them
/// wait (`DRAWS_AHEAD`). NIPPO_AHEAD overrides it.
const AHEAD: usize = 1024;

/// Draws hd may post before it waits for the canvas: each may hold
/// decoded footage frames, 8 MB each at 1080p.
const DRAWS_AHEAD: usize = 16;

fn ahead() -> usize {
    std::env::var("NIPPO_AHEAD").ok().and_then(|v| v.parse().ok()).filter(|&n| n >= 1).unwrap_or(AHEAD)
}

unsafe fn worker<'a>(this: *mut c_void) -> &'a mut Worker {
    &mut *(this as *mut Worker)
}

#[no_mangle]
pub extern "C" fn canvas_create() -> *mut c_void {
    instance(Worker::new())
}

#[no_mangle]
pub unsafe extern "C" fn canvas_destroy(this: *mut c_void) {
    release::<Worker>(this)
}

fn gpu() -> Option<Gpu> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        ..Default::default()
    }))
    .ok()?;
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("hd motion"),
        required_limits: adapter.limits(),
        ..Default::default()
    }))
    .ok()?;
    let options = RendererOptions { use_cpu: false, antialiasing_support: AaSupport::area_only(), num_init_threads: None, pipeline_cache: None };
    let renderer = Renderer::new(&device, options).ok()?;
    Some(Gpu { device, queue, renderer })
}

#[no_mangle]
pub unsafe extern "C" fn canvas_open(this: *mut c_void, width: u32, height: u32, session: i32) -> i32 {
    worker(this).call(move |canvas| open(canvas, width, height, session)).unwrap_or(GPU_FAILED)
}

fn open(canvas: &mut Canvas, width: u32, height: u32, session: i32) -> i32 {
    if canvas.gpu.is_none() {
        canvas.gpu = gpu();
    }
    let Some(gpu) = canvas.gpu.as_ref() else { return NO_GPU };
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("frame"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let padded_row = (width * 4).div_ceil(256) * 256;
    let readback = readback_ring(&gpu.device, (padded_row * height) as u64);
    let pixels = Arc::new(Vec::new());
    canvas.target = Some(Target {
        width,
        height,
        texture,
        view,
        readback,
        next: 0,
        pending: std::collections::VecDeque::new(),
        padded_row,
        pixels,
        session,
        gpu_wait: 0.0,
        encoder_wait: 0.0,
        convert: None,
    });
    OK
}

/// One readback buffer of `size` bytes for each frame in flight.
fn readback_ring(device: &wgpu::Device, size: u64) -> Vec<wgpu::Buffer> {
    (0..in_flight())
        .map(|_| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("readback"),
                size,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            })
        })
        .collect()
}

/// From now on, frames go through compute pipeline `pipeline`, dispatched
/// `groups_x` × `groups_y`, into `bytes` bytes that are read back and sent
/// as they are. A negative `pipeline` sends the frame's RGBA again.
#[no_mangle]
pub unsafe extern "C" fn canvas_output(this: *mut c_void, pipeline: i32, bytes: u32, groups_x: u32, groups_y: u32) -> i32 {
    worker(this).call(move |canvas| output(canvas, pipeline, bytes, groups_x, groups_y)).unwrap_or(GPU_FAILED)
}

fn output(canvas: &mut Canvas, pipeline: i32, bytes: u32, groups_x: u32, groups_y: u32) -> i32 {
    let (Some(gpu), Some(target)) = (canvas.gpu.as_ref(), canvas.target.as_mut()) else { return NOT_OPEN };
    let code = drain(gpu, target);
    if code != OK {
        return code;
    }
    if pipeline < 0 {
        target.convert = None;
        target.readback = readback_ring(&gpu.device, (target.padded_row * target.height) as u64);
        target.next = 0;
        return OK;
    }
    let Some(compute) = canvas.resources.compute(pipeline as usize) else { return BAD_INPUT };
    if bytes == 0 || bytes % 4 != 0 {
        return BAD_INPUT;
    }
    let device = &gpu.device;
    let out = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("converted frame"),
        size: bytes as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let bound = crate::resources::checked(device, || {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("convert"),
            layout: &compute.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&target.view) },
                wgpu::BindGroupEntry { binding: 1, resource: out.as_entire_binding() },
            ],
        })
    });
    let Ok(bind) = bound else { return BAD_INPUT };
    target.readback = readback_ring(device, bytes as u64);
    target.next = 0;
    target.convert = Some(Convert { pipeline: compute.clone(), bind, output: out, bytes, groups: (groups_x, groups_y) });
    OK
}

/// Reads numbers off the front of an encoded list.
struct Reader<'a> {
    numbers: &'a [f32],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [f32]> {
        let slice = self.numbers.get(self.at..self.at + n)?;
        self.at += n;
        Some(slice)
    }

    fn one(&mut self) -> Option<f32> {
        self.take(1).map(|n| n[0])
    }

    fn color(&mut self) -> Option<Color> {
        let c = self.take(4)?;
        Some(Color::new([c[0], c[1], c[2], c[3]]))
    }

    fn transform(&mut self) -> Option<Affine> {
        let t = self.take(6)?;
        Some(Affine::new([t[0] as f64, t[1] as f64, t[2] as f64, t[3] as f64, t[4] as f64, t[5] as f64]))
    }

    /// A paint: a kind (0 solid, 1 linear, 2 radial), then its numbers.
    fn paint(&mut self) -> Option<Brush> {
        match self.one()? as u32 {
            0 => Some(Brush::Solid(self.color()?)),
            1 => {
                let p = self.take(4)?;
                let gradient = Gradient::new_linear((p[0] as f64, p[1] as f64), (p[2] as f64, p[3] as f64));
                Some(Brush::Gradient(gradient.with_stops(self.stops()?.as_slice())))
            }
            2 => {
                let p = self.take(3)?;
                let gradient = Gradient::new_radial((p[0] as f64, p[1] as f64), p[2]);
                Some(Brush::Gradient(gradient.with_stops(self.stops()?.as_slice())))
            }
            _ => None,
        }
    }

    /// Gradient stops: a count, then `offset r g b a` each.
    fn stops(&mut self) -> Option<Vec<(f32, Color)>> {
        let count = self.one()? as usize;
        (0..count).map(|_| Some((self.one()?, self.color()?))).collect()
    }

    /// A fill rule: 0 nonzero, 1 even-odd.
    fn rule(&mut self) -> Option<Fill> {
        match self.one()? as u32 {
            0 => Some(Fill::NonZero),
            1 => Some(Fill::EvenOdd),
            _ => None,
        }
    }

    /// A stroke style: `width cap join miter dash_offset k dashes(k)`.
    fn stroke(&mut self) -> Option<Stroke> {
        let s = self.take(6)?;
        let cap = match s[1] as u32 {
            0 => Cap::Butt,
            1 => Cap::Round,
            2 => Cap::Square,
            _ => return None,
        };
        let join = match s[2] as u32 {
            0 => Join::Miter,
            1 => Join::Round,
            2 => Join::Bevel,
            _ => return None,
        };
        let (offset, count) = (s[4] as f64, s[5] as usize);
        let mut stroke = Stroke::new(s[0] as f64).with_caps(cap).with_join(join).with_miter_limit(s[3] as f64);
        if count > 0 {
            let dashes: Vec<f64> = self.take(count)?.iter().map(|&d| d as f64).collect();
            // A pattern with no length would never advance.
            if dashes.iter().all(|&d| d >= 0.0) && dashes.iter().sum::<f64>() > 0.0 {
                stroke = stroke.with_dashes(offset, dashes);
            }
        }
        Some(stroke)
    }

    /// A path: its length, then verbs, each followed by its points.
    fn path(&mut self) -> Option<BezPath> {
        let len = self.one()? as usize;
        let p = self.take(len)?;
        let point = |i: usize| Point::new(p[i] as f64, p[i + 1] as f64);
        let mut path = BezPath::new();
        let mut i = 0;
        while i < p.len() {
            let n = match p[i] as u32 { 0 | 1 => 2, 2 => 4, 3 => 6, 4 => 0, _ => return None };
            if i + 1 + n > p.len() {
                return None;
            }
            match p[i] as u32 {
                0 => path.move_to(point(i + 1)),
                1 => path.line_to(point(i + 1)),
                2 => path.quad_to(point(i + 1), point(i + 3)),
                3 => path.curve_to(point(i + 1), point(i + 3), point(i + 5)),
                _ => path.close_path(),
            }
            i += 1 + n;
        }
        Some(path)
    }
}

/// What decoding needs besides the numbers: the GPU and hd's resources.
struct Context<'a> {
    gpu: &'a mut Gpu,
    resources: &'a mut Resources,
    fonts: &'a [(FontData, Vec<i16>)],
    frames: &'a Frames,
    images: &'a [ImageBrush],
    /// Why decoding stopped, when the GPU (not the list) was the problem.
    failed: Option<i32>,
    /// Offscreen renders so far this frame, to name one that times out.
    renders: usize,
}

/// Decoded footage frames by slot, as `Media` left them for one frame.
type Frames = HashMap<i32, (u32, u32, Arc<Vec<u8>>)>;

/// Builds `scene` from a frame's commands; returns its background. Renders
/// into textures and dispatches run as they come, in order; the frame's
/// own scene is rendered after.
fn decode(scene: &mut Scene, list: &[f32], full: Rect, context: &mut Context) -> Option<Color> {
    let mut r = Reader { numbers: list, at: 0 };
    let background = r.color()?;
    scene.reset();
    if ops(scene, &mut r, full, context)? {
        return None; // an end of render with no render open
    }
    let gpu = &mut *context.gpu;
    context.resources.flush(&gpu.device, &gpu.queue, &mut gpu.renderer)?;
    Some(background)
}

/// Decodes commands into `scene` until the list ends (false) or an end of
/// render (true). Transforms apply after the innermost pushed transform.
fn ops(scene: &mut Scene, r: &mut Reader, full: Rect, context: &mut Context) -> Option<bool> {
    let mut stack = vec![Affine::IDENTITY];
    while r.at < r.numbers.len() {
        let base = *stack.last()?;
        match r.one()? as u32 {
            1 => {
                let (transform, paint, rule, path) = (r.transform()?, r.paint()?, r.rule()?, r.path()?);
                scene.fill(rule, base * transform, &paint, None, &path);
            }
            2 => {
                let (transform, paint, stroke, path) = (r.transform()?, r.paint()?, r.stroke()?, r.path()?);
                scene.stroke(&stroke, base * transform, &paint, None, &path);
            }
            3 => {
                let (transform, color) = (r.transform()?, r.color()?);
                let (font, size, len) = (r.one()? as usize, r.one()?, r.one()? as usize);
                let glyphs = r.take(len)?;
                let (data, coords) = context.fonts.get(font)?;
                scene
                    .draw_glyphs(data)
                    .font_size(size)
                    .transform(base * transform)
                    .normalized_coords(coords)
                    .brush(color)
                    .draw(Fill::NonZero, glyphs.chunks_exact(3).map(|g| Glyph { id: g[0] as u32, x: g[1], y: g[2] }));
            }
            4 => {
                let opacity = r.one()?;
                scene.push_layer(Fill::NonZero, Mix::Normal, opacity.clamp(0.0, 1.0), Affine::IDENTITY, &full);
            }
            5 => scene.pop_layer(),
            7 => {
                let (transform, rule, path) = (r.transform()?, r.rule()?, r.path()?);
                scene.push_clip_layer(rule, base * transform, &path);
            }
            8 => {
                let transform = r.transform()?;
                let s = r.take(3)?;
                let image = context.images.get(s[0] as usize)?;
                let (sx, sy) = (s[1] as f64 / image.image.width as f64, s[2] as f64 / image.image.height as f64);
                scene.draw_image(image, base * transform * Affine::scale_non_uniform(sx, sy));
            }
            9 => {
                // What follows until the layer's end keeps (or, inverted, removes) the layer below.
                let compose = if r.one()? != 0.0 { Compose::DestOut } else { Compose::DestIn };
                scene.push_layer(Fill::NonZero, BlendMode::new(Mix::Normal, compose), 1.0, Affine::IDENTITY, &full);
            }
            12 => {
                let mix = match r.one()? as u32 {
                    0 => Mix::Normal,
                    1 => Mix::Multiply,
                    2 => Mix::Screen,
                    3 => Mix::Overlay,
                    4 => Mix::Darken,
                    5 => Mix::Lighten,
                    6 => Mix::ColorDodge,
                    7 => Mix::ColorBurn,
                    8 => Mix::HardLight,
                    9 => Mix::SoftLight,
                    10 => Mix::Difference,
                    11 => {
                        let add = BlendMode::new(Mix::Normal, Compose::Plus);
                        scene.push_layer(Fill::NonZero, add, 1.0, Affine::IDENTITY, &full);
                        continue;
                    }
                    _ => return None,
                };
                scene.push_layer(Fill::NonZero, BlendMode::new(mix, Compose::SrcOver), 1.0, Affine::IDENTITY, &full);
            }
            13 => {
                let transform = r.transform()?;
                let id = r.one()? as u32;
                let gpu = &mut *context.gpu;
                let image = context.resources.image(&mut gpu.renderer, id)?;
                scene.draw_image(&image, base * transform);
            }
            15 => {
                let transform = r.transform()?;
                stack.push(base * transform);
            }
            16 => {
                if stack.len() < 2 {
                    return None;
                }
                stack.pop();
            }
            20 => {
                let t = r.take(4)?;
                let gpu = &mut *context.gpu;
                context.resources.texture(&gpu.device, &mut gpu.renderer, t[0] as u32, t[1] as u32, t[2] as u32, t[3] as u32)?;
            }
            21 => {
                let id = r.one()? as u32;
                let gpu = &mut *context.gpu;
                context.resources.free(&mut gpu.renderer, id);
            }
            22 => {
                let id = r.one()? as u32;
                let (width, height) = context.resources.view(id).map(|(_, w, h)| (w, h))?;
                let mut sub = Scene::new();
                if !ops(&mut sub, r, Rect::new(0.0, 0.0, width as f64, height as f64), context)? {
                    return None; // the render never ended
                }
                if !renderable(width, height) {
                    eprintln!("nippo: an offscreen render of {width}×{height} is too large for Vello: it would overflow Vello's command buffer and hang the GPU, so the frame stops here");
                    context.failed = Some(GPU_FAILED);
                    return None;
                }
                let gpu = &mut *context.gpu;
                // Dispatches queued before this render run before it.
                context.resources.flush(&gpu.device, &gpu.queue, &mut gpu.renderer)?;
                let (view, _, _) = context.resources.view(id)?;
                let params = RenderParams { base_color: Color::TRANSPARENT, width, height, antialiasing_method: AaConfig::Area };
                gpu.renderer.render_to_texture(&gpu.device, &gpu.queue, &sub, view, &params).ok()?;
                context.resources.touched(&mut gpu.renderer, id);
                context.renders += 1;
                let code = bound(gpu, &format!("offscreen render {} ({width}×{height}) and the work queued before it", context.renders));
                if code != OK {
                    context.failed = Some(code);
                    return None;
                }
            }
            23 => return Some(true),
            24 | 26 => {
                // 24 dispatch: `pipeline groups_x groups_y`; 26 draw: `pipeline
                // target flags vertices instances`, flags 1 to clear the
                // target, 2 to test depth and 4 to draw 4× multisampled. Then `n (kind id)(n) k uniforms(k)`; kinds: 0 texture, 1 buffer, 2 the bilinear sampler.
                let opcode = r.numbers[r.at - 1] as u32;
                let pipeline = r.one()? as usize;
                let (draw, groups) = if opcode == 26 {
                    let d = r.take(4)?;
                    (Some((d[0] as u32, d[1] as u32, d[2] as u32, d[3] as u32)), (0, 0))
                } else {
                    let g = r.take(2)?;
                    (None, (g[0] as u32, g[1] as u32))
                };
                let n = r.one()? as usize;
                let pairs = r.take(2 * n)?;
                let mut resources = Vec::with_capacity(n);
                for pair in pairs.chunks_exact(2) {
                    resources.push(match pair[0] as u32 {
                        0 => Resource::Texture(pair[1] as u32),
                        1 => Resource::Buffer(pair[1] as u32),
                        2 => Resource::Sampler,
                        _ => return None,
                    });
                }
                let count = r.one()? as usize;
                let values = r.take(count)?;
                context.resources.queue(pipeline, draw, groups, resources, values)?;
            }
            27 => {
                // upload: `texture slot time`, the footage frame Media left in
                // `slot`; the time only tells programs apart.
                let t = r.take(3)?;
                let (width, height, rgba) = context.frames.get(&(t[1] as i32))?;
                let gpu = &mut *context.gpu;
                context.resources.upload(&gpu.device, &gpu.queue, &mut gpu.renderer, t[0] as u32, *width, *height, &rgba[..])?;
            }
            25 => {
                let id = r.one()? as u32;
                let count = r.one()? as usize;
                let data = r.take(count)?;
                let gpu = &mut *context.gpu;
                context.resources.buffer(&gpu.device, &gpu.queue, id, data)?;
            }
            _ => return None,
        }
    }
    Some(false)
}

/// A buffer the writer of `session` is done with and nothing else holds,
/// or a new one.
fn spare(session: i32) -> Vec<u8> {
    let shared = shared();
    let Some(pipe) = shared.sessions.get(&session) else { return Vec::new() };
    while let Ok(buffer) = pipe.spare.try_recv() {
        if let Ok(buffer) = Arc::try_unwrap(buffer) {
            return buffer;
        }
    }
    Vec::new()
}

/// Queues one frame of pixels for the writer thread of encoder `session`.
/// The shared lock is released before the send, which may wait for ffmpeg.
fn send(session: i32, pixels: Arc<Vec<u8>>, waited: &mut f64) -> i32 {
    let frames = {
        let shared = shared();
        let Some(pipe) = shared.sessions.get(&session) else { return NOT_OPEN };
        let Some(frames) = pipe.frames.as_ref() else { return NOT_OPEN };
        frames.clone()
    };
    let started = Instant::now();
    let sent = frames.send(pixels);
    *waited += started.elapsed().as_nanos() as f64;
    if sent.is_err() { ENCODER_FAILED } else { OK }
}

/// Frames submitted but not yet read back, at most: 1 reads each frame
/// back while the next is drawn. More measured no faster on a shared GPU;
/// NIPPO_IN_FLIGHT overrides it.
const IN_FLIGHT: usize = 1;

fn in_flight() -> usize {
    std::env::var("NIPPO_IN_FLIGHT").ok().and_then(|v| v.parse().ok()).filter(|&n| n >= 1).unwrap_or(IN_FLIGHT) + 1
}

/// Command buffers a frame may gather before they go to the GPU and the
/// frame waits for them; NIPPO_BATCH overrides it. A heavy frame (many
/// offscreen renders and shader passes) then reaches the GPU as several
/// bounded submissions instead of one, and the buffers each part freed
/// return to the pool. Committed GPU work can't be cancelled, and one
/// huge submission has hung Apple GPUs for good.
const BATCH: usize = 8;

fn batch_limit() -> usize {
    std::env::var("NIPPO_BATCH").ok().and_then(|v| v.parse().ok()).filter(|&n| n >= 1).unwrap_or(BATCH)
}

/// Whether Vello can render a `width`×`height` target. It reserves 64
/// command slots for each 16×16 tile in a buffer of 2^23 slots; past half
/// of it there's too little room left for the commands, and an overflow
/// makes its GPU stages loop forever rather than fail.
fn renderable(width: u32, height: u32) -> bool {
    let tiles = (width as u64).div_ceil(16) * (height as u64).div_ceil(16);
    tiles * 64 <= 1 << 22
}

/// Seconds nippo waits for the GPU to finish a submission before it gives
/// up on the render; NIPPO_GPU_TIMEOUT overrides it.
const GPU_TIMEOUT: u64 = 20;

fn gpu_timeout() -> Duration {
    Duration::from_secs(std::env::var("NIPPO_GPU_TIMEOUT").ok().and_then(|v| v.parse().ok()).filter(|&n| n >= 1).unwrap_or(GPU_TIMEOUT))
}

/// Waits for `submission`. Past the timeout it says so and fails, rather
/// than waiting forever on a GPU that has stopped.
fn wait(gpu: &Gpu, submission: wgpu::SubmissionIndex, what: &str) -> i32 {
    let timeout = gpu_timeout();
    match gpu.device.poll(wgpu::PollType::Wait { submission_index: Some(submission), timeout: Some(timeout) }) {
        Ok(_) => OK,
        Err(wgpu::PollError::Timeout) => {
            eprintln!(
                "nippo: the GPU did not finish {what} in {} s, so the render stops here. Work already on the GPU can't be cancelled: if it stays busy, restart the machine. NIPPO_GPU_TIMEOUT sets the wait; NIPPO_BATCH=2 submits a heavy frame in smaller parts.",
                timeout.as_secs()
            );
            GPU_FAILED
        }
        Err(_) => GPU_FAILED,
    }
}

/// Once the open batch holds `batch_limit()` command buffers, submits
/// them and waits for them to finish; `what` names them if they time out.
fn bound(gpu: &mut Gpu, what: &str) -> i32 {
    if gpu.renderer.batch_len() < batch_limit() {
        return OK;
    }
    match gpu.renderer.submit_part(&gpu.queue) {
        Some(submission) => wait(gpu, submission, what),
        None => OK,
    }
}

/// Reads back every pending frame, oldest first.
fn drain(gpu: &Gpu, target: &mut Target) -> i32 {
    while !target.pending.is_empty() {
        let code = read_back(gpu, target);
        if code != OK {
            return code;
        }
    }
    OK
}

/// Waits for the oldest pending frame, if any, copies its pixels out of the
/// padded rows into a spare buffer (the frame's only copy), and hands
/// them to the encoder.
fn read_back(gpu: &Gpu, target: &mut Target) -> i32 {
    let Some((slot, submission)) = target.pending.pop_front() else { return OK };
    let started = Instant::now();
    let code = wait(gpu, submission, "the frame's main picture and its readback");
    if code != OK {
        return code;
    }
    target.gpu_wait += started.elapsed().as_nanos() as f64;
    let buffer = &target.readback[slot];
    {
        let Ok(data) = buffer.slice(..).get_mapped_range() else { return GPU_FAILED };
        // Let go of the last frame first, so its buffer can come back.
        target.pixels = Arc::new(Vec::new());
        let mut pixels = spare(target.session);
        pixels.clear();
        match &target.convert {
            Some(convert) => pixels.extend_from_slice(&data[..convert.bytes as usize]),
            None => {
                for row in data.chunks(target.padded_row as usize).take(target.height as usize) {
                    pixels.extend_from_slice(&row[..(target.width * 4) as usize]);
                }
            }
        }
        target.pixels = Arc::new(pixels);
    }
    buffer.unmap();
    let mut waited = 0.0;
    let code = send(target.session, target.pixels.clone(), &mut waited);
    target.encoder_wait += waited;
    code
}

#[no_mangle]
pub unsafe extern "C" fn canvas_draw(this: *mut c_void, list: *const f32, list_len: usize) -> i32 {
    let list = floats(list, list_len).to_vec();
    // The footage frames this frame draws, as Media left them for it:
    // Media fills the table for the next frame while this one draws.
    let frames = shared().frames.clone();
    worker(this).post_draw(move |canvas| draw(canvas, &list, &frames))
}

fn draw(canvas: &mut Canvas, list: &[f32], frames: &Frames) -> i32 {
    {
        let shared = shared();
        if canvas.fonts.len() != shared.fonts.len() {
            canvas.fonts = shared.fonts.clone();
        }
    }
    let (Some(gpu), Some(target)) = (canvas.gpu.as_mut(), canvas.target.as_mut()) else { return NOT_OPEN };
    let full = Rect::new(0.0, 0.0, target.width as f64, target.height as f64);
    // The frame, offscreen work included, goes to the GPU as one
    // submission, or as several bounded ones when it is heavy (`bound`).
    gpu.renderer.begin_batch();
    let t0 = Instant::now();
    let background = {
        let mut context = Context { gpu, resources: &mut canvas.resources, fonts: &canvas.fonts, frames, images: &canvas.images, failed: None, renders: 0 };
        match decode(&mut canvas.scene, list, full, &mut context) {
            Some(background) => background,
            None => return context.failed.unwrap_or(BAD_INPUT),
        }
    };
    let code = bound(gpu, "the frame's last shader passes");
    if code != OK {
        return code;
    }
    let t1 = Instant::now();
    let params = RenderParams { base_color: background, width: target.width, height: target.height, antialiasing_method: AaConfig::Area };
    // The queue runs in order, so this render starts after the last frame's copy.
    if gpu.renderer.render_to_texture(&gpu.device, &gpu.queue, &canvas.scene, &target.view, &params).is_err() {
        return GPU_FAILED;
    }
    let t2 = Instant::now();
    let slot = target.next;
    let mut commands = gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("readback") });
    if let Some(convert) = &target.convert {
        {
            let mut pass = commands.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("convert"), timestamp_writes: None });
            pass.set_pipeline(&convert.pipeline);
            pass.set_bind_group(0, &convert.bind, &[]);
            pass.dispatch_workgroups(convert.groups.0, convert.groups.1, 1);
        }
        commands.copy_buffer_to_buffer(&convert.output, 0, &target.readback[slot], 0, convert.bytes as u64);
    } else {
        commands.copy_texture_to_buffer(
            target.texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &target.readback[slot],
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(target.padded_row), rows_per_image: None },
            },
            wgpu::Extent3d { width: target.width, height: target.height, depth_or_array_layers: 1 },
        );
    }
    gpu.renderer.record(&gpu.queue, commands.finish());
    let Some(submission) = gpu.renderer.submit_batch(&gpu.queue) else { return GPU_FAILED };
    let t3 = Instant::now();
    target.readback[slot].slice(..).map_async(wgpu::MapMode::Read, |_| {});
    target.next = (slot + 1) % target.readback.len();
    target.pending.push_back((slot, submission));
    // The oldest frames go to the encoder once the ring is full.
    while target.pending.len() >= target.readback.len() {
        let code = read_back(gpu, target);
        if code != OK {
            return code;
        }
    }
    times::note([t1 - t0, t2 - t1, t3 - t2, t3.elapsed(), t0.elapsed()]);
    OK
}

/// With NIPPO_TIMES set, where the canvas thread's time goes, printed every
/// 300 frames: decoding the list (offscreen renders and dispatches
/// included), the final Vello render, submitting, reading back, in all.
mod times {
    use std::sync::Mutex;
    use std::time::Duration;
    static SUM: Mutex<([f64; 5], u32)> = Mutex::new(([0.0; 5], 0));
    pub fn note(parts: [Duration; 5]) {
        if std::env::var_os("NIPPO_TIMES").is_none() {
            return;
        }
        let mut sum = SUM.lock().unwrap();
        for (k, d) in parts.iter().enumerate() {
            sum.0[k] += d.as_secs_f64() * 1000.0;
        }
        sum.1 += 1;
        if sum.1 == 300 {
            let n = sum.1 as f64;
            eprintln!(
                "canvas ms/frame: decode {:.2}  final render {:.2}  submit {:.2}  readback {:.2}  total {:.2}",
                sum.0[0] / n, sum.0[1] / n, sum.0[2] / n, sum.0[3] / n, sum.0[4] / n
            );
            *sum = ([0.0; 5], 0);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn canvas_repeat(this: *mut c_void) -> i32 {
    worker(this).post(repeat)
}

fn repeat(canvas: &mut Canvas) -> i32 {
    let (Some(gpu), Some(target)) = (canvas.gpu.as_ref(), canvas.target.as_mut()) else { return NOT_OPEN };
    // The frame to repeat may still be on the GPU: read back everything.
    let code = drain(gpu, target);
    if code != OK {
        return code;
    }
    if target.pixels.is_empty() {
        return NOT_OPEN;
    }
    let mut waited = 0.0;
    let code = send(target.session, target.pixels.clone(), &mut waited);
    target.encoder_wait += waited;
    code
}

#[no_mangle]
pub unsafe extern "C" fn canvas_flush(this: *mut c_void) -> i32 {
    let w = worker(this);
    let code = w
        .call(|canvas| match (canvas.gpu.as_ref(), canvas.target.as_mut()) {
            (Some(gpu), Some(target)) => drain(gpu, target),
            _ => NOT_OPEN,
        })
        .unwrap_or(GPU_FAILED);
    w.or_failed(code)
}

/// Writes nanoseconds hd spent in canvas calls, and the canvas's thread
/// spent waiting for the GPU and for the encoder, then resets them.
#[no_mangle]
pub unsafe extern "C" fn canvas_timings(this: *mut c_void, out: *mut f64, out_len: usize) -> i32 {
    if out.is_null() || out_len < 3 {
        return BAD_INPUT;
    }
    let w = worker(this);
    let waits = w.call(|canvas| match canvas.target.as_mut() {
        Some(target) => {
            let waits = (target.gpu_wait, target.encoder_wait);
            target.gpu_wait = 0.0;
            target.encoder_wait = 0.0;
            waits
        }
        None => (0.0, 0.0),
    });
    let out = std::slice::from_raw_parts_mut(out, out_len);
    out[0] = w.in_calls;
    w.in_calls = 0.0;
    let (gpu, encoder) = waits.unwrap_or((0.0, 0.0));
    out[1] = gpu;
    out[2] = encoder;
    OK
}

/// Decodes a PNG or JPEG; writes its width and height into `size` and
/// returns its id.
#[no_mangle]
pub unsafe extern "C" fn canvas_image(this: *mut c_void, data: *const u8, data_len: usize, size: *mut f32, size_len: usize) -> i32 {
    if size.is_null() || size_len < 2 {
        return BAD_INPUT;
    }
    let data = bytes(data, data_len).to_vec();
    let Some((id, width, height)) = worker(this).call(move |canvas| image(canvas, &data)).flatten() else { return BAD_INPUT };
    let out = std::slice::from_raw_parts_mut(size, size_len);
    out[0] = width as f32;
    out[1] = height as f32;
    id
}

fn image(canvas: &mut Canvas, data: &[u8]) -> Option<(i32, u32, u32)> {
    let decoded = image::load_from_memory(data).ok()?;
    let pixels = decoded.to_rgba8();
    let (width, height) = pixels.dimensions();
    let image = ImageData {
        data: Blob::new(std::sync::Arc::new(pixels.into_raw())),
        format: ImageFormat::Rgba8,
        alpha_type: ImageAlphaType::Alpha,
        width,
        height,
    };
    canvas.images.push(ImageBrush::new(image));
    Some(((canvas.images.len() - 1) as i32, width, height))
}

/// Compiles a compute shader from complete WGSL; its id, or `BAD_KERNEL`
/// with the compiler's message in `message`, cut to fit and padded with zeros.
#[no_mangle]
pub unsafe extern "C" fn canvas_compile(this: *mut c_void, wgsl: *const u8, wgsl_len: usize, message: *mut u8, message_len: usize) -> i32 {
    let source = text(wgsl, wgsl_len).to_string();
    let result = worker(this).call(move |canvas| {
        if canvas.gpu.is_none() {
            canvas.gpu = gpu();
        }
        let Some(gpu) = canvas.gpu.as_ref() else { return Err(None) };
        canvas.resources.compile(&gpu.device, &source).map_err(Some)
    });
    let Some(result) = result else { return GPU_FAILED };
    match result {
        Err(None) => NO_GPU,
        Ok(id) => id as i32,
        Err(Some(error)) => {
            if !message.is_null() && message_len > 0 {
                let out = std::slice::from_raw_parts_mut(message, message_len);
                out.fill(0);
                let bytes = error.as_bytes();
                let n = bytes.len().min(message_len - 1);
                out[..n].copy_from_slice(&bytes[..n]);
            }
            BAD_KERNEL
        }
    }
}
