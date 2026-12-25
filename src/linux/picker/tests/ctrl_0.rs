//! Ctrl+0, the key of the tenth row.

use super::*;

/// A picker with nine rows named "row", then "tenth", which records its URL
/// in `file`, and "eleventh".
fn shown_with_eleven(file: &Path) -> Rc<Picker> {
    let rows = (1..=9).map(|n| choice(&format!("row {n}"), None));
    let last = [recording("tenth", file), choice("eleventh", None)];
    show_alone(rows.chain(last).collect(), || {})
}

fn press_ctrl_0(picker: &Picker) {
    let control = gdk::ModifierType::CONTROL_MASK;
    assert!(press_in_window(picker, gdk::Key::_0, control));
}

#[gtk::test]
fn opens_the_tenth_row() {
    let name = format!("doorman-tenth-{}", std::process::id());
    let file = std::env::temp_dir().join(name);
    let picker = shown_with_eleven(&file);
    press_ctrl_0(&picker);
    assert_eq!(recorded(&file), "https://x.example");
    assert!(!picker.window.is_visible());
}

#[gtk::test]
fn opens_nothing_with_nine_rows_left() {
    let picker = shown_with_eleven(Path::new("/nonexistent/file"));
    picker.search.set_text("row");
    assert_eq!(picker.rows.choice_at(8), Some(8));
    press_ctrl_0(&picker);
    assert!(picker.window.is_visible());
    picker.window.close();
}
