"""The second round for the next build: OTT, DROPS and SPACE. neu5.py <folder> <sounds>: drafts, by numpy, not by the app.
`sounds` holds the wav files of round 2. First `neu5.py <folder> <sounds> twice`, then `klang7 <sounds> liste5.txt` for today's."""
import sys
import wave

import numpy as np
from scipy import signal as sg

R, S = 48000, 4992
out, src = sys.argv[1].rstrip('/') + '/', sys.argv[2].rstrip('/') + '/'
db = lambda v: 10 ** (v / 20)


def load(name):
    w = wave.open(f'{src}{name}.wav')
    x = np.frombuffer(w.readframes(w.getnframes()), {2: '<i2', 4: '<i4'}[w.getsampwidth()]).astype(float)
    return x.reshape(-1, w.getnchannels())[:, [0, -1]] / 2 ** (8 * w.getsampwidth() - 1)


def put(name, x):
    np.asarray(x).astype(np.float32).tofile(f'{out}{name}.st')


def split(x, f):
    lo, hi = (sg.butter(2, f, k, fs=R, output='sos') for k in ('low', 'high'))
    twice = lambda s, x: sg.sosfilt(s, sg.sosfilt(s, x, axis=0), axis=0)
    return twice(lo, x), twice(hi, x)


def ott(x, depth=0.7, warm=0.0, quick=1.0):
    """Loudness, not peaks: the power of a band over a time of its own, and a knock is let through before it is pressed.
    What is pressed down comes back as gain behind it, so that the whole gets thicker instead of quieter."""
    low, rest = split(x, 100)
    mid, high = split(rest, 2500)
    # Rise and fall, ms; the lines, dB; what every band gets back.
    bands = [(low, 34, 210, -34, -40, 9.5), (mid, 18, 150, -31, -41, 6.5), (high, 9, 95, -36, -42, 10.0)]
    y = np.zeros_like(x)
    for band, up, down, top, bottom, back in bands:
        p = (band ** 2).mean(1)
        a, b = np.exp(-1 / (up * quick * R / 1000)), np.exp(-1 / (down * R / 1000))
        level, e = np.empty(len(p)), 0.0
        for i, v in enumerate(p.tolist()):
            c = a if v > e else b
            e = v + c * (e - v)
            level[i] = e
        L = 10 * np.log10(level + 1e-9)
        # Round corners at both lines; the quiet is lifted four to one, and what is nearly silent is left alone.
        soft = lambda d: np.where(d <= -3, 0, np.where(d >= 3, d, (d + 3) ** 2 / 12))
        lift = np.minimum(0.76 * soft(bottom - L), 30) * np.clip((L + 78) / 18, 0, 1)
        # The lift comes slowly and goes at once, or the first knock after a rest would come lifted.
        slow, now = np.exp(-1 / (0.06 * R)), 0.0
        lifted = np.empty(len(lift))
        # A knock is known at once by its peak.
        peak = 20 * np.log10(np.abs(band).max(1) + 1e-6)
        for i, (v, p_) in enumerate(zip(lift.tolist(), peak.tolist())):
            v = min(v, max(0.0, bottom + 6 - p_)) if p_ > bottom + 6 else v
            now = v if v < now else v + slow * (now - v)
            lifted[i] = now
        g = -0.97 * soft(L - top) + lifted
        part = band * db(depth * (g + back))[:, None]
        if warm:
            k = 1 + warm * (2.2 if up > 30 else 1.2 if up > 10 else 0.5)
            big = sg.resample_poly(part, 4, 1, axis=0)
            part = sg.resample_poly(np.tanh(k * big + 0.1) - np.tanh(0.1), 1, 4, axis=0) / k
        y += part
    # Never over the top, and round where it gets there.
    return np.tanh(y * 0.9) / 0.9


def bent(x, h):
    """Through the answer `h(f)`, with room for its end."""
    n = len(x) + 4 * R
    f = np.fft.rfftfreq(n, 1 / R)
    return np.fft.irfft(np.fft.rfft(x, n, axis=0) * h(np.maximum(f, 1.0))[:, None], n, axis=0)[:len(x)]


def fall(f, at, many):
    """`many` plain all-passes at `at`: every pitch comes later the lower it is. One long fall from top to bottom."""
    s = 1j * np.tan(np.pi * np.minimum(f, 0.4999 * R) / R) / np.tan(np.pi * at / R)
    return ((1 - s) / (1 + s)) ** many


def drops(x, at, many, back=0.0, gap=0.0):
    """The fall, and it comes round again."""
    def h(f):
        d = fall(f, at, many) * np.exp(-2j * np.pi * f * gap)
        return d * (1 - back ** 2) / (1 - back * d) if back else d
    return bent(x, h)


def space(x, longest, back, seconds, seed=3):
    """Every band of the sound comes back for itself, on sixteenths, wide, and rings."""
    g, N, H = np.random.default_rng(seed), 4096, 1024
    x = np.concatenate([x, np.zeros((R, 2))])
    f, _, Z = sg.stft(x, R, nperseg=N, noverlap=N - H, axis=0)
    A = np.abs(Z).transpose(0, 2, 1)
    edges = np.geomspace(90, 14000, 15)
    band = np.digitize(f, edges)
    late = 1 + g.permutation(16) % longest
    stay = np.exp(-6.9 * H / R / seconds)
    held, past, B = np.zeros(A[:, 0].shape), [np.zeros(A[:, 0].shape)] * 400, np.zeros_like(A)
    frames = np.round(late * S / H).astype(int)
    side = g.uniform(0.15, 0.85, 16)[band]
    for t in range(A.shape[1]):
        echo = np.zeros_like(held)
        for b in range(16):
            echo[band == b] = past[-frames[b]][band == b]
        past.append(A[:, t] + back * echo)
        held = np.maximum(held * stay, echo)
        B[:, t] = held
    B *= np.stack([np.sqrt(1 - side), np.sqrt(side)], 1)[:, None]
    _, y = sg.istft((B * np.exp(2j * np.pi * g.uniform(size=B.shape))).transpose(0, 2, 1), R, nperseg=N, noverlap=N - H, freq_axis=0, time_axis=2)
    y = np.pad(y.T[:len(x)], ((0, max(0, len(x) - y.shape[1])), (0, 0)))
    # As much of it as of the sound itself.
    return x + y * np.sqrt((x ** 2).mean() / (y ** 2).mean())


def again(f, x):
    """What a loop gives from its second time round on, when everything has settled."""
    return f(np.concatenate([x, x]))[len(x):]


def twice():
    """The same for the app: each sound twice in a file, for liste5.txt; what it renders is cut in `settled`."""
    for name in ('mix', 'lead', 'pad', 'drums'):
        with wave.open(f'{src}{name}.wav') as w:
            how, data = w.getparams(), w.readframes(w.getnframes())
        with wave.open(f'{src}{name}_twice.wav', 'wb') as w:
            w.setparams(how), w.writeframes(data * 2)


def settled():
    for name in ('o_mix', 'o_lead', 'o_pad', 'd_drums', 'd_lead'):
        x = np.fromfile(f'{src}{name}_o.st', np.float32).reshape(-1, 2)
        put(f'{name}_o', x[len(x) // 2:])


if __name__ == '__main__' and sys.argv[3:] == ['twice']:
    twice()
elif __name__ == '__main__':
    settled()
    for name in ('mix', 'lead', 'pad'):
        x = load(name)
        put(f'o_{name}_dry', x)
        for k, warm, quick in (('punch', 0.0, 0.5), ('fat', 0.9, 0.2)):
            y = again(lambda x: ott(x * 2, 0.7, warm, quick), x)
            put(f'o_{name}_{k}', y)
            print(name, k, 'peak', round(float(np.abs(y).max()), 2), 'rms', *(round(float(20 * np.log10(np.sqrt((v ** 2).mean()))), 1) for v in (x, y)))
    for name in ('drums', 'lead'):
        x = load(name)
        put(f'd_{name}_dry', x)
        put(f'd_{name}_long', again(lambda x: drops(x, 420, 90), x))
        put(f'd_{name}_back', again(lambda x: drops(x, 700, 60, 0.8, 0.02), x))
    x = load('stab')
    x = np.concatenate([x, np.zeros((2 * R, 2))])
    put('s_new', space(x, 6, 0.55, 1.2))
