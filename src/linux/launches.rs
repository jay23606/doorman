//! The browsers started a moment ago, each of which is about to put up or
//! raise a window. The window manager gives that window the keyboard, which
//! a picker already up for the next link then loses.

use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    time::{Duration, Instant},
};

/// How long after it was started a browser may still take the keyboard. A
/// running one does within 100 ms and a closed one within a second, but the
/// first start of a Flatpak browser can take five.
const TIME_TO_SHOW: Duration = Duration::from_secs(5);

/// How long a browser that took the keyboard may go on taking it. One that
/// starts can do so twice, some 20 ms apart: its new window is given the
/// keyboard, and then the browser asks for it.
const TIME_TO_SETTLE: Duration = Duration::from_millis(500);

#[derive(Default)]
pub struct Launches {
    /// When each browser was started, less those blamed already.
    started: RefCell<VecDeque<Instant>>,
    /// When a browser was last blamed for the first time.
    blamed: Cell<Option<Instant>>,
}

impl Launches {
    /// A browser was started for a link at `now`.
    pub fn add(&self, now: Instant) {
        self.started.borrow_mut().push_back(now);
    }

    /// Put the keyboard lost at `now` down to one of the browsers started,
    /// and tell whether there was one to blame. Each takes the blame once,
    /// and for what follows until it has settled, so that a person can leave
    /// the picker.
    pub fn blame_one(&self, now: Instant) -> bool {
        if self.next_started(now).is_some() {
            self.blamed.set(Some(now));
        }
        let blamed = self.blamed.get();
        blamed.is_some_and(|blamed| now - blamed <= TIME_TO_SETTLE)
    }

    /// The browser started first, of those that may still take the keyboard
    /// at `now`; it is not given again.
    fn next_started(&self, now: Instant) -> Option<Instant> {
        let mut started = self.started.borrow_mut();
        started.retain(|&start| now - start <= TIME_TO_SHOW);
        started.pop_front()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Launches at each of `starts`, in milliseconds after the time given
    /// with them.
    fn launches<const N: usize>(starts: [u64; N]) -> (Launches, Instant) {
        let (launches, zero) = (Launches::default(), Instant::now());
        for start in starts {
            launches.add(zero + Duration::from_millis(start));
        }
        (launches, zero)
    }

    #[test]
    fn no_browser_is_to_blame_when_none_was_started() {
        let (launches, zero) = launches([]);
        assert!(!launches.blame_one(zero));
    }

    #[test]
    fn a_browser_is_to_blame_up_to_five_seconds_after_its_start() {
        for (at, blamed) in [(1000, true), (6000, true), (6001, false)] {
            let (launches, zero) = launches([1000]);
            let loss = zero + Duration::from_millis(at);
            assert_eq!(launches.blame_one(loss), blamed, "at {at} ms");
        }
    }

    #[test]
    fn each_browser_is_to_blame_once() {
        let (launches, zero) = launches([0, 10]);
        let losses = [1000, 2000, 3000].map(|at| zero + Duration::from_millis(at));
        let blamed = losses.map(|loss| launches.blame_one(loss));
        assert_eq!(blamed, [true, true, false]);
    }

    #[test]
    fn a_browser_stays_to_blame_for_half_a_second_and_no_longer() {
        let (launches, zero) = launches([0]);
        // Counted from the first loss: those between do not prolong it.
        let losses = [100, 120, 600, 601].map(|at| zero + Duration::from_millis(at));
        let blamed = losses.map(|loss| launches.blame_one(loss));
        assert_eq!(blamed, [true, true, true, false]);
    }

    #[test]
    fn a_browser_started_too_long_ago_leaves_the_blame_to_a_later_one() {
        let (launches, zero) = launches([0, 3000]);
        let losses = [6000, 7000].map(|at| zero + Duration::from_millis(at));
        let blamed = losses.map(|loss| launches.blame_one(loss));
        assert_eq!(blamed, [true, false]);
    }
}
