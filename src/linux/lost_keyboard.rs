//! Notices when a browser that was just started takes the keyboard from a
//! picker, as opposed to a person leaving it for another window.

use super::launches::Launches;
use gtk::prelude::*;
use std::{rc::Rc, time::Instant};

/// Have `take_back` run each time `picker` loses the keyboard and one of
/// `launches` may be why.
pub fn on_taken_by_browser(
    picker: &gtk::ApplicationWindow,
    launches: Rc<Launches>,
    take_back: impl Fn(&gtk::ApplicationWindow) + 'static,
) {
    picker.connect_is_active_notify(move |picker| {
        if is_up_without_keyboard(picker) && launches.blame_one(Instant::now()) {
            take_back(picker);
        }
    });
}

/// A picker that closes loses the keyboard as well, once it is hidden.
fn is_up_without_keyboard(picker: &gtk::ApplicationWindow) -> bool {
    picker.is_visible() && !picker.is_active()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linux::testing::application;
    use std::cell::Cell;

    /// Whether the keyboard is taken back when a window, `shown` or not, hears
    /// that it has none, a browser having been `started` or not. Under weston
    /// no window ever has it, so the test only has to say so.
    fn is_taken_back(started: bool, shown: bool) -> bool {
        let window = gtk::ApplicationWindow::new(&application());
        let launches = Rc::new(Launches::default());
        started.then(|| launches.add("a", Instant::now()));
        let taken = Rc::new(Cell::new(false));
        let take = taken.clone();
        on_taken_by_browser(&window, launches, move |_| take.set(true));
        window.set_visible(shown);
        window.notify("is-active");
        window.destroy();
        taken.get()
    }

    #[gtk::test]
    fn takes_the_keyboard_back_from_a_browser_that_was_started() {
        assert!(is_taken_back(true, true));
    }

    #[gtk::test]
    fn leaves_the_keyboard_alone_when_no_browser_was_started() {
        assert!(!is_taken_back(false, true));
    }

    #[gtk::test]
    fn a_hidden_window_takes_no_keyboard_back() {
        assert!(!is_taken_back(true, false));
    }
}
