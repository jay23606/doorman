//! A scratch folder for one test, emptied when the test ends.

use std::{fs, path::PathBuf};

pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new(test: &str) -> Self {
        // The process id at its full width: tests/allocations.rs counts the
        // bytes asked for, which follow the length of this path, and an id
        // of four digits or five would give two answers on one machine.
        let name = format!("doorman-{test}-{:010}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
