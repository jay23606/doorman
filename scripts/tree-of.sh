#!/bin/sh
# Put a revision's code, such as v0.3.0's, in a folder under target/ with
# the tests and examples as they are here, and print the folder. Both
# versions can then be measured the same way, by the same compiler.
set -eu
cd "$(dirname "$0")/.."
tree="$PWD/target/counts/$1"
mkdir -p "$tree"
git archive "$1" | tar -x -C "$tree"
cp -R tests examples "$tree/"
echo "$tree"
