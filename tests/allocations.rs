//! Allocation budgets: how often, and for how much, the steps on the
//! click-to-panel path ask for memory. The same code asks the same on every
//! run, however busy the machine, so a step that starts to do more work
//! fails here long before tests/latency.rs could tell it from noise.

mod chrome;
mod counting;
mod scratch;

use counting::{Asked, asked_by};
use doorman::rules::open_by_rule;
use scratch::Scratch;
use std::{fs, hint::black_box};

// About a fifth over what they took on 2026-12-22, 1,513 times for 125,221
// bytes and 950 for 101,237: room for another platform, a longer path to the
// scratch folder or a new standard library, not for more work per item.
const RULES_BUDGET: Asked = Asked {
    times: 1_800,
    bytes: 150_000,
};
const PROFILES_BUDGET: Asked = Asked {
    times: 1_150,
    bytes: 122_000,
};

#[test]
fn looking_for_a_rule_stays_within_its_budget() {
    let scratch = Scratch::new("allocations-rules");
    let file = scratch.0.join("rules.json");
    let rule = r#"{"url":"nowhere.test","hours":"09:00-18:00","browser":"Chrome"}"#;
    fs::write(&file, format!("[{}]", vec![rule; 100].join(","))).unwrap();
    let look = || assert!(!open_by_rule(&file, "https://example.com", None, &[]));
    assert_within(RULES_BUDGET, asked_by(look), "looking through 100 rules");
}

#[test]
fn finding_the_profiles_stays_within_its_budget() {
    let scratch = Scratch::new("allocations-profiles");
    scratch.install_chrome();
    scratch.write_local_state(&local_state(20));
    let find = || assert_eq!(scratch.choices().len(), 22);
    assert_within(PROFILES_BUDGET, asked_by(find), "finding 20 profiles");
}

/// A counter that missed some would keep every budget.
#[test]
fn counts_each_time_memory_is_asked_for() {
    let grow = || {
        let mut bytes: Vec<u8> = black_box(Vec::with_capacity(100));
        bytes.reserve_exact(300);
        drop(black_box(bytes));
        drop(black_box(vec![0u8; 50]));
    };
    let expected = Asked {
        times: 3,
        bytes: 100 + 300 + 50,
    };
    assert_eq!(asked_by(grow), expected);
}

fn assert_within(budget: Asked, asked: Asked, step: &str) {
    // scripts/count-allocations.sh reads this line.
    println!("{step}: {asked}");
    assert!(
        asked.times <= budget.times && asked.bytes <= budget.bytes,
        "{step} took {asked}, budget {budget}"
    );
}

/// What Chrome keeps about `count` profiles, each with an account photo.
fn local_state(count: usize) -> String {
    let profile = |n| {
        format!(
            r#""Profile {n}":{{"name":"Person {n}","use_gaia_picture":true,
            "gaia_picture_file_name":"Google Profile Picture.png",
            "avatar_icon":"chrome://theme/IDR_PROFILE_AVATAR_29",
            "default_avatar_fill_color":-16747854}}"#
        )
    };
    let profiles: Vec<_> = (1..=count).map(profile).collect();
    let profiles = profiles.join(",");
    format!(r#"{{"profile":{{"last_used":"Profile 1","info_cache":{{{profiles}}}}}}}"#)
}
