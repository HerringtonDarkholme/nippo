//! `native.Media`: the ffmpegs that decode footage, and the frames they
//! give, by the numbers hd gives them. It decides nothing: hd writes every
//! command line, and says which frames to read, keep and show (see
//! `pkg.decode`).

use std::collections::HashMap;
use std::ffi::c_void;
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{sync_channel, Receiver};
use std::sync::Arc;

use crate::{instance, release, shared, text, BAD_INPUT, NOT_OPEN, OK};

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
    processes: HashMap<i32, Process>,
    frames: HashMap<i32, Arc<Vec<u8>>>,
    /// How many processes were started: the next one's number.
    started: i32,
}

unsafe fn media<'a>(this: *mut c_void) -> &'a mut Media {
    &mut *(this as *mut Media)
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
pub unsafe extern "C" fn media_start(this: *mut c_void, args: *const u8, args_len: usize, size: u32, ahead: u32) -> i32 {
    let media = media(this);
    let mut command = Command::new("ffmpeg");
    command.args(text(args, args_len).split('\u{1f}')).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let Ok(mut child) = command.spawn() else { return BAD_INPUT };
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
