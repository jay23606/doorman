//! Chrome's built-in avatars, which `Local State` names by address.

/// The file of a built-in avatar, from Local State's address for it.
pub fn avatar_file(address: &str) -> Option<&'static str> {
    let number = address.strip_prefix("chrome://theme/IDR_PROFILE_AVATAR_")?;
    // parse() would take a sign too, as in +29.
    let digits = number.bytes().all(|byte| byte.is_ascii_digit());
    let index: usize = number.parse().ok().filter(|_| digits)?;
    AVATAR_FILES.get(index.checked_sub(FIRST_AVATAR)?).copied()
}

/// Chrome's built-in avatars, numbered from FIRST_AVATAR, from
/// chrome/browser/profiles/profile_avatar_icon_util.cc. Number 26 is the
/// placeholder Chrome draws itself, which gets the initial here.
const FIRST_AVATAR: usize = 27;
const AVATAR_FILES: [&str; 29] = [
    "avatar_origami_cat.png",
    "avatar_origami_corgi.png",
    "avatar_origami_dragon.png",
    "avatar_origami_elephant.png",
    "avatar_origami_fox.png",
    "avatar_origami_monkey.png",
    "avatar_origami_panda.png",
    "avatar_origami_penguin.png",
    "avatar_origami_pinkbutterfly.png",
    "avatar_origami_rabbit.png",
    "avatar_origami_unicorn.png",
    "avatar_illustration_basketball.png",
    "avatar_illustration_bike.png",
    "avatar_illustration_bird.png",
    "avatar_illustration_cheese.png",
    "avatar_illustration_football.png",
    "avatar_illustration_ramen.png",
    "avatar_illustration_sunglasses.png",
    "avatar_illustration_sushi.png",
    "avatar_illustration_tamagotchi.png",
    "avatar_illustration_vinyl.png",
    "avatar_abstract_avocado.png",
    "avatar_abstract_cappuccino.png",
    "avatar_abstract_icecream.png",
    "avatar_abstract_icewater.png",
    "avatar_abstract_melon.png",
    "avatar_abstract_onigiri.png",
    "avatar_abstract_pizza.png",
    "avatar_abstract_sandwich.png",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_file_of_a_built_in_avatar() {
        let file = avatar_file;
        assert_eq!(
            file("chrome://theme/IDR_PROFILE_AVATAR_29"),
            Some("avatar_origami_dragon.png")
        );
        assert_eq!(
            file("chrome://theme/IDR_PROFILE_AVATAR_55"),
            Some("avatar_abstract_sandwich.png")
        );
        assert_eq!(file("chrome://theme/IDR_PROFILE_AVATAR_26"), None);
        assert_eq!(file("chrome://theme/IDR_PROFILE_AVATAR_56"), None);
        assert_eq!(file("chrome://theme/IDR_PROFILE_AVATAR_+29"), None);
        assert_eq!(
            file("chrome://theme/IDR_PROFILE_AVATAR_PLACEHOLDER_LARGE"),
            None
        );
    }

    /// What holds for any address `Local State` may give.
    mod properties {
        use super::*;
        use proptest::{prelude::*, sample::select};

        /// A number around the avatars', written with what may come
        /// before and after it.
        fn written_number() -> impl Strategy<Value = (String, usize)> {
            let (before, after) = (
                select(vec!["", "+", "-", "0", " "]),
                select(vec!["", " ", "x"]),
            );
            (before, 0..100usize, after)
                .prop_map(|(before, number, after)| (format!("{before}{number}{after}"), number))
        }

        proptest! {
            #[test]
            fn reads_any_address_without_panicking(address in "\\PC*") {
                avatar_file(&address);
            }

            #[test]
            fn takes_only_digits_as_an_avatar_number((written, number) in written_number()) {
                let file = avatar_file(&format!("chrome://theme/IDR_PROFILE_AVATAR_{written}"));
                let digits = written.bytes().all(|byte| byte.is_ascii_digit());
                let known = (FIRST_AVATAR..FIRST_AVATAR + AVATAR_FILES.len()).contains(&number);
                prop_assert_eq!(file.is_some(), digits && known, "{:?}", written);
            }
        }
    }
}
