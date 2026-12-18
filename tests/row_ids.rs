//! The ids of the rows this machine gives, with a Flatpak of this user's
//! added in a home folder of the test's own.
#![cfg(target_os = "linux")]

use std::{collections::HashSet, env, fs, path::Path};

#[test]
fn gives_every_row_an_id_of_its_own_however_its_browser_was_installed() {
    let home = env::temp_dir().join(format!("doorman-ids-{}", std::process::id()));
    // SAFETY: the only test in this binary, so no other thread reads these.
    unsafe {
        env::set_var("HOME", &home);
        env::remove_var("XDG_CONFIG_HOME");
        env::remove_var("XDG_DATA_HOME");
    }
    let chrome = home.join(".local/share/flatpak/exports/bin/com.google.Chrome");
    fs::create_dir_all(chrome.parent().unwrap()).unwrap();
    fs::write(&chrome, b"").unwrap();
    let found = doorman::all_choices();
    fs::remove_dir_all(home).unwrap();
    let flatpak = found.iter().filter(|c| Path::new(&c.app) == chrome);
    let ids: Vec<_> = flatpak.map(|c| c.id.as_str()).collect();
    let rows = ["profile Default", "window Private", "window Guest"];
    assert_eq!(ids, rows.map(|row| format!("user flatpak Chrome {row}")));
    // A packaged Chrome on this machine has the same three rows.
    let all: HashSet<_> = found.iter().map(|c| &c.id).collect();
    assert_eq!(all.len(), found.len());
}
