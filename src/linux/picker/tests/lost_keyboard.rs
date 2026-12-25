//! The keyboard, which a browser that was just started takes from the next
//! picker.

use super::*;

/// Whether one of the browsers `picker` knows of is to blame for a keyboard
/// lost `seconds` from now, when one blamed until now has settled.
fn has_one_to_blame(picker: &Picker, seconds: u64) -> bool {
    let loss = Instant::now() + Duration::from_secs(seconds);
    picker.launches.blame_one(loss)
}

#[gtk::test]
fn a_picked_browser_may_take_the_keyboard_from_the_next_picker() {
    let shown = shown("picked");
    shown.picker.open(Some(0));
    assert_eq!(recorded(&shown.opened[0]), "https://x.example");
    // The picker it closed did not use it up.
    assert!(has_one_to_blame(&shown.picker, 1));
    assert!(!has_one_to_blame(&shown.picker, 2));
}

#[gtk::test]
fn a_dismissed_picker_or_a_browser_that_cannot_start_takes_no_keyboard() {
    let shown = shown("none-started");
    let (program, args) = ("/nonexistent/browser".into(), vec![]);
    shown.picker.choices.borrow_mut()[0].target = Target::Run { program, args };
    shown.picker.open(Some(0));
    shown.picker.window.close();
    assert!(!has_one_to_blame(&shown.picker, 1));
}

#[gtk::test]
fn the_picker_listens_for_the_browser_that_takes_the_keyboard() {
    let picker = shown("listens").picker;
    picker.launches.add("a", Instant::now());
    // Under weston no window ever has the keyboard: this only says so.
    picker.window.notify("is-active");
    assert!(!has_one_to_blame(&picker, 1));
    picker.window.close();
}
