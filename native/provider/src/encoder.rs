//! `native.Output`: ffmpeg in a child process, writing straight to the file
//! hd names. `finish` returns its size, not its bytes, so a finished movie
//! never travels back through hd's memory.

use std::ffi::c_void;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, sync_channel, Receiver, Sender};
use std::sync::Arc;

use crate::{bytes, instance, release, shared, text, Pipe, Written, ENCODER_FAILED, NOT_OPEN};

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
    let args: Vec<String> = text(args, args_len)
        .split('\u{1f}')
        .filter(|a| !a.is_empty())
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
    let (frames, queue) = sync_channel::<Written>(3);
    let (done, spare) = channel::<Arc<Vec<u8>>>();
    let writer = std::thread::spawn(move || {
        let mut stdin = std::io::BufWriter::with_capacity(1 << 16, stdin);
        write(&mut stdin, queue, done) && stdin.flush().is_ok()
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

/// Writes each frame's head, then its pixels, as they come.
fn write(out: &mut impl Write, queue: Receiver<Written>, done: Sender<Arc<Vec<u8>>>) -> bool {
    for (head, pixels) in queue {
        if out.write_all(&head).is_err() || out.write_all(&pixels).is_err() {
            return false;
        }
        let _ = done.send(pixels);
    }
    true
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
