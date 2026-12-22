#!/bin/sh
# Print what tests/allocations.rs counts, one line per step, as
# system,step,times,bytes. Given a revision, such as v0.3.0, it counts that
# code instead, with the tests as they are here: both are then measured the
# same way, by the same compiler. Fails when the tests do not build there.
set -eu
cd "$(dirname "$0")/.."
if [ $# -gt 0 ]; then
    # In a target folder of its own: cargo mixes up two copies sharing one.
    tree="target/allocations/$1"
    mkdir -p "$tree"
    git archive "$1" | tar -x -C "$tree"
    cp -R tests "$tree/"
    cd "$tree"
    export CARGO_TARGET_DIR="$PWD/target"
fi
case "$(uname)" in
Darwin) system=macOS ;;
Linux) system=Linux ;;
*) system=Windows ;;
esac
cargo test --locked --release --test allocations --no-run >&2
# A count over its budget fails the test but is still a count.
output=$(cargo test --locked --release --test allocations -- --nocapture) || true
# With one test thread, the name of the test comes first on the line.
counts=$(printf '%s\n' "$output" | sed -nE \
    "s/^(test .* \.\.\. )?(.+): ([0-9]+) times, ([0-9]+) bytes\$/$system,\2,\3,\4/p")
[ -n "$counts" ] || { echo "nothing was counted" >&2; exit 1; }
printf '%s\n' "$counts" | sort
