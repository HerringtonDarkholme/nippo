//! `native.Media`: ffmpeg and ffprobe child processes on files kept here,
//! and the frames they decode, by the numbers hd gives them. It decides
//! nothing: hd writes every command line, and says which frames to read,
//! keep and show (see `pkg.decode`).

use std::collections::HashMap;
use std::ffi::c_void;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{sync_channel, Receiver};
use std::sync::Arc;

use crate::{bytes, instance, release, shared, text, BAD_INPUT, NOT_OPEN, OK, SHORT};

/// A running ffmpeg, and the frames its reader thread has read ahead.
struct Process {
    child: Child,
    frames: Receiver<Vec<u8>>,
}

impl Drop for Process {
    fn drop(&mut self) {
        // The reader thread ends when the pipe closes or its receiver goes.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Default)]
struct Media {
    files: HashMap<i32, PathBuf>,
    processes: HashMap<i32, Process>,
    frames: HashMap<i32, Arc<Vec<u8>>>,
    /// How many files were kept and processes started: the next numbers.
    /// Files count alone, since a segment's identity includes theirs.
    kept: i32,
    started: i32,
}

impl Media {
    /// `program` with hd's arguments, `{file}` replaced by the file's path.
    fn command(&self, program: &str, file: i32, args: &str) -> Option<Command> {
        let path = self.files.get(&file)?;
        let mut command = Command::new(program);
        for arg in args.split('\u{1f}') {
            if arg == "{file}" { command.arg(path) } else { command.arg(arg) };
        }
        Some(command)
    }

    /// Everything `program` printed, once it ended well.
    fn output(&self, program: &str, file: i32, args: &str) -> Result<Vec<u8>, i32> {
        let run = self.command(program, file, args).ok_or(NOT_OPEN)?.output().map_err(|_| BAD_INPUT)?;
        if run.status.success() { Ok(run.stdout) } else { Err(BAD_INPUT) }
    }
}

impl Drop for Media {
    fn drop(&mut self) {
        self.processes.clear();
        for file in self.files.values() {
            let _ = std::fs::remove_file(file);
        }
    }
}

static FILES: AtomicU32 = AtomicU32::new(0);

unsafe fn media<'a>(this: *mut c_void) -> &'a mut Media {
    &mut *(this as *mut Media)
}

/// Copies `from` to the front of `out`; its length, or `SHORT`.
unsafe fn give<T: Copy>(from: &[T], out: *mut T, out_len: usize) -> i32 {
    if out.is_null() || out_len < from.len() {
        return SHORT;
    }
    std::slice::from_raw_parts_mut(out, out_len)[..from.len()].copy_from_slice(from);
    from.len() as i32
}

#[no_mangle]
pub extern "C" fn media_create() -> *mut c_void {
    instance(Media::default())
}

#[no_mangle]
pub unsafe extern "C" fn media_destroy(this: *mut c_void) {
    release::<Media>(this)
}

#[no_mangle]
pub unsafe extern "C" fn media_keep(this: *mut c_void, data: *const u8, len: usize) -> i32 {
    let n = FILES.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("hd-motion-{}-media-{n}", std::process::id()));
    if std::fs::write(&path, bytes(data, len)).is_err() {
        return BAD_INPUT;
    }
    let media = media(this);
    let file = media.kept;
    media.kept += 1;
    media.files.insert(file, path);
    file
}

#[no_mangle]
pub unsafe extern "C" fn media_discard(this: *mut c_void, file: i32) -> i32 {
    let Some(path) = media(this).files.remove(&file) else { return NOT_OPEN };
    let _ = std::fs::remove_file(path);
    OK
}

#[no_mangle]
pub unsafe extern "C" fn media_probe(this: *mut c_void, file: i32, args: *const u8, args_len: usize, out: *mut u8, out_len: usize) -> i32 {
    match media(this).output("ffprobe", file, text(args, args_len)) {
        Ok(printed) => give(&printed, out, out_len),
        Err(code) => code,
    }
}

#[no_mangle]
pub unsafe extern "C" fn media_samples(this: *mut c_void, file: i32, args: *const u8, args_len: usize, out: *mut f32, out_len: usize) -> i32 {
    let raw = match media(this).output("ffmpeg", file, text(args, args_len)) {
        Ok(raw) => raw,
        Err(code) => return code,
    };
    let samples: Vec<f32> = raw.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
    let code = give(&samples, out, out_len);
    if code == SHORT && !out.is_null() && out_len > 0 {
        *out = samples.len() as f32;
    }
    code
}

#[no_mangle]
pub unsafe extern "C" fn media_start(this: *mut c_void, file: i32, args: *const u8, args_len: usize, size: u32, ahead: u32) -> i32 {
    let media = media(this);
    let Some(mut command) = media.command("ffmpeg", file, text(args, args_len)) else { return NOT_OPEN };
    let Ok(mut child) = command.stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return BAD_INPUT };
    let Some(mut stdout) = child.stdout.take() else { return BAD_INPUT };
    let (send, frames) = sync_channel::<Vec<u8>>(ahead as usize);
    std::thread::spawn(move || loop {
        let mut frame = vec![0u8; size as usize];
        if stdout.read_exact(&mut frame).is_err() || send.send(frame).is_err() {
            return;
        }
    });
    let process = media.started;
    media.started += 1;
    media.processes.insert(process, Process { child, frames });
    process
}

#[no_mangle]
pub unsafe extern "C" fn media_next(this: *mut c_void, process: i32, frame: i32) -> i32 {
    let media = media(this);
    let Some(running) = media.processes.get(&process) else { return NOT_OPEN };
    let Ok(pixels) = running.frames.recv() else { return 0 };
    media.frames.insert(frame, Arc::new(pixels));
    1
}

#[no_mangle]
pub unsafe extern "C" fn media_stop(this: *mut c_void, process: i32) -> i32 {
    if media(this).processes.remove(&process).is_some() { OK } else { NOT_OPEN }
}

#[no_mangle]
pub unsafe extern "C" fn media_share(this: *mut c_void, from: i32, to: i32) -> i32 {
    let media = media(this);
    let Some(pixels) = media.frames.get(&from).cloned() else { return NOT_OPEN };
    media.frames.insert(to, pixels);
    OK
}

#[no_mangle]
pub unsafe extern "C" fn media_drop(this: *mut c_void, frame: i32) -> i32 {
    if media(this).frames.remove(&frame).is_some() { OK } else { NOT_OPEN }
}

/// Puts the frame in the shared table, where the canvas's upload command
/// finds it.
#[no_mangle]
pub unsafe extern "C" fn media_show(this: *mut c_void, frame: i32, slot: i32, width: u32, height: u32) -> i32 {
    let Some(pixels) = media(this).frames.get(&frame) else { return NOT_OPEN };
    if pixels.len() != width as usize * height as usize * 4 {
        return BAD_INPUT;
    }
    shared().frames.insert(slot, (width, height, Arc::clone(pixels)));
    OK
}

#[no_mangle]
pub unsafe extern "C" fn media_pixels(this: *mut c_void, frame: i32, out: *mut u8, out_len: usize) -> i32 {
    match media(this).frames.get(&frame) {
        Some(pixels) => give(pixels, out, out_len),
        None => NOT_OPEN,
    }
}
