//! Shows real lists and checks how tall and wide they are.

use super::*;

const ROW: i32 = 50;

/// A list of `count` rows, each 50 pixels tall, in rows that scroll.
fn list_of(count: i32) -> (gtk::ListBox, gtk::ScrolledWindow) {
    let list = gtk::ListBox::new();
    (0..count).for_each(|_| list.append(&tall_row()));
    let rows = scrolled(&list);
    (list, rows)
}

fn tall_row() -> gtk::ListBoxRow {
    // Without the theme's padding, which would add to the height.
    let row = gtk::ListBoxRow::builder().css_name("plain-row");
    row.height_request(ROW).build()
}

#[gtk::test]
fn is_as_tall_as_its_rows_until_limited() {
    let (list, rows) = list_of(30);
    assert_eq!(natural_height(&rows), 30 * ROW);
    assert_eq!(natural_height(&list), 30 * ROW);
    rows.set_max_content_height(3 * ROW);
    assert_eq!(natural_height(&rows), 3 * ROW);
}

#[gtk::test]
fn is_as_wide_as_its_rows() {
    let (list, rows) = list_of(1);
    // As little as the ellipsis, and naturally more than the picker.
    let name = gtk::Label::new(Some(&"long name ".repeat(20)));
    name.set_ellipsize(gtk::pango::EllipsizeMode::End);
    list.row_at_index(0).unwrap().set_child(Some(&name));
    let width = |widget: &gtk::Widget| widget.measure(gtk::Orientation::Horizontal, -1);
    assert_eq!(width(rows.upcast_ref()), width(list.upcast_ref()));
}

#[test]
fn the_lowest_screen_limits_the_rows_to_what_the_rest_leaves() {
    assert_eq!(tallest_rows(vec![1600, 1080, 1440], 117), Some(923));
    assert_eq!(tallest_rows(vec![200], 117), Some(60));
    assert_eq!(tallest_rows(vec![], 117), None);
}
