#!/usr/bin/env -S python3 -I
"""Compare allocation counts with those of the last release, and fail when a
step asks for memory over 5% more often, or for over 5% more of it.

Usage: scripts/compare-allocations.py RELEASE BEFORE.csv NOW.csv
Both files are lines of scripts/count-allocations.sh. RELEASE, such as
v0.3.0, says which lines of tests/allocations-accepted.csv apply. Prints a
Markdown table.

The release stays put while changes are merged, so small rises add up until
they show. Against the latest main each would pass on its own.
"""
import csv
import sys
from pathlib import Path

ACCEPTED = Path(__file__).parent.parent / "tests/allocations-accepted.csv"
MARGIN_PERCENT = 5


def main():
    release, before_file, now_file = sys.argv[1:]
    before, now = counts(before_file), counts(now_file)
    if not now:
        sys.exit("nothing was counted")
    accepted = accepted_since(release, ACCEPTED)
    print(f"| System | Step | {release} | Now | |\n|---|---|---|---|---|")
    risen = [key for key in now if report(key, before.get(key), now[key], accepted)]
    if risen:
        sys.exit(f"Over {MARGIN_PERCENT}% more than {release}; see Allocations in TESTING.md")


def counts(file):
    """(times, bytes) for each (system, step)."""
    with open(file, newline="") as lines:
        return {(s, step): (int(t), int(b)) for s, step, t, b in csv.reader(lines)}


def accepted_since(release, file):
    """(times, bytes) let through on purpose since `release`, for each step."""
    total = {}
    with open(file, newline="") as lines:
        for row in csv.DictReader(lines):
            if row["since"] == release:
                times, size = total.get(row["step"], (0, 0))
                total[row["step"]] = times + int(row["times"]), size + int(row["bytes"])
    return total


def report(key, before, now, accepted):
    """Print a step's row, and say whether it rose too much."""
    system, step = key
    rose = before is not None and has_risen(before, now, accepted.get(step, (0, 0)))
    verdict = "**too much**" if rose else "not in the release" if before is None else "ok"
    print(f"| {system} | {step} | {shown(before)} | {shown(now)} | {verdict} |")
    return rose


def has_risen(before, now, accepted):
    """Whether times or bytes passed the margin over `before` and `accepted`.

    >>> has_risen((100, 1000), (105, 1050), (0, 0))
    False
    >>> has_risen((100, 1000), (106, 1000), (0, 0))
    True
    >>> has_risen((100, 1000), (100, 1051), (0, 0))
    True
    >>> has_risen((100, 1000), (126, 1000), (20, 0))
    False
    >>> has_risen((100, 1000), (127, 1000), (20, 0))
    True
    """
    # In whole numbers, where 5% over 100 is 105 and not a hair more.
    limits = [(b + a) * (100 + MARGIN_PERCENT) for b, a in zip(before, accepted)]
    return any(n * 100 > limit for n, limit in zip(now, limits))


def shown(count):
    return "–" if count is None else f"{count[0]:,} times, {count[1]:,} bytes"


if __name__ == "__main__":
    main()
