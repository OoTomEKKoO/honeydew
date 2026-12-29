#!/bin/bash
# Formats the code and builds the library's unit tests. The compiler's errors go to stdout, all of it to target/fork/build.txt.
# Takes one to three minutes: run it in the background and wait for the line `EXIT`.
cd "$(dirname "$0")/../.." || exit 1
mkdir -p target/fork
cargo fmt
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 cargo test --lib --no-run >target/fork/build.txt 2>&1
code=$?
grep -a -A14 "^\(error\|warning\)" target/fork/build.txt | head -60
echo "EXIT $code"
exit $code
