//! Finds the browsers and profiles on this computer and opens links with
//! them. The picker window is in the binary, under src/macos.

pub mod choice;
pub mod chromium;
mod chromium_avatar;
pub mod chromium_profile;
pub mod initial;
pub mod launch;
pub mod local_time;
pub mod order;
pub mod rules;
#[cfg(target_os = "macos")]
pub mod safari;
#[cfg(target_os = "macos")]
mod safari_memory;
#[cfg(target_os = "macos")]
mod safari_menu;
#[cfg(target_os = "macos")]
mod safari_open;
#[cfg(target_os = "macos")]
pub mod safari_profiles;
#[cfg(target_os = "macos")]
pub mod timing;

use choice::Choice;
use std::{
    env,
    path::{Path, PathBuf},
};

/// Where macOS apps keep their data.
#[cfg(target_os = "macos")]
fn app_support() -> PathBuf {
    let home = env::var("HOME").unwrap_or_default();
    Path::new(&home).join("Library/Application Support")
}

/// The rules the user writes to skip the panel; Doorman only reads them.
#[cfg(target_os = "macos")]
pub fn rules_file() -> PathBuf {
    app_support().join("Doorman/rules.json")
}

/// The rules the user writes to skip the panel; Doorman only reads them.
#[cfg(target_os = "linux")]
pub fn rules_file() -> PathBuf {
    config_dir().join("doorman/rules.json")
}

/// Every browser and profile the picker can offer, discovered afresh so
/// new profiles show up without a restart.
#[cfg(target_os = "macos")]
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

/// Every browser and profile the picker can offer, discovered afresh so
/// new profiles show up without a restart.
#[cfg(target_os = "linux")]
pub fn all_choices() -> Vec<Choice> {
    let home = PathBuf::from(env::var_os("HOME").unwrap_or_default());
    let packaged = chromium::choices(chromium::BROWSERS, Path::new("/usr/bin"), &config_dir());
    let snap_bin = Path::new("/snap/bin");
    let snaps = chromium::choices_installed_as("snap", chromium::SNAPS, snap_bin, &home);
    let found = [packaged, snaps, flatpak_choices(&home)];
    let mut choices: Vec<_> = found.into_iter().flatten().collect();
    order::arrange(&mut choices, &order_file());
    choices
}

/// The Flatpak browsers installed for everyone, then those for this user.
// shortcut: one installed both ways is listed twice.
#[cfg(target_os = "linux")]
fn flatpak_choices(home: &Path) -> Vec<Choice> {
    let user_data = dir_from_env("XDG_DATA_HOME", home.join(".local/share"));
    let user = user_data.join("flatpak/exports/bin");
    let system = PathBuf::from("/var/lib/flatpak/exports/bin");
    let exports = [("flatpak", system), ("user flatpak", user)];
    let apps = home.join(".var/app");
    let found = |(way, bin): &(&str, PathBuf)| {
        chromium::choices_installed_as(way, chromium::FLATPAKS, bin, &apps)
    };
    exports.iter().flat_map(found).collect()
}

/// The folder `variable` names, or `fallback` when it names none.
#[cfg(target_os = "linux")]
fn dir_from_env(variable: &str, fallback: PathBuf) -> PathBuf {
    // Empty counts as unset, or paths would hang off the current folder.
    let named = env::var_os(variable).filter(|dir| !dir.is_empty());
    named.map_or(fallback, PathBuf::from)
}

/// Keep the order of `choices` for the links to come.
pub fn save_order(choices: &[Choice]) {
    if let Err(error) = order::save(choices, &order_file()) {
        eprintln!("doorman: could not save the order of the rows: {error}");
    }
}

#[cfg(target_os = "macos")]
fn order_file() -> PathBuf {
    app_support().join("Doorman/order.txt")
}

#[cfg(target_os = "linux")]
fn order_file() -> PathBuf {
    config_dir().join("doorman/order.txt")
}

/// Where Chrome looks for its data too.
#[cfg(target_os = "linux")]
fn config_dir() -> PathBuf {
    let home = env::var("HOME").unwrap_or_default();
    dir_from_env("XDG_CONFIG_HOME", Path::new(&home).join(".config"))
}

#[cfg(test)]
mod tests {
    #[cfg(target_os = "macos")]
    const BESIDE: &str = "Library/Application Support/Doorman/rules.json";
    #[cfg(target_os = "linux")]
    const BESIDE: &str = "doorman/rules.json";

    #[test]
    fn keeps_the_rules_beside_the_other_app_data() {
        assert!(super::rules_file().ends_with(BESIDE));
    }
}
