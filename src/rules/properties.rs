//! What holds for every rules file and every name, not only the examples
//! in tests.rs.

use super::{Sender, contains_ignoring_case, parse, row::RowName, tests::brave};
use crate::any_case::tests::names;
use proptest::{prelude::*, sample::Index};
use serde_json::{Map, Value};

/// The keys docs/rules.md lists.
const KEYS: [&str; 6] = ["url", "app", "days", "hours", "browser", "profile"];

/// Any JSON value, small.
fn any_json() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::from),
        any::<i64>().prop_map(Value::from),
        "\\PC{0,8}".prop_map(Value::from),
    ];
    leaf.prop_recursive(2, 8, 3, |inner| {
        let pairs = prop::collection::btree_map("[a-z]{1,6}", inner.clone(), 0..3);
        let object = pairs.prop_map(|pairs| Value::Object(pairs.into_iter().collect()));
        prop_oneof![
            prop::collection::vec(inner, 0..3).prop_map(Value::from),
            object
        ]
    })
}

/// Mostly what `key` takes, a wrong value of that type at times, and now
/// and then anything.
fn value_for(key: &str) -> BoxedStrategy<Value> {
    let fitting: BoxedStrategy<Value> = match key {
        "days" => {
            let day = prop::sample::select(vec!["Sun", "Mon", "Tue", "Sat", "mon"]);
            prop::collection::vec(day, 0..3)
                .prop_map(Value::from)
                .boxed()
        }
        "hours" => "[01][0-9]:[0-5][0-9]-[0-2][0-9]:[0-5][0-9]"
            .prop_map(Value::from)
            .boxed(),
        _ => "[a-zA-Z0-9.: ]{0,8}".prop_map(Value::from).boxed(),
    };
    prop_oneof![9 => fitting, 1 => any_json()].boxed()
}

/// An object shaped like a rule: each key there or not, and now and then
/// one docs/rules.md does not list.
fn rule() -> impl Strategy<Value = Value> {
    let odds = |key| if key == "browser" { 0.9 } else { 0.4 };
    let field = |key: &'static str| prop::option::weighted(odds(key), value_for(key));
    let fields: Vec<_> = KEYS.iter().map(|&key| field(key)).collect();
    let stranger = prop::option::weighted(0.1, ("[a-z]{1,6}", any_json()));
    (fields, stranger).prop_map(|(values, stranger)| {
        let mut object = Map::new();
        for (key, value) in KEYS.iter().zip(values) {
            object.extend(value.map(|value| (key.to_string(), value)));
        }
        object.extend(stranger);
        Value::Object(object)
    })
}

/// Mostly a list of rule-shaped objects, now and then any JSON.
fn rules_file() -> impl Strategy<Value = Value> {
    let list = prop::collection::vec(prop_oneof![9 => rule(), 1 => any_json()], 1..4);
    prop_oneof![9 => list.prop_map(Value::from), 1 => any_json()]
}

/// A name, and any run of its characters.
fn name_and_part() -> impl Strategy<Value = (String, String)> {
    (names(), any::<Index>(), any::<Index>()).prop_map(|(name, one, other)| {
        let chars: Vec<char> = name.chars().collect();
        let (one, other) = (one.index(chars.len() + 1), other.index(chars.len() + 1));
        let part = chars[one.min(other)..one.max(other)].iter().collect();
        (name, part)
    })
}

proptest! {
    #[test]
    fn reads_any_text_without_panicking(text in "\\PC*") {
        let _ = parse::rules(&text);
    }

    #[test]
    fn reads_rules_only_from_a_list_of_objects_with_known_keys(value in rules_file()) {
        if let Ok(rules) = parse::rules(&value.to_string()) {
            let list = value.as_array().expect("only a list is read");
            prop_assert_eq!(rules.len(), list.len());
            for (rule, given) in rules.iter().zip(list) {
                let object = given.as_object().expect("only objects are read");
                prop_assert!(object.keys().all(|key| KEYS.contains(&key.as_str())));
                prop_assert_eq!(Some(rule.row.browser.as_str()), object["browser"].as_str());
                prop_assert_ne!(rule.url.as_deref(), Some(""));
                prop_assert!(rule.days.iter().flatten().all(|&day| day < 7));
            }
        }
    }

    #[test]
    fn a_link_holds_any_part_of_itself_in_any_case((link, part) in name_and_part()) {
        let (upper, lower) = (part.to_uppercase(), part.to_lowercase());
        prop_assert!(contains_ignoring_case(&link, &upper), "part in capitals {upper:?}");
        prop_assert!(contains_ignoring_case(&link, &lower), "part in small letters {lower:?}");
        let upper = link.to_uppercase();
        prop_assert!(contains_ignoring_case(&upper, &part), "link in capitals {upper:?}");
    }

    #[test]
    fn a_sender_goes_by_any_of_its_names_in_any_case(name in names()) {
        let sender = Sender { names: vec!["com.example.app".into(), name.clone()] };
        prop_assert!(sender.is_called(&name.to_uppercase()), "in capitals");
        prop_assert!(sender.is_called(&name.to_lowercase()), "in small letters");
    }

    #[test]
    fn a_rule_names_its_row_in_any_case(profile in names()) {
        let rows = [brave(Some(&profile), "browser")];
        let (browser, profile) = ("BRAVE".into(), Some(profile.to_uppercase()));
        let in_capitals = RowName { browser, profile };
        prop_assert!(in_capitals.only_in(&rows).is_ok(), "{in_capitals}");
    }
}
