#!/bin/bash
# Runs every unit test of the library (about five minutes on four cores), from a copy of the program, so that the code can
# be built on meanwhile. Run it in the background; target/fork/all.txt ends with `EXIT`. A test that failed here and was
# mended since: run it again alone with run-tests.sh.
cd "$(dirname "$0")/../.." || exit 1
mkdir -p target/fork
tests=target/fork/lib-tests
cp -f "$(tools/fork/test-program.sh)" "$tests"
timeout 3600 "$tests" >target/fork/all.txt 2>&1
code=$?
echo "EXIT $code" >>target/fork/all.txt
grep -a "FAILED\|^test result\|^EXIT" target/fork/all.txt
exit $code
