//! Rules that skip the panel: the first one that matches a link says which
//! choice opens it.

mod hours;
mod parse;
mod row;

use crate::{
    choice::Choice,
    launch,
    local_time::{self, Moment},
};
use hours::Hours;
use row::RowName;
use std::{fs, io::ErrorKind, path::Path};

/// The app a link came from, under every name the system has for it.
#[derive(Clone, Debug, Default)]
pub struct Sender {
    /// Its bundle id, the name it shows and its file's name, those known.
    pub names: Vec<String>,
}

/// One entry of the rules file. Every condition given has to hold.
#[derive(Debug, PartialEq)]
struct Rule {
    /// Text the link has to contain.
    url: Option<String>,
    app: Option<String>,
    /// Days since Sunday.
    days: Option<Vec<u8>>,
    hours: Option<Hours>,
    /// The row that opens the link.
    row: RowName,
}

/// Open `url` as the rules in `file` say. False when the panel has to ask:
/// no rule matches, it names no single row, or the program that opens the
/// row could not be started.
pub fn open_by_rule(file: &Path, url: &str, sender: Option<&Sender>, choices: &[Choice]) -> bool {
    let rules = read(file);
    let first_match = |now| rules.iter().find(|rule| rule.matches(url, sender, now));
    let rule = local_time::now().and_then(first_match);
    let choice = rule.and_then(|rule| row_named(rule, choices));
    choice.is_some_and(|choice| launched(choice, url))
}

/// The one row in `choices` that `rule` names, or none, with why printed.
fn row_named<'a>(rule: &Rule, choices: &'a [Choice]) -> Option<&'a Choice> {
    let say_why = |reason: &String| eprintln!("doorman: {reason}");
    rule.row.only_in(choices).inspect_err(say_why).ok()
}

/// The rules in `file`, read afresh for each link. No rules without the
/// file, or when anything in it is wrong, which is printed.
fn read(file: &Path) -> Vec<Rule> {
    rules_in(file).unwrap_or_else(|reason| {
        eprintln!("doorman: ignoring {}: {reason}", file.display());
        vec![]
    })
}

/// The rules in `file`, none if there is no file, or what is wrong with it.
fn rules_in(file: &Path) -> Result<Vec<Rule>, String> {
    match fs::read_to_string(file) {
        Ok(json) => parse::rules(&json),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(vec![]),
        Err(error) => Err(error.to_string()),
    }
}

// shortcut: only a program that cannot start counts as failed. One that starts
// and then fails shows no panel: Safari's script opens the link outside the
// profile itself, any other loses it; wait for its exit if that happens in
// practice.
fn launched(choice: &Choice, url: &str) -> bool {
    let opened = launch::open(&choice.target, url);
    if let Err(error) = &opened {
        eprintln!("doorman: could not open {}: {error}", choice.title());
    }
    opened.is_ok()
}

impl Rule {
    fn matches(&self, url: &str, sender: Option<&Sender>, now: Moment) -> bool {
        let (text, app) = (self.url.as_deref(), self.app.as_deref());
        let days = self.days.as_ref();
        text.is_none_or(|text| contains_ignoring_case(url, text))
            && app.is_none_or(|app| sender.is_some_and(|s| s.is_called(app)))
            && days.is_none_or(|days| days.contains(&now.weekday))
            && self.hours.as_ref().is_none_or(|h| h.contains(now.minute))
    }
}

/// Whether `url` has `text` anywhere in it, whatever the case of either.
fn contains_ignoring_case(url: &str, text: &str) -> bool {
    url.to_lowercase().contains(&text.to_lowercase())
}

impl Sender {
    /// Whether `app` is one of this app's names, ignoring case.
    fn is_called(&self, app: &str) -> bool {
        let wanted = app.to_lowercase();
        self.names.iter().any(|name| name.to_lowercase() == wanted)
    }
}

#[cfg(test)]
mod properties;
#[cfg(test)]
mod tests;
