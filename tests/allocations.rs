//! Allocation budgets: how often, and for how much, the steps on the
//! click-to-panel path ask for memory. The same code asks the same on every
//! run, however busy the machine, so a step that starts to do more work
//! fails here long before tests/latency.rs could tell it from noise.

mod chrome;
mod counting;
mod scratch;
mod steps;

use counting::{Asked, asked_by};
use scratch::Scratch;
use std::hint::black_box;

// About a fifth over what they took on 2026-12-23, 1,513 times for 125,221
// bytes and 970 for 105,983: room for another platform, a longer path to the
// scratch folder or a new standard library, not for more work per item.
const RULES_BUDGET: Asked = Asked {
    times: 1_800,
    bytes: 150_000,
};
const PROFILES_BUDGET: Asked = Asked {
    times: 1_150,
    bytes: 122_000,
};

/// Every step is counted before any count is printed or judged, so the lines
/// scripts/count-allocations.sh reads come out whole or not at all: a step
/// that fails its own check leaves none, and a count past its budget is
/// still printed.
#[test]
fn each_step_stays_within_its_budget() {
    let counted = [
        (steps::RULES, asked_for_a_rule(), RULES_BUDGET),
        (steps::PROFILES, asked_for_the_profiles(), PROFILES_BUDGET),
    ];
    for (step, asked, _) in counted {
        println!("{step}: {asked}");
    }
    for (step, asked, budget) in counted {
        assert_within(budget, asked, step);
    }
}

fn asked_for_a_rule() -> Asked {
    let scratch = Scratch::new("allocations-rules");
    let file = steps::write_rules(&scratch);
    asked_by(|| steps::look_for_a_rule(&file))
}

fn asked_for_the_profiles() -> Asked {
    let scratch = Scratch::new("allocations-profiles");
    steps::install_profiles(&scratch);
    asked_by(|| steps::find_the_profiles(&scratch))
}

/// A counter that missed some would keep every budget.
#[test]
fn counts_each_time_memory_is_asked_for() {
    let resize = || {
        let mut bytes: Vec<u8> = black_box(Vec::with_capacity(100));
        bytes.reserve_exact(300);
        bytes.shrink_to(10);
        drop(black_box(bytes));
        drop(black_box(vec![0u8; 50]));
    };
    let expected = Asked {
        times: 4,
        bytes: 100 + 300 + 10 + 50,
    };
    assert_eq!(asked_by(resize), expected);
}

/// A request the system refuses is counted too, and three of the largest
/// there is add up to more than a count can hold. The sum wraps: a panic
/// inside the allocator is not allowed.
#[test]
fn keeps_counting_when_the_bytes_no_longer_add_up() {
    let ask_for_too_much = || {
        for _ in 0..3 {
            let refused = Vec::<u8>::new().try_reserve_exact(isize::MAX as usize);
            assert!(black_box(refused).is_err());
        }
    };
    assert_eq!(asked_by(ask_for_too_much).times, 3);
}

fn assert_within(budget: Asked, asked: Asked, step: &str) {
    assert!(
        asked.times <= budget.times && asked.bytes <= budget.bytes,
        "{step} took {asked}, budget {budget}"
    );
}
