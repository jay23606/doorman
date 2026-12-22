#!/bin/sh
# Add this commit's allocation counts to allocations.csv on the measurements
# branch, which holds nothing else, and push it. The argument is a file of
# lines from scripts/count-allocations.sh. CI runs this on main.
set -eu
counts=$(realpath "$1")
cd "$(dirname "$0")/.."
commit=$(git rev-parse HEAD)
date=$(TZ=UTC git log -1 --date=format-local:%Y-%m-%dT%H:%M:%SZ --format=%cd)
tree=$(mktemp -d)
trap 'git worktree remove --force "$tree"' EXIT
git worktree add --quiet --detach "$tree"

# Start from the branch as GitHub has it, or from nothing the first time.
take_latest() {
    if git ls-remote --exit-code --heads origin measurements >/dev/null; then
        # In the worktree, as each has a FETCH_HEAD of its own.
        git -C "$tree" fetch --quiet origin measurements
        git -C "$tree" checkout --quiet --detach FETCH_HEAD
    else
        git -C "$tree" checkout --quiet --orphan first-measurement
        git -C "$tree" rm -rfq .
        echo "date,commit,system,step,times,bytes" >"$tree/allocations.csv"
    fi
}

# Two merges close together both push; the one that loses starts over.
for _ in 1 2 3 4 5; do
    take_latest
    if grep -q ",$commit," "$tree/allocations.csv"; then
        echo "already recorded"
        exit 0
    fi
    sed "s/^/$date,$commit,/" "$counts" >>"$tree/allocations.csv"
    git -C "$tree" add allocations.csv
    git -C "$tree" commit --quiet -m "Count allocations at $commit"
    git -C "$tree" push --quiet origin HEAD:refs/heads/measurements && exit 0
done
echo "could not push the counts" >&2
exit 1
