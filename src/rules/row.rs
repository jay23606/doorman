//! The row a rule names: a browser and maybe a profile, as the panel shows
//! them.

use crate::choice::Choice;
use std::fmt;

/// The names of a row, as a rule gives them or as a row has them.
#[derive(Debug, PartialEq)]
pub(super) struct RowName {
    pub(super) browser: String,
    pub(super) profile: Option<String>,
}

impl RowName {
    /// The one row in `choices` with these names. None, with the reason
    /// printed, when no row has them or several do: a rule cannot tell twins
    /// apart, so the panel has to ask.
    pub(super) fn only_in<'a>(&self, choices: &'a [Choice]) -> Option<&'a Choice> {
        let rows: Vec<_> = choices.iter().filter(|c| self.names(c)).collect();
        if rows.len() != 1 {
            self.say_it_fits_no_single_row(rows.len(), choices);
        }
        rows.first().copied().filter(|_| rows.len() == 1)
    }

    /// In any case: people write JOARIUM as joarium.
    fn names(&self, choice: &Choice) -> bool {
        let lower = |name: &String| name.to_lowercase();
        lower(&choice.browser) == lower(&self.browser)
            && choice.profile.as_ref().map(lower) == self.profile.as_ref().map(lower)
    }

    /// Print why the panel asks, and the rows there are to name instead.
    fn say_it_fits_no_single_row(&self, found: usize, choices: &[Choice]) {
        let rows: Vec<_> = choices.iter().map(|c| Self::of(c).to_string()).collect();
        eprintln!("doorman: a rule needs one row named {self}, there are {found}");
        eprintln!("doorman: the rows are {}", rows.join(", "));
    }

    fn of(choice: &Choice) -> Self {
        let (browser, profile) = (choice.browser.clone(), choice.profile.clone());
        Self { browser, profile }
    }
}

/// "Chrome Work", or "Safari" for a row without a profile.
impl fmt::Display for RowName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let profile = self.profile.iter().map(String::as_str);
        let names: Vec<_> = [self.browser.as_str()].into_iter().chain(profile).collect();
        f.write_str(&names.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_as_the_browser_then_the_profile_if_any() {
        let (browser, profile) = ("Chrome".to_string(), Some("Work".to_string()));
        let with_profile = RowName { browser, profile };
        assert_eq!(with_profile.to_string(), "Chrome Work");
        let (browser, profile) = ("Safari".to_string(), None);
        assert_eq!(RowName { browser, profile }.to_string(), "Safari");
    }
}
