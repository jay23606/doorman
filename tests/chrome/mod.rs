//! A Chrome of the test's own in a scratch folder, laid out the way each
//! platform does.

use crate::scratch::Scratch;
use doorman::{choice::Choice, chromium};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[cfg(target_os = "macos")]
const CHROME: [&str; 2] = [
    "Applications/Google Chrome.app",
    "Application Support/Google/Chrome",
];
#[cfg(target_os = "linux")]
const CHROME: [&str; 2] = ["bin/google-chrome-stable", "config/google-chrome"];
#[cfg(target_os = "windows")]
const CHROME: [&str; 2] = [
    r"Program Files\Google\Chrome\Application\chrome.exe",
    r"Local\Google\Chrome\User Data",
];

impl Scratch {
    pub fn install_chrome(&self) -> PathBuf {
        self.install(CHROME[0])
    }

    /// An empty file at `program`, standing for a browser.
    pub fn install(&self, program: &str) -> PathBuf {
        let app = self.0.join(program);
        fs::create_dir_all(app.parent().unwrap()).unwrap();
        fs::write(&app, b"").unwrap();
        app
    }

    pub fn write_local_state(&self, json: &str) {
        let dir = self.data_dir();
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("Local State"), json).unwrap();
    }

    pub fn data_dir(&self) -> PathBuf {
        self.0.join(CHROME[1])
    }

    /// The account photo of the profile in `profile_dir`, where Chrome
    /// keeps it.
    pub fn add_photo(&self, profile_dir: &str) -> PathBuf {
        let photo = self.data_dir().join(profile_dir);
        fs::create_dir_all(&photo).unwrap();
        let photo = photo.join("Google Profile Picture.png");
        fs::write(&photo, b"png").unwrap();
        photo
    }

    /// The folder of programs and the app data folder Chrome is under.
    pub fn roots(&self) -> [PathBuf; 2] {
        CHROME.map(|path| self.0.join(Path::new(path).iter().next().unwrap()))
    }

    pub fn choices(&self) -> Vec<Choice> {
        let [app, data] = self.roots();
        chromium::choices(chromium::BROWSERS, &app, &data)
    }
}
