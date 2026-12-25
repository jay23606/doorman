//! How tall the rows get before they scroll: ten of them, or fewer on a
//! screen with no room for ten.

use gtk::{gdk, prelude::*};

/// How many rows show at once: as many as have a digit to open them.
const MOST_ROWS: i32 = 10;

/// What the picker leaves free of a screen's height, for the bar or panel a
/// desktop keeps there. GTK 4 does not say how tall that is.
const LEFT_FREE: i32 = 40;

/// About one row: what still shows of the rows on a screen too small for
/// more.
const LEAST: i32 = 60;

/// What `gtk::ScrolledWindow` takes for no limit.
const NO_LIMIT: i32 = -1;

pub struct HeightLimit {
    rows: gtk::ScrolledWindow,
    /// What the screen has room for, if there is a screen to go by.
    screen: Option<i32>,
}

impl HeightLimit {
    /// The limit of `rows`, which also keeps the `picker` around them within
    /// the screen. Nothing says which screen a window will be put on, so the
    /// lowest one counts.
    pub fn within_screen(picker: &gtk::Box, rows: &gtk::ScrolledWindow) -> Self {
        let others = natural_height(picker) - natural_height(rows);
        let screen = tallest_rows(screen_heights(), others);
        let rows = rows.clone();
        Self { rows, screen }
    }

    /// Set the limit by the rows now in `list`, the one that scrolls. For
    /// each time they change.
    pub fn fit(&self, list: &gtk::ListBox) {
        let ten_rows = height_of_first_ten_if_more(list);
        let limits = self.screen.into_iter().chain(ten_rows);
        let height = limits.min().unwrap_or(NO_LIMIT);
        self.rows.set_max_content_height(height);
    }
}

/// How tall `list` would be with its first ten rows only, if it has more.
/// Measured, since that depends on the theme and its fonts, and a row that
/// could not be opened, with its third line, can be taller than the others.
fn height_of_first_ten_if_more(list: &gtk::ListBox) -> Option<i32> {
    let past_ten = (MOST_ROWS..).map_while(|position| list.row_at_index(position));
    let heights = past_ten.map(|row| natural_height(&row));
    let past_ten = heights.reduce(|sum, height| sum + height)?;
    Some(natural_height(list) - past_ten)
}

pub fn natural_height(widget: &impl IsA<gtk::Widget>) -> i32 {
    widget.preferred_size().1.height()
}

fn screen_heights() -> Vec<i32> {
    let monitors = gdk::Display::default().map(|display| display.monitors());
    let monitors = monitors.iter().flat_map(|list| list.iter::<gdk::Monitor>());
    let connected = monitors.filter_map(Result::ok);
    connected.map(|m| m.geometry().height()).collect()
}

/// How tall the rows can be on each of `screens` when the rest of the picker
/// takes `others`; no limit without a screen to go by.
fn tallest_rows(screens: Vec<i32>, others: i32) -> Option<i32> {
    let lowest = screens.into_iter().min()?;
    Some((lowest - LEFT_FREE - others).max(LEAST))
}

#[cfg(test)]
mod tests;
