//! The installed program, started the way a desktop starts it.
#![cfg(target_os = "linux")]

use std::process::Command;

#[test]
fn quits_at_once_when_given_nothing_it_can_open() {
    // A D-Bus session of its own. Doorman is one app per session: on a
    // shared one, a Doorman another test started, still quitting, would
    // own the name and this one would fail to register.
    let status = Command::new("dbus-run-session")
        .args(["--", env!("CARGO_BIN_EXE_doorman"), "javascript://alert(1)"])
        .status()
        .unwrap();
    assert!(status.success());
}
