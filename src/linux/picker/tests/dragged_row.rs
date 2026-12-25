//! Rows dragged to another place.

use super::*;
use std::sync::Mutex;

#[gtk::test]
fn a_dropped_row_takes_the_new_place_and_the_order_is_kept() {
    static KEPT: Mutex<String> = Mutex::new(String::new());
    let shown = shown("dropped");
    shown.picker.keep_order.set(|choices| {
        *KEPT.lock().unwrap() = choices.iter().map(Choice::title).collect();
    });
    let list = shown.picker.rows.widget();
    wait_for_layout(list);
    let target = controllers::<gtk::DropTarget>(list).next().unwrap();
    // The drag carries the choice of the row grabbed, by its handle.
    let carried = grab(list, handle_at(list, 1));
    let drop = |value: &glib::Value| {
        let value = glib::BoxedValue(value.clone());
        target.emit_by_name::<bool>("drop", &[&value, &0f64, &1f64])
    };
    assert!(drop(&carried));
    assert_eq!(*KEPT.lock().unwrap(), "WorkHome");
    // Dropped where it already is, once the rebuilt rows are laid out,
    // nothing is kept.
    wait_for_layout(&list.row_at_index(0).unwrap());
    KEPT.lock().unwrap().clear();
    assert!(drop(&0u32.to_value()));
    assert_eq!(*KEPT.lock().unwrap(), "");
    // Onto itself, or below the rows, nothing moves.
    assert!(!shown.picker.move_row(0, 0));
    assert!(!shown.picker.move_row(0, 5));
    // The row dropped stays highlighted.
    shown.picker.search.emit_activate();
    assert_eq!(recorded(&shown.opened[1]), "https://x.example");
}

#[gtk::test]
fn a_row_dragged_while_searching_moves_among_all_rows() {
    let titles = ["Home", "Work", "Wonder"];
    let choices = titles.map(|t| choice(t, None)).into();
    let picker = show_alone(choices, || {});
    picker.keep_order.set(|_| {});
    picker.search.set_text("W");
    let list = picker.rows.widget();
    wait_for_layout(list);
    // Wonder, second on screen, onto Work, first on screen; Home is hidden.
    let carried = picker.rows.choice_at(1).unwrap();
    assert!(picker.move_row(carried, 0));
    let order: String = picker.choices.borrow().iter().map(Choice::title).collect();
    assert_eq!(order, "HomeWonderWork");
}
