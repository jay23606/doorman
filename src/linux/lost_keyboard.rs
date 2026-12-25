//! Notices when a picker loses the keyboard at a time when a browser that was
//! just given a link may be why. Nothing says who took it: a person who leaves
//! the picker at such a time looks the same.

use super::launches::Launches;
use gtk::prelude::*;
use std::{rc::Rc, time::Instant};

/// Have `take_back` run each time `picker` loses the keyboard and one of
/// `launches` may be why.
pub fn when_lost_after_launch(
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
    /// that it has none, a row having just been `launched` or not. Under weston
    /// no window ever has it, so the test only has to say so.
    fn is_taken_back(launched: bool, shown: bool) -> bool {
        let window = gtk::ApplicationWindow::new(&application());
        let launches = Rc::new(Launches::default());
        launched.then(|| launches.add("a", Instant::now()));
        let taken = Rc::new(Cell::new(false));
        let take = taken.clone();
        when_lost_after_launch(&window, launches, move |_| take.set(true));
        window.set_visible(shown);
        window.notify("is-active");
        window.destroy();
        taken.get()
    }

    #[gtk::test]
    fn takes_the_keyboard_back_just_after_a_launch() {
        assert!(is_taken_back(true, true));
    }

    #[gtk::test]
    fn leaves_the_keyboard_alone_without_a_launch() {
        assert!(!is_taken_back(false, true));
    }

    #[gtk::test]
    fn a_hidden_window_takes_no_keyboard_back() {
        assert!(!is_taken_back(true, false));
    }
}
