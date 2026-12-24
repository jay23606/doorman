//! Keeps the picker within the screen: past a height the rows scroll, under
//! a search field and a link that always show.

use gtk::{gdk, prelude::*};
use std::{cell::Cell, rc::Rc};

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
    let height = tallest_rows(screen_heights(), others);
    height.iter().for_each(|&h| rows.set_max_content_height(h));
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

/// Scroll as little as shows all of `row`, the highlighted one, without
/// giving it the focus. A row just added has no place in the list yet, so
/// that waits for its layout.
pub fn bring_into_view(list: &gtk::ListBox, row: &gtk::ListBoxRow) {
    if row.height() > 0 {
        scroll_to(list, row);
    } else {
        scroll_once_laid_out(list, row);
    }
}

fn scroll_to(list: &gtk::ListBox, row: &gtk::ListBoxRow) {
    let place = list.adjustment().zip(row.compute_bounds(list));
    place.iter().for_each(|(adjustment, bounds)| {
        let top = f64::from(bounds.y());
        adjustment.clamp_page(top, top + f64::from(bounds.height()));
    });
}

/// Scroll to `row` right after the next layout, which places it, and before
/// that frame is drawn, unless another row is highlighted by then.
fn scroll_once_laid_out(list: &gtk::ListBox, row: &gtk::ListBoxRow) {
    // A list not on screen yet comes up at its first row.
    let Some(clock) = list.frame_clock() else {
        return;
    };
    let (list, row) = (list.downgrade(), row.downgrade());
    let listening = Rc::new(Cell::new(None));
    let this = listening.clone();
    let id = clock.connect_layout(move |clock| {
        this.take().into_iter().for_each(|id| clock.disconnect(id));
        let row = row.upgrade().filter(|row| row.is_selected());
        if let Some((list, row)) = list.upgrade().zip(row) {
            scroll_to(&list, &row);
        }
    });
    listening.set(Some(id));
}

#[cfg(test)]
mod tests;
