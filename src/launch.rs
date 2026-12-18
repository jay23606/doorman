//! Opens a link with the picked choice.

use crate::choice::Target;
use std::{io, process::Command, thread};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

/// Only web links and local files get through, since the URL ends up as a
/// program argument.
pub fn is_browsable(url: &str) -> bool {
    let scheme = url.split_once("://").map(|(scheme, _)| scheme);
    let browsable = |s: &str| {
        ["http", "https", "file"]
            .iter()
            .any(|b| s.eq_ignore_ascii_case(b))
    };
    scheme.is_some_and(browsable)
}

/// Open `url` with `target` without waiting for the browser.
pub fn open(target: &Target, url: &str) -> io::Result<()> {
    let mut command = command(target, url);
    #[cfg(target_os = "linux")]
    linux::detach(&mut command);
    #[cfg(target_os = "windows")]
    windows::detach(&mut command);
    let mut child = command.spawn()?;
    // Reap it so finished launches don't linger as zombie processes.
    thread::spawn(move || child.wait());
    Ok(())
}

fn command(target: &Target, url: &str) -> Command {
    match target {
        Target::Run { program, args } => {
            let mut run = Command::new(program);
            run.args(args).arg(url);
            run
        }
        #[cfg(target_os = "macos")]
        Target::SafariProfile {
            item,
            window_prefix,
        } => crate::safari_open::in_profile_command(item, window_prefix.as_deref(), url),
        #[cfg(target_os = "macos")]
        Target::SafariPrivate => crate::safari_open::in_private_command(url),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A program every system has, which exits at once whatever it is given.
    #[cfg(unix)]
    pub(crate) const PROGRAM_THAT_EXITS: &str = "/usr/bin/true";
    #[cfg(windows)]
    pub(crate) const PROGRAM_THAT_EXITS: &str = "whoami.exe";

    #[test]
    fn lets_only_web_links_and_files_through() {
        assert!(is_browsable("https://example.com/a?b=c"));
        assert!(is_browsable("HTTP://example.com"));
        assert!(!is_browsable("--profile-directory=x"));
        assert!(is_browsable("file:///Users/me/page.html"));
        assert!(!is_browsable("javascript://alert(1)"));
    }

    fn run(program: &str) -> Target {
        let (program, args) = (program.into(), vec![]);
        Target::Run { program, args }
    }

    #[test]
    fn reports_a_program_it_cannot_start() {
        assert!(open(&run(PROGRAM_THAT_EXITS), "https://x.y").is_ok());
        assert!(open(&run("/nonexistent/browser"), "https://x.y").is_err());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn opens_safari_windows_through_applescript() {
        let targets = [
            Target::SafariProfile {
                item: "New Work Window".into(),
                window_prefix: None,
            },
            Target::SafariPrivate,
        ];
        for target in targets {
            let command = command(&target, "https://x.y");
            assert!(command.get_args().any(|arg| arg == "/usr/bin/osascript"));
        }
    }

    #[test]
    fn puts_the_url_after_the_arguments() {
        let target = Target::Run {
            program: "/usr/bin/open".into(),
            args: vec!["-b".into(), "com.apple.Safari".into()],
        };
        let args: Vec<_> = command(&target, "https://x.y")
            .get_args()
            .map(|a| a.to_owned())
            .collect();
        assert_eq!(args, ["-b", "com.apple.Safari", "https://x.y"]);
    }

    /// What holds for any link, as it ends up a program argument.
    mod properties {
        use super::*;
        use proptest::prelude::*;

        /// Any text without NUL, which no argument can hold, or mostly text
        /// that starts like a link, a web one about one time in twelve.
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
    }
}
