//! Where Doorman keeps its files on Linux, and the browsers it finds there.

use crate::{choice::Choice, chromium, order};
use std::{
    env,
    path::{Path, PathBuf},
};

/// The rules the user writes to skip the panel; Doorman only reads them.
pub fn rules_file() -> PathBuf {
    config_dir().join("doorman/rules.json")
}

/// Every browser and profile the picker can offer, discovered afresh so
/// new profiles show up without a restart.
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
fn flatpak_choices(home: &Path) -> Vec<Choice> {
    let user_data = dir_from_env("XDG_DATA_HOME", home.join(".local/share"));
    let user = user_data.join("flatpak/exports/bin");
    let system = PathBuf::from("/var/lib/flatpak/exports/bin");
    flatpak_choices_in(&system, &user, &home.join(".var/app"))
}

/// `flatpak_choices` with its folders given. One installed both ways is
/// listed once, as the user's: Flatpak starts the user's install from either
/// export, so the system rows would start the same browser.
fn flatpak_choices_in(system: &Path, user: &Path, apps: &Path) -> Vec<Choice> {
    let system_rows = chromium::choices_installed_as("flatpak", chromium::FLATPAKS, system, apps);
    let system_only = system_rows
        .into_iter()
        .filter(|choice| !exported_to(user, &choice.app));
    let user_rows = chromium::choices_installed_as("user flatpak", chromium::FLATPAKS, user, apps);
    system_only.chain(user_rows).collect()
}

/// Whether the export folder `user` also exports the app at `app`.
fn exported_to(user: &Path, app: &str) -> bool {
    Path::new(app)
        .file_name()
        .is_some_and(|name| user.join(name).exists())
}

/// The folder `variable` names, or `fallback` when it names none.
fn dir_from_env(variable: &str, fallback: PathBuf) -> PathBuf {
    // Empty counts as unset, or paths would hang off the current folder.
    let named = env::var_os(variable).filter(|dir| !dir.is_empty());
    named.map_or(fallback, PathBuf::from)
}

pub(crate) fn order_file() -> PathBuf {
    config_dir().join("doorman/order.txt")
}

/// Where Chrome looks for its data too.
fn config_dir() -> PathBuf {
    let home = env::var("HOME").unwrap_or_default();
    dir_from_env("XDG_CONFIG_HOME", Path::new(&home).join(".config"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn lists_a_flatpak_installed_both_ways_once_as_the_users() {
        let root = env::temp_dir().join(format!("doorman-flatpak-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let system = root.join("system/exports/bin");
        let user = root.join("user/exports/bin");
        let apps = root.join("apps");
        fs::create_dir_all(&system).unwrap();
        fs::create_dir_all(&user).unwrap();
        fs::write(system.join("com.brave.Browser"), "").unwrap();
        fs::write(system.join("com.google.Chrome"), "").unwrap();
        fs::write(user.join("com.brave.Browser"), "").unwrap();

        let choices = flatpak_choices_in(&system, &user, &apps);
        let _ = fs::remove_dir_all(&root);

        let brave: Vec<_> = choices
            .iter()
            .filter(|choice| choice.app.ends_with("com.brave.Browser"))
            .collect();
        let chrome: Vec<_> = choices
            .iter()
            .filter(|choice| choice.app.ends_with("com.google.Chrome"))
            .collect();
        assert!(!brave.is_empty());
        assert!(brave.iter().all(|choice| choice.id.starts_with("user flatpak ")));
        assert!(!chrome.is_empty());
        assert!(chrome.iter().all(|choice| choice.id.starts_with("flatpak ")));
    }
}
