//! The picker for one link: type to filter, arrows to move, Return or a
//! click to open, Escape to cancel. Losing focus does not cancel: window
//! managers where focus follows the mouse would drop the link. Only just
//! after a browser was given a link does the picker take the keyboard back.

mod events;

use super::{
    height_limit::HeightLimit,
    input_method,
    keys::{self, Command},
    launches::Launches,
    rows::Rows,
    scrolled_rows, views,
};
use doorman::{choice::Choice, launch, order};
use gtk::{gdk, glib, prelude::*};
use std::{
    cell::{Cell, RefCell},
    io,
    rc::Rc,
    time::Instant,
};

pub struct Picker {
    url: String,
    choices: RefCell<Vec<Choice>>,
    window: gtk::ApplicationWindow,
    search: gtk::Entry,
    rows: Rows,
    height_limit: HeightLimit,
    /// The rows just given a link, to which a pick adds its own.
    launches: Rc<Launches>,
    on_finish: Box<dyn Fn()>,
    /// Where a new order of the rows goes; tests keep it off the disk.
    keep_order: Cell<fn(&[Choice])>,
}

/// Show the picker for `url`; `on_finish` runs once something is picked or
/// the picker is dismissed. The picker takes the keyboard back when one of
/// `launches` may be why it lost it.
pub fn show(
    app: &gtk::Application,
    url: String,
    choices: Vec<Choice>,
    launches: Rc<Launches>,
    on_finish: impl Fn() + 'static,
) -> Rc<Picker> {
    // Before a row looks for its icon.
    input_method::start();
    let on_finish = Box::new(on_finish);
    let picker = Rc::new(Picker::new(app, url, choices, launches, on_finish));
    events::listen(&picker);
    picker.show_matching_rows();
    picker.window.present();
    picker.search.grab_focus();
    picker
}

impl Picker {
    fn new(
        app: &gtk::Application,
        url: String,
        choices: Vec<Choice>,
        launches: Rc<Launches>,
        on_finish: Box<dyn Fn()>,
    ) -> Self {
        let (search, rows) = (views::search_entry(), Rows::new());
        let scrolled = scrolled_rows::scrolled(rows.widget());
        let content = views::content(&search, &url, &scrolled);
        let height_limit = HeightLimit::within_screen(&content, &scrolled);
        let window = views::window(app, &content);
        let choices = RefCell::new(choices);
        Self {
            url,
            choices,
            window,
            search,
            rows,
            height_limit,
            launches,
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
        match self.launch(index) {
            Ok(()) => self.window.close(),
            Err(error) => self.show_failure(index, &error),
        }
    }

    /// Hand the link to the choice at `index`, and remember that its browser
    /// may take the keyboard.
    fn launch(&self, index: usize) -> io::Result<()> {
        let choice = &self.choices.borrow()[index];
        launch::open(&choice.target, &self.url)?;
        self.launches.add(&choice.id, Instant::now());
        Ok(())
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
        self.height_limit.fit(self.rows.widget());
    }
}

#[cfg(test)]
mod tests;
