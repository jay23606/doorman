//! The local time from the C runtime on Windows.

use std::{mem, ptr};

/// The local date and time now, or None when the C runtime cannot tell.
pub fn local_now() -> Option<libc::tm> {
    // Read the time zone afresh, as unix.rs does.
    unsafe { libc::tzset() };
    let time = unsafe { libc::time(ptr::null_mut()) };
    let mut local: libc::tm = unsafe { mem::zeroed() };
    // localtime_r with its arguments swapped, giving an error number back.
    let error = unsafe { libc::localtime_s(&mut local, &time) };
    (error == 0).then_some(local)
}
