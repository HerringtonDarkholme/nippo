//! `native.Output`: ffmpeg in a child process, writing straight to the file
//! hd names. `finish` returns its size, not its bytes, so a finished movie
//! never travels back through hd's memory.

use std::ffi::c_void;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, sync_channel, Receiver, Sender};
use std::sync::Arc;

use crate::{bytes, instance, release, shared, text, Pipe, ENCODER_FAILED, NOT_OPEN};

/// The input files handed over since the last `start`.
struct Encoder {
    inputs: Vec<std::path::PathBuf>,
    /// The session this encoder started, while it runs.
    session: Option<i32>,
}

static OUTPUTS: AtomicU32 = AtomicU32::new(0);

#[no_mangle]
pub extern "C" fn encoder_create() -> *mut c_void {
    instance(Encoder { inputs: Vec::new(), session: None })
}

#[no_mangle]
pub unsafe extern "C" fn encoder_destroy(this: *mut c_void) {
    if let Some(pipe) = take_session(&mut *(this as *mut Encoder)) {
        close(pipe);
    }
    release::<Encoder>(this)
}

/// Removes this encoder's running session from the shared table.
fn take_session(encoder: &mut Encoder) -> Option<Pipe> {
    let session = encoder.session.take()?;
    shared().sessions.remove(&session)
}

fn scratch(kind: &str) -> std::path::PathBuf {
    let n = OUTPUTS.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("hd-motion-{}-{kind}-{n}", std::process::id()))
}

/// Writes an input's bytes to a file of the library's; returns its number.
#[no_mangle]
pub unsafe extern "C" fn encoder_input(this: *mut c_void, data: *const u8, data_len: usize) -> i32 {
    let encoder = &mut *(this as *mut Encoder);
    let file = scratch("input");
    if std::fs::write(&file, bytes(data, data_len)).is_err() {
        return ENCODER_FAILED;
    }
    encoder.inputs.push(file);
    (encoder.inputs.len() - 1) as i32
}

/// Starts ffmpeg with hd's arguments, `{inputN}` replaced by input N's file,
/// and `path` last.
#[no_mangle]
pub unsafe extern "C" fn encoder_start(this: *mut c_void, args: *const u8, args_len: usize, path: *const u8, path_len: usize) -> i32 {
    let encoder = &mut *(this as *mut Encoder);
    let inputs = std::mem::take(&mut encoder.inputs);
    let file = std::path::PathBuf::from(text(path, path_len));
    if file.as_os_str().is_empty() {
        return ENCODER_FAILED;
    }
    let mut framing: Option<Framing> = None;
    let args: Vec<String> = text(args, args_len)
        .split('\u{1f}')
        .filter(|a| !a.is_empty())
        .filter(|a| match a.strip_prefix("{frames ").and_then(|rest| rest.strip_suffix('}')) {
            Some(spec) => {
                framing = Framing::parse(spec);
                false
            }
            None => true,
        })
        .map(|a| {
            a.strip_prefix("{input")
                .and_then(|rest| rest.strip_suffix('}'))
                .and_then(|n| n.parse::<usize>().ok())
                .and_then(|n| inputs.get(n))
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_else(|| a.to_string())
        })
        .collect();
    let Ok(mut child) = Command::new("ffmpeg").args(&args).arg(&file).stdin(Stdio::piped()).spawn() else {
        return ENCODER_FAILED;
    };
    let Some(stdin) = child.stdin.take() else { return ENCODER_FAILED };
    // A few frames may wait for ffmpeg; past that, drawing waits for it.
    let (frames, queue) = sync_channel::<Arc<Vec<u8>>>(3);
    let (done, spare) = channel::<Arc<Vec<u8>>>();
    let writer = std::thread::spawn(move || {
        let mut stdin = std::io::BufWriter::with_capacity(1 << 16, stdin);
        let fed = match framing {
            Some(framing) => write_timed(&mut stdin, framing, queue, done),
            None => write_raw(&mut stdin, queue, done),
        };
        fed && stdin.flush().is_ok()
    });
    let pipe = Pipe { child, frames: Some(frames), spare, writer: Some(writer), file, inputs };
    if let Some(old) = take_session(encoder) {
        close(old);
    }
    let mut shared = shared();
    let session = shared.next_session;
    shared.next_session += 1;
    shared.sessions.insert(session, pipe);
    encoder.session = Some(session);
    session
}

/// What `{frames W H FOURCC NUM DEN}` says about the frames: their size,
/// their layout (`I420` or `RGBA`) and their rate.
#[derive(Clone, Copy)]
struct Framing {
    width: u32,
    height: u32,
    fourcc: [u8; 4],
    num: u64,
    den: u64,
}

impl Framing {
    fn parse(spec: &str) -> Option<Framing> {
        let parts: Vec<&str> = spec.split(' ').collect();
        let [width, height, fourcc, num, den] = parts[..] else { return None };
        let fourcc: [u8; 4] = fourcc.as_bytes().try_into().ok()?;
        let (num, den): (u64, u64) = (num.parse().ok()?, den.parse().ok()?);
        (num > 0 && den > 0).then_some(())?;
        Some(Framing { width: width.parse().ok()?, height: height.parse().ok()?, fourcc, num, den })
    }

    /// Frame `n`'s time in microseconds (Matroska's ticks, below).
    fn micros(&self, n: u64) -> u64 {
        (n as u128 * 1_000_000 * self.den as u128 / self.num as u128) as u64
    }
}

/// Writes every frame as it comes, raw.
fn write_raw(out: &mut impl Write, queue: Receiver<Arc<Vec<u8>>>, done: Sender<Arc<Vec<u8>>>) -> bool {
    for frame in queue {
        if out.write_all(&frame).is_err() {
            return false;
        }
        let _ = done.send(frame);
    }
    true
}

/// Frames at the end that are always written, held or not. A held frame
/// otherwise lasts until the next one written; x264's B-frames put each
/// decode time a few written frames behind, and an mp4's length ends
/// where its last decode time does, so the last frames are written one
/// by one and the file is as long as the video.
const TAIL: u64 = 8;

/// Writes the frames as Matroska, each stamped with its time. A repeated
/// frame (the same buffer as the frame before) isn't written: the frame
/// before lasts until the next one written. The last `TAIL` frames are.
fn write_timed(out: &mut impl Write, framing: Framing, queue: Receiver<Arc<Vec<u8>>>, done: Sender<Arc<Vec<u8>>>) -> bool {
    if out.write_all(&mkv::header(framing)).is_err() {
        return false;
    }
    let mut n: u64 = 0;
    let mut last: Option<Arc<Vec<u8>>> = None;
    let mut written: Option<u64> = None;
    for frame in queue {
        let held = last.as_ref().is_some_and(|last| Arc::ptr_eq(last, &frame));
        if !held {
            if out.write_all(&mkv::frame(framing.micros(n), frame.len())).is_err() || out.write_all(&frame).is_err() {
                return false;
            }
            written = Some(n);
        }
        last = Some(Arc::clone(&frame));
        n += 1;
        let _ = done.send(frame);
    }
    // The held frame again, for the last frames not yet written.
    let Some(last) = last else { return true };
    let from = written.map_or(0, |w| w + 1).max(n.saturating_sub(TAIL));
    for k in from..n {
        if out.write_all(&mkv::frame(framing.micros(k), last.len())).is_err() || out.write_all(&last).is_err() {
            return false;
        }
    }
    true
}

/// Just enough Matroska for ffmpeg to read uncompressed frames with their
/// times: a header, one track, and a cluster per frame. Sizes not known
/// in advance (the segment's) are left unknown, as a stream allows.
mod mkv {
    use super::Framing;

    /// An EBML variable-length size.
    fn size(n: u64) -> Vec<u8> {
        let mut length = 1;
        while length < 8 && n >= (1u64 << (7 * length)) - 1 {
            length += 1;
        }
        let marked = n | (1u64 << (7 * length));
        marked.to_be_bytes()[8 - length..].to_vec()
    }

    fn element(id: &[u8], body: &[u8]) -> Vec<u8> {
        let mut out = id.to_vec();
        out.extend(size(body.len() as u64));
        out.extend_from_slice(body);
        out
    }

    fn uint(id: &[u8], value: u64) -> Vec<u8> {
        let bytes = value.to_be_bytes();
        let skip = bytes.iter().take(7).take_while(|&&b| b == 0).count();
        element(id, &bytes[skip..])
    }

    /// The EBML header, the segment's start, its info and its one track.
    pub fn header(f: Framing) -> Vec<u8> {
        let ebml = [
            uint(&[0x42, 0x86], 1),
            uint(&[0x42, 0xF7], 1),
            uint(&[0x42, 0xF2], 4),
            uint(&[0x42, 0xF3], 8),
            element(&[0x42, 0x82], b"matroska"),
            uint(&[0x42, 0x87], 4),
            uint(&[0x42, 0x85], 2),
        ]
        .concat();
        let mut out = element(&[0x1A, 0x45, 0xDF, 0xA3], &ebml);
        // The segment, of unknown size.
        out.extend([0x18, 0x53, 0x80, 0x67, 0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
        // Ticks of a microsecond.
        let info = [uint(&[0x2A, 0xD7, 0xB1], 1000), element(&[0x4D, 0x80], b"nippo"), element(&[0x57, 0x41], b"nippo")].concat();
        out.extend(element(&[0x15, 0x49, 0xA9, 0x66], &info));
        let video = [uint(&[0xB0], f.width as u64), uint(&[0xBA], f.height as u64), element(&[0x2E, 0xB5, 0x24], &f.fourcc)].concat();
        let track = [
            uint(&[0xD7], 1),
            uint(&[0x73, 0xC5], 1),
            uint(&[0x83], 1),
            element(&[0x86], b"V_UNCOMPRESSED"),
            // One frame, in nanoseconds: how long the last frame lasts.
            uint(&[0x23, 0xE3, 0x83], 1_000_000_000 * f.den / f.num),
            element(&[0xE0], &video),
        ]
        .concat();
        out.extend(element(&[0x16, 0x54, 0xAE, 0x6B], &element(&[0xAE], &track)));
        out
    }

    /// A cluster holding one keyframe of `bytes` bytes at `micros`, up to
    /// the frame's bytes, which follow it.
    pub fn frame(micros: u64, bytes: usize) -> Vec<u8> {
        let timestamp = uint(&[0xE7], micros);
        // Track 1, no offset from the cluster's time, a keyframe.
        let block_head = [0x81, 0x00, 0x00, 0x80];
        let block_size = (block_head.len() + bytes) as u64;
        let mut block = vec![0xA3];
        block.extend(size(block_size));
        block.extend(block_head);
        let cluster_size = (timestamp.len() + block.len()) as u64 + bytes as u64;
        let mut out = vec![0x1F, 0x43, 0xB6, 0x75];
        out.extend(size(cluster_size));
        out.extend(timestamp);
        out.extend(block);
        out
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn sizes_take_the_fewest_bytes_and_avoid_the_unknown_marker() {
            assert_eq!(size(0), vec![0x80]);
            assert_eq!(size(126), vec![0xFE]);
            // 127 in one byte would read as "unknown size".
            assert_eq!(size(127), vec![0x40, 0x7F]);
            assert_eq!(size(3_110_404), vec![0x10, 0x2F, 0x76, 0x04]);
        }

        #[test]
        fn a_frame_head_sizes_the_cluster_and_block_around_its_bytes() {
            let head = frame(33_333, 10);
            // Cluster id, size 1 byte; timestamp element; block id, size, head.
            assert_eq!(&head[..4], &[0x1F, 0x43, 0xB6, 0x75]);
            assert_eq!(head[4] as usize & 0x7F, head.len() - 5 + 10);
        }
    }
}

/// Ends ffmpeg's input once the writer has sent every frame, waits for
/// ffmpeg, and returns the size of what it wrote.
fn close(mut pipe: Pipe) -> Option<u64> {
    drop(pipe.frames.take());
    let fed = pipe.writer.take().map(|writer| writer.join().unwrap_or(false)).unwrap_or(false);
    let written = match pipe.child.wait() {
        Ok(status) if status.success() && fed => std::fs::metadata(&pipe.file).ok().map(|m| m.len()),
        _ => None,
    };
    for input in &pipe.inputs {
        let _ = std::fs::remove_file(input);
    }
    written
}

extern "C" {
    fn complete_i64(token: *mut c_void, value: i64) -> bool;
    fn complete_error(token: *mut c_void, error: i32) -> bool;
}

#[no_mangle]
pub unsafe extern "C" fn encoder_finish(this: *mut c_void, token: *mut c_void) {
    let pipe = take_session(&mut *(this as *mut Encoder));
    match pipe.map(close) {
        Some(Some(size)) => {
            complete_i64(token, size as i64);
        }
        Some(None) => {
            complete_error(token, ENCODER_FAILED);
        }
        None => {
            complete_error(token, NOT_OPEN);
        }
    }
}

/// `finish` completes before it returns, so a cancel has nothing to undo.
#[no_mangle]
pub extern "C" fn encoder_finish_abort(_this: *mut c_void, _token: *mut c_void, _completed: bool) {}
