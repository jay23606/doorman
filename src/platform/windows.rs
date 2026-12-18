//! Where Doorman keeps its files on Windows, and the browsers it finds there.

use crate::{choice::Choice, chromium, order};
use std::{env, path::PathBuf};

/// The rules the user writes to skip the panel; Doorman only reads them.
pub fn rules_file() -> PathBuf {
    app_dir().join("rules.json")
}

/// Every browser and profile the picker can offer, discovered afresh so
/// new profiles show up without a restart.
pub fn all_choices() -> Vec<Choice> {
    // An installer puts a browser in Program Files, in the one for 32-bit
    // programs, or, installing for one user only, in the local app data.
    let roots = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"];
    let folders: Vec<_> = roots.into_iter().filter_map(folder).collect();
    let app_data = folder("LOCALAPPDATA").unwrap_or_default();
    let mut choices = chromium::choices_in_first_of(chromium::BROWSERS, &folders, &app_data);
    order::arrange(&mut choices, &order_file());
    choices
}

pub(crate) fn order_file() -> PathBuf {
    app_dir().join("order.txt")
}

/// Doorman's folder among the settings that follow the user to other
/// computers.
// shortcut: Windows sets APPDATA for everyone who logs on; without it the
// files would hang off the current folder.
fn app_dir() -> PathBuf {
    folder("APPDATA").unwrap_or_default().join("Doorman")
}

/// The folder the environment `variable` names, if it is set.
fn folder(variable: &str) -> Option<PathBuf> {
    env::var_os(variable).map(PathBuf::from)
}
