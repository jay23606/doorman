#!/bin/sh
# Start the app many times, four at once and with every processor kept
# busy, and fail when a start does not get its picker up. A start that
# hangs once in thousands on a quiet machine hangs a few times in a hundred
# this way: the load stretches the moment in which two threads can end up
# waiting for each other. 600 starts miss a hang that one start in a
# hundred has about once in 400 runs. Needs weston and gdbus.
#
# Usage: scripts/start-under-load.sh [STARTS]
set -eu
cd "$(dirname "$0")/.."
starts=${1:-600}
cargo build --release --locked
busy=
for _ in $(seq "$(nproc)"); do
    (while :; do :; done) &
    busy="$busy $!"
done
trap 'kill $busy' EXIT
# One hidden display for them all, and a D-Bus session for each.
seq "$starts" |
    scripts/headless.sh xargs -P 4 -n 1 dbus-run-session -- scripts/picker-comes-up.sh
echo "$starts starts, each with its picker up"
