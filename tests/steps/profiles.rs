//! Finding the rows of a Chrome with 20 profiles.

use crate::scratch::Scratch;

pub const PROFILES: &str = "finding 20 profiles";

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
