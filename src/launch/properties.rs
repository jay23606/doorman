//! What holds for any link, as it ends up a program argument.

use super::*;
use proptest::prelude::*;

/// Any text without NUL, which no argument can hold, or mostly text that
/// starts like a link, a web one about one time in twelve.
fn link() -> impl Strategy<Value = String> {
    prop_oneof![
        1 => "[^\\x00]{0,20}",
        3 => "[ -]?(?i:https?|file|javascript|data)(://|:/|:)[^\\x00]{0,12}",
    ]
}

proptest! {
    #[test]
    fn lets_through_only_what_starts_with_a_web_or_file_scheme(url in link()) {
        if is_browsable(&url) {
            let lower = url.to_ascii_lowercase();
            let schemes = ["http://", "https://", "file://"];
            prop_assert!(schemes.iter().any(|s| lower.starts_with(s)), "{url:?}");
        }
    }

    #[test]
    fn passes_the_link_whole_after_the_arguments(
        args in prop::collection::vec("[^\\x00]{0,6}", 0..4), url in link()
    ) {
        let target = Target::Run { program: "browser".into(), args: args.clone() };
        let command = command(&target, &url);
        let given: Vec<_> = command.get_args().map(|arg| arg.to_str()).collect();
        let expected = args.iter().chain([&url]).map(|arg| Some(arg.as_str()));
        prop_assert_eq!(given, expected.collect::<Vec<_>>());
    }
}
