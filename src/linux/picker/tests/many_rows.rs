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

/// Whether all of the highlighted row shows.
fn highlighted_shows(picker: &Picker) -> bool {
    let (list, scroll) = (picker.rows.widget(), scroll(picker));
    let row = list.selected_row().expect("a row is highlighted");
    let bounds = row.compute_bounds(list).unwrap();
    let (top, height) = (f64::from(bounds.y()), f64::from(bounds.height()));
    height > 0.0 && scroll.value() <= top && top + height <= scroll.value() + scroll.page_size()
}

fn press_times(picker: &Picker, key: gdk::Key, times: usize) {
    for _ in 0..times {
        press_in_window(picker, key, gdk::ModifierType::empty());
        assert!(highlighted_shows(picker));
    }
}

fn search_has_the_focus(picker: &Picker) -> bool {
    let focused = GtkWindowExt::focus(&picker.window);
    focused.is_some_and(|widget| widget.is_ancestor(&picker.search))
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

#[gtk::test]
fn the_arrows_keep_the_highlighted_row_in_view() {
    let picker = shown_with(30);
    press_times(&picker, gdk::Key::Down, 29);
    assert_eq!(picker.rows.highlighted_choice(), Some(29));
    assert!(scroll(&picker).value() > 0.0);
    // Scrolled away with the wheel, an arrow comes back even at the end.
    scroll(&picker).set_value(0.0);
    press_times(&picker, gdk::Key::Down, 1);
    press_times(&picker, gdk::Key::Up, 29);
    assert_eq!(scroll(&picker).value(), 0.0);
    assert!(search_has_the_focus(&picker));
    picker.window.close();
}

#[gtk::test]
fn a_search_shows_its_first_row() {
    let picker = shown_with(30);
    press_times(&picker, gdk::Key::Down, 29);
    // P1 and P10 to P19, still more than fit.
    picker.search.set_text("1");
    wait_until("the first match shows", || highlighted_shows(&picker));
    assert_eq!(picker.rows.highlighted_choice(), Some(0));
    assert_eq!(scroll(&picker).value(), 0.0);
    assert!(search_has_the_focus(&picker));
    picker.window.close();
}

#[gtk::test]
fn a_row_dropped_out_of_view_is_scrolled_to() {
    let picker = shown_with(30);
    assert!(picker.move_row(0, 25));
    wait_until("the dropped row shows", || highlighted_shows(&picker));
    assert_eq!(picker.rows.highlighted_choice(), Some(25));
    assert!(search_has_the_focus(&picker));
    picker.window.close();
}

#[gtk::test]
fn a_row_scrolled_into_view_is_dragged_by_its_handle() {
    let picker = shown_with(30);
    press_times(&picker, gdk::Key::Down, 29);
    let list = picker.rows.widget();
    let handle = handle_at(list, 28);
    wait_until("the handle is on screen", || {
        let place = list.compute_point(&picker.window, &handle).unwrap();
        (0.0..600.0).contains(&place.y())
    });
    assert_eq!(grab(list, handle).get::<u32>(), Ok(28));
    picker.window.close();
}

// shortcut: GTK 4 can't send a touch from a test, so this checks what the
// picker does when told of one; that GTK tells it was tried under Broadway.
#[gtk::test]
fn the_rows_do_not_follow_a_finger_on_a_handle() {
    let picker = shown_with(30);
    let list = picker.rows.widget();
    let rows = list.ancestor(gtk::ScrolledWindow::static_type());
    let rows = rows.and_downcast::<gtk::ScrolledWindow>().unwrap();
    let finger = controllers::<gtk::GestureDrag>(list).next().unwrap();
    assert!(finger.is_touch_only());
    assert_eq!(finger.propagation_phase(), gtk::PropagationPhase::Capture);
    let handle = handle_at(list, 1);
    let y = f64::from(handle.y());
    let come_down = |x: f64| finger.emit_by_name::<()>("drag-begin", &[&x, &y]);
    come_down(f64::from(handle.x()));
    assert!(!rows.is_kinetic_scrolling(), "on a handle");
    finger.emit_by_name::<()>("drag-end", &[&0f64, &0f64]);
    assert!(rows.is_kinetic_scrolling(), "once lifted");
    come_down(1.0);
    assert!(rows.is_kinetic_scrolling(), "beside the handle");
    picker.window.close();
}
