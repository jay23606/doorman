//! Keeps the picker within the screen, by how tall its rows get before they
//! scroll.

use gtk::{gdk, prelude::*};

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
    /// The limit that keeps `picker`, which holds `rows`, within the screen.
    /// Nothing says which screen a window will be put on, so the lowest one
    /// counts.
    pub fn within_screen(picker: &gtk::Box, rows: &gtk::ScrolledWindow) -> Self {
        let others = natural_height(picker) - natural_height(rows);
        let screen = tallest_rows(screen_heights(), others);
        let rows = rows.clone();
        Self { rows, screen }
    }

    pub fn apply(&self) {
        let height = self.screen.unwrap_or(NO_LIMIT);
        self.rows.set_max_content_height(height);
    }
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
