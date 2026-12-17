//! Latency budgets: a link has to show the picker at once, so steps on that
//! path fail the build when they get slow. They run on this machine's real
//! browsers; the whole click-to-panel time is scripts/bench-launch.py's job.

use doorman::{all_choices, rules::open_by_rule};
use std::{
    env, fs,
    path::PathBuf,
    process,
    time::{Duration, Instant},
};

/// Discovery runs while AppKit starts up, about 60 ms; staying well under
/// that keeps it off the critical path.
const DISCOVERY_BUDGET: Duration = Duration::from_millis(30);
/// A rule is looked for when each link arrives, before its browser or the
/// panel, so it has to cost next to nothing.
const RULES_BUDGET: Duration = Duration::from_millis(5);

#[test]
fn discovery_finishes_within_its_budget() {
    let median = median_of(15, || drop(all_choices()));
    println!("discovery median: {median:?}");
    assert!(
        median < DISCOVERY_BUDGET,
        "discovery took {median:?}, budget {DISCOVERY_BUDGET:?}"
    );
}

#[test]
fn looking_for_a_rule_finishes_within_its_budget() {
    let file = rules_for_other_links(100);
    let look = || assert!(!open_by_rule(&file, "https://example.com", None, &[]));
    let median = median_of(15, look);
    fs::remove_file(&file).unwrap();
    println!("rule lookup median: {median:?}");
    assert!(
        median < RULES_BUDGET,
        "looking for a rule took {median:?}, budget {RULES_BUDGET:?}"
    );
}

/// A rules file with `count` rules, more than anyone writes, none of which
/// holds for the link looked up.
fn rules_for_other_links(count: usize) -> PathBuf {
    let rule = r#"{"url":"nowhere.test","hours":"09:00-18:00","browser":"Chrome"}"#;
    let name = format!("doorman-latency-rules-{}.json", process::id());
    let file = env::temp_dir().join(name);
    fs::write(&file, format!("[{}]", vec![rule; count].join(","))).unwrap();
    file
}

fn median_of(runs: usize, mut step: impl FnMut()) -> Duration {
    let mut times: Vec<_> = (0..runs).map(|_| time(&mut step)).collect();
    times.sort();
    times[runs / 2]
}

fn time(step: &mut impl FnMut()) -> Duration {
    let started = Instant::now();
    step();
    started.elapsed()
}
