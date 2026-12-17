//! Quitting when no link is left. Each link arrives in an Apple event of its
//! own, and quitting while one is handled drops those queued behind it.

use objc2::{MainThreadMarker, runtime::AnyObject, sel};
use objc2_app_kit::NSApplication;
use objc2_foundation::{NSObject, NSObjectNSDelayedPerforming};

/// Seconds without a link before quitting: the links of one open, or a
/// second click while Doorman starts, arrive well within it.
const IDLE: f64 = 0.5;

/// Quit at once. Only right when no link can be queued behind the one being
/// handled, as after a picker.
pub fn now(mtm: MainThreadMarker) {
    NSApplication::sharedApplication(mtm).terminate(None);
}

/// Quit after a moment in which `cancel` is not called. Asking again starts
/// the wait over.
pub fn when_idle(mtm: MainThreadMarker) {
    cancel(mtm);
    let app = NSApplication::sharedApplication(mtm);
    // SAFETY: terminate: takes its sender, which may be nil.
    unsafe { app.performSelector_withObject_afterDelay(sel!(terminate:), None, IDLE) };
}

/// Call off the quit that `when_idle` is waiting to do, if any.
pub fn cancel(mtm: MainThreadMarker) {
    let app = NSApplication::sharedApplication(mtm);
    let (app, quit): (&AnyObject, _) = (app.as_ref(), sel!(terminate:));
    // SAFETY: the target, selector and argument `when_idle` asked with.
    unsafe { NSObject::cancelPreviousPerformRequestsWithTarget_selector_object(app, quit, None) };
}
