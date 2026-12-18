//! The order the user dragged the rows into, saved with one row per line.

use crate::choice::Choice;
use std::{fs, io, path::Path};

/// Sort `choices` as `file` lists their ids. Rows it does not list, such as
/// new profiles, come last in the order found, so ⌘1 to ⌘9 stay put.
// shortcut: a renamed Safari profile counts as new, and a row missing when
// the order is saved loses its place; merge with the saved list if that bites.
pub fn arrange(choices: &mut [Choice], file: &Path) {
    let Ok(text) = fs::read_to_string(file) else {
        return;
    };
    let lines: Vec<_> = text.lines().collect();
    let place = |c: &Choice| lines.iter().position(|&line| line == c.id);
    // A stable sort, so the unlisted keep the order found.
    choices.sort_by_cached_key(|c| place(c).unwrap_or(usize::MAX));
}

/// Put the choice at `from` where the one at `to` is, shifting those between.
pub fn move_choice(choices: &mut [Choice], from: usize, to: usize) {
    if from < to {
        choices[from..=to].rotate_left(1);
    } else {
        choices[to..=from].rotate_right(1);
    }
}

/// Save the order of `choices` in `file`, whole or not at all.
// shortcut: an id holding a line break, or ending in a carriage return, would
// not come back. Ids are made of browser names, profile folder names and
// Safari's menu titles, which hold neither; escape them if one ever does.
pub fn save(choices: &[Choice], file: &Path) -> io::Result<()> {
    let lines: String = choices.iter().map(|c| c.id.clone() + "\n").collect();
    file.parent().map_or(Ok(()), fs::create_dir_all)?;
    // A failed write leaves the old order rather than half of the new one.
    let partial = file.with_extension("partial");
    fs::write(&partial, lines)?;
    fs::rename(partial, file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choice::Target;

    fn choices(titles: &[&str]) -> Vec<Choice> {
        let choice = |title: &&str| Choice {
            browser: "Chrome".into(),
            profile: Some((*title).into()),
            app: String::new(),
            picture: None,
            target: Target::Run {
                program: "browser".into(),
                args: vec![],
            },
            id: format!("Chrome profile {title}"),
        };
        titles.iter().map(choice).collect()
    }

    fn titles(choices: &[Choice]) -> String {
        choices.iter().map(Choice::title).collect()
    }

    #[test]
    fn moves_a_row_up_or_down() {
        let mut rows = choices(&["A", "B", "C", "D"]);
        move_choice(&mut rows, 0, 2);
        assert_eq!(titles(&rows), "BCAD");
        move_choice(&mut rows, 3, 0);
        assert_eq!(titles(&rows), "DBCA");
        move_choice(&mut rows, 1, 1);
        assert_eq!(titles(&rows), "DBCA");
    }

    #[test]
    fn keeps_the_saved_order_and_puts_new_rows_last() {
        let dir = std::env::temp_dir().join(format!("doorman-order-{}", std::process::id()));
        let file = dir.join("doorman/order.txt");
        let mut found = choices(&["A", "B"]);
        arrange(&mut found, &file);
        assert_eq!(titles(&found), "AB");
        assert!(!file.exists());
        save(&choices(&["C", "A"]), &file).unwrap();
        let mut found = choices(&["New", "A", "B", "C"]);
        arrange(&mut found, &file);
        assert_eq!(titles(&found), "CANewB");
        assert!(!file.with_extension("partial").exists());
        // Rows go by their id, so two of one title keep their own places.
        let mut twins = choices(&["Me", "Me"]);
        twins[1].id = "Chrome profile Profile 2".into();
        twins.reverse();
        save(&twins, &file).unwrap();
        twins.reverse();
        arrange(&mut twins, &file);
        assert_eq!(twins[0].id, "Chrome profile Profile 2");
        fs::remove_dir_all(dir).unwrap();
    }

    /// What holds for any rows, any move and any saved order.
    mod properties {
        use super::*;
        use proptest::prelude::*;
        use std::sync::atomic::{AtomicUsize, Ordering};

        /// A number of rows and two places among them.
        fn moves() -> impl Strategy<Value = (usize, usize, usize)> {
            (1..8usize).prop_flat_map(|len| (Just(len), 0..len, 0..len))
        }

        /// Titles, all different, in the order saved and the order found,
        /// both shuffled by proptest. A BTreeSet, as a HashSet's order
        /// comes from its hasher's random keys: a seed would not replay
        /// the same case, and shrinking would chase a moving one.
        fn saved_and_found(
            title: &'static str,
        ) -> impl Strategy<Value = (Vec<String>, Vec<String>)> {
            prop::collection::btree_set(title, 0..6).prop_flat_map(|titles| {
                let titles: Vec<_> = titles.into_iter().collect();
                (
                    Just(titles.clone()).prop_shuffle(),
                    Just(titles).prop_shuffle(),
                )
            })
        }

        fn rows(titles: &[String]) -> Vec<Choice> {
            choices(&titles.iter().map(String::as_str).collect::<Vec<_>>())
        }

        /// The titles of the rows `found`, arranged by a file that saved
        /// the rows `saved`. A folder of its own for each case.
        fn arranged(saved: &[String], found: &[String]) -> Vec<String> {
            static CASES: AtomicUsize = AtomicUsize::new(0);
            let case = CASES.fetch_add(1, Ordering::Relaxed);
            let dir = format!("doorman-order-{}-{case}", std::process::id());
            let dir = std::env::temp_dir().join(dir);
            save(&rows(saved), &dir.join("order.txt")).unwrap();
            let mut found = rows(found);
            arrange(&mut found, &dir.join("order.txt"));
            fs::remove_dir_all(dir).unwrap();
            found.iter().map(|row| row.title().to_string()).collect()
        }

        proptest! {
            /// The model: a Vec, whose remove and insert are surely right.
            #[test]
            fn moving_a_row_is_taking_it_out_and_putting_it_back((len, from, to) in moves()) {
                let mut model: Vec<String> = ('A'..).take(len).map(String::from).collect();
                let mut rows = rows(&model);
                move_choice(&mut rows, from, to);
                let moved = model.remove(from);
                model.insert(to, moved);
                prop_assert_eq!(titles(&rows), model.concat());
            }

            /// Any title but one with a line break: see `save`.
            #[test]
            fn a_saved_order_comes_back_however_the_rows_are_found(
                (saved, found) in saved_and_found("[^\\r\\n]{0,8}")
            ) {
                prop_assert_eq!(arranged(&saved, &found), saved);
            }

            #[test]
            fn rows_the_file_lacks_come_last_in_the_order_found(
                (saved, mut found) in saved_and_found("[a-f]{1,2}"),
                gone in 0..3usize,
                new in prop::collection::vec("[x-z]{3}", 0..4),
            ) {
                found.truncate(found.len().saturating_sub(gone));
                let kept = saved.iter().filter(|title| found.contains(title));
                let expected: Vec<_> = kept.chain(&new).cloned().collect();
                let mixed: Vec<_> = new.iter().chain(&found).cloned().collect();
                prop_assert_eq!(arranged(&saved, &mixed), expected);
            }
        }
    }
}
