//! Sets up the input method before the picker is built, so that it is not
//! being set up while the picker's icons load.
//!
//! GTK sets up the input method the first time a text field is shown, and
//! other threads are loading the window's icons at that moment. IBus opens
//! a file while its class is set up, with GObject's class lock held, and
//! loading an icon opens one too. When these are the first two files the
//! process opens through GIO, the one registers GIO's file type and waits
//! for the class lock, the other holds that lock and waits for the type:
//! the picker never appears. It takes IBus as the input method, no GVfs
//! and a theme built into GTK, which is what CI has.
//! `scripts/start-under-load.sh` starts the app until it happens.

use gtk::prelude::*;
use std::sync::Once;

/// Set up the input method a text field will use, the first time this is
/// called. Call it before building a window that has one.
pub fn start() {
    static STARTED: Once = Once::new();
    STARTED.call_once(|| {
        // Asking for the text being typed is what makes GTK load it.
        let _ = gtk::IMMulticontext::new().preedit_string();
    });
}
