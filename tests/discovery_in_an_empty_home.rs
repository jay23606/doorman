//! Discovery in a home folder of the test's own, with nothing in it.
#![cfg(target_os = "macos")]

mod scratch;

use scratch::Scratch;
use std::env;

#[test]
fn offers_safari_even_before_reading_its_menu() {
    let home = Scratch::new("empty-home");
    // SAFETY: the only test in this binary. The one other thread is the
    // harness's, which waits for it to end and reads no environment.
    unsafe { env::set_var("HOME", &home.0) };
    let found = doorman::all_choices();
    // Safari comes with macOS, so the picker always has it to offer.
    assert!(found.iter().any(|choice| choice.browser == "Safari"));
}
