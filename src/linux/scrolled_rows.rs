//! Keeps the picker within the screen: past a height the rows scroll, under
//! a search field and a link that always show.

use gtk::{gdk, prelude::*};

/// What the picker leaves free of a screen's height, for the bar or panel a
/// desktop keeps there. GTK 4 does not say how tall that is.
const LEFT_FREE: i32 = 40;

/// About one row: what still shows of the rows on a screen too small for
/// more.
const LEAST: i32 = 60;

/// `list` as tall as its rows, scrolling once `fit_to_screen` limits it.
pub fn scrolled(list: &gtk::ListBox) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .child(list)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .propagate_natural_width(true)
        // Tab goes from the search field to the rows, with no stop between.
        .focusable(false)
        .build()
}

/// Let `rows` be only as tall as keeps `picker`, which holds them, within
/// the screen. Nothing says which screen a window will be put on, so the
/// lowest one counts.
pub fn fit_to_screen(picker: &gtk::Box, rows: &gtk::ScrolledWindow) {
    let others = natural_height(picker) - natural_height(rows);
    if let Some(height) = tallest_rows(screen_heights(), others) {
        rows.set_max_content_height(height);
    }
}

fn natural_height(widget: &impl IsA<gtk::Widget>) -> i32 {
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
