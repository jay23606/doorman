//! The steps before the panel that are counted, each on made-up files of a
//! fixed size, so every machine does the same work.

use crate::scratch::Scratch;
use doorman::rules::open_by_rule;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub const RULES: &str = "looking through 100 rules";
pub const PROFILES: &str = "finding 20 profiles";

/// A file of 100 rules, none of which holds for the link looked up.
pub fn write_rules(scratch: &Scratch) -> PathBuf {
    let file = scratch.0.join("rules.json");
    let rule = r#"{"url":"nowhere.test","hours":"09:00-18:00","browser":"Chrome"}"#;
    fs::write(&file, format!("[{}]", vec![rule; 100].join(","))).unwrap();
    file
}

pub fn look_for_a_rule(file: &Path) {
    assert!(!open_by_rule(file, "https://example.com", None, &[]));
}

/// A Chrome with 20 profiles.
pub fn install_profiles(scratch: &Scratch) {
    scratch.install_chrome();
    scratch.write_local_state(&local_state(20));
}

/// Finds a row for each profile, a private window and guest mode.
pub fn find_the_profiles(scratch: &Scratch) {
    assert_eq!(scratch.choices().len(), 22);
}

/// What Chrome keeps about `count` profiles, each with an account photo.
fn local_state(count: usize) -> String {
    let profile = |n| {
        format!(
            r#""Profile {n}":{{"name":"Person {n}","use_gaia_picture":true,
            "gaia_picture_file_name":"Google Profile Picture.png",
            "avatar_icon":"chrome://theme/IDR_PROFILE_AVATAR_29",
            "default_avatar_fill_color":-16747854}}"#
        )
    };
    let profiles: Vec<_> = (1..=count).map(profile).collect();
    let profiles = profiles.join(",");
    format!(r#"{{"profile":{{"last_used":"Profile 1","info_cache":{{{profiles}}}}}}}"#)
}
