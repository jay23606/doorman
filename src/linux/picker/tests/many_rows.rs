//! A picker with more rows than the screen has room for. The tests' screen
//! is 640 pixels tall.

use super::*;
use crate::linux::{app::load_style, testing::wait_until};

/// A picker with rows P1 to P<count>, laid out.
fn shown_with(count: usize) -> Rc<Picker> {
    let titles = (1..=count).map(|n| format!("P{n}"));
    let choices = titles.map(|title| choice(&title, None)).collect();
    let picker = show(&application(), "https://x.example".into(), choices, || {});
    picker.keep_order.set(|_| {});
    wait_for_layout(picker.rows.widget());
    picker
}

fn scroll(picker: &Picker) -> gtk::Adjustment {
    picker.rows.widget().adjustment().expect("the rows scroll")
}

#[gtk::test]
fn leaves_40_pixels_of_the_screen_free_and_shows_the_search_field() {
    let picker = shown_with(30);
    assert_eq!(picker.window.height(), 600);
    let search = picker.search.compute_bounds(&picker.window).unwrap();
    assert!(search.y() >= 0.0 && search.height() > 0.0);
    assert!(scroll(&picker).upper() > scroll(&picker).page_size());
    picker.window.close();
}

#[gtk::test]
fn shrinks_with_a_search_and_grows_back() {
    let picker = shown_with(30);
    // P7, P17 and P27, which fit.
    picker.search.set_text("7");
    wait_until("the picker shrinks", || picker.window.height() < 600);
    let rows = scroll(&picker);
    wait_until("no row is cut", || rows.page_size() == rows.upper());
    picker.search.set_text("");
    wait_until("the picker grows back", || picker.window.height() == 600);
    picker.window.close();
}

#[gtk::test]
fn the_line_of_an_empty_picker_is_not_stretched() {
    load_style();
    let picker = shown_with(1);
    let height = picker.window.height();
    picker.search.set_text("nothing");
    wait_until("the picker shrinks", || picker.window.height() < height);
    let line = picker.rows.widget().measure(gtk::Orientation::Vertical, -1);
    assert_eq!(scroll(&picker).page_size(), f64::from(line.1));
    picker.window.close();
}

#[gtk::test]
fn tab_goes_from_the_search_field_to_the_rows() {
    let picker = shown_with(30);
    picker.window.child_focus(gtk::DirectionType::TabForward);
    let focused = GtkWindowExt::focus(&picker.window).unwrap();
    assert!(focused.is::<gtk::ListBoxRow>(), "{focused:?}");
    picker.window.close();
}
