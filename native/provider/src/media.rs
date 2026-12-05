//! `native.Media`: footage decoding. Not built yet: every call says so, so
//! a video that asks for footage fails clearly instead of drawing nothing.

use std::ffi::c_void;

use crate::{instance, release, NOT_OPEN};

struct Media;

#[no_mangle]
pub extern "C" fn media_create() -> *mut c_void {
    instance(Media)
}

#[no_mangle]
pub unsafe extern "C" fn media_destroy(this: *mut c_void) {
    release::<Media>(this)
}

#[no_mangle]
pub extern "C" fn media_open(_this: *mut c_void, _bytes: *const u8, _len: usize, _info: *mut f64, _info_len: usize) -> i32 {
    NOT_OPEN
}

#[no_mangle]
pub extern "C" fn media_frame(_this: *mut c_void, _handle: i32, _pts: i64, _id: i32) -> i32 {
    NOT_OPEN
}

#[no_mangle]
pub extern "C" fn media_pcm(_this: *mut c_void, _handle: i32, _out: *mut f32, _out_len: usize) -> i32 {
    NOT_OPEN
}
