//! Discovery in a home folder of the test's own, with nothing in it.
#![cfg(target_os = "macos")]

use std::{env, fs};

#[test]
fn offers_safari_even_before_reading_its_menu() {
    let home = env::temp_dir().join(format!("doorman-empty-home-{}", std::process::id()));
    fs::create_dir_all(&home).unwrap();
    // SAFETY: the only test in this binary, so no other thread reads it.
    unsafe { env::set_var("HOME", &home) };
    let found = doorman::all_choices();
    fs::remove_dir_all(home).unwrap();
    // Safari comes with macOS, so the picker always has it to offer.
    assert!(found.iter().any(|choice| choice.browser == "Safari"));
}
