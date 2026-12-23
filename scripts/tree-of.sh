#!/bin/sh
# Put a revision's code, such as v0.3.0's, in a folder under target/ with
# the tests and examples as they are here, and print the folder. Both
# versions can then be measured the same way, by the same compiler.
set -eu
cd "$(dirname "$0")/.."
# A name git does not know would leave the folder with no code of its own,
# and cargo would then build the code around it: this repository's.
commit=$(git rev-parse --verify --quiet "$1^{commit}") || {
    echo "no revision is called $1" >&2
    exit 1
}
tree="$PWD/target/counts/$1"
mkdir -p "$tree"
git archive "$commit" | tar -x -C "$tree"
cp -R tests examples "$tree/"
echo "$tree"
