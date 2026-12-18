//! The local time from the C library on macOS and Linux.

use std::{mem, ptr};

unsafe extern "C" {
    fn tzset();
}

/// The local date and time now, or None when the C library cannot tell.
pub fn local_now() -> Option<libc::tm> {
    // localtime_r need not read the time zone by itself.
    unsafe { tzset() };
    let time = unsafe { libc::time(ptr::null_mut()) };
    let mut local: libc::tm = unsafe { mem::zeroed() };
    let filled = unsafe { !libc::localtime_r(&time, &mut local).is_null() };
    filled.then_some(local)
}
