//! Reaching the main thread, the only one AppKit may be used from, from
//! another one.

use dispatch2::{DispatchQueue, MainThreadBound};
use objc2::MainThreadMarker;

/// What any thread may call, once, to have `on_main` called with the same
/// value on the main thread, at its next turn. `on_main` is only ever called
/// or dropped there, where it was made.
pub fn relay<T: Send + 'static>(
    on_main: impl FnOnce(T) + 'static,
    mtm: MainThreadMarker,
) -> impl FnOnce(T) + Send + 'static {
    let on_main = MainThreadBound::new(on_main, mtm);
    move |value| {
        DispatchQueue::main().exec_async(move || {
            let mtm = MainThreadMarker::new().expect("the main queue runs on the main thread");
            on_main.into_inner(mtm)(value);
        });
    }
}
