#!/bin/bash
# run.sh names…: builds the unit tests and runs those whose names hold one of the parts
cd "$(git rev-parse --show-toplevel)"
mkdir -p target/fork
tools/fork/build-tests.sh > target/fork/b.txt 2>&1; grep -A12 "^error\|^warning\|EXIT" target/fork/b.txt | head -60
for t in "$@"; do $(tools/fork/test-program.sh) $t 2>&1 | grep -a "panicked at\|^test result" -A4 | grep -v "BACKTR\|^--\|^$\|^wrote" | cut -c1-300; done
