#!/bin/bash
# Runs every unit test of the library in three processes at once (about 45 minutes on four cores), from a copy of the
# program, so that the code can be built on meanwhile. Run it in the background; target/fork/all-{0,1,2}.txt end with `EXIT`.
# A test that failed here and was mended since: run it again alone with run-tests.sh.
cd "$(dirname "$0")/../.." || exit 1
mkdir -p target/fork
tests=target/fork/lib-tests
cp -f "$(ls -t target/debug/deps/honeydew-* | grep -v '\.' | head -1)" "$tests"
"$tests" --list 2>/dev/null | sed -n 's/: test$//p' >target/fork/all
for part in 0 1 2; do
    awk "NR % 3 == $part" target/fork/all >"target/fork/part-$part"
    (
        xargs -a "target/fork/part-$part" timeout 5400 "$tests" --exact --test-threads 1 >"target/fork/all-$part.txt" 2>&1
        echo "EXIT $?" >>"target/fork/all-$part.txt"
    ) &
done
wait
grep -a "FAILED\|^EXIT" target/fork/all-?.txt
