//! The native side of hd's `native.Shaper`, `native.Gpu`, `native.Media`
//! and `native.Output` traits: a thin binding of Parley, Vello and ffmpeg.
//!
//! It decides nothing. hd lays text out, builds every frame's display
//! program, and picks the encoder's arguments. This library shapes text,
//! draws the program hd encodes, runs the ffmpeg commands hd writes, and
//! pipes pixels out of and into them.

mod canvas;
mod encoder;
mod media;
mod resources;
mod shaper;

use std::collections::HashMap;
use std::ffi::c_void;
use std::process::Child;
use std::sync::mpsc::{Receiver, SyncSender};
use std::thread::JoinHandle;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};

use vello::peniko::FontData;

/// The codes a call returns besides success. They match `pkg.native`.
pub(crate) const OK: i32 = 0;
pub(crate) const NO_GPU: i32 = -1;
pub(crate) const NOT_OPEN: i32 = -2;
pub(crate) const BAD_INPUT: i32 = -3;
pub(crate) const GPU_FAILED: i32 = -4;
pub(crate) const ENCODER_FAILED: i32 = -5;
pub(crate) const SHORT: i32 = -6;
pub(crate) const BAD_KERNEL: i32 = -7;

/// What the three traits share: the fonts the shaper found, by the ids it
/// gave hd, and the running encoders, by session. Several programs can run
/// in one process (as `hd test` does), so nothing here belongs to just one:
/// hd tells a canvas which session to draw into.
pub(crate) struct Shared {
    pub font_ids: HashMap<(u64, u32, Vec<i16>), u32>,
    pub fonts: Vec<(FontData, Vec<i16>)>,
    pub sessions: HashMap<i32, Pipe>,
    pub next_session: i32,
    /// Decoded footage frames, `width, height, RGBA`, by the slot hd named;
    /// the canvas's upload command copies one into a texture.
    pub frames: HashMap<i32, (u32, u32, Arc<Vec<u8>>)>,
}

/// What the encoder gets for one frame: hd's bytes, then the pixels.
pub(crate) type Written = (Vec<u8>, Arc<Vec<u8>>);

/// A running ffmpeg, the thread that feeds it frames, and the file of this
/// library's it writes to. The canvas hands a frame to the thread and goes
/// on drawing the next while ffmpeg encodes.
pub(crate) struct Pipe {
    pub child: Child,
    /// Frames for the writer thread; dropping it ends ffmpeg's input. A
    /// repeated frame is the same buffer sent again.
    pub frames: Option<SyncSender<Written>>,
    /// Buffers the writer is done with, to reuse once nothing else holds them.
    pub spare: Receiver<Arc<Vec<u8>>>,
    /// The writer thread: false if ffmpeg stopped taking frames.
    pub writer: Option<JoinHandle<bool>>,
    pub file: std::path::PathBuf,
    /// Input files hd handed over, removed when the encoder finishes.
    pub inputs: Vec<std::path::PathBuf>,
}

static SHARED: LazyLock<Mutex<Shared>> =
    LazyLock::new(|| Mutex::new(Shared { font_ids: HashMap::new(), fonts: Vec::new(), sessions: HashMap::new(), next_session: 0, frames: HashMap::new() }));

pub(crate) fn shared() -> MutexGuard<'static, Shared> {
    SHARED.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub(crate) unsafe fn floats<'a>(ptr: *const f32, len: usize) -> &'a [f32] {
    if len == 0 || ptr.is_null() { &[] } else { std::slice::from_raw_parts(ptr, len) }
}

pub(crate) unsafe fn bytes<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
    if len == 0 || ptr.is_null() { &[] } else { std::slice::from_raw_parts(ptr, len) }
}

pub(crate) unsafe fn text<'a>(ptr: *const u8, len: usize) -> &'a str {
    if len == 0 || ptr.is_null() { "" } else { std::str::from_utf8(std::slice::from_raw_parts(ptr, len)).unwrap_or("") }
}

/// Boxes `value` as the `self` a table's slots get.
pub(crate) fn instance<T>(value: T) -> *mut c_void {
    Box::into_raw(Box::new(value)) as *mut c_void
}

/// Drops the instance `create` made.
pub(crate) unsafe fn release<T>(this: *mut c_void) {
    if !this.is_null() {
        drop(Box::from_raw(this as *mut T));
    }
}

extern "C" {
    fn table_shaper() -> *const c_void;
    fn table_gpu() -> *const c_void;
    fn table_media() -> *const c_void;
    fn table_output() -> *const c_void;
}

/// The entry symbols hd looks up: the tables the C shim builds.
#[no_mangle]
pub extern "C" fn hd_motion_Shaper() -> *const c_void {
    unsafe { table_shaper() }
}

#[no_mangle]
pub extern "C" fn hd_motion_Gpu() -> *const c_void {
    unsafe { table_gpu() }
}

#[no_mangle]
pub extern "C" fn hd_motion_Media() -> *const c_void {
    unsafe { table_media() }
}

#[no_mangle]
pub extern "C" fn hd_motion_Output() -> *const c_void {
    unsafe { table_output() }
}
