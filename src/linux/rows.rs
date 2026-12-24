//! The rows on screen: which choice each one opens, and which one is
//! highlighted for Return.

use super::row;
use doorman::choice::Choice;
use gtk::prelude::*;
use std::cell::RefCell;

pub struct Rows {
    list: gtk::ListBox,
    /// The index of the choice each row opens, top to bottom.
    shown: RefCell<Vec<usize>>,
}

impl Rows {
    pub fn new() -> Self {
        let list = gtk::ListBox::new();
        list.set_selection_mode(gtk::SelectionMode::Browse);
        list.add_css_class("choices");
        let shown = RefCell::default();
        Self { list, shown }
    }

    pub fn widget(&self) -> &gtk::ListBox {
        &self.list
    }

    /// Show the choices matching `query`, the first one highlighted.
    pub fn show_matching(&self, choices: &[Choice], query: &str) {
        self.list.remove_all();
        let matching: Vec<_> = (0..choices.len())
            .filter(|&i| choices[i].matches(query))
            .collect();
        for (position, &i) in matching.iter().enumerate() {
            // The first nine answer to Ctrl and their number.
            let shortcut = (position < 9).then_some(position + 1);
            self.list
                .append(&row::choice_row(&choices[i], shortcut, None));
        }
        *self.shown.borrow_mut() = matching;
        self.highlight(0);
    }

    /// Move the highlight one row down or up, staying within the rows.
    pub fn move_highlight(&self, down: bool) {
        let current = self.highlighted();
        self.highlight(if down {
            current + 1
        } else {
            current.saturating_sub(1)
        });
    }

    pub fn highlighted_choice(&self) -> Option<usize> {
        self.choice_at(self.highlighted())
    }

    /// The choice the row at `position`, counting from 0, opens.
    pub fn choice_at(&self, position: usize) -> Option<usize> {
        self.shown.borrow().get(position).copied()
    }

    /// Highlight the row opening `choice`, or the first if it isn't shown.
    pub fn highlight_choice(&self, choice: usize) {
        let position = self.shown.borrow().iter().position(|&c| c == choice);
        self.highlight(position.unwrap_or(0));
    }

    fn highlighted(&self) -> usize {
        self.list
            .selected_row()
            .map_or(0, |row| row.index() as usize)
    }

    fn highlight(&self, position: usize) {
        let last = self.shown.borrow().len().saturating_sub(1);
        let row = self.list.row_at_index(position.min(last) as i32);
        self.list.select_row(row.as_ref());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linux::testing::{choice, texts};

    /// Rows showing `count` choices, P1 to P<count>.
    fn rows_of(count: usize) -> Rows {
        let choices: Vec<_> = (1..=count)
            .map(|n| choice(&format!("P{n}"), None))
            .collect();
        let rows = Rows::new();
        rows.show_matching(&choices, "");
        rows
    }

    #[gtk::test]
    fn numbers_the_first_nine_rows_for_ctrl_and_no_more() {
        let rows = rows_of(10);
        let shortcut = |position| {
            let row = rows.widget().row_at_index(position).unwrap();
            let texts = texts(row.upcast_ref());
            texts.into_iter().find(|text| text.starts_with("Ctrl+"))
        };
        let shown: Vec<_> = (0..10).map(shortcut).collect();
        let mut expected: Vec<_> = (1..=9).map(|n| Some(format!("Ctrl+{n}"))).collect();
        expected.push(None);
        assert_eq!(shown, expected);
    }

    #[gtk::test]
    fn highlights_the_row_of_a_choice_or_else_the_first() {
        let rows = rows_of(3);
        rows.highlight_choice(2);
        assert_eq!(rows.highlighted_choice(), Some(2));
        rows.highlight_choice(7);
        assert_eq!(rows.highlighted_choice(), Some(0));
    }
}
