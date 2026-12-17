//! The folders the XDG variables name, in a home folder of the test's own.
#![cfg(target_os = "linux")]

use std::{env, ffi::OsStr, fs, path::Path};

#[test]
fn takes_an_empty_variable_as_unset_and_follows_a_set_one() {
    let home = env::temp_dir().join(format!("doorman-xdg-{}", std::process::id()));
    // SAFETY: the only test in this binary, so no other thread reads these.
    unsafe { env::set_var("HOME", &home) };
    name_folders("", "");
    assert_looks_in(&home.join(".config"), &home.join(".local/share"));
    let (config, data) = (home.join("settings"), home.join("data"));
    name_folders(&config, &data);
    assert_looks_in(&config, &data);
    fs::remove_dir_all(home).unwrap();
}

fn name_folders(config: impl AsRef<OsStr>, data: impl AsRef<OsStr>) {
    // SAFETY: the only test in this binary, so no other thread reads these.
    unsafe {
        env::set_var("XDG_CONFIG_HOME", config);
        env::set_var("XDG_DATA_HOME", data);
    }
}

/// The rules are expected in `config`, and a Flatpak installed for this user
/// under `data` is found.
fn assert_looks_in(config: &Path, data: &Path) {
    assert_eq!(doorman::rules_file(), config.join("doorman/rules.json"));
    let chrome = data.join("flatpak/exports/bin/com.google.Chrome");
    fs::create_dir_all(chrome.parent().unwrap()).unwrap();
    fs::write(&chrome, b"").unwrap();
    let found = doorman::all_choices();
    assert!(found.iter().any(|choice| Path::new(&choice.app) == chrome));
}
