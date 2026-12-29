#!/bin/bash
# The path of the library's unit test program that build-tests.sh built last, as cargo named it.
cd "$(dirname "$0")/../.." || exit 1
sed -n 's/.*Executable unittests src\/lib.rs (\(.*\))$/\1/p' target/fork/build.txt | tail -1
