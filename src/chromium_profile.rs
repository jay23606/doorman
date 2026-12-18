//! A Chromium-family profile as the browser's `Local State` file describes
//! it, and the picture that stands for it.

use crate::{choice::Picture, chromium_avatar::avatar_file};
use serde_json::Value;
use std::path::Path;

/// A profile as `Local State` describes it.
#[derive(Debug, PartialEq)]
pub struct Profile {
    /// The profile's folder, such as "Profile 1".
    pub dir: String,
    pub name: String,
    /// The account photo's file name inside the profile's folder.
    pub photo_file: Option<String>,
    /// The built-in avatar's file name inside the browser's Avatars folder.
    pub avatar_file: Option<&'static str>,
    /// The avatar's 0xAARRGGBB color.
    pub color: Option<u32>,
}

/// The profiles in a `Local State` document, or only the default profile
/// when it lists none, or is missing or unreadable: the browser opens that
/// one then.
pub fn profiles(local_state: &str) -> Vec<Profile> {
    let json: Value = serde_json::from_str(local_state).unwrap_or_default();
    let cache = json["profile"]["info_cache"]
        .as_object()
        .into_iter()
        .flatten();
    let found: Vec<_> = cache
        .map(|(dir, info)| Profile::from_info(dir, info))
        .collect();
    if found.is_empty() {
        return vec![Profile::from_info("Default", &Value::Null)];
    }
    found
}

/// The folder of the profile used last, or of the first one when `Local
/// State` names none that is still there: naming another would create it.
pub fn last_used_dir<'a>(local_state: &str, profiles: &'a [Profile]) -> &'a str {
    let json: Value = serde_json::from_str(local_state).unwrap_or_default();
    let last = json["profile"]["last_used"].as_str();
    let used = profiles.iter().find(|p| Some(p.dir.as_str()) == last);
    used.or(profiles.first()).map_or("Default", |p| &p.dir)
}

impl Profile {
    /// What Chrome shows for the profile, found under the browser's
    /// `data_dir`: its photo, else its built-in avatar, else its initial.
    pub fn picture(&self, data_dir: &Path) -> Picture {
        let photo = self
            .photo_file
            .as_ref()
            .map(|f| data_dir.join(&self.dir).join(f));
        // Chrome downloads the avatars it shows into this folder.
        let avatar = self.avatar_file.map(|f| data_dir.join("Avatars").join(f));
        match photo.into_iter().chain(avatar).find(|path| path.exists()) {
            Some(path) => Picture::Photo(path.to_string_lossy().into()),
            None => Picture::Initial(self.color),
        }
    }

    fn from_info(dir: &str, info: &Value) -> Self {
        let name = info["name"].as_str().unwrap_or(dir).into();
        // Chrome's rule: the photo when asked for, or instead of an avatar
        // nobody picked.
        let photo_wanted =
            info["use_gaia_picture"] == true || info["is_using_default_avatar"] == true;
        let photo_file = info["gaia_picture_file_name"]
            .as_str()
            .filter(|f| photo_wanted && !f.is_empty());
        // Chrome writes colors as signed 32-bit numbers.
        let color_keys = ["default_avatar_fill_color", "profile_highlight_color"];
        let color = color_keys
            .iter()
            .find_map(|key| info[*key].as_i64())
            .map(|c| c as u32);
        Self {
            dir: dir.into(),
            name,
            photo_file: photo_file.map(String::from),
            avatar_file: info["avatar_icon"].as_str().and_then(avatar_file),
            color,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(dir: &str, name: &str) -> Profile {
        Profile {
            dir: dir.into(),
            name: name.into(),
            photo_file: None,
            avatar_file: None,
            color: None,
        }
    }

    #[test]
    fn reads_profile_folders_and_names() {
        let json = r#"{"profile":{"info_cache":{
            "Default":{"name":"Personal"},"Profile 1":{"name":"Work"}}}}"#;
        assert_eq!(
            profiles(json),
            [profile("Default", "Personal"), profile("Profile 1", "Work")]
        );
    }

    #[test]
    fn reads_the_account_photo_and_the_avatar_color() {
        let json = r#"{"profile":{"info_cache":{"Default":{"name":"Me",
            "gaia_picture_file_name":"Google Profile Picture.png","use_gaia_picture":true,"default_avatar_fill_color":-16747854}}}}"#;
        let me = &profiles(json)[0];
        assert_eq!(me.photo_file.as_deref(), Some("Google Profile Picture.png"));
        assert_eq!(me.color, Some(0xFF00_72B2));
    }

    #[test]
    fn leaves_the_photo_out_when_chrome_is_told_to_show_an_avatar() {
        let json = r#"{"profile":{"info_cache":{"Default":{"name":"Me",
            "gaia_picture_file_name":"Google Profile Picture.png","use_gaia_picture":false}}}}"#;
        assert_eq!(profiles(json)[0].photo_file, None);
    }

    #[test]
    fn shows_the_photo_instead_of_an_avatar_nobody_picked() {
        let json = r#"{"profile":{"info_cache":{"Default":{"name":"Me",
            "gaia_picture_file_name":"Google Profile Picture.png","use_gaia_picture":false,
            "is_using_default_avatar":true}}}}"#;
        assert_eq!(
            profiles(json)[0].photo_file.as_deref(),
            Some("Google Profile Picture.png")
        );
    }

    #[test]
    fn remembers_the_last_used_profile_while_it_exists() {
        let known = [profile("Default", "Me"), profile("Profile 1", "Work")];
        let used = |dir| format!(r#"{{"profile":{{"last_used":"{dir}"}}}}"#);
        assert_eq!(last_used_dir(&used("Profile 1"), &known), "Profile 1");
        assert_eq!(last_used_dir(&used("Profile 9"), &known), "Default");
        assert_eq!(last_used_dir("", &known), "Default");
    }

    #[test]
    fn falls_back_to_default_profile_when_local_state_lists_none() {
        assert_eq!(profiles(""), [profile("Default", "Default")]);
        let empty = r#"{"profile":{"info_cache":{}}}"#;
        assert_eq!(profiles(empty), [profile("Default", "Default")]);
    }

    /// What holds for any `Local State`, which Chrome may be writing as
    /// Doorman reads it.
    mod properties {
        use super::*;
        use proptest::prelude::*;
        use serde_json::json;

        fn folder() -> impl Strategy<Value = String> {
            "(Default|Profile [0-9])"
        }

        fn info() -> impl Strategy<Value = Value> {
            let (name, color) = (
                prop::option::of("\\PC{0,6}"),
                prop::option::of(any::<i64>()),
            );
            (name, color, any::<bool>()).prop_map(|(name, color, photo)| {
                let file = "Google Profile Picture.png";
                json!({"name": name, "default_avatar_fill_color": color,
                    "use_gaia_picture": photo, "gaia_picture_file_name": file})
            })
        }

        /// As Chrome writes it, with any profiles in it, maybe none.
        fn local_state() -> impl Strategy<Value = String> {
            let cache = prop::collection::btree_map(folder(), info(), 0..4);
            (cache, prop::option::of(folder())).prop_map(|(cache, last)| {
                json!({"profile": {"info_cache": cache, "last_used": last}}).to_string()
            })
        }

        proptest! {
            #[test]
            fn reads_any_text_without_panicking(text in "\\PC*") {
                last_used_dir(&text, &profiles(&text));
            }

            #[test]
            fn always_finds_a_profile_and_one_of_them_was_used_last(text in local_state()) {
                let found = profiles(&text);
                prop_assert!(!found.is_empty(), "no profile in {}", text);
                let last = last_used_dir(&text, &found);
                prop_assert!(found.iter().any(|profile| profile.dir == last), "{last}");
            }
        }
    }
}
