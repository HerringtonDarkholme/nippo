//! `native.Gpu`: decodes the display program hd encodes into a Vello scene,
//! draws it on the GPU, and writes the pixels into the open output.
//! Effect scopes go through `effects`: drawn offscreen, processed by a
//! compute pass, and drawn back as images.
//!
//! Drawing is pipelined: `draw` submits its frame and then reads back the
//! frame before it, so the GPU draws one frame while hd builds the next.
//! Two readback buffers take turns; `flush` reads back the last one.
//!
//! The encoding is `pkg.display.encode`'s: a background `r g b a`, then
//! operations, each an opcode and its numbers.

use std::collections::HashMap;
use std::ffi::c_void;
use std::hash::{Hash, Hasher};
use std::time::Instant;

use vello::kurbo::{Affine, BezPath, Cap, Join, Point, Rect, Stroke};
use vello::peniko::{Blob, BlendMode, Brush, Color, Compose, Fill, Gradient, ImageAlphaType, ImageBrush, ImageData, ImageFormat, Mix};
use vello::wgpu;
use vello::{AaConfig, AaSupport, Glyph, RenderParams, Renderer, RendererOptions, Scene};

use crate::effects::{bucket, Effects, Pass, Scope};
use crate::{text, BAD_KERNEL, bytes, floats, instance, release, shared, Shared, BAD_INPUT, ENCODER_FAILED, GPU_FAILED, NOT_OPEN, NO_GPU, OK};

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
    /// Two buffers, so one frame can be read while the next is copied.
    readback: [wgpu::Buffer; 2],
    /// The buffer the next frame is copied into.
    next: usize,
    /// A frame submitted but not yet read back: its buffer and submission.
    pending: Option<(usize, wgpu::SubmissionIndex)>,
    padded_row: u32,
    /// The last frame's pixels, kept for `repeat`.
    pixels: Vec<u8>,
    /// The encoder session frames go to.
    session: i32,
    /// Nanoseconds waiting for the GPU to finish frames, and for the encoder to take them.
    gpu_wait: f64,
    encoder_wait: f64,
}

struct Canvas {
    gpu: Option<Gpu>,
    target: Option<Target>,
    scene: Scene,
    /// Images hd loaded, by the ids `image` returned.
    images: Vec<ImageBrush>,
    /// Nanoseconds spent inside `draw`, `repeat` and `flush`.
    in_calls: f64,
    /// Effect pipelines and textures, made when a frame first needs them.
    effects: Option<Effects>,
    /// The last frame's scope table, kept for its allocations.
    seen: HashMap<u64, Vec<Seen>>,
}

#[no_mangle]
pub extern "C" fn canvas_create() -> *mut c_void {
    instance(Canvas { gpu: None, target: None, scene: Scene::new(), images: Vec::new(), in_calls: 0.0, effects: None, seen: HashMap::new() })
}

#[no_mangle]
pub unsafe extern "C" fn canvas_destroy(this: *mut c_void) {
    release::<Canvas>(this)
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
    let canvas = &mut *(this as *mut Canvas);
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
        usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let padded_row = (width * 4).div_ceil(256) * 256;
    let buffer = || {
        gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: (padded_row * height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        })
    };
    let readback = [buffer(), buffer()];
    let pixels = Vec::with_capacity((width * height * 4) as usize);
    canvas.target = Some(Target {
        width,
        height,
        texture,
        view,
        readback,
        next: 0,
        pending: None,
        padded_row,
        pixels,
        session,
        gpu_wait: 0.0,
        encoder_wait: 0.0,
    });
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

/// What decoding needs besides the numbers: the GPU, for effect passes.
struct Context<'a> {
    gpu: &'a mut Gpu,
    effects: &'a mut Option<Effects>,
    shared: &'a Shared,
    images: &'a [ImageBrush],
    /// This frame's effect scopes, by a hash of what makes them look the
    /// way they do, so an identical scope reuses the first one's result.
    seen: HashMap<u64, Vec<Seen>>,
}

/// A scope already met this frame: where its numbers are, its result, its
/// height and the pending entry that draws it.
struct Seen {
    start: usize,
    end: usize,
    image: ImageBrush,
    height: u32,
    pending: usize,
}

/// A scope's identity: its region, scale, passes and contents, but not the
/// transform it's drawn under. `start` is just past the opcode.
fn identity<'a>(numbers: &'a [f32], start: usize, end: usize) -> impl Iterator<Item = &'a f32> {
    numbers[start..start + 5].iter().chain(&numbers[start + 11..end])
}

fn fingerprint(numbers: &[f32], start: usize, end: usize) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for n in identity(numbers, start, end) {
        n.to_bits().hash(&mut hasher);
    }
    hasher.finish()
}

/// Builds `scene` from an encoded display program; returns its background.
/// Effect scopes are collected while decoding and drawn at the end, leaves
/// first, so their passes are queued before the frame that shows them.
fn decode(scene: &mut Scene, list: &[f32], full: Rect, context: &mut Context) -> Option<Color> {
    let mut r = Reader { numbers: list, at: 0 };
    let background = r.color()?;
    scene.reset();
    if let Some(effects) = context.effects.as_mut() {
        effects.reset();
    }
    context.seen.clear();
    if ops(scene, &mut r, Affine::IDENTITY, full, context)?.0 {
        return None; // an end of scope with no scope open
    }
    // Draw the scopes the frame collected, before the frame that shows them.
    if let Some(effects) = context.effects.as_mut() {
        let gpu = &mut *context.gpu;
        effects.run(&gpu.device, &gpu.queue, &mut gpu.renderer)?;
    }
    Some(background)
}

/// Decodes operations into `scene`, each transform after `base`, until the
/// list ends (false) or an end-of-scope op (true). Also returns the height
/// of the tallest effect scope met: 0 for one with none inside, -1 for none.
fn ops(scene: &mut Scene, r: &mut Reader, base: Affine, full: Rect, context: &mut Context) -> Option<(bool, i64)> {
    let mut tallest: i64 = -1;
    while r.at < r.numbers.len() {
        match r.one()? as u32 {
            1 => {
                let (transform, paint, path) = (r.transform()?, r.paint()?, r.path()?);
                scene.fill(Fill::NonZero, base * transform, &paint, None, &path);
            }
            2 => {
                let (transform, paint, width, path) = (r.transform()?, r.paint()?, r.one()?, r.path()?);
                let stroke = Stroke::new(width as f64).with_caps(Cap::Round).with_join(Join::Round);
                scene.stroke(&stroke, base * transform, &paint, None, &path);
            }
            3 => {
                let (transform, color) = (r.transform()?, r.color()?);
                let (font, size, len) = (r.one()? as usize, r.one()?, r.one()? as usize);
                let glyphs = r.take(len)?;
                let (data, coords) = context.shared.fonts.get(font)?;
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
                let (transform, path) = (r.transform()?, r.path()?);
                scene.push_clip_layer(Fill::NonZero, base * transform, &path);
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
            10 => {
                let start = r.at;
                let region = r.take(4)?;
                let scale = r.one()? as f64;
                let transform = r.transform()?;
                let px = scale as f32;
                let mut passes = Vec::new();
                for _ in 0..r.one()? as usize {
                    match r.one()? as u32 {
                        0 => passes.push(Pass::Blur(r.one()? * px)),
                        1 => {
                            let id = r.one()? as usize;
                            let count = r.one()? as usize;
                            let values = r.take(count)?;
                            let mut params = [0f32; 16];
                            params.get_mut(..count)?.copy_from_slice(values);
                            passes.push(Pass::Kernel(id, params));
                        }
                        _ => return None,
                    }
                }
                let (x, y, w, h) = (region[0] as f64, region[1] as f64, region[2] as f64, region[3] as f64);
                let width = bucket((w * scale).ceil() as u32);
                let height = bucket((h * scale).ceil() as u32);
                let inner = Affine::scale(scale) * Affine::translate((-x, -y));
                let mut sub = Scene::new();
                let own = Rect::new(0.0, 0.0, width as f64, height as f64);
                let mark = context.effects.as_ref().map_or(0, |e| e.pending());
                let (ended, inside) = ops(&mut sub, r, inner, own, context)?;
                if !ended {
                    return None; // the scope never ended
                }
                let place = base * transform * Affine::translate((x, y)) * Affine::scale(1.0 / scale);
                let key = fingerprint(r.numbers, start, r.at);
                let numbers = r.numbers;
                let found = context.seen.get(&key).and_then(|list| {
                    list.iter().find(|o| identity(numbers, o.start, o.end).eq(identity(numbers, start, r.at)))
                });
                if let Some(found) = found {
                    // Drawn already this frame: drop what this copy queued, and reuse.
                    let (image, h) = (found.image.clone(), found.height);
                    if let Some(effects) = context.effects.as_mut() {
                        effects.discard(mark);
                    }
                    for list in context.seen.values_mut() {
                        list.retain(|o| o.pending < mark);
                    }
                    scene.draw_image(&image, place);
                    tallest = tallest.max(h as i64);
                    continue;
                }
                let height_of_scope = (inside + 1) as u32;
                tallest = tallest.max(height_of_scope as i64);
                let gpu = &mut *context.gpu;
                if context.effects.is_none() {
                    *context.effects = Some(Effects::new(&gpu.device).ok()?);
                }
                let effects = context.effects.as_mut()?;
                for pass in &passes {
                    if let Pass::Kernel(id, _) = pass {
                        if !effects.has_kernel(*id) {
                            return None;
                        }
                    }
                }
                let scope = Scope { region: [region[0], region[1], region[2], region[3]], scale: px };
                let pending = effects.pending();
                let image = effects.scope(&gpu.device, &mut gpu.renderer, height_of_scope, sub, (width, height), scope, passes);
                context.seen.entry(key).or_default().push(Seen { start, end: r.at, image: image.clone(), height: height_of_scope, pending });
                scene.draw_image(&image, place);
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
            11 => return Some((true, tallest)),
            _ => return None,
        }
    }
    Some((false, tallest))
}

/// Queues one frame of pixels for the writer thread of encoder `session`.
/// The shared lock is released before the send, which may wait for ffmpeg.
fn send(session: i32, pixels: &[u8], waited: &mut f64) -> i32 {
    let (frames, mut buffer) = {
        let shared = shared();
        let Some(pipe) = shared.sessions.get(&session) else { return NOT_OPEN };
        let Some(frames) = pipe.frames.as_ref() else { return NOT_OPEN };
        (frames.clone(), pipe.spare.try_recv().unwrap_or_default())
    };
    buffer.clear();
    buffer.extend_from_slice(pixels);
    let started = Instant::now();
    let sent = frames.send(buffer);
    *waited += started.elapsed().as_nanos() as f64;
    if sent.is_err() { ENCODER_FAILED } else { OK }
}

/// Waits for the pending frame, if any, copies its pixels out, and hands
/// them to the encoder.
fn read_back(gpu: &Gpu, target: &mut Target) -> i32 {
    let Some((slot, submission)) = target.pending.take() else { return OK };
    let wait = wgpu::PollType::Wait { submission_index: Some(submission), timeout: None };
    let started = Instant::now();
    let polled = gpu.device.poll(wait);
    target.gpu_wait += started.elapsed().as_nanos() as f64;
    if polled.is_err() {
        return GPU_FAILED;
    }
    let buffer = &target.readback[slot];
    {
        let Ok(data) = buffer.slice(..).get_mapped_range() else { return GPU_FAILED };
        target.pixels.clear();
        for row in data.chunks(target.padded_row as usize).take(target.height as usize) {
            target.pixels.extend_from_slice(&row[..(target.width * 4) as usize]);
        }
    }
    buffer.unmap();
    let mut waited = 0.0;
    let code = send(target.session, &target.pixels, &mut waited);
    target.encoder_wait += waited;
    code
}

#[no_mangle]
pub unsafe extern "C" fn canvas_draw(this: *mut c_void, list: *const f32, list_len: usize) -> i32 {
    let started = Instant::now();
    let canvas = &mut *(this as *mut Canvas);
    let code = draw(canvas, list, list_len);
    canvas.in_calls += started.elapsed().as_nanos() as f64;
    code
}

unsafe fn draw(canvas: &mut Canvas, list: *const f32, list_len: usize) -> i32 {
    let (Some(gpu), Some(target)) = (canvas.gpu.as_mut(), canvas.target.as_mut()) else { return NOT_OPEN };
    let full = Rect::new(0.0, 0.0, target.width as f64, target.height as f64);
    let background = {
        let shared = shared();
        let seen = std::mem::take(&mut canvas.seen);
        let mut context = Context { gpu, effects: &mut canvas.effects, shared: &shared, images: &canvas.images, seen };
        let decoded = decode(&mut canvas.scene, floats(list, list_len), full, &mut context);
        canvas.seen = std::mem::take(&mut context.seen);
        match decoded {
            Some(background) => background,
            None => return BAD_INPUT,
        }
    };
    let params = RenderParams { base_color: background, width: target.width, height: target.height, antialiasing_method: AaConfig::Area };
    // The queue runs in order, so this render starts after the last frame's copy.
    if gpu.renderer.render_to_texture(&gpu.device, &gpu.queue, &canvas.scene, &target.view, &params).is_err() {
        return GPU_FAILED;
    }
    let slot = target.next;
    let mut commands = gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("readback") });
    commands.copy_texture_to_buffer(
        target.texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &target.readback[slot],
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(target.padded_row), rows_per_image: None },
        },
        wgpu::Extent3d { width: target.width, height: target.height, depth_or_array_layers: 1 },
    );
    let submission = gpu.queue.submit([commands.finish()]);
    target.readback[slot].slice(..).map_async(wgpu::MapMode::Read, |_| {});
    target.next = 1 - slot;
    let previous = read_back(gpu, target);
    target.pending = Some((slot, submission));
    previous
}

#[no_mangle]
pub unsafe extern "C" fn canvas_repeat(this: *mut c_void) -> i32 {
    let started = Instant::now();
    let canvas = &mut *(this as *mut Canvas);
    let code = repeat(canvas);
    canvas.in_calls += started.elapsed().as_nanos() as f64;
    code
}

fn repeat(canvas: &mut Canvas) -> i32 {
    let (Some(gpu), Some(target)) = (canvas.gpu.as_ref(), canvas.target.as_mut()) else { return NOT_OPEN };
    // The frame to repeat may still be on the GPU: read it back first.
    let code = read_back(gpu, target);
    if code != OK {
        return code;
    }
    if target.pixels.is_empty() {
        return NOT_OPEN;
    }
    let mut waited = 0.0;
    let code = send(target.session, &target.pixels, &mut waited);
    target.encoder_wait += waited;
    code
}

#[no_mangle]
pub unsafe extern "C" fn canvas_flush(this: *mut c_void) -> i32 {
    let started = Instant::now();
    let canvas = &mut *(this as *mut Canvas);
    let code = match (canvas.gpu.as_ref(), canvas.target.as_mut()) {
        (Some(gpu), Some(target)) => read_back(gpu, target),
        _ => NOT_OPEN,
    };
    canvas.in_calls += started.elapsed().as_nanos() as f64;
    code
}

/// Writes nanoseconds spent inside draw/repeat/flush, waiting for the GPU,
/// and waiting for the encoder, then resets them.
#[no_mangle]
pub unsafe extern "C" fn canvas_timings(this: *mut c_void, out: *mut f64, out_len: usize) -> i32 {
    let canvas = &mut *(this as *mut Canvas);
    if out.is_null() || out_len < 3 {
        return BAD_INPUT;
    }
    let out = std::slice::from_raw_parts_mut(out, out_len);
    out[0] = canvas.in_calls;
    canvas.in_calls = 0.0;
    if let Some(target) = canvas.target.as_mut() {
        out[1] = target.gpu_wait;
        out[2] = target.encoder_wait;
        target.gpu_wait = 0.0;
        target.encoder_wait = 0.0;
    }
    OK
}

/// Decodes a PNG or JPEG; writes its width and height into `size` and
/// returns its id.
#[no_mangle]
pub unsafe extern "C" fn canvas_image(this: *mut c_void, data: *const u8, data_len: usize, size: *mut f32, size_len: usize) -> i32 {
    let canvas = &mut *(this as *mut Canvas);
    if size.is_null() || size_len < 2 {
        return BAD_INPUT;
    }
    let Ok(decoded) = image::load_from_memory(bytes(data, data_len)) else { return BAD_INPUT };
    let pixels = decoded.to_rgba8();
    let (width, height) = pixels.dimensions();
    let image = ImageData {
        data: Blob::new(std::sync::Arc::new(pixels.into_raw())),
        format: ImageFormat::Rgba8,
        alpha_type: ImageAlphaType::Alpha,
        width,
        height,
    };
    let out = std::slice::from_raw_parts_mut(size, size_len);
    out[0] = width as f32;
    out[1] = height as f32;
    canvas.images.push(ImageBrush::new(image));
    (canvas.images.len() - 1) as i32
}

/// Compiles a user kernel; its id, or `BAD_KERNEL` with the compiler's
/// message in `message`, cut to fit and padded with zeros.
#[no_mangle]
pub unsafe extern "C" fn canvas_compile(this: *mut c_void, wgsl: *const u8, wgsl_len: usize, message: *mut u8, message_len: usize) -> i32 {
    let canvas = &mut *(this as *mut Canvas);
    if canvas.gpu.is_none() {
        canvas.gpu = gpu();
    }
    let Some(gpu) = canvas.gpu.as_ref() else { return NO_GPU };
    let result = match canvas.effects.as_mut() {
        Some(effects) => effects.compile(&gpu.device, text(wgsl, wgsl_len)),
        None => match Effects::new(&gpu.device) {
            Ok(effects) => canvas.effects.insert(effects).compile(&gpu.device, text(wgsl, wgsl_len)),
            Err(error) => Err(format!("the built-in effect passes failed to build: {error}")),
        },
    };
    match result {
        Ok(id) => id as i32,
        Err(error) => {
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
