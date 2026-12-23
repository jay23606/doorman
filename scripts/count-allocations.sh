#!/bin/sh
# Print what tests/allocations.rs counts, one line per step, as
# system,step,times,bytes,compiler. Given a revision, such as v0.3.0, it
# counts that code instead. Fails when the tests do not build there. The
# compiler's version is there because a new one moves the counts with no
# change in the code.
set -eu
cd "$(dirname "$0")/.."
if [ $# -gt 0 ]; then
    tree=$(scripts/tree-of.sh "$1")
    cd "$tree"
    # A target folder of its own: cargo mixes up two copies sharing one.
    export CARGO_TARGET_DIR="$tree/target"
fi
case "$(uname)" in
Darwin) system=macOS ;;
Linux) system=Linux ;;
*) system=Windows ;;
esac
compiler=$(rustc --version | cut -d' ' -f2)
cargo test --locked --release --test allocations --no-run >&2
# A count over its budget fails the test but is still a count. A step that
# fails its own check prints no line for any step, and nothing is counted.
output=$(cargo test --locked --release --test allocations -- --nocapture) || true
# The name of a test, or the dots of quiet output, can come first on a line.
counts=$(printf '%s\n' "$output" | sed -nE \
    "s/^(test .* \.\.\. |\.+)?(.+): ([0-9]+) times, ([0-9]+) bytes\$/$system,\2,\3,\4,$compiler/p")
[ -n "$counts" ] || { echo "nothing was counted" >&2; exit 1; }
printf '%s\n' "$counts" | sort
