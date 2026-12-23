//! An allocator that passes everything on to the system's and counts what
//! each thread asks for.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    fmt,
};

/// How many times memory was asked for, and how much in all. Memory given
/// back is not taken off: this is work done, not memory held.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Asked {
    pub times: usize,
    pub bytes: usize,
}

impl fmt::Display for Asked {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} times, {} bytes", self.times, self.bytes)
    }
}

thread_local! {
    // By thread, so tests running side by side do not count each other's.
    // `const` and without a destructor, so using it never allocates.
    static ASKED: Cell<Asked> = const { Cell::new(Asked { times: 0, bytes: 0 }) };
}

/// What `step` asks for on this thread. Threads it starts are not counted.
pub fn asked_by(step: impl FnOnce()) -> Asked {
    let before = ASKED.get();
    step();
    let after = ASKED.get();
    // The sums wrap, see `count`, and so do their differences.
    Asked {
        times: after.times.wrapping_sub(before.times),
        bytes: after.bytes.wrapping_sub(before.bytes),
    }
}

fn count(bytes: usize) {
    let Asked { times, bytes: sum } = ASKED.get();
    // Wrapping: a sum past the largest number must not panic in here, which
    // a plain `+` does in a debug build.
    ASKED.set(Asked {
        times: times.wrapping_add(1),
        bytes: sum.wrapping_add(bytes),
    });
}

struct Counting;

#[global_allocator]
static ALLOCATOR: Counting = Counting;

// SAFETY: every call goes to the system's allocator with what came in, and
// counting neither allocates nor panics.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(layout.size());
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }

    /// Another size, larger or smaller, counts as asking anew for the whole
    /// of it: the memory may be copied either way.
    unsafe fn realloc(&self, old: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        count(size);
        unsafe { System.realloc(old, layout, size) }
    }

    unsafe fn dealloc(&self, old: *mut u8, layout: Layout) {
        unsafe { System.dealloc(old, layout) }
    }
}
