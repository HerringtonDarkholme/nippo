//! `native.Media`: footage decoding through ffmpeg and ffprobe child
//! processes. `open` probes a file once (sound alone opens with width 0); `frame` decodes the frame showing
//! at a time into the shared frame table, where the canvas's upload
//! command finds it; `pcm` decodes the sound as mono 48 kHz floats.
//!
//! Frames come out at the stream's nominal rate (constant frame rate), so
//! frame `n` shows from `n / rate`. Decoding runs forward; a request behind
//! the decoder, or more than two seconds ahead, restarts it at a seek.

use std::collections::HashMap;
use std::ffi::c_void;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

use crate::{bytes, instance, release, shared, BAD_INPUT, NOT_OPEN, OK, SHORT};

struct Clip {
    file: PathBuf,
    width: u32,
    height: u32,
    /// Frames per second as a ratio.
    rate: (u64, u64),
    /// A decoder to ask for by name: libvpx for VP9, whose alpha ffmpeg's
    /// own VP9 decoder drops.
    codec: Option<&'static str>,
    /// Set when the stream carries no color matrix and is HD: players read
    /// those as BT.709, and so does this, where ffmpeg alone would assume
    /// BT.601. Tagged streams decode by their tags.
    untagged_hd: bool,
    /// A decoder for each slot that draws this clip, so two draws at
    /// different times each run forward instead of seeking every frame.
    decoders: HashMap<i32, Decoder>,
}

#[derive(Default)]
struct Decoder {
    process: Option<(Child, ChildStdout)>,
    /// The index of the frame the process gives next.
    next: i64,
    /// The last frame read, kept for times past the end.
    last: Vec<u8>,
}

impl Drop for Decoder {
    fn drop(&mut self) {
        stop(&mut self.process);
    }
}

impl Drop for Clip {
    fn drop(&mut self) {
        self.decoders.clear();
        let _ = std::fs::remove_file(&self.file);
    }
}

fn stop(decoder: &mut Option<(Child, ChildStdout)>) {
    if let Some((mut child, _)) = decoder.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

struct Media {
    clips: Vec<Clip>,
}

static FILES: AtomicU32 = AtomicU32::new(0);

#[no_mangle]
pub extern "C" fn media_create() -> *mut c_void {
    instance(Media { clips: Vec::new() })
}

#[no_mangle]
pub unsafe extern "C" fn media_destroy(this: *mut c_void) {
    release::<Media>(this)
}

/// Keeps the bytes in a file of the library's, probes the first video
/// stream, and writes `width, height, rate numerator, rate denominator,
/// duration in seconds, 1 if it has sound`. Returns the clip's handle.
#[no_mangle]
pub unsafe extern "C" fn media_open(this: *mut c_void, data: *const u8, len: usize, info: *mut f64, info_len: usize) -> i32 {
    let media = &mut *(this as *mut Media);
    if info.is_null() || info_len < 6 {
        return SHORT;
    }
    let n = FILES.fetch_add(1, Ordering::Relaxed);
    let file = std::env::temp_dir().join(format!("hd-motion-{}-media-{n}", std::process::id()));
    if std::fs::write(&file, bytes(data, len)).is_err() {
        return BAD_INPUT;
    }
    let probe = |entries: &str, stream: &str| -> Option<String> {
        let out = Command::new("ffprobe")
            .args(["-v", "error", "-select_streams", stream, "-show_entries", entries, "-of", "csv=p=0"])
            .arg(&file)
            .output()
            .ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
    };
    let sound = probe("stream=index", "a:0").is_some_and(|s| !s.is_empty());
    let video = probe("stream=width,height,r_frame_rate", "v:0").unwrap_or_default();
    if video.is_empty() {
        // Sound alone: no frames to give, but `pcm` reads it.
        if !sound {
            let _ = std::fs::remove_file(&file);
            return BAD_INPUT;
        }
        let duration = probe("format=duration", "a:0").and_then(|d| d.parse::<f64>().ok()).unwrap_or(0.0);
        let out = std::slice::from_raw_parts_mut(info, info_len);
        out[..6].copy_from_slice(&[0.0, 0.0, 0.0, 1.0, duration, 1.0]);
        media.clips.push(Clip { file, width: 0, height: 0, rate: (0, 1), codec: None, untagged_hd: false, decoders: HashMap::new() });
        return (media.clips.len() - 1) as i32;
    }
    let fields: Vec<&str> = video.split(',').collect();
    let (Some(width), Some(height), Some(rate)) = (
        fields.first().and_then(|v| v.parse::<u32>().ok()),
        fields.get(1).and_then(|v| v.parse::<u32>().ok()),
        fields.get(2).and_then(|v| {
            let (a, b) = v.split_once('/')?;
            Some((a.parse::<u64>().ok()?, b.parse::<u64>().ok()?))
        }),
    ) else {
        let _ = std::fs::remove_file(&file);
        return BAD_INPUT;
    };
    if width == 0 || height == 0 || rate.0 == 0 || rate.1 == 0 {
        let _ = std::fs::remove_file(&file);
        return BAD_INPUT;
    }
    let duration = probe("format=duration", "v:0").and_then(|d| d.parse::<f64>().ok()).unwrap_or(0.0);
    let out = std::slice::from_raw_parts_mut(info, info_len);
    out[..6].copy_from_slice(&[width as f64, height as f64, rate.0 as f64, rate.1 as f64, duration, if sound { 1.0 } else { 0.0 }]);
    let codec = (probe("stream=codec_name", "v:0").as_deref() == Some("vp9")).then_some("libvpx-vp9");
    let tag = probe("stream=color_space", "v:0").unwrap_or_default();
    let untagged_hd = (tag.is_empty() || tag == "unknown") && height >= 720;
    media.clips.push(Clip { file, width, height, rate, codec, untagged_hd, decoders: HashMap::new() });
    (media.clips.len() - 1) as i32
}

/// Decodes the frame showing at `micros` and leaves its RGBA pixels in the
/// shared frame table under `slot`.
#[no_mangle]
pub unsafe extern "C" fn media_frame(this: *mut c_void, handle: i32, micros: i64, slot: i32) -> i32 {
    let media = &mut *(this as *mut Media);
    let Some(clip) = media.clips.get_mut(handle as usize) else { return NOT_OPEN };
    if clip.width == 0 {
        return BAD_INPUT;
    }
    let (num, den) = (clip.rate.0 as i128, clip.rate.1 as i128);
    // The frame showing at this time: floor(t * rate), with a little slack
    // so a time computed for a frame's start lands on that frame.
    let wanted = ((micros.max(0) as i128 * num + 500) / (den * 1_000_000)) as i64;
    let size = (clip.width * clip.height * 4) as usize;
    let ahead = (2 * num / den).max(1) as i64;
    let (file, width, height, codec) = (clip.file.clone(), clip.width, clip.height, clip.codec);
    let matrix = if clip.untagged_hd { "scale=in_color_matrix=bt709:in_range=tv" } else { "scale" };
    let decoder = clip.decoders.entry(slot).or_default();
    // The frame read last (`next - 1`) is held, so asking for it again,
    // as slow motion does, reads nothing.
    let held = wanted == decoder.next - 1 && !decoder.last.is_empty();
    let behind = wanted < decoder.next && !held;
    if !held && (decoder.process.is_none() || behind || wanted > decoder.next + ahead) {
        stop(&mut decoder.process);
        let seek = wanted as f64 * den as f64 / num as f64;
        let mut command = Command::new("ffmpeg");
        command.args(["-v", "error", "-noautorotate", "-ss", &format!("{seek:.6}")]);
        if let Some(name) = codec {
            command.args(["-c:v", name]);
        }
        let spawned = command
            .arg("-i")
            .arg(&file)
            .args(["-an", "-vf", matrix, "-f", "rawvideo", "-pix_fmt", "rgba", "-fps_mode", "cfr", "-r", &format!("{num}/{den}"), "-"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let Ok(mut child) = spawned else { return BAD_INPUT };
        let Some(stdout) = child.stdout.take() else { return BAD_INPUT };
        decoder.process = Some((child, stdout));
        decoder.next = wanted;
    }
    let mut have = !decoder.last.is_empty() && decoder.next > wanted;
    let mut frame = std::mem::take(&mut decoder.last);
    frame.resize(size, 0);
    while decoder.next <= wanted {
        let Some((_, stdout)) = decoder.process.as_mut() else { break };
        if stdout.read_exact(&mut frame).is_err() {
            // Past the end: hold the last frame read.
            stop(&mut decoder.process);
            break;
        }
        have = true;
        decoder.next += 1;
    }
    if !have {
        return BAD_INPUT;
    }
    let mut shared = shared();
    let entry = shared.frames.entry(slot).or_insert_with(|| (0, 0, Vec::new()));
    entry.0 = width;
    entry.1 = height;
    entry.2.clear();
    entry.2.extend_from_slice(&frame);
    decoder.last = frame;
    OK
}

/// The frame showing at `micros`, decoded as `frame` decodes it, copied
/// into `out` (width × height × 4 bytes). Returns the byte count, or
/// `SHORT` when `out` is too small.
#[no_mangle]
pub unsafe extern "C" fn media_pixels(this: *mut c_void, handle: i32, micros: i64, out: *mut u8, out_len: usize) -> i32 {
    // A slot of its own, apart from the draw slots, so checking an export
    // never disturbs a render's decoders.
    let slot = -1 - handle;
    let code = media_frame(this, handle, micros, slot);
    if code != OK {
        return code;
    }
    let Some((_, _, pixels)) = shared().frames.remove(&slot) else { return BAD_INPUT };
    if out.is_null() || out_len < pixels.len() {
        return SHORT;
    }
    std::slice::from_raw_parts_mut(out, out_len)[..pixels.len()].copy_from_slice(&pixels);
    pixels.len() as i32
}

/// The clip's sound as mono 48 kHz samples. Returns how many it wrote, or
/// `SHORT` with the count needed in `out[0]` when `out` is too small.
#[no_mangle]
pub unsafe extern "C" fn media_pcm(this: *mut c_void, handle: i32, out: *mut f32, out_len: usize) -> i32 {
    let media = &mut *(this as *mut Media);
    let Some(clip) = media.clips.get(handle as usize) else { return NOT_OPEN };
    let Ok(run) = Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(&clip.file)
        .args(["-vn", "-ac", "1", "-ar", "48000", "-f", "f32le", "-"])
        .output()
    else {
        return BAD_INPUT;
    };
    if !run.status.success() {
        return BAD_INPUT;
    }
    let samples: Vec<f32> = run.stdout.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
    if out.is_null() || out_len < samples.len() {
        if !out.is_null() && out_len > 0 {
            *out = samples.len() as f32;
        }
        return SHORT;
    }
    std::slice::from_raw_parts_mut(out, out_len)[..samples.len()].copy_from_slice(&samples);
    samples.len() as i32
}
