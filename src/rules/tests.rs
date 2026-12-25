use super::*;
use crate::{
    choice::Target,
    launch::tests::{ENDS_WELL, FAILS, HOW_IT_FAILS, PROGRAM_THAT_EXITS, target},
};
use std::{path::PathBuf, sync::mpsc};

const MONDAY_NOON: Moment = Moment {
    weekday: 1,
    minute: 12 * 60,
};
const LINK: &str = "https://x.y";

fn rule(json: &str) -> Rule {
    parse::rules(&format!("[{json}]")).unwrap().remove(0)
}

fn sender(names: &[&str]) -> Sender {
    let names = names.iter().map(|name| (*name).into()).collect();
    Sender { names }
}

fn slack() -> Sender {
    sender(&["com.tinyspeck.slackmacgap", "Slack"])
}

pub(super) fn brave(profile: Option<&str>, program: &str) -> Choice {
    let (program, args) = (program.into(), vec![]);
    Choice {
        browser: "Brave".into(),
        profile: profile.map(String::from),
        app: String::new(),
        picture: None,
        target: Target::Run { program, args },
        id: String::new(),
    }
}

/// A rules file of its own for one test, holding `json`.
fn file(name: &str, json: &str) -> PathBuf {
    let name = format!("doorman-rules-{name}-{}.json", std::process::id());
    let path = std::env::temp_dir().join(name);
    fs::write(&path, json).unwrap();
    path
}

fn opens(name: &str, json: &str, choices: &[Choice]) -> bool {
    row_opened(name, json, choices).is_some()
}

/// The row that opens the link under the rules in `json`.
fn row_opened<'a>(name: &str, json: &str, choices: &'a [Choice]) -> Option<&'a Choice> {
    let file = file(name, json);
    let row = open_by_rule(&file, LINK, None, choices);
    fs::remove_file(file).unwrap();
    row
}

/// What a caller hears of the program a rule starts for a row that opens
/// links with `opener`, or nothing when the rule cannot start it.
fn hears(name: &str, opener: Target) -> Option<Result<(), String>> {
    let file = file(name, r#"[{"browser":"Brave"}]"#);
    let row = Choice {
        target: opener,
        ..brave(None, "")
    };
    let (tell, told) = mpsc::channel();
    let on_exit = move |ended| tell.send(ended).unwrap();
    let started = open_by_rule_then(&file, LINK, None, &[row], on_exit).is_some();
    fs::remove_file(file).unwrap();
    // Nothing is told of a program that never started, and never will be.
    let heard = told.recv().ok();
    assert_eq!(started, heard.is_some());
    heard
}

#[test]
fn matches_a_rule_without_conditions_always() {
    assert!(rule(r#"{"browser":"B"}"#).matches(LINK, None, MONDAY_NOON));
}

#[test]
fn matches_the_sender_by_name_or_bundle_id_in_any_case() {
    let by = |app: &str| rule(&format!(r#"{{"app":"{app}","browser":"B"}}"#));
    let matches = |app| by(app).matches(LINK, Some(&slack()), MONDAY_NOON);
    assert!(matches("slack"));
    assert!(matches("COM.TinySpeck.SlackMacGap"));
    assert!(!matches("Mail"));
    assert!(!by("Slack").matches(LINK, None, MONDAY_NOON));
    assert!(!by("").matches(LINK, Some(&Sender::default()), MONDAY_NOON));
}

#[test]
fn matches_the_sender_by_any_of_its_names() {
    // WhatsApp shows its name behind a mark nobody sees or types.
    let names = ["net.whatsapp.WhatsApp", "\u{200e}WhatsApp", "WhatsApp"];
    let named = rule(r#"{"app":"whatsapp","browser":"B"}"#);
    assert!(named.matches(LINK, Some(&sender(&names)), MONDAY_NOON));
    assert!(!named.matches(LINK, Some(&sender(&names[..2])), MONDAY_NOON));
}

#[test]
fn matches_text_anywhere_in_the_link_in_any_case() {
    let with = |text: &str| rule(&format!(r#"{{"url":"{text}","browser":"B"}}"#));
    let matches = |text, link| with(text).matches(link, None, MONDAY_NOON);
    assert!(matches("github", "https://github.com/rust-lang/rust"));
    assert!(matches("GitHub.com/", "https://GITHUB.com/"));
    let wrapped = "https://slack-redir.net/link?url=https%3A%2F%2Fgithub.com";
    assert!(matches("github", wrapped));
    assert!(!matches("github", "https://gitlab.com/"));
}

#[test]
fn matches_only_on_the_days_given() {
    let on = |day: &str| rule(&format!(r#"{{"days":["{day}"],"browser":"B"}}"#));
    assert!(on("Mon").matches(LINK, None, MONDAY_NOON));
    assert!(!on("Tue").matches(LINK, None, MONDAY_NOON));
}

#[test]
fn needs_every_condition_given_to_hold() {
    let all =
        rule(r#"{"url":"x.y","app":"Slack","days":["Mon"],"hours":"09:00-18:00","browser":"B"}"#);
    let slack = slack();
    assert!(all.matches(LINK, Some(&slack), MONDAY_NOON));
    assert!(!all.matches("https://a.b", Some(&slack), MONDAY_NOON));
    assert!(!all.matches(LINK, None, MONDAY_NOON));
    let tuesday = Moment {
        weekday: 2,
        ..MONDAY_NOON
    };
    assert!(!all.matches(LINK, Some(&slack), tuesday));
    let evening = Moment {
        minute: 1200,
        ..MONDAY_NOON
    };
    assert!(!all.matches(LINK, Some(&slack), evening));
}

#[test]
fn names_a_row_as_the_panel_does_in_any_case() {
    let rows = [brave(Some("Work"), "a"), brave(None, "b")];
    let title = |json: &str| rule(json).row.only_in(&rows).ok().map(Choice::title);
    assert_eq!(
        title(r#"{"browser":"Brave","profile":"Work"}"#),
        Some("Work")
    );
    assert_eq!(title(r#"{"browser":"Brave"}"#), Some("Brave"));
    assert_eq!(
        title(r#"{"browser":"brave","profile":"WORK"}"#),
        Some("Work")
    );
    assert_eq!(title(r#"{"browser":"Brave","profile":"Home"}"#), None);
    assert_eq!(title(r#"{"browser":"Chrome"}"#), None);
}

#[test]
fn says_why_a_rule_finds_no_single_row_and_which_rows_there_are() {
    let rows = [
        brave(Some("Work"), "a"),
        brave(Some("WORK"), "b"),
        brave(None, "c"),
    ];
    let reason = |json: &str| rule(json).row.only_in(&rows).err().unwrap();
    let named = "the rows are Brave Work, Brave WORK, Brave";
    assert_eq!(
        reason(r#"{"browser":"Brave","profile":"work"}"#),
        format!("a rule needs one row named Brave work, there are 2; {named}")
    );
    assert_eq!(
        reason(r#"{"browser":"Chrome"}"#),
        format!("a rule needs one row named Chrome, there are 0; {named}")
    );
}

#[test]
fn opens_with_the_first_rule_that_matches() {
    let json = r#"[{"app":"Slack","browser":"Brave","profile":"Broken"},
        {"browser":"Brave"},{"browser":"Brave","profile":"Broken"}]"#;
    let rows = [
        brave(Some("Broken"), "/nonexistent/browser"),
        brave(None, PROGRAM_THAT_EXITS),
    ];
    assert!(opens("first", json, &rows));
}

#[test]
fn tells_which_row_opened_the_link() {
    let rows = ["Home", "Work"].map(|p| brave(Some(p), PROGRAM_THAT_EXITS));
    let json = r#"[{"browser":"Brave","profile":"Work"}]"#;
    let row = row_opened("which", json, &rows);
    assert_eq!(row.map(Choice::title), Some("Work"));
}

#[test]
fn passes_over_a_rule_for_text_the_link_lacks() {
    let json = r#"[{"url":"github","browser":"Brave","profile":"Broken"},
        {"url":"X.Y","browser":"Brave"}]"#;
    let rows = [
        brave(Some("Broken"), "/nonexistent/browser"),
        brave(None, PROGRAM_THAT_EXITS),
    ];
    assert!(opens("url", json, &rows));
}

#[test]
fn asks_when_the_matching_rule_names_a_row_that_is_gone() {
    let json = r#"[{"browser":"Brave","profile":"Gone"},{"browser":"Brave"}]"#;
    assert!(!opens("gone", json, &[brave(None, PROGRAM_THAT_EXITS)]));
}

#[test]
fn asks_when_two_rows_share_the_names_the_rule_gives() {
    // Case does not tell them apart either.
    let rows = [
        brave(Some("Work"), PROGRAM_THAT_EXITS),
        brave(Some("WORK"), PROGRAM_THAT_EXITS),
    ];
    let json = r#"[{"browser":"Brave","profile":"Work"}]"#;
    assert!(!opens("twins", json, &rows));
}

#[test]
fn asks_when_the_browser_cannot_be_launched() {
    let rows = [brave(None, "/nonexistent/browser")];
    assert!(!opens("failed", r#"[{"browser":"Brave"}]"#, &rows));
}

#[test]
fn tells_how_the_browser_a_rule_started_ended() {
    assert_eq!(hears("well", target(ENDS_WELL)), Some(Ok(())));
    let why = format!("could not open Brave: {HOW_IT_FAILS}");
    assert_eq!(hears("badly", target(FAILS)), Some(Err(why)));
}

#[test]
fn tells_nothing_of_a_browser_a_rule_cannot_start() {
    assert_eq!(hears("unstarted", target(&["/nonexistent/browser"])), None);
}

#[test]
fn asks_without_a_rules_file_or_with_a_bad_one() {
    let rows = [brave(None, PROGRAM_THAT_EXITS)];
    assert!(!opens("bad", r#"[{"browser":"Brave"},{}]"#, &rows));
    let missing = Path::new("/nonexistent/rules.json");
    assert!(read(missing).is_empty());
    assert!(read(&a_folder()).is_empty());
}

#[test]
fn says_nothing_of_a_missing_rules_file_but_why_it_cannot_read_one() {
    // Most people write no rules, and a warning on every link would be noise.
    assert_eq!(rules_in(Path::new("/nonexistent/rules.json")), Ok(vec![]));
    assert!(rules_in(&a_folder()).is_err());
}

/// A folder that is there, which cannot be read as a file. Not temp_dir(),
/// which on Windows ends in a separator: Windows takes a path ending so as
/// one that is not found.
fn a_folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}
