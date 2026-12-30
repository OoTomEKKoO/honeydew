"""The third listening page, what the first left open: neu3.py new <folder>. Today's side: `klang6 <folder> three`."""
from pathlib import Path

exec((Path(__file__).parent / 'neu.py').read_text().split("if __name__")[0])
n, twice = STEP + 600, LEAD * 2
e = pluck(n)
t = np.arange(n) / R


def voices(k, start, cents, level, amount=1.9):
    """Seven voices; 3 is the one in the middle."""
    x = np.zeros((n, 2))
    for i in range(7):
        o = i / 3 - 1
        v = level(i) * e * tone(k, n, SINE, mod=SINE, amount=amount, cents=cents * o, start=start[i])
        pan = 0.9 * o * (-1) ** i
        x += 0.4 * np.stack([v * min(1, 1 - pan), v * min(1, 1 + pan)], 1)
    return x


# All strike at one place and only then drift apart: the hardest start.
put('uni3_one', line(twice, lambda k: voices(k, [0] * 7, 12, lambda i: 1.0)))
# The one in the middle strikes alone and loud; the sides come in under it and make it wide.
mid = 1.4 + 2.2 * np.exp(-t / 0.014)
come = 0.62 * (1 - np.exp(-t / 0.012))
put('uni3_mid', line(twice, lambda k: voices(k, PHASES, 9, lambda i: mid if i == 3 else come)))
