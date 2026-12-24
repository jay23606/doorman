//! The picker for one link: type to filter, arrows to move, Return or a
//! click to open, Escape to cancel. Losing focus does not cancel: window
//! managers where focus follows the mouse would drop the link.

use super::{
    drag, input_method,
    keys::{self, Command},
    rows::Rows,
    views,
};
use doorman::{choice::Choice, launch, order};
use gtk::{gdk, glib, prelude::*};
use std::{
    cell::{Cell, RefCell},
    io,
    rc::Rc,
};

pub struct Picker {
    url: String,
    choices: RefCell<Vec<Choice>>,
    window: gtk::ApplicationWindow,
    search: gtk::Entry,
    rows: Rows,
    on_finish: Box<dyn Fn()>,
    /// Where a new order of the rows goes; tests keep it off the disk.
    keep_order: Cell<fn(&[Choice])>,
}

/// Show the picker for `url`; `on_finish` runs once something is picked or
/// the picker is dismissed.
pub fn show(
    app: &gtk::Application,
    url: String,
    choices: Vec<Choice>,
    on_finish: impl Fn() + 'static,
) -> Rc<Picker> {
    // Before a row looks for its icon.
    input_method::start();
    let picker = Rc::new(Picker::new(app, url, choices, Box::new(on_finish)));
    listen_to_search(&picker);
    listen_to_rows(&picker);
    listen_to_drops(&picker);
    listen_to_keys(&picker);
    listen_to_close(&picker);
    picker.show_matching_rows();
    picker.window.present();
    picker.search.grab_focus();
    picker
}

fn listen_to_search(picker: &Rc<Picker>) {
    let this = picker.clone();
    picker
        .search
        .connect_changed(move |_| this.show_matching_rows());
    let this = picker.clone();
    // Return with nothing matching leaves the picker up to search again.
    picker.search.connect_activate(move |_| {
        this.open(this.rows.highlighted_choice());
    });
}

fn listen_to_rows(picker: &Rc<Picker>) {
    let this = picker.clone();
    picker.rows.widget().connect_row_activated(move |_, row| {
        this.open(this.rows.choice_at(row.index() as usize));
    });
}

fn listen_to_drops(picker: &Rc<Picker>) {
    let (this, that) = (picker.clone(), picker.clone());
    let carry = move |position| that.rows.choice_at(position);
    drag::on_row_dropped(picker.rows.widget(), carry, move |choice, onto| {
        if this.move_row(choice, onto) {
            this.keep_order.get()(&this.choices.borrow());
        }
    });
}

/// The name of the picker's key controller, apart from those GTK adds.
const KEYS: &str = "picker-keys";

fn listen_to_keys(picker: &Rc<Picker>) {
    let keys = gtk::EventControllerKey::new();
    keys.set_name(Some(KEYS));
    // Ahead of the search field, which would take the arrows.
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let this = picker.clone();
    keys.connect_key_pressed(move |_, key, _, modifiers| this.press(key, modifiers));
    picker.window.add_controller(keys);
}

/// Closing the window, by Escape or the window manager, moves on to the next
/// link.
fn listen_to_close(picker: &Rc<Picker>) {
    let this = picker.clone();
    picker.window.connect_close_request(move |window| {
        // The next window must exist before this one goes, or the app quits.
        (this.on_finish)();
        window.destroy();
        glib::Propagation::Stop
    });
}

impl Picker {
    fn new(
        app: &gtk::Application,
        url: String,
        choices: Vec<Choice>,
        on_finish: Box<dyn Fn()>,
    ) -> Self {
        let (search, rows) = (views::search_entry(), Rows::new());
        let window = views::window(app, &views::content(&search, &url, rows.widget()));
        let choices = RefCell::new(choices);
        Self {
            url,
            choices,
            window,
            search,
            rows,
            on_finish,
            keep_order: Cell::new(doorman::save_order),
        }
    }

    /// Act on a key the picker knows, and let the search field have the rest.
    fn press(&self, key: gdk::Key, modifiers: gdk::ModifierType) -> glib::Propagation {
        let Some(command) = keys::command(key, modifiers) else {
            return glib::Propagation::Proceed;
        };
        self.run(command);
        glib::Propagation::Stop
    }

    fn run(&self, command: Command) {
        match command {
            Command::Up => self.rows.move_highlight(false),
            Command::Down => self.rows.move_highlight(true),
            Command::Cancel => self.window.close(),
            Command::Open(position) => self.open(self.rows.choice_at(position)),
        }
    }

    /// Open the choice at `index`, if there is one, and go away, or stay to
    /// pick another if its program cannot be started.
    fn open(&self, index: Option<usize>) {
        let Some(index) = index else {
            return;
        };
        let opened = launch::open(&self.choices.borrow()[index].target, &self.url);
        match opened {
            Ok(()) => self.window.close(),
            Err(error) => self.show_failure(index, &error),
        }
    }

    /// Say on the row of the choice at `index`, and on stderr, why it could
    /// not be opened.
    fn show_failure(&self, index: usize, error: &io::Error) {
        let choice = &self.choices.borrow()[index];
        eprintln!("doorman: could not open {}: {error}", choice.title());
        self.rows.mark_failed(choice, error.to_string());
        self.show_matching_rows();
        self.rows.highlight_choice(index);
        // A click had moved the focus to a row that is now gone.
        self.search.grab_focus_without_selecting();
    }

    /// Put `choice` where the row at position `onto` is, still highlighted;
    /// whether it moved.
    fn move_row(&self, choice: usize, onto: usize) -> bool {
        let Some(to) = self.rows.choice_at(onto).filter(|&to| to != choice) else {
            return false;
        };
        order::move_choice(&mut self.choices.borrow_mut(), choice, to);
        self.show_matching_rows();
        self.rows.highlight_choice(to);
        true
    }

    fn show_matching_rows(&self) {
        self.rows
            .show_matching(&self.choices.borrow(), &self.search.text());
    }
}

#[cfg(test)]
mod tests;
