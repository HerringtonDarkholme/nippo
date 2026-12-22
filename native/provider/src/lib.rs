//! The native side of hd's `native.Shaper`, `native.Gpu`, `native.Media`
//! and `native.Output` traits: a thin binding of Parley, Vello and ffmpeg.
//!
//! It decides nothing. hd lays text out, builds every frame's display
//! program, and picks the encoder's arguments. This library shapes text,
//! draws the program hd encodes, and streams pixels into and out of the
//! ffmpegs hd asks for.

mod canvas;
mod encoder;
mod media;
mod resources;
mod shaper;

use std::collections::HashMap;
use std::ffi::c_void;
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

/// What the traits share: the fonts the shaper found, by the ids it
/// gave hd, and the running encoders, by session. Several programs can run
/// in one process (as `hd test` does), so nothing here belongs to just one:
/// hd tells a canvas which session to draw into.
#[derive(Default)]
pub(crate) struct Shared {
    pub font_ids: HashMap<(u64, u32, Vec<i16>), u32>,
    pub fonts: Vec<(FontData, Vec<i16>)>,
    pub sessions: HashMap<i32, encoder::Pipe>,
    pub next_session: i32,
    /// Decoded footage frames, `width, height, RGBA`, by the slot hd named;
    /// the canvas's upload command copies one into a texture.
    pub frames: HashMap<i32, (u32, u32, Arc<Vec<u8>>)>,
}

static SHARED: LazyLock<Mutex<Shared>> = LazyLock::new(Mutex::default);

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

/// The entry symbols hd looks up, for the tables the C shim builds.
macro_rules! entries {
    ($($entry:ident => $table:ident),*) => {
        extern "C" { $(fn $table() -> *const c_void;)* }
        $(#[no_mangle]
        pub extern "C" fn $entry() -> *const c_void {
            unsafe { $table() }
        })*
    };
}

entries!(hd_motion_Shaper => table_shaper, hd_motion_Gpu => table_gpu, hd_motion_Media => table_media, hd_motion_Output => table_output);
