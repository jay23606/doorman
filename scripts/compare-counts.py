#!/usr/bin/env -S python3 -I
"""Compare counts with those of the last release, and fail when a step takes
too much more than it did: over 5% more requests for memory or bytes, or over
2% more instructions.

Usage: scripts/compare-counts.py KIND RELEASE BEFORE.csv NOW.csv
KIND is allocations or instructions, and both files are lines of
scripts/count-KIND.sh. RELEASE, such as v0.3.0, says which lines of
tests/counts-accepted.csv apply. Prints a Markdown table.

The release stays put while changes are merged, so small rises add up until
they show. Against the latest main each would pass on its own.
"""
import csv
import sys
from pathlib import Path

ACCEPTED = Path(__file__).parent.parent / "tests/counts-accepted.csv"
# What each kind counts, and how many percent more is let through.
KINDS = {"allocations": (["times", "bytes"], 5), "instructions": (["instructions"], 2)}


def main():
    kind, release, before_file, now_file = sys.argv[1:]
    units, margin = KINDS[kind]
    before, now = counts(before_file), counts(now_file)
    if not now:
        sys.exit("nothing was counted")
    accepted = accepted_since(release, units, ACCEPTED)
    print(f"| System | Step | {release} | Now | |\n|---|---|---|---|---|")
    risen = []
    for key, count in now.items():
        verdict = judge(before.get(key), count, accepted.get(key[1]), margin)
        print(row(key, before.get(key), count, units, verdict))
        risen += [key] if verdict == TOO_MUCH else []
    if risen:
        sys.exit(f"Over {margin}% more than {release}; see Counts in TESTING.md")


def counts(file):
    """The numbers counted for each (system, step)."""
    with open(file, newline="") as lines:
        return {(s, step): [int(n) for n in found] for s, step, *found in csv.reader(lines)}


def accepted_since(release, units, file):
    """How much more of each unit is let through on purpose, for each step."""
    total = {}
    with open(file, newline="") as lines:
        for line in csv.DictReader(lines):
            if line["since"] == release:
                so_far = total.get(line["step"], [0] * len(units))
                more = [int(line[unit] or 0) for unit in units]
                total[line["step"]] = [a + b for a, b in zip(so_far, more)]
    return total


TOO_MUCH = "**too much**"


def judge(before, now, accepted, margin):
    """What to say of a step: whether any of its numbers rose over `margin`
    percent past `before` and what was accepted.

    >>> judge([100, 1000], [105, 1050], None, 5)
    'ok'
    >>> judge([100, 1000], [106, 1000], None, 5)
    '**too much**'
    >>> judge([100, 1000], [100, 1051], None, 5)
    '**too much**'
    >>> judge([100, 1000], [126, 1000], [20, 0], 5)
    'ok'
    >>> judge([100, 1000], [127, 1000], [20, 0], 5)
    '**too much**'
    >>> judge([1000], [1021], None, 2)
    '**too much**'
    >>> judge(None, [1000], None, 2)
    'not in the release'
    """
    if before is None:
        return "not in the release"
    # In whole numbers, where 5% over 100 is 105 and not a hair more.
    expected = [b + a for b, a in zip(before, accepted or [0] * len(before))]
    rose = any(n * 100 > e * (100 + margin) for n, e in zip(now, expected))
    return TOO_MUCH if rose else "ok"


def row(key, before, now, units, verdict):
    cells = [*key, shown(before, units), shown(now, units), verdict]
    return f"| {' | '.join(cells)} |"


def shown(count, units):
    if count is None:
        return "–"
    return ", ".join(f"{number:,} {unit}" for number, unit in zip(count, units))


if __name__ == "__main__":
    main()
