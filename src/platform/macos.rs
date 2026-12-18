//! Where Doorman keeps its files on macOS, and the browsers it finds there.

use crate::{choice::Choice, chromium, order, safari, safari_profiles};
use std::{
    env,
    path::{Path, PathBuf},
};

/// Where macOS apps keep their data.
fn app_support() -> PathBuf {
    let home = env::var("HOME").unwrap_or_default();
    Path::new(&home).join("Library/Application Support")
}

/// The rules the user writes to skip the panel; Doorman only reads them.
pub fn rules_file() -> PathBuf {
    app_support().join("Doorman/rules.json")
}

/// Every browser and profile the picker can offer, discovered afresh so
/// new profiles show up without a restart.
pub fn all_choices() -> Vec<Choice> {
    let home = env::var("HOME").unwrap_or_default();
    let app_support = app_support();
    let applications = Path::new("/Applications");
    let mut choices = chromium::choices(chromium::BROWSERS, applications, &app_support);
    let profiles = safari_profiles::profiles(&Path::new(&home).join(safari_profiles::DATABASE));
    let memory = app_support.join("Doorman/safari-profiles.json");
    choices.extend(safari::choices(&profiles, &memory));
    order::arrange(&mut choices, &order_file());
    choices
}

pub(crate) fn order_file() -> PathBuf {
    app_support().join("Doorman/order.txt")
}
