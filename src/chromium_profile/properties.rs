//! What holds for any `Local State`, which Chrome may be writing as Doorman
//! reads it.

use super::LocalState;
use proptest::prelude::*;
use serde_json::{Value, json};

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
        let read = LocalState::parse(&text);
        read.last_used_dir(&read.profiles());
    }

    #[test]
    fn always_finds_a_profile_and_one_of_them_was_used_last(text in local_state()) {
        let read = LocalState::parse(&text);
        let found = read.profiles();
        prop_assert!(!found.is_empty(), "no profile in {}", text);
        let last = read.last_used_dir(&found);
        prop_assert!(found.iter().any(|profile| profile.dir == last), "{last}");
    }
}
