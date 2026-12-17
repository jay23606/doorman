//! A link waiting to be opened, with what was only knowable as it arrived.

use doorman::{
    choice::Choice,
    rules::{self, Sender},
};
use objc2_app_kit::{NSEvent, NSEventModifierFlags};

/// A link, who sent it and whether the picker was asked for, noted when it
/// arrived.
pub struct Link {
    pub url: String,
    sender: Option<Sender>,
    /// Option was held, which asks for the picker whatever the rules say.
    asks_for_picker: bool,
}

impl Link {
    /// `url` arriving now from `sender`.
    pub fn arriving(url: String, sender: Option<Sender>) -> Self {
        let held = NSEvent::modifierFlags_class();
        let asks_for_picker = held.contains(NSEventModifierFlags::Option);
        Self {
            url,
            sender,
            asks_for_picker,
        }
    }

    /// Open it as the rules say. False when the picker has to ask.
    pub fn opened_by_rule(&self, choices: &[Choice]) -> bool {
        let (file, sender) = (doorman::rules_file(), self.sender.as_ref());
        !self.asks_for_picker && rules::open_by_rule(&file, &self.url, sender, choices)
    }
}
