#!/bin/bash
# Which tests are gone since the list of the classic ones began, and which are new: every one that is gone needs its
# successor in the app's look, or a line in FORK_STATUS.md that says why its subject no longer exists.
cd "$(dirname "$0")/../.." || exit 1
base=$(git log --format=%h --diff-filter=A -- src/ui/classic_tests.txt | tail -1)
mkdir -p target/fork
git grep -hoE "fn [a-z0-9_]{12,}\(\)" "$base" -- src | sort -u >target/fork/fns-old
grep -rhoE "fn [a-z0-9_]{12,}\(\)" src | sort -u >target/fork/fns-new
echo "gone:"; comm -23 target/fork/fns-old target/fork/fns-new
echo "new:"; comm -13 target/fork/fns-old target/fork/fns-new
