//! A link waiting to be opened, with what was only knowable as it arrived.

use doorman::{
    choice::Choice,
    rules::{self, Sender},
};
use objc2_app_kit::{NSEvent, NSEventModifierFlags};

/// A link and who sent it, noted when it arrived.
pub struct Link {
    pub url: String,
    pub sender: Option<Sender>,
}

impl Link {
    /// Open it as the rules say. False when the picker has to ask, which
    /// holding Option asks for whatever the rules say.
    pub fn opened_by_rule(&self, choices: &[Choice]) -> bool {
        let option_held = NSEvent::modifierFlags_class().contains(NSEventModifierFlags::Option);
        let (file, sender) = (doorman::rules_file(), self.sender.as_ref());
        !option_held && rules::open_by_rule(&file, &self.url, sender, choices)
    }
}
