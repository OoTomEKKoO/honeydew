#!/bin/bash
# run-tests.sh <seconds> <filter>...: runs the unit tests built last whose names hold a filter, and prints the failures.
# All output: target/fork/run-<first filter>.txt. Several groups may run at once.
cd "$(dirname "$0")/../.." || exit 1
mkdir -p target/fork
seconds=$1
shift
tests=$(ls -t target/debug/deps/honeydew-* | grep -v '\.' | head -1)
out="target/fork/run-${1//[^a-zA-Z0-9_]/_}.txt"
timeout "$seconds" "$tests" "$@" >"$out" 2>&1
code=$?
grep -a "^test .*FAILED\|panicked at\|test result" -A4 "$out" | grep -v "\.\.\. ok" | cut -c1-500 | head -70
echo "EXIT $code"
