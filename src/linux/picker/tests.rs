//! Drives a real picker window and checks what it opens.

use super::*;
use crate::linux::testing::{application, choice, texts, wait_for_layout};
use doorman::choice::Target;
use gtk::glib::translate::IntoGlib;
use std::{
    cell::Cell,
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    thread,
    time::Duration,
};

/// A choice that writes the URL it is given into `file`.
fn recording(title: &str, file: &Path) -> Choice {
    let script = format!("printf %s \"$0\" > '{}'", file.display());
    let mut choice = choice(title, None);
    choice.target = Target::Run {
        program: "/bin/sh".into(),
        args: vec!["-c".into(), script],
    };
    choice
}

struct Shown {
    picker: Rc<Picker>,
    finished: Rc<Cell<bool>>,
    /// Where each of the two choices records the URL.
    opened: [PathBuf; 2],
}

fn shown(test: &str) -> Shown {
    let file = |n| std::env::temp_dir().join(format!("doorman-{test}-{n}-{}", std::process::id()));
    let opened = [file(1), file(2)];
    let choices = vec![recording("Home", &opened[0]), recording("Work", &opened[1])];
    let finished = Rc::new(Cell::new(false));
    let done = finished.clone();
    let url = "https://x.example".into();
    let picker = show(&application(), url, choices, move || done.set(true));
    Shown {
        picker,
        finished,
        opened,
    }
}

/// Press `key` as the window gets it, through the picker's key controller.
/// Whether the picker took it.
fn press_in_window(picker: &Picker, key: gdk::Key, modifiers: gdk::ModifierType) -> bool {
    let controllers = picker.window.observe_controllers();
    let ours = (0..controllers.n_items())
        .filter_map(|i| controllers.item(i))
        .filter_map(|c| c.downcast::<gtk::EventController>().ok())
        .find(|c| c.name().as_deref() == Some(KEYS))
        .expect("the window listens to keys");
    let args: [&dyn ToValue; 3] = [&key.into_glib(), &0u32, &modifiers];
    ours.emit_by_name::<bool>("key-pressed", &args)
}

/// What a launched choice recorded, waiting for its process to write it.
fn recorded(file: &Path) -> String {
    for _ in 0..200 {
        match fs::read_to_string(file) {
            Ok(url) if !url.is_empty() => {
                fs::remove_file(file).unwrap();
                return url;
            }
            _ => thread::sleep(Duration::from_millis(10)),
        }
    }
    panic!("nothing was opened");
}

#[gtk::test]
fn return_opens_the_first_row_matching_what_was_typed() {
    let shown = shown("typed");
    shown.picker.search.set_text("wor");
    shown.picker.search.emit_activate();
    assert_eq!(recorded(&shown.opened[1]), "https://x.example");
    assert!(shown.finished.get() && !shown.opened[0].exists());
}

#[gtk::test]
fn return_with_nothing_matching_keeps_the_picker_up() {
    let shown = shown("nothing");
    shown.picker.search.set_text("zzz");
    shown.picker.search.emit_activate();
    assert!(!shown.finished.get());
    shown.picker.window.close();
}

#[gtk::test]
fn a_clicked_row_opens_its_choice() {
    let shown = shown("click");
    let list = shown.picker.rows.widget();
    let second = list.row_at_index(1).unwrap();
    list.emit_by_name::<()>("row-activated", &[&second]);
    assert_eq!(recorded(&shown.opened[1]), "https://x.example");
}

#[gtk::test]
fn arrows_move_the_highlight_and_a_shortcut_opens_its_row() {
    let shown = shown("keys");
    let press = |key, modifiers| press_in_window(&shown.picker, key, modifiers);
    let plain = gdk::ModifierType::empty();
    press(gdk::Key::Down, plain);
    press(gdk::Key::Down, plain);
    assert_eq!(shown.picker.rows.highlighted_choice(), Some(1));
    press(gdk::Key::Up, plain);
    assert_eq!(shown.picker.rows.highlighted_choice(), Some(0));
    assert!(
        !press(gdk::Key::a, plain),
        "a letter goes to the search field"
    );
    press(gdk::Key::_2, gdk::ModifierType::CONTROL_MASK);
    assert_eq!(recorded(&shown.opened[1]), "https://x.example");
}

#[gtk::test]
fn escape_closes_without_opening_anything() {
    let shown = shown("escape");
    press_in_window(&shown.picker, gdk::Key::Escape, gdk::ModifierType::empty());
    assert!(shown.finished.get() && !shown.opened.iter().any(|f| f.exists()));
}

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

#[gtk::test]
fn a_dropped_row_takes_the_new_place_and_the_order_is_kept() {
    static KEPT: Mutex<String> = Mutex::new(String::new());
    let shown = shown("dropped");
    shown.picker.keep_order.set(|choices| {
        *KEPT.lock().unwrap() = choices.iter().map(Choice::title).collect();
    });
    let list = shown.picker.rows.widget();
    wait_for_layout(list);
    let controllers = list.observe_controllers();
    let found = || (0..controllers.n_items()).filter_map(|i| controllers.item(i));
    let source = found()
        .find_map(|c| c.downcast::<gtk::DragSource>().ok())
        .unwrap();
    let target = found()
        .find_map(|c| c.downcast::<gtk::DropTarget>().ok())
        .unwrap();
    // The drag carries the choice of the row grabbed, by its handle.
    let row = list.row_at_index(1).unwrap().child().unwrap();
    let handle = row
        .last_child()
        .unwrap()
        .compute_bounds(list)
        .unwrap()
        .center();
    let at = [
        &f64::from(handle.x()) as &dyn ToValue,
        &f64::from(handle.y()),
    ];
    let carried = source.emit_by_name::<Option<gdk::ContentProvider>>("prepare", &at);
    let carried = carried.unwrap().value(glib::Type::U32).unwrap();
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
    let picker = show(&application(), "https://x.example".into(), choices, || {});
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
