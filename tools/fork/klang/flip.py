"""Drafts of more things FLIP may do to a slice, and of an FM whose lows stay: flip.py <folder with the dry loops> <out>.
By numpy, not by the app. A slice is an eighth, as the app would cut these loops."""
import sys
from pathlib import Path

import numpy as np

src, out = sys.argv[1].rstrip('/') + '/', sys.argv[2].rstrip('/') + '/'
sys.argv = ['x', 'none', out]
exec((Path(__file__).parent / 'neu.py').read_text().split('if __name__')[0])
OS = globals().get('OS', 8)
N = 2 * STEP


def ends(x, a=96, b=240):
    """Short fades, so that no cut clicks."""
    x = x.copy()
    a, b = min(a, len(x) // 2), min(b, len(x) // 2)
    x[:a] *= np.linspace(0, 1, a)[:, None]
    x[-b:] *= np.linspace(1, 0, b)[:, None]
    return x


def at(x, where):
    """`x` read at the places `where`, silence outside."""
    i = np.arange(len(x))
    return np.stack([np.interp(where, i, x[:, c], 0, 0) for c in (0, 1)], 1)


def fit(x, n):
    return np.concatenate([x[:n], np.zeros((max(0, n - len(x)), 2))])


def today(x):
    """What FLIP does already, gently: two pairs change places, one slice goes backwards, one repeats."""
    s = [x[k * N:(k + 1) * N].copy() for k in range(len(x) // N)]
    for a, b in ((3, 11), (6, 14)):
        if b < len(s):
            s[a], s[b] = s[b], s[a]
    s[5] = s[5][::-1]
    s[9] = np.concatenate([ends(s[9][:N // 2])] * 2)
    return [ends(v) for v in s]


# --- one slice, done to -----------------------------------------------------------------------------------------------

def stop(s, k):
    """The slice runs down like a tape that is stopped."""
    t = np.arange(N) / N
    where = np.cumsum(np.maximum(1 - t ** 1.5, 0))
    s[k] = ends(at(s[k], where), b=900)


def roll(s, k):
    """A roll that gathers pace: a half, a quarter, eighths, and comes up as it goes."""
    parts, left = [], 0
    for d, g in ((4, .6), (4, .7), (8, .75), (8, .82), (8, .9), (8, 1.0)):
        parts.append(ends(s[k][:N // d]) * g)
    s[k] = fit(np.concatenate(parts), N)


def half(s, k):
    """Half as fast over two slices: twice as long and an octave lower."""
    x = np.concatenate([s[k], s[(k + 1) % len(s)]])
    y = at(x, np.arange(2 * N) / 2)
    s[k] = y[:N]
    if k + 1 < len(s):
        s[k + 1] = ends(y[N - 96:2 * N - 96], a=2)


def hold(s, k):
    """The slice's first moment stands: its colour goes on under a soft fall, at its own pitch."""
    size = 4096
    x = fit(s[k], N)
    w = np.hanning(size)[:, None]
    mag = np.abs(np.fft.rfft(x[400:400 + size] * w, axis=0))
    r = np.random.default_rng(3)
    y = np.zeros((N + size, 2))
    for h in range(0, N, size // 8):
        ph = np.exp(2j * np.pi * r.random(mag.shape[0]))[:, None]
        y[h:h + size] += np.fft.irfft(mag * ph, size, axis=0) * w
    y = y[:N]
    level = lambda v: np.sqrt((v ** 2).mean()) + 1e-9
    y *= level(x[:size]) / level(y[:size * 2])
    fall_ = np.exp(-np.arange(N) / N * 1.6)[:, None]
    t = np.clip(np.arange(N) / 1800, 0, 1)[:, None]
    s[k] = ends(x * (1 - t) + 0.9 * y * fall_ * t, b=900)


def suck(s, k):
    """The slice's end is the next hit coming: backwards, swelling into it."""
    nxt = s[(k + 1) % len(s)]
    y = nxt[::-1] * (np.linspace(0, 1, N) ** 2)[:, None]
    keep = np.clip(np.linspace(1.6, 0, N), 0, 1)[:, None]
    s[k] = ends(s[k] * keep + 0.9 * y, b=96)


def throw(x, slices, ks):
    """Only this slice goes into an echo, each one darker, and the echoes give way to what plays."""
    wet = np.zeros_like(x)
    for k in ks:
        tap = slices[k].copy()
        for e in range(1, 5):
            tap = sg.lfilter(*sg.butter(1, [250, 5200 / e ** 0.5], 'band', fs=R), tap, axis=0)
            a = k * N + e * 3 * STEP // 2
            pan = np.array([1.0, 0.55] if e % 2 else [0.55, 1.0])
            for w in (a % len(x),):
                n = min(N, len(x) - w)
                wet[w:w + n] += 0.62 ** e * 1.15 * tap[:n] * pan
    p = np.abs(x).max(1)
    env = sg.lfilter([1 - np.exp(-1 / (0.03 * R))], [1, -np.exp(-1 / (0.03 * R))], p)
    duck = 1 / (1 + 2.5 * env / (env.max() + 1e-9))
    return x + wet * duck[:, None]


# --- the second round (2.1.): what plays with time and pitch, as he liked that best -----------------------------------

def ladder_(s, k):
    """Four repeats, each a step higher."""
    q = N // 4
    parts = [ends(at(s[k], np.arange(q) * 2 ** (p / 12))) for p in (0, 3, 7, 12)]
    s[k] = np.concatenate(parts)


def bounce(s, k):
    """Like a ball let go: the repeats come closer together and get quieter."""
    y, t, gap, g = np.zeros((N, 2)), 0, N * 0.36, 1.0
    while t < N - 300 and gap > 240:
        n = int(min(gap, N - t))
        y[t:t + n] += ends(s[k][:n]) * g
        t, gap, g = t + n, gap * 0.68, g * 0.84
    s[k] = y


def boomerang(s, k):
    """Forwards to its middle, and the same way back."""
    a = s[k][:N // 2]
    s[k] = ends(np.concatenate([a, a[::-1]]))


def spin(s, k):
    """Gets going from standing still, as a record does."""
    t = np.arange(N) / N
    speed = np.minimum((t / 0.62) ** 1.3, 1)
    s[k] = ends(at(s[k], np.cumsum(speed)))


def double(s, k):
    """Twice as fast, twice."""
    a = ends(at(s[k], np.arange(N // 2) * 2.0))
    s[k] = np.concatenate([a, a])


def micro(s, k):
    """Its place filled with the starts of four slices."""
    q = N // 4
    s[k] = np.concatenate([ends(s[j % len(s)][:q]) for j in (k, k + 5, k + 2, k + 7)])


def dive(s, k):
    """Stays in time and falls an octave on its way."""
    t = np.arange(N) / N
    s[k] = ends(at(s[k], np.cumsum(2 ** (-t ** 1.4))))


def triplet(s, k):
    """Three in the time of two."""
    n = 2 * N // 3
    y = np.concatenate([ends(s[j % len(s)][:n]) for j in (k, k, k + 1)])
    s[k] = y[:N]
    if k + 1 < len(s):
        s[k + 1] = y[N:2 * N]


def late(s, k):
    """A breath, then the slice a sixteenth late: what follows is cut short."""
    a = N // 2
    s[k] = np.concatenate([np.zeros((a, 2)), ends(s[k][:N - a])])


def scratch(s, k):
    """A hand on the record: forwards, back, forwards."""
    t = np.arange(N) / N
    knots = [(0, 0), (.22, .42), (.42, .08), (.58, .46), (.74, .14), (1, .62)]
    tx, px = zip(*knots)
    i = np.clip(np.searchsorted(tx, t, 'right') - 1, 0, len(tx) - 2)
    tx, px = np.array(tx), np.array(px)
    u = (t - tx[i]) / (tx[i + 1] - tx[i])
    u = u * u * (3 - 2 * u)
    s[k] = ends(at(s[k], (px[i] + (px[i + 1] - px[i]) * u) * N * 0.9))


SPOTS = {'stop': (stop, (7, 15)), 'roll': (roll, (7, 15)), 'half': (half, (6, 13)), 'hold': (hold, (4, 10)),
         'suck': (suck, (3, 11)), 'throw': (None, (4, 13)),
         'ladder': (ladder_, (6, 15)), 'bounce': (bounce, (3, 12)), 'boomerang': (boomerang, (4, 10)),
         'spin': (spin, (4, 12)), 'double': (double, (6, 14)), 'micro': (micro, (7, 15)), 'dive': (dive, (6, 14)),
         'triplet': (triplet, (6, 14)), 'late': (late, (4, 10)), 'scratch': (scratch, (5, 13))}
# Takes of several, each once.
TAKES = {'all': ('hold4 roll7 suck11 stop15', 13), 'best': ('suck3 roll7 suck11 stop15', None),
         'take1': ('boomerang4 ladder7 late10 stop15', None), 'take2': ('spin2 bounce7 double11 micro15', None)}
for name in ('d_drums', 'o_lead', 'o_pad', 'o_mix'):
    x = np.fromfile(f'{src}{name}_dry.st', np.float32).reshape(-1, 2).astype(float)[:16 * N]
    put(f'{name}_plain', x)
    base = today(x)
    put(f'{name}_now', np.concatenate(base))
    for fx, (do, ks) in SPOTS.items():
        s = [v.copy() for v in base]
        if do:
            for k in ks:
                do(s, k)
            y = np.concatenate([fit(v, N) for v in s])
        else:
            y = throw(np.concatenate(s), s, ks)
        put(f'{name}_{fx}', y)
    for take, (what_, echo) in TAKES.items():
        s = [v.copy() for v in base]
        for w in what_.split():
            fx = w.rstrip('0123456789')
            SPOTS[fx][0](s, int(w[len(fx):]))
        y = np.concatenate([fit(v, N) for v in s])
        put(f'{name}_{take}', throw(y, s, (echo,)) if echo else y)

# --- FM ---------------------------------------------------------------------------------------------------------------
KEYS = [29, 0, 29, 29, 0, 29, 32, 0, 29, 0, 29, 29, 0, 36, 34, 32]


def fm(ratio, amount, table, keep=0.0, warm=0.0):
    def make(key):
        n = int(1.6 * STEP)
        t = np.arange(n) / R
        x = tone(key, n, table, mod=SINE, ratio=ratio, amount=lambda t: amount * (0.35 + 0.65 * np.exp(-t / 0.07)), start=0.0)
        f0 = float(hz(key))
        if keep:
            # Nothing of the FM below its second partial: there the plain tone stands, always the same.
            x = sg.sosfiltfilt(sg.butter(2, 1.55 * f0, 'high', fs=R, output='sos'), x, padlen=0)
            x = 0.8 * x + keep * np.sin(2 * np.pi * f0 * t)
        if warm:
            up = sg.resample_poly(x * (1 + warm), 4, 1)
            x = sg.resample_poly(np.tanh(up + 0.15) - np.tanh(0.15), 1, 4)
            x = sg.sosfilt(sg.butter(1, 5200, fs=R, output='sos'), x)
        return x * pluck(n, 0.42, 0.001, 0.94)
    return line(KEYS, make)


for tag, ratio, amount, table in (('a', 1, 0.34, SINE), ('b', 2, 0.28, SINE), ('c', 1, 0.2, SAW)):
    put(f'fm_{tag}_now', fm(ratio, amount, table))
    put(f'fm_{tag}_low', fm(ratio, amount, table, keep=0.5))
    put(f'fm_{tag}_warm', fm(ratio, amount, table, keep=0.5, warm=1.6))
