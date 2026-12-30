"""One picture of the screens on which tests of the last classic-tests.sh run missed something (arguments: the place, and from which one on)."""
import os, re, sys
from PIL import Image, ImageDraw
text = open("target/fork/classic.txt", errors="replace").read()
shots = []
for m in re.finditer(r"thread '([^']+)' \(\d+\) panicked at (\S+):\n", text):
    path = "target/preview/missing_" + m[1].replace("::", "_") + ".png"
    if sys.argv[1] in m[2] and os.path.exists(path):
        shots.append((m[1].split("::")[-1], path))
if len(sys.argv) > 2:
    shots = shots[int(sys.argv[2]):][:12]
step = max(1, len(shots) // 12)
sheet = Image.new("RGB", (1650, 1100))
for k, (name, path) in enumerate(shots[::step][:12]):
    shot = Image.open(path).convert("RGB")
    shot.thumbnail((545, 260))
    at = (k % 3 * 275, k // 3 * 275)
    sheet.paste(shot, (at[0], at[1] + 14))
    ImageDraw.Draw(sheet).text(at, name[:88], fill="white")
sheet.save("target/preview/classic_look.png")
print(len(shots))
