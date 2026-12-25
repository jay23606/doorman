//! Checks how tall the rows may get.

use super::*;
use crate::linux::{scrolled_rows::scrolled, testing::row_as_tall_as};

/// How tall rows of `heights` show on a screen with room for `screen`.
fn shown_height(heights: &[i32], screen: Option<i32>) -> i32 {
    let (list, limit) = limited(screen);
    fill(&list, heights);
    limit.fit(&list);
    natural_height(&limit.rows)
}

fn limited(screen: Option<i32>) -> (gtk::ListBox, HeightLimit) {
    let list = gtk::ListBox::new();
    let rows = scrolled(&list);
    (list, HeightLimit { rows, screen })
}

fn fill(list: &gtk::ListBox, heights: &[i32]) {
    list.remove_all();
    let rows = heights.iter().map(|&height| row_as_tall_as(height));
    rows.for_each(|row| list.append(&row));
}

#[gtk::test]
fn ten_rows_show_at_most() {
    for (count, height) in [(1, 50), (9, 450), (10, 500), (11, 500), (48, 500)] {
        let heights = vec![50; count];
        assert_eq!(shown_height(&heights, None), height, "{count} rows");
    }
}

#[gtk::test]
fn the_lower_of_ten_rows_and_the_screen_counts() {
    assert_eq!(shown_height(&[50; 11], Some(499)), 499);
    assert_eq!(shown_height(&[50; 11], Some(501)), 500);
    assert_eq!(shown_height(&[50; 9], Some(449)), 449);
    assert_eq!(shown_height(&[50; 9], Some(451)), 450);
}

#[gtk::test]
fn a_taller_row_counts_when_it_is_among_the_first_ten() {
    let with_taller = |position: usize| {
        let mut heights = [50; 12];
        heights[position] = 70;
        shown_height(&heights, None)
    };
    assert_eq!(with_taller(0), 520);
    assert_eq!(with_taller(9), 520);
    assert_eq!(with_taller(10), 500);
    assert_eq!(with_taller(11), 500);
}

#[gtk::test]
fn follows_the_rows_as_they_change() {
    let (list, limit) = limited(None);
    for (heights, limited_to) in [
        (&[50; 30][..], 500),
        (&[50; 3], NO_LIMIT),
        (&[40; 11], 400),
        (&[60; 10], NO_LIMIT),
        (&[], NO_LIMIT),
    ] {
        fill(&list, heights);
        limit.fit(&list);
        assert_eq!(limit.rows.max_content_height(), limited_to);
    }
}

#[test]
fn the_lowest_screen_limits_the_rows_to_what_the_rest_leaves() {
    assert_eq!(tallest_rows(vec![1600, 1080, 1440], 117), Some(923));
    assert_eq!(tallest_rows(vec![200], 117), Some(60));
    assert_eq!(tallest_rows(vec![], 117), None);
}
