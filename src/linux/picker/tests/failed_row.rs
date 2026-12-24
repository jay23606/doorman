//! A picked row whose program cannot be started.

use super::*;
use crate::linux::testing::texts;

/// A picker whose second choice, Work, names a program that is not there.
fn shown_with_work_gone(test: &str) -> Shown {
    let shown = shown(test);
    let (program, args) = ("/nonexistent/browser".into(), vec![]);
    shown.picker.choices.borrow_mut()[1].target = Target::Run { program, args };
    shown
}

/// The titles of the rows on screen that say they could not be opened.
fn marked(picker: &Picker) -> Vec<String> {
    let list = picker.rows.widget();
    let rows = (0..).map_while(|i| list.row_at_index(i));
    let texts = rows.map(|row| texts(row.upcast_ref()));
    // The system words the reason in the language of whoever runs the tests.
    let reason = fs::read("/nonexistent/browser").unwrap_err();
    let line = format!("Could not open: {reason}");
    let says_why = |text: &String| *text == line;
    let failed = texts.filter(|texts| texts.iter().any(says_why));
    failed.map(|texts| texts[0].clone()).collect()
}

#[gtk::test]
fn a_browser_that_cannot_start_leaves_the_picker_up_to_pick_another() {
    let shown = shown_with_work_gone("another");
    let picker = &shown.picker;
    assert!(marked(picker).is_empty());
    picker.open(Some(1));
    assert!(!shown.finished.get() && picker.window.is_visible());
    assert_eq!(marked(picker), ["Work"]);
    assert_eq!(picker.rows.highlighted_choice(), Some(1));
    picker.open(Some(0));
    assert_eq!(recorded(&shown.opened[0]), "https://x.example");
    assert!(shown.finished.get());
}

#[gtk::test]
fn a_failed_row_stays_marked_while_searching_and_when_moved() {
    let shown = shown_with_work_gone("marked");
    let picker = &shown.picker;
    picker.search.set_text("wor");
    picker.search.emit_activate();
    assert_eq!(picker.search.text(), "wor");
    assert_eq!(marked(picker), ["Work"]);
    picker.search.set_text("");
    assert_eq!(marked(picker), ["Work"]);
    assert!(picker.move_row(1, 0));
    assert_eq!(marked(picker), ["Work"]);
    picker.window.close();
}

#[gtk::test]
fn typing_searches_again_after_a_clicked_row_fails() {
    let shown = shown_with_work_gone("focus");
    let picker = &shown.picker;
    let list = picker.rows.widget();
    let work = list.row_at_index(1).unwrap();
    // A click gives the row the focus before it opens it.
    work.grab_focus();
    list.emit_by_name::<()>("row-activated", &[&work]);
    let focused = GtkWindowExt::focus(&picker.window).expect("something has the focus");
    assert!(focused.is_ancestor(&picker.search));
    picker.window.close();
}
