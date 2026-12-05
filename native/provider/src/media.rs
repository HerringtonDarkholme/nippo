//! `native.Media`: footage decoding through ffmpeg and ffprobe child
//! processes. `open` probes a file once (sound alone opens with width 0); `frame` decodes the frame showing
//! at a time into the shared frame table, where the canvas's upload
//! command finds it; `pcm` decodes the sound as mono 48 kHz floats.
//!
//! Frames come out at the stream's nominal rate (constant frame rate), so
//! frame `n` shows from `n / rate`. Decoding runs forward; a request behind
//! the decoder, or more than two seconds ahead, restarts it at a seek.
//! Played backwards, a decoder decodes the run of frames ending at the
//! one asked for and keeps them, so reversing costs one seek per run
//! rather than one per frame.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::ffi::c_void;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{sync_channel, Receiver};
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

/// Frames a decoder reads ahead of the one asked for: decoding overlaps
/// drawing, and memory stays at a few frames per draw slot.
const AHEAD: usize = 4;

/// Decoder processes alive at once, over every clip: past this, starting
/// one stops the one used least recently. A long edit's footage costs a
/// few processes, not one per clip it has drawn.
const LIVE: usize = 8;

#[derive(Default)]
struct Decoder {
    /// ffmpeg, and the frames its reader thread has decoded ahead.
    process: Option<(Child, Receiver<Vec<u8>>)>,
    /// The index of the frame the process gives next.
    next: i64,
    /// The last frame read, shared with the frame table without a copy.
    last: Arc<Vec<u8>>,
    /// When it was last asked for a frame, in `Media::tick`s.
    used: u64,
    /// The frame asked for last, to tell playing backwards from a jump.
    asked: i64,
    /// Frames kept for playing backwards, by index.
    back: HashMap<i64, Arc<Vec<u8>>>,
    /// Set while the decoder reads a backward run into `back`.
    filling: bool,
}

/// Bytes of frames a decoder keeps for playing backwards.
const BACK_BYTES: usize = 128 << 20;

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

fn stop(decoder: &mut Option<(Child, Receiver<Vec<u8>>)>) {
    // Dropping the receiver ends the reader thread at its next frame.
    if let Some((mut child, _)) = decoder.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

struct Media {
    clips: Vec<Clip>,
    /// Counts frame requests, to find the decoder used least recently.
    tick: u64,
}

impl Media {
    /// Stops the least recently used decoders outside `keep` until
    /// `starting` more fit under `LIVE`, or none outside `keep` run: a
    /// frame's own decoders are never stopped for each other.
    fn make_room(&mut self, keep: &HashSet<(usize, i32)>, starting: usize) {
        loop {
            let mut live = 0;
            let mut oldest: Option<(u64, usize, i32)> = None;
            for (c, clip) in self.clips.iter().enumerate() {
                for (slot, decoder) in clip.decoders.iter() {
                    if decoder.process.is_some() {
                        live += 1;
                        if !keep.contains(&(c, *slot)) && oldest.map_or(true, |(used, _, _)| decoder.used < used) {
                            oldest = Some((decoder.used, c, *slot));
                        }
                    }
                }
            }
            match oldest {
                Some((_, c, slot)) if live + starting > LIVE => {
                    if let Some(decoder) = self.clips[c].decoders.get_mut(&slot) {
                        stop(&mut decoder.process);
                    }
                }
                _ => return,
            }
        }
    }

    /// Live decoder processes, for tests.
    #[cfg(test)]
    fn live(&self) -> usize {
        self.clips.iter().flat_map(|c| c.decoders.values()).filter(|d| d.process.is_some()).count()
    }
}

static FILES: AtomicU32 = AtomicU32::new(0);

#[no_mangle]
pub extern "C" fn media_create() -> *mut c_void {
    instance(Media { clips: Vec::new(), tick: 0 })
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
/// shared frame table under `slot`: a batch of one.
#[no_mangle]
pub unsafe extern "C" fn media_frame(this: *mut c_void, handle: i32, micros: i64, slot: i32) -> i32 {
    let request = [handle as f64, micros as f64, slot as f64];
    media_frames(this, request.as_ptr(), 3)
}

/// Every footage frame one video frame draws, as `handle micros slot`
/// triples, each left in the shared frame table under its slot. Decoders
/// in the batch are never stopped to make room for each other; every
/// decoder that must start or seek starts before any is waited on, so
/// their start-up overlaps.
#[no_mangle]
pub unsafe extern "C" fn media_frames(this: *mut c_void, requests: *const f64, len: usize) -> i32 {
    let media = &mut *(this as *mut Media);
    if requests.is_null() || len % 3 != 0 {
        return BAD_INPUT;
    }
    let numbers = std::slice::from_raw_parts(requests, len);
    let batch: Vec<(i32, i64, i32)> = numbers.chunks_exact(3).map(|r| (r[0] as i32, r[1] as i64, r[2] as i32)).collect();
    media.tick += 1;
    let tick = media.tick;
    let mut keep = HashSet::new();
    let mut starting = 0;
    for &(handle, _, slot) in &batch {
        let Some(clip) = media.clips.get(handle as usize) else { return NOT_OPEN };
        if clip.width == 0 {
            return BAD_INPUT;
        }
        if clip.decoders.get(&slot).map_or(true, |d| d.process.is_none()) {
            starting += 1;
        }
        keep.insert((handle as usize, slot));
    }
    media.make_room(&keep, starting);
    let mut wanted = Vec::with_capacity(batch.len());
    for &(handle, micros, slot) in &batch {
        match begin(&mut media.clips[handle as usize], micros, slot, tick) {
            Ok(frame) => wanted.push(frame),
            Err(code) => return code,
        }
    }
    for (&(handle, _, slot), &frame) in batch.iter().zip(&wanted) {
        let code = collect(&mut media.clips[handle as usize], slot, frame);
        if code != OK {
            return code;
        }
    }
    OK
}

/// Gets `slot`'s decoder ready to give the frame showing at `micros`:
/// starts or seeks it when it can't run forward to that frame. Returns the
/// frame's index.
fn begin(clip: &mut Clip, micros: i64, slot: i32, tick: u64) -> Result<i64, i32> {
    let (num, den) = (clip.rate.0 as i128, clip.rate.1 as i128);
    // The frame showing at this time: floor(t * rate), with a little slack
    // so a time computed for a frame's start lands on that frame.
    let wanted = ((micros.max(0) as i128 * num + 500) / (den * 1_000_000)) as i64;
    let size = (clip.width * clip.height * 4) as usize;
    let ahead = (2 * num / den).max(1) as i64;
    let (file, codec) = (clip.file.clone(), clip.codec);
    let matrix = if clip.untagged_hd { "scale=in_color_matrix=bt709:in_range=tv" } else { "scale" };
    let decoder = clip.decoders.entry(slot).or_default();
    decoder.used = tick;
    let backwards = wanted < decoder.asked && decoder.asked - wanted <= 4;
    decoder.asked = wanted;
    if decoder.back.contains_key(&wanted) {
        return Ok(wanted);
    }
    // The frame read last (`next - 1`) is held, so asking for it again,
    // as slow motion does, reads nothing.
    let held = wanted == decoder.next - 1 && !decoder.last.is_empty();
    let behind = wanted < decoder.next && !held;
    if !held && (decoder.process.is_none() || behind || wanted > decoder.next + ahead) {
        stop(&mut decoder.process);
        // Backwards: start a run's length earlier and keep the whole run.
        let run = (BACK_BYTES / size.max(1)).clamp(1, 30) as i64;
        let first = if backwards && behind { (wanted - run + 1).max(0) } else { wanted };
        decoder.back.clear();
        decoder.filling = first < wanted;
        let seek = first as f64 * den as f64 / num as f64;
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
        let Ok(mut child) = spawned else { return Err(BAD_INPUT) };
        let Some(mut stdout) = child.stdout.take() else { return Err(BAD_INPUT) };
        let (frames, ahead) = sync_channel::<Vec<u8>>(AHEAD);
        std::thread::spawn(move || loop {
            let mut frame = vec![0u8; size];
            if stdout.read_exact(&mut frame).is_err() || frames.send(frame).is_err() {
                return;
            }
        });
        decoder.process = Some((child, ahead));
        decoder.next = first;
    }
    Ok(wanted)
}

/// Reads `slot`'s decoder up to frame `wanted` and shares that frame
/// under `slot`, without copying it. Past the end, the last frame holds.
fn collect(clip: &mut Clip, slot: i32, wanted: i64) -> i32 {
    let (width, height) = (clip.width, clip.height);
    let Some(decoder) = clip.decoders.get_mut(&slot) else { return BAD_INPUT };
    if let Some(kept) = decoder.back.get(&wanted) {
        decoder.last = Arc::clone(kept);
        shared().frames.insert(slot, (width, height, Arc::clone(&decoder.last)));
        return OK;
    }
    while decoder.next <= wanted {
        let Some((_, ahead)) = decoder.process.as_mut() else { break };
        match ahead.recv() {
            Ok(next) => decoder.last = Arc::new(next),
            Err(_) => {
                stop(&mut decoder.process);
                break;
            }
        }
        if decoder.filling {
            decoder.back.insert(decoder.next, Arc::clone(&decoder.last));
        }
        decoder.next += 1;
    }
    if decoder.filling {
        // The run is read; going on forward would decode frames no one asks for.
        decoder.filling = false;
        stop(&mut decoder.process);
    }
    if decoder.last.is_empty() {
        return BAD_INPUT;
    }
    shared().frames.insert(slot, (width, height, Arc::clone(&decoder.last)));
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
    let pixels: &[u8] = &pixels;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeking_lands_where_running_forward_does() {
        let dir = std::env::temp_dir().join(format!("nippo-seek-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("clip.mp4");
        let made = Command::new("ffmpeg")
            .args(["-v", "error", "-y", "-f", "lavfi", "-i", "testsrc=size=64x36:rate=30:duration=3", "-pix_fmt", "yuv420p"])
            .arg(&file)
            .status()
            .unwrap();
        assert!(made.success());
        let mut media = Media { clips: Vec::new(), tick: 0 };
        media.clips.push(Clip { file, width: 64, height: 36, rate: (30, 1), codec: None, untagged_hd: false, decoders: HashMap::new() });
        let this = &mut media as *mut Media as *mut c_void;
        let frame_at = |slot: i32, k: i64| -> Vec<u8> {
            // The start of frame k, as the renderer computes it.
            let micros = k * 1_000_000 / 30;
            assert_eq!(unsafe { media_frame(this, 0, micros, slot) }, 0);
            shared().frames[&slot].2.to_vec()
        };
        let forward: Vec<Vec<u8>> = (0..80).map(|k| frame_at(0, k)).collect();
        let mut wrong = Vec::new();
        for k in [5i64, 17, 30, 44, 61, 79] {
            if frame_at(100 + k as i32, k) != forward[k as usize] {
                let found = forward.iter().position(|f| *f == frame_at(100 + k as i32, k));
                wrong.push((k, found));
            }
        }
        // Played backwards from the end, every frame matches, and the
        // decoder restarts once a run, not once a frame.
        let mut starts = 0;
        let mut backwards = Vec::new();
        for k in (0..80i64).rev() {
            let before = media.clips[0].decoders.get(&7).map(|d| d.back.len());
            if frame_at(7, k) != forward[k as usize] {
                backwards.push(k);
            }
            let after = media.clips[0].decoders.get(&7).map(|d| d.back.len());
            if before != after {
                starts += 1;
            }
        }
        drop(media);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(wrong.is_empty(), "seeking gave other frames (asked, got): {wrong:?}");
        assert!(backwards.is_empty(), "playing backwards gave other frames at {backwards:?}");
        assert!(starts <= 5, "{starts} restarts for 80 frames backwards");
    }

    #[test]
    fn keeps_decoders_bounded() {
        let dir = std::env::temp_dir().join(format!("nippo-media-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("source.mp4");
        let made = Command::new("ffmpeg")
            .args(["-v", "error", "-y", "-f", "lavfi", "-i", "testsrc=size=64x36:rate=30:duration=1", "-pix_fmt", "yuv420p"])
            .arg(&source)
            .status()
            .unwrap();
        assert!(made.success());
        let mut media = Media { clips: Vec::new(), tick: 0 };
        for k in 0..(LIVE + 4) {
            let file = dir.join(format!("clip-{k}.mp4"));
            std::fs::copy(&source, &file).unwrap();
            media.clips.push(Clip { file, width: 64, height: 36, rate: (30, 1), codec: None, untagged_hd: false, decoders: HashMap::new() });
        }
        let this = &mut media as *mut Media as *mut c_void;
        for k in 0..media.clips.len() {
            assert_eq!(unsafe { media_frame(this, k as i32, 100_000, 0) }, 0);
        }
        assert_eq!(media.live(), LIVE);
        // The clips drawn last still run; the first ones were stopped.
        assert!(media.clips[LIVE + 3].decoders[&0].process.is_some());
        assert!(media.clips[0].decoders[&0].process.is_none());
        // A stopped clip draws again, from a new process.
        assert_eq!(unsafe { media_frame(this, 0, 200_000, 0) }, 0);
        // A batch larger than LIVE keeps every decoder it asks for, and the
        // next frame runs them all forward without starting any again.
        let batch: Vec<f64> = (0..media.clips.len()).flat_map(|k| [k as f64, 300_000.0, 1.0]).collect();
        assert_eq!(unsafe { media_frames(this, batch.as_ptr(), batch.len()) }, 0);
        let live = |m: &Media| m.clips.iter().filter(|c| c.decoders.get(&1).map_or(false, |d| d.process.is_some())).count();
        assert_eq!(live(&media), LIVE + 4);
        let pids: Vec<u32> = media.clips.iter().map(|c| c.decoders[&1].process.as_ref().unwrap().0.id()).collect();
        let next: Vec<f64> = (0..media.clips.len()).flat_map(|k| [k as f64, 333_333.0, 1.0]).collect();
        assert_eq!(unsafe { media_frames(this, next.as_ptr(), next.len()) }, 0);
        let again: Vec<u32> = media.clips.iter().map(|c| c.decoders[&1].process.as_ref().unwrap().0.id()).collect();
        assert_eq!(pids, again);
        drop(media);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
