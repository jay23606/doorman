#!/bin/sh
# Add this commit's counts to KIND.csv on the measurements branch, which
# holds nothing else, and push it. CI runs this on main. Lines the file
# already has are left alone, so a system that could not be counted the
# first time is added when its job is run again.
#
# Usage: scripts/record-counts.sh KIND FILE
# KIND is allocations or instructions, and FILE has lines from
# scripts/count-KIND.sh.
set -eu
kind=$1
counts=$(realpath "$2")
case "$kind" in
allocations) units=times,bytes ;;
instructions) units=instructions ;;
*) echo "no kind of count is called $kind" >&2; exit 1 ;;
esac
header="date,commit,system,step,$units,compiler"
cd "$(dirname "$0")/.."
commit=$(git rev-parse HEAD)
date=$(TZ=UTC git log -1 --date=format-local:%Y-%m-%dT%H:%M:%SZ --format=%cd)
tree=$(mktemp -d)
file="$tree/$kind.csv"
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
    fi
    [ -f "$file" ] || echo "$header" >"$file"
    # A file begun before a column was added gets today's header. Its older
    # lines stay as they are, without that column.
    sed "1s/^date,.*/$header/" "$file" >"$file.new"
    mv "$file.new" "$file"
}

# This commit's lines, less those of a system and step the file already has.
missing() {
    while IFS=, read -r system step rest; do
        grep -qF ",$commit,$system,$step," "$file" ||
            echo "$date,$commit,$system,$step,$rest"
    done <"$counts"
}

# Two merges close together both push; the one that loses starts over.
for _ in 1 2 3 4 5; do
    take_latest
    new=$(missing)
    [ -n "$new" ] || { echo "already recorded"; exit 0; }
    printf '%s\n' "$new" >>"$file"
    git -C "$tree" add "$kind.csv"
    git -C "$tree" commit --quiet -m "Count $kind at $commit"
    git -C "$tree" push --quiet origin HEAD:refs/heads/measurements && exit 0
done
echo "could not push the counts" >&2
exit 1
