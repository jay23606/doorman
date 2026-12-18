//! The folders Windows names in environment variables, pointed at folders
//! of the test's own.
#![cfg(target_os = "windows")]

mod scratch;

use scratch::Scratch;
use std::{
    env, fs,
    path::{Path, PathBuf},
};

#[test]
fn finds_browsers_and_keeps_its_files_where_the_variables_say() {
    let scratch = Scratch::new("windows-folders");
    let [programs, programs_32, local, roaming] =
        ["programs", "programs 32", "local", "roaming"].map(|name| scratch.0.join(name));
    // SAFETY: the only test in this binary, so no other thread reads these.
    unsafe {
        env::set_var("ProgramFiles", &programs);
        env::set_var("ProgramFiles(x86)", &programs_32);
        env::set_var("LOCALAPPDATA", &local);
        env::set_var("APPDATA", &roaming);
    }
    assert_eq!(doorman::rules_file(), roaming.join(r"Doorman\rules.json"));
    let installed = [
        install(&programs, r"Google\Chrome\Application\chrome.exe"),
        install(&programs_32, r"Microsoft\Edge\Application\msedge.exe"),
        install(&local, r"Vivaldi\Application\vivaldi.exe"),
    ];
    let found = doorman::all_choices();
    let apps: Vec<_> = found.iter().map(|choice| Path::new(&choice.app)).collect();
    for app in installed {
        let rows = apps.iter().filter(|found| **found == app);
        // The default profile, a private window and guest mode.
        assert_eq!(rows.count(), 3, "{app:?} in {apps:#?}");
    }
}

/// An empty file at `program` under `folder`, standing for a browser.
fn install(folder: &Path, program: &str) -> PathBuf {
    let app = folder.join(program);
    fs::create_dir_all(app.parent().unwrap()).unwrap();
    fs::write(&app, b"").unwrap();
    app
}
