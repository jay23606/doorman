//! A picker with no row to show.

use super::*;
use crate::linux::testing::texts;

const NO_BROWSER: &str = "Doorman found none of the browsers it opens links with: \
                          Chrome, Brave, Edge, Vivaldi, Chromium.";
const NO_MATCH: &str = "Nothing matches your search.";

/// A picker on a computer with no browser Doorman lists, and whether it is
/// done.
fn shown_without_browsers() -> (Rc<Picker>, Rc<Cell<bool>>) {
    let finished = Rc::new(Cell::new(false));
    let done = finished.clone();
    let url = "https://x.example".into();
    let picker = show(&application(), url, vec![], move || done.set(true));
    (picker, finished)
}

/// Every text where the rows go.
fn said(picker: &Picker) -> Vec<String> {
    texts(picker.rows.widget().upcast_ref())
}

#[gtk::test]
fn without_browsers_it_names_those_it_opens_links_with() {
    let (picker, _) = shown_without_browsers();
    assert_eq!(said(&picker), [NO_BROWSER]);
    // Whatever is typed, the search is not why the list is empty.
    picker.search.set_text("firefox");
    assert_eq!(said(&picker), [NO_BROWSER]);
    picker.window.close();
}

#[gtk::test]
fn without_browsers_return_does_nothing_and_escape_closes() {
    let (picker, finished) = shown_without_browsers();
    let plain = gdk::ModifierType::empty();
    press_in_window(&picker, gdk::Key::Down, plain);
    picker.search.emit_activate();
    assert!(!finished.get() && picker.window.is_visible());
    press_in_window(&picker, gdk::Key::Escape, plain);
    assert!(finished.get());
}

#[gtk::test]
fn the_line_wraps_inside_the_picker() {
    let (picker, _) = shown_without_browsers();
    let line = picker.rows.widget().first_child().unwrap();
    wait_for_layout(&line);
    assert_eq!(picker.window.width(), 600);
    let line = line.downcast::<gtk::Label>().unwrap();
    assert!(line.is_mapped() && line.layout().line_count() > 1);
    picker.window.close();
}

#[gtk::test]
fn a_search_that_matches_nothing_says_so_until_something_matches() {
    let shown = shown("unmatched");
    let picker = &shown.picker;
    let all_rows = said(picker);
    for unmatched in ["z", "zz"] {
        picker.search.set_text(unmatched);
        assert_eq!(said(picker), [NO_MATCH]);
    }
    picker.search.set_text("");
    assert_eq!(said(picker), all_rows);
    picker.window.close();
}
