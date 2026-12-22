//! `native.Output`: the ffmpeg that takes the frames the canvas draws. hd
//! writes its whole command line.

use std::ffi::c_void;
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, sync_channel, Receiver, Sender, SyncSender};
use std::sync::Arc;
use std::thread::JoinHandle;

use crate::{instance, release, shared, text, ENCODER_FAILED, NOT_OPEN, OK};

/// What the encoder gets for one frame: hd's bytes, then the pixels.
type Written = (Vec<u8>, Arc<Vec<u8>>);

/// A running ffmpeg and the thread that feeds it frames, so the canvas
/// draws the next one while ffmpeg takes this one.
pub(crate) struct Pipe {
    child: Child,
    /// Dropping it ends ffmpeg's input.
    pub frames: SyncSender<Written>,
    /// Buffers the writer is done with, to reuse once nothing else holds them.
    pub spare: Receiver<Arc<Vec<u8>>>,
    /// False if ffmpeg stopped taking frames.
    writer: JoinHandle<bool>,
}

/// The session this encoder started, while it runs.
struct Encoder(Option<i32>);

impl Encoder {
    /// Ends the running session: its input once every frame is written,
    /// then ffmpeg.
    fn close(&mut self) -> i32 {
        let Some(pipe) = self.0.take().and_then(|session| shared().sessions.remove(&session)) else { return NOT_OPEN };
        let Pipe { mut child, frames, spare: _spare, writer } = pipe;
        drop(frames);
        let fed = writer.join().unwrap_or(false);
        let ended = child.wait().is_ok_and(|status| status.success());
        if fed && ended { OK } else { ENCODER_FAILED }
    }
}

#[no_mangle]
pub extern "C" fn encoder_create() -> *mut c_void {
    instance(Encoder(None))
}

#[no_mangle]
pub unsafe extern "C" fn encoder_destroy(this: *mut c_void) {
    (*(this as *mut Encoder)).close();
    release::<Encoder>(this)
}

#[no_mangle]
pub unsafe extern "C" fn encoder_start(this: *mut c_void, args: *const u8, args_len: usize) -> i32 {
    let encoder = &mut *(this as *mut Encoder);
    encoder.close();
    let args = text(args, args_len).split('\u{1f}');
    let Ok(mut child) = Command::new("ffmpeg").args(args).stdin(Stdio::piped()).spawn() else { return ENCODER_FAILED };
    let Some(stdin) = child.stdin.take() else { return ENCODER_FAILED };
    // Frames may wait for ffmpeg, so drawing runs on through its slow
    // moments; past these, drawing waits for it.
    let (frames, queue) = sync_channel::<Written>(12);
    let (done, spare) = channel();
    let writer = std::thread::spawn(move || {
        let mut stdin = std::io::BufWriter::with_capacity(1 << 16, stdin);
        write(&mut stdin, queue, done) && stdin.flush().is_ok()
    });
    let mut shared = shared();
    let session = shared.next_session;
    shared.next_session += 1;
    shared.sessions.insert(session, Pipe { child, frames, spare, writer });
    encoder.0 = Some(session);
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

#[no_mangle]
pub unsafe extern "C" fn encoder_finish(this: *mut c_void) -> i32 {
    (*(this as *mut Encoder)).close()
}
