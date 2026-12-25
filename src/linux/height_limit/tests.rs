//! Checks how tall the rows may get.

use super::*;

#[test]
fn the_lowest_screen_limits_the_rows_to_what_the_rest_leaves() {
    assert_eq!(tallest_rows(vec![1600, 1080, 1440], 117), Some(923));
    assert_eq!(tallest_rows(vec![200], 117), Some(60));
    assert_eq!(tallest_rows(vec![], 117), None);
}
