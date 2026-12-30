"""Where the tests of the last classic-tests.sh run failed, the most frequent places first (argument: how many)."""
import collections, re, sys
text = open("target/fork/classic.txt", errors="replace").read()
found = re.finditer(r"thread '([^']+)' \(\d+\) panicked at (\S+):\n(.{0,70})", text)
places = collections.defaultdict(list)
for m in found:
    places[(m[2], m[3][:60])].append(m[1].split("::", 2)[-1][:70])
for (place, what), tests in sorted(places.items(), key=lambda p: -len(p[1]))[: int((sys.argv + [15])[1])]:
    print(len(tests), place, "|", what, "|", tests[0])
