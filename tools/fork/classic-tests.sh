#!/bin/bash
# The tests that still measure the classic layout (src/ui/classic_tests.txt), run with the app's real look; the ones that
# pass leave the list. Arguments: parts of the names to try (none: all). What fails is in target/fork/classic.txt.
cd "$(dirname "$0")/../.." || exit 1
list=src/ui/classic_tests.txt
tried=target/fork/classic-tried
if [ $# -gt 0 ]; then grep -F "$(printf '%s\n' "$@")" "$list"; else cat "$list"; fi >"$tried"
HONEYDEW_NO_CLASSIC=1 xargs -a "$tried" timeout ${SECONDS_MAX:-85} "$(tools/fork/test-program.sh)" --exact >target/fork/classic.txt 2>&1
sed -n 's/^test \(.*\) \.\.\. ok$/\1/p' target/fork/classic.txt >target/fork/classic-ok
grep -vxFf target/fork/classic-ok "$list" >"$list.new"
mv "$list.new" "$list"
echo "tried $(wc -l <"$tried"), passed $(wc -l <target/fork/classic-ok), left $(wc -l <"$list")"
