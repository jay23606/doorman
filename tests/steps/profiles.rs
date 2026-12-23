//! Finding the rows of a Chrome with 20 profiles.

use crate::scratch::Scratch;
use doorman::choice::Picture;

pub const PROFILES: &str = "finding 20 profiles";

const COUNT: usize = 20;

/// A Chrome with 20 profiles, each with its account photo.
pub fn install_profiles(scratch: &Scratch) {
    scratch.install_chrome();
    scratch.write_local_state(&local_state());
    for folder in (1..=COUNT).map(dir) {
        scratch.add_photo(&folder);
    }
}

/// Finds a row for each profile, with its photo, then a private window and
/// guest mode.
pub fn find_the_profiles(scratch: &Scratch) {
    let choices = scratch.choices();
    let photos = choices
        .iter()
        .filter(|choice| shows_a_photo(choice.picture.as_ref()));
    assert_eq!((choices.len(), photos.count()), (COUNT + 2, COUNT));
}

fn shows_a_photo(picture: Option<&Picture>) -> bool {
    matches!(picture, Some(Picture::Photo(_)))
}

fn dir(number: usize) -> String {
    format!("Profile {number}")
}

/// What Chrome keeps about the profiles.
fn local_state() -> String {
    let profile = |n| {
        format!(
            r#""{}":{{"name":"Person {n}","use_gaia_picture":true,
            "gaia_picture_file_name":"Google Profile Picture.png",
            "avatar_icon":"chrome://theme/IDR_PROFILE_AVATAR_29",
            "default_avatar_fill_color":-16747854}}"#,
            dir(n)
        )
    };
    let profiles: Vec<_> = (1..=COUNT).map(profile).collect();
    let profiles = profiles.join(",");
    format!(r#"{{"profile":{{"last_used":"Profile 1","info_cache":{{{profiles}}}}}}}"#)
}
