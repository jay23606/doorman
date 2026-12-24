//! What the picker says where the rows would be when it has none to show.

use doorman::{choice::Choice, chromium::BROWSERS};
use gtk::prelude::*;

/// A line saying why no row is shown: there are no `choices`, or the search
/// matches none of them.
pub fn explanation(choices: &[Choice]) -> gtk::Label {
    let text = if choices.is_empty() {
        no_browser_found()
    } else {
        "Nothing matches your search.".into()
    };
    wrapped_label(&text)
}

fn no_browser_found() -> String {
    let names: Vec<_> = BROWSERS.iter().map(|browser| browser.name).collect();
    let names = names.join(", ");
    format!("Doorman found none of the browsers it opens links with: {names}.")
}

/// A label that takes more lines rather than widen the picker.
fn wrapped_label(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_wrap(true);
    label.set_max_width_chars(60);
    label.set_xalign(0.0);
    label.add_css_class("empty");
    label
}
