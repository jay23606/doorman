//! The links waiting to be opened, in the order they came, and whether a
//! picker is up for one of them.

use super::{launches::Launches, link::Link};
use doorman::{choice::Choice, launch};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    path::PathBuf,
    rc::Rc,
    time::Instant,
};

pub struct Links {
    waiting: RefCell<VecDeque<Link>>,
    picking: Cell<bool>,
    launches: Rc<Launches>,
    /// The rules that open a link without a picker; tests give their own.
    rules: PathBuf,
    /// Finds the rows there are to open a link with; tests give their own.
    find_choices: fn() -> Vec<Choice>,
}

impl Links {
    pub fn new(rules: PathBuf, find_choices: fn() -> Vec<Choice>) -> Rc<Self> {
        let (waiting, picking, launches) = Default::default();
        Rc::new(Self {
            waiting,
            picking,
            launches,
            rules,
            find_choices,
        })
    }

    /// Queue the links that can be browsed.
    pub fn add(&self, urls: impl Iterator<Item = String>) {
        let browsable = urls.filter(|url| launch::is_browsable(url));
        let arriving = browsable.map(Link::arriving);
        self.waiting.borrow_mut().extend(arriving);
    }

    /// Whether the last link taken for the picker is still being picked for.
    pub fn is_picking(&self) -> bool {
        self.picking.get()
    }

    /// The rows just given a link, by a rule here or by a picker.
    pub fn launches(&self) -> Rc<Launches> {
        self.launches.clone()
    }

    /// Open the waiting links as the rules say, up to one that needs the
    /// picker: its URL, and the rows to pick from. None when none is left.
    pub fn open_up_to_picker(&self) -> Option<(String, Vec<Choice>)> {
        let for_picker = self.open_by_rules();
        self.picking.set(for_picker.is_some());
        for_picker
    }

    fn open_by_rules(&self) -> Option<(String, Vec<Choice>)> {
        // Found once: nothing changes between links opened back to back.
        let mut found = None;
        while let Some(link) = self.next() {
            let choices = found.take().unwrap_or_else(self.find_choices);
            let Some(row) = link.open_by_rule(&self.rules, &choices) else {
                return Some((link.url, choices));
            };
            self.launches.add(&row.id, Instant::now());
            found = Some(choices);
        }
        None
    }

    fn next(&self) -> Option<Link> {
        self.waiting.borrow_mut().pop_front()
    }
}
