"""The "new" side of the listening page: drafts of ideas for the sound, by numpy, not by the app.

    neu.py prep <folder>    the texture and the wavetables that examples/klang6.rs plays
    neu.py new <folder>     the drafts (after klang6; needs ladder.c built as <folder>/ladder.so)

Everything is ours: no sound or wave of another maker is in it.
"""
import ctypes
import sys
import wave

import numpy as np
from scipy import signal as sg

R, STEP = 48000, 4992
# Where seven voices begin: always the same, not at one place (a knock), nor evenly round the turn, where the first
# partial cancels. Of many throws the one whose first eight partials are nearest to seven voices by chance, on each side.
PHASES = [0.986, 0.856, 0.305, 0.0, 0.232, 0.821, 0.231]
LEAD = [53, 53, 65, 53, 56, 53, 65, 54, 53, 53, 60, 53, 58, 56, 54, 53]
what, F = sys.argv[1], sys.argv[2].rstrip('/') + '/'
rng = np.random.default_rng(7)
hz = lambda key: 440 * 2 ** ((np.asarray(key, float) - 69) / 12)


def put(name, x):
    x = np.asarray(x)
    if x.ndim == 1:
        x = np.stack([x, x], 1)
    x.astype(np.float32).tofile(f'{F}{name}.st')


def get(name):
    return np.fromfile(f'{F}{name}.st', np.float32).reshape(-1, 2).astype(float)


def spectrum_table(amps, phases):
    """Frames of 1024 points out of amplitudes and phases of the partials 1.."""
    s = np.zeros((len(amps), 513), complex)
    n = min(amps.shape[1], 510)
    s[:, 1:n + 1] = amps[:, :n] * np.exp(1j * phases[:, :n])
    x = np.fft.irfft(s, 1024)
    return x / np.sqrt((x ** 2).mean(1, keepdims=True)) * 0.3


def dice(wild, seed):
    """Four pictures of one family, blended by their spectrum, from dull to bright, the first partial always alike."""
    g = np.random.default_rng(seed)
    h = np.arange(1, 401)
    base = h ** -g.uniform(0.45, 0.95)
    tooth = 1 - g.uniform(0, 0.9) * (h % g.integers(2, 6) == 0)
    phase = g.uniform(-np.pi, np.pi, 400) * (1.0 if wild else 0.35)
    pics = []
    for k in range(4):
        a = base * tooth * np.exp(-h / (14 * 3.6 ** k))
        for _ in range(3 if wild else 2):
            a += g.uniform(0.1, 0.6 if wild else 0.35) * np.exp(-0.5 * ((h - g.uniform(2, 8 * 2.4 ** k)) / g.uniform(0.6, 1 + 2 * k)) ** 2)
        if wild:
            a *= np.exp(g.normal(0, 1.3, 400)) * (g.uniform(size=400) < 0.55)
            a[0] = max(a[0], 0.35)
        pics.append(a)
    pics.sort(key=lambda a: (a * h).sum() / a.sum())
    way = np.linspace(0, 3, 32)
    amps = np.array([np.exp([np.interp(w, range(4), c) for c in np.log(np.array(pics).T + 1e-5)]) for w in way])
    turn = np.outer(way, (np.sqrt(h) - 1) * (0.9 if wild else 0.2))
    p = phase + turn
    p[:, 0] = -np.pi / 2
    return spectrum_table(amps, p)


def bent(kind):
    """A saw whose partials are pulled apart, pushed up, or smeared."""
    h = np.arange(1, 121)
    amps, g = np.zeros((32, 400)), np.random.default_rng(3)
    wild = np.exp(g.normal(0, 1.6, 400))
    for k in range(32):
        t = k / 31
        to = [h ** (1 + 0.55 * t), h + 22 * t * (h > 1), h * 1.0][kind]
        for a, x in zip(1 / h, to):
            i = int(x)
            if i < 399:
                amps[k, i - 1] += a * (1 - x + i)
                amps[k, i] += a * (x - i)
        if kind == 2:
            wide = 0.5 + 2 * t
            blur = np.exp(-np.arange(-60, 61) ** 2 / (2 * wide ** 2))
            amps[k] = np.convolve(amps[k] * wild ** (1.6 * t), blur / blur.sum(), 'same')
        amps[k, 0] = max(amps[k, 0], 0.4)
    return spectrum_table(amps, np.full((32, 400), -np.pi / 2))


def texture():
    """Six seconds that never stand still: a deep FM tone, a moving band of noise and small bells, each side its own."""
    n = 6 * R
    t = np.arange(n) / R
    out = []
    for c in (0, 1):
        g = np.random.default_rng(20 + c)
        f = 130.813 * (1 + 0.0015 * np.sin(2 * np.pi * (0.31 + 0.1 * c) * t))
        p = 2 * np.pi * np.cumsum(f) / R
        deep = 2.5 + 2.2 * np.sin(2 * np.pi * 0.43 * t + c) + 1.2 * np.sin(2 * np.pi * 1.7 * t)
        x = 0.4 * np.sin(p + deep * np.sin(2 * p + 0.5 * np.sin(5 * p)))
        noise = g.normal(size=n)
        for lo, hi, slow in ((700, 1400, 0.6), (2200, 4800, 1.1), (6000, 11000, 2.3)):
            band = sg.sosfilt(sg.butter(2, [lo, hi], 'band', fs=R, output='sos'), noise)
            x += 0.35 * band * (0.5 + 0.5 * np.sin(2 * np.pi * slow * t + 2 * c + lo)) ** 2
        for _ in range(46):
            at, k = int(g.integers(0, n - R)), g.integers(3, 40)
            m = np.arange(R // 2) / R
            x[at:at + R // 2] += 0.16 * np.sin(2 * np.pi * 130.813 * k * 1.003 * m) * np.exp(-m * 14)
        out.append(0.5 * x / np.abs(x).max() + 0.25 * np.tanh(2 * x))
    return np.stack(out, 1)


def wav(name, x):
    with wave.open(f'{F}{name}.wav', 'wb') as w:
        w.setnchannels(x.shape[1]), w.setsampwidth(2), w.setframerate(R)
        w.writeframes((np.clip(x, -1, 1) * 32000).astype('<i2').tobytes())


# --- the osc -----------------------------------------------------------------------------------------------------------

OS = 8


def limited(frames, f0):
    """`frames` with the partials that fit under 20 kHz at `f0`, at 4096 points."""
    s = np.fft.rfft(frames, axis=1)
    top = max(1, int(20000 / f0))
    full = np.zeros((len(frames), 2049), complex)
    k = min(top + 1, s.shape[1])
    full[:, :k] = s[:, :k] * 4096 / frames.shape[1]
    return np.fft.irfft(full, 4096)


def read(frames, phase, pos):
    p = (phase % 1) * 4096
    i = p.astype(int)
    f, i = p - i, i % 4096
    q = np.clip(pos, 0, 1) * (len(frames) - 1)
    a = np.minimum(q.astype(int), max(len(frames) - 2, 0))
    m, b = q - a, np.minimum(a + 1, len(frames) - 1)
    j = (i + 1) % 4096
    return (1 - m) * (frames[a, i] * (1 - f) + frames[a, j] * f) + m * (frames[b, i] * (1 - f) + frames[b, j] * f)


def tone(key, n, table, pos=0.0, mod=None, mpos=0.0, ratio=1.0, amount=0.0, start=0.0, cents=0.0, msync=1.0, ring=0.0):
    """One voice. The modulator's phase is the carrier's own times the ratio: nothing can drift, every hit is the same."""
    f0 = hz(key) * 2 ** (cents / 1200)
    t = np.arange(n * OS) / (R * OS)
    env = lambda v: np.broadcast_to(v(t) if callable(v) else v, t.shape)
    p = f0 * t
    out = p + start
    y = 1.0
    if mod is not None:
        m = read(limited(mod, f0 * ratio * 2), ((p * ratio) % 1) * msync, env(mpos))
        out = out + env(amount) * m
        y = 1 - ring + ring * m * 2
    x = read(limited(table, f0), out, env(pos)) * y
    return sg.resample_poly(x, 1, OS)


def pluck(n, decay=0.21, attack=0.0008, gate=0.8):
    t = np.arange(n) / R
    e = np.minimum(t / attack, 1) * np.exp(-t / decay * 2.2)
    return e * np.clip((n * gate / R + 0.012 - t) / 0.012, 0, 1)


def line(keys, make, step=STEP, ring=0):
    out = np.zeros((step * len(keys) + ring, 2))
    seen = {}
    for k, key in enumerate(keys):
        if key:
            if key not in seen:
                x = np.asarray(make(key))
                seen[key] = np.stack([x, x], 1) if x.ndim == 1 else x
            x = seen[key]
            m = min(len(x), len(out) - k * step)
            out[k * step:k * step + m] += x[:m]
    return out


H = np.arange(1, 400)
SINE = spectrum_table(np.array([[1.0]]), np.array([[-np.pi / 2]]))
SAW = spectrum_table(np.array([1 / H]), np.full((1, 399), -np.pi / 2))
SAW = SAW / 1.0


def saw(key, n, table=SAW, **more):
    return tone(key, n, table, **more)


# --- the filter --------------------------------------------------------------------------------------------------------

def ladder(x, cut, reso, drive=1.0, fat=0.0, soft=1.0):
    lib = ctypes.CDLL(F + 'ladder.so').ladder
    up = sg.resample_poly(x, 4, 1).astype(float)
    c = np.interp(np.arange(len(up)) / 4, np.arange(len(cut)), cut).astype(float)
    y = np.zeros(len(up))
    d = ctypes.POINTER(ctypes.c_double)
    lib(up.ctypes.data_as(d), c.ctypes.data_as(d), y.ctypes.data_as(d), len(up), *map(ctypes.c_double, (4.0 * R, reso, drive, fat, soft)))
    return sg.resample_poly(y, 1, 4)


def fall(n, low, octaves, secs, bend=5.0):
    t = np.arange(n) / R / secs
    e = np.where(t < 1, (np.exp(-bend * t) - np.exp(-bend)) / (1 - np.exp(-bend)), 0)
    return np.minimum(low * 2 ** (octaves * e), 20000)


# --- grains and spectra ------------------------------------------------------------------------------------------------

def grains(tex, n, rate, place, long, pitch, gain=None):
    """Grains that begin between the samples; `rate` a second, `long` in their spacings, `pitch` a ratio."""
    out = np.zeros((n + R, 2))
    at, k = 0.0, 0
    while at < n:
        t = at / R
        r, l, p = (v(t) if callable(v) else v for v in (rate, long, pitch))
        size = l * R / r
        i = np.arange(int(np.ceil(at)), int(at + size))
        w = 0.5 - 0.5 * np.cos(2 * np.pi * (i - at) / size)
        src = place(t) * R + (i - at) * p
        for c in (0, 1):
            out[i, c] += w * np.interp(src, np.arange(len(tex)), tex[:, c])
        at += R / r
        k += 1
    return out[:n]


def enhance(x, much):
    """Three bands pressed, each on its own, then a warm bend."""
    bands = [sg.sosfilt(sg.butter(2, 180, 'low', fs=R, output='sos'), x, axis=0)]
    bands.append(sg.sosfilt(sg.butter(2, [180, 2800], 'band', fs=R, output='sos'), x, axis=0))
    bands.append(sg.sosfilt(sg.butter(2, 2800, 'high', fs=R, output='sos'), x, axis=0))
    y = 0
    for b, to in zip(bands, (0.2, 0.2, 0.11)):
        level = np.sqrt(sg.lfilter([1 - 0.9996], [1, -0.9996], (b ** 2).mean(1)) + 1e-7)
        y = y + b * (np.clip(to / level, 0.25, 6) ** (0.75 * much))[:, None]
    return np.tanh(1.8 * y + 0.12) - np.tanh(0.12)


def frozen(tex, n, size, alive, place, calm=0.06, seed=1):
    """SPECTRAL standing at `place` seconds: the loudness of each band goes on as the sound's own does around there."""
    hop = size // 4
    win = np.sqrt(sg.get_window('hann', size))
    g = np.random.default_rng(seed)
    out = np.zeros((n + 2 * size, 2))
    seen = np.arange(-int(0.35 * R), int(0.35 * R), hop) + int(place * R)
    for c in (0, 1):
        mags = np.array([np.abs(np.fft.rfft(win * tex[a:a + size, c])) for a in seen])
        here = np.fft.rfft(win * tex[int(place * R):int(place * R) + size, c])
        nxt = np.fft.rfft(win * tex[int(place * R) + hop:int(place * R) + hop + size, c])
        turn = np.angle(nxt * np.conj(here))
        phase = np.angle(here)
        mean = np.sqrt((mags ** 2).mean(0))
        # The bins around a partial turn with it, by as much as it does.
        if size > 1024:
            tops = np.flatnonzero((mean[2:-2] > mean[1:-3]) & (mean[2:-2] >= mean[3:-1]) & (mean[2:-2] > mean[:-4]) & (mean[2:-2] > mean[4:])) + 2
            near = tops[np.abs(np.arange(len(mean))[:, None] - tops[None]).argmin(1)]
            turn = turn[near] % (2 * np.pi)
        # Each band walks on its own through the 0.7 seconds around the place.
        width = max(1, size // 128)
        many = len(mean) // width + 1
        walk = g.uniform(0, len(seen), many)
        pace = g.normal(0, 0.55, many)
        for k in range(n // hop):
            walk += pace
            pace = 0.97 * pace + 0.13 * g.normal(0, 1, many)
            tri = np.abs((walk % (2 * len(seen) - 2)) - (len(seen) - 1))
            pick = np.interp(np.arange(len(mean)) / width, np.arange(many), tri)
            i = np.minimum(pick.astype(int), len(seen) - 2)
            b = np.arange(len(mean))
            live = mags[i, b] * (1 - pick + i) + mags[i + 1, b] * (pick - i)
            m = mean * (1 - alive) + live * alive
            # The bins around a partial turn as one, or it breaks up.
            loose = np.interp(np.arange(len(mean)) / width, np.arange(many), g.normal(size=many))
            phase = phase + turn + alive * calm * loose
            y = np.fft.irfft(m * np.exp(1j * phase), size) * win
            out[k * hop:k * hop + size, c] += 0.5 * y
    return out[:n]


def smear(tex, n, size=2048):
    """Each band dies away on its own and comes back later: RELEASE and DELAY per band."""
    hop = size // 4
    win = np.sqrt(sg.get_window('hann', size))
    g = np.random.default_rng(5)
    x = np.zeros((n + size, 2))
    # A short knock of the sound each beat, as a loop would have.
    for b in range(0, n, 4 * STEP):
        m = min(2 * STEP, n - b)
        at = int((0.4 + 1.1 * (b // STEP % 8) / 4) * R)
        x[b:b + m] += tex[at:at + m] * np.exp(-np.arange(m) / 2600)[:, None]
    dry, out = x[:n].copy(), np.zeros((n + size, 2))
    bins = size // 2 + 1
    late = (np.interp(np.arange(bins), np.linspace(0, bins, 40), g.uniform(2, 60, 40))).astype(int)
    for c in (0, 1):
        spec = np.array([np.fft.rfft(win * x[a:a + size, c]) for a in range(0, n, hop)])
        held = np.zeros(bins)
        for k in range(len(spec)):
            old = np.where(k - late >= 0, np.abs(spec[np.maximum(k - late, 0), np.arange(bins)]), 0)
            held = np.maximum(held * 0.955, np.maximum(np.abs(spec[k]) * 0.6, old))
            ph = g.uniform(0, 2 * np.pi, bins)
            y = np.fft.irfft(0.7 * held * np.exp(1j * ph) + spec[k], size) * win
            out[k * hop:k * hop + size, c] += (0.5 * y)[:len(out) - k * hop]
    return dry, out[:n]


def kick(n=int(0.3 * R)):
    t = np.arange(n) / R
    p = 47 * t + (230 * 0.018 * (1 - np.exp(-t / 0.018))) + (2200 * 0.0016 * (1 - np.exp(-t / 0.0016)))
    return np.tanh(1.5 * np.sin(2 * np.pi * p)) * np.exp(-t / 0.13) * np.clip((n - np.arange(n)) / 1500, 0, 1)


def hat(n=3600):
    x = np.random.default_rng(2).normal(size=n) * np.exp(-np.arange(n) / 700)
    return sg.sosfilt(sg.butter(4, 7500, 'high', fs=R, output='sos'), x)


def prep():
    tex = texture()
    wav('tex', tex), wav('texl', tex[:, :1]), wav('texr', tex[:, 1:])
    for name, all_ in (('dice', [dice(False, s) for s in (2, 5, 8, 13, 21)]), ('wild', [dice(True, s) for s in (3, 4, 9, 16, 25)]), ('bent', [bent(k) for k in range(3)])):
        np.concatenate(all_).astype(np.float32).tofile(f'{F}{name}.tab')


def new():
    tex = texture()
    twice = LEAD * 2
    n = STEP + 600
    e = pluck(n)
    drop = lambda top, low, secs: (lambda t: low + (top - low) * np.exp(-t / secs))
    # A saw that rises as it modulates pushes the partials up; one that falls takes them away.
    rise = -SAW
    put('fmsaw_new', line(twice, lambda k: e * tone(k, n, SINE, mod=rise, amount=0.48)))
    tab = dice(False, 5)
    put('fmtab_new', line(twice, lambda k: e * tone(k, n, SINE, mod=tab, mpos=drop(1, 0.1, 0.05), amount=drop(1.1, 0.35, 0.06))))
    put('fmtab_alt', line(twice, lambda k: e * tone(k, n, tab, pos=drop(0.7, 0.0, 0.08), mod=dice(True, 9), mpos=drop(0.9, 0.2, 0.04), ratio=2, amount=drop(0.8, 0.2, 0.05))))
    sync = lambda k, s: e * tone(k, n, SINE, mod=SINE, msync=s, amount=drop(1.3, 0.5, 0.07))
    out = np.zeros((STEP * 32 + n, 2))
    for i, k in enumerate(twice):
        out[i * STEP:i * STEP + n] += sync(k, 1.2 + 2.6 * (0.5 - 0.5 * np.cos(2 * np.pi * i / 32)))[:, None]
    put('fmsync_new', out)
    put('ring_new', line(twice, lambda k: e * tone(k, n, SAW, mod=SINE, ratio=3.5, amount=drop(0.5, 0.05, 0.05), ring=0.8)))
    # Seven voices, each with a modulator of its own that is tied to it, and a place in the turn of its own.
    def many(k):
        x = np.zeros((n, 2))
        for i in range(7):
            o = i / 3 - 1
            v = e * tone(k, n, SINE, mod=SINE, amount=1.9, cents=12 * o, start=PHASES[i])
            pan = o * (-1) ** i
            x += 0.4 * np.stack([v * min(1, 1 - pan), v * min(1, 1 + pan)], 1)
        return x
    put('fmuni_new', line(twice, many))
    # The whole saw.
    m = 2 * STEP + 600
    low = [29, 29, 41, 29, 32, 29, 41, 30]
    # Under the loudness of today's notes, so that nothing but the partials differs.
    x, heard = line(low, lambda k: saw(k, 2 * STEP), 2 * STEP), get('saw')
    for i, k in enumerate(low):
        turn, part = int(R / hz(k)), slice(i * 2 * STEP, (i + 1) * 2 * STEP)
        level = np.sqrt(sg.fftconvolve(heard[part, 0] ** 2, np.ones(turn) / turn, 'same').clip(0))
        x[part] *= level[:, None] * np.minimum(1, np.arange(2 * STEP) / 48)[:, None]
    put('saw_new', x)
    # The psy bass.
    bass = [0, 29, 29, 29] * 8
    b = STEP + 200
    amp = pluck(b, 0.26, 0.0006, 0.72)

    def deep(cut, octs, secs, reso, drive, fat, soft=1.0, bend=5.0, keys=bass, post=0.0):
        after = lambda x: x if not post else sg.resample_poly(np.tanh(post * sg.resample_poly(x, 4, 1) + 0.1) - np.tanh(0.1), 1, 4)
        return line(keys, lambda k: amp * after(ladder(2.2 * saw(k, b), fall(b, cut, octs, secs, bend), reso, drive, fat, soft)))

    put('psy_new', deep(160, 5.8, 0.1, 0.3, 1.5, 0.6, bend=3.2, post=1.6))
    put('fat_non', deep(130, 4.5, 0.075, 0.8, 0.25, 0.0, 0.3))
    put('fat_new', deep(130, 4.5, 0.075, 0.8, 0.25, 0.8, 0.3))
    put('sat_new', deep(330, 3, 0.12, 0.45, 2.6, 0.6, post=1.4))
    put('range_new', deep(24, 9.7, 0.10, 0.35, 1.4, 0.7, bend=2.6, post=1.4))
    acid = [29, 29, 41, 32, 29, 44, 41, 30, 29, 41, 29, 53, 41, 32, 30, 41] * 2
    put('acid_new', deep(110, 4.8, 0.13, 0.93, 1.9, 0.45, keys=acid, post=2.0))
    # Grains.
    place = lambda t: 1.8 + 0.1 * t
    s = 5 * R
    put('enh_old', get('gran_new')), put('enh_new', enhance(get('gran_new') * 0.9, 1.0))
    keys, st = [48, 48, 55, 48, 51, 53, 48, 46], 3 * STEP
    tuned = lambda k: grains(tex, st, float(hz(k)), lambda t: 1.8 + 0.12 * t, 2.5, 1.0) * np.clip((st - np.arange(st)) / 900, 0, 1)[:, None] * np.minimum(np.arange(st) / 60, 1)[:, None]
    put('tone_new', line(keys, tuned, st))
    put('formant_new', grains(tex, s, 65.4 * 2, lambda t: 1.8 + 0.02 * t, 2.0, lambda t: 2 ** (1.6 * np.sin(2 * np.pi * 0.3 * t))))
    # Spectra.
    put('spec_new', frozen(tex, s, 4096, 0.85, 1.8))
    put('rough_new', frozen(tex, s, 256, 0.9, 1.8, calm=0.5))
    dry, wet = smear(tex, 5 * R)
    put('smear_old', dry), put('smear_new', wet)
    # The loudest chord.
    c = get('chord')
    put('clip_old', np.clip(c, -1, 1))
    peak = np.abs(c).max(1)
    hold = np.lib.stride_tricks.sliding_window_view(np.pad(peak, (0, 143)), 144).max(1)
    need = np.minimum(1, 0.94 / np.maximum(hold, 1e-6))
    ease = need.copy()
    for i in range(1, len(ease)):
        ease[i] = min(need[i], ease[i - 1] + (1 - ease[i - 1]) * 0.00025)
    w = np.hanning(144)
    ease = np.convolve(np.pad(ease, (143, 0), 'edge'), w / w.sum(), 'valid')
    put('clip_new', c * ease[:len(c), None])



def loud(x):
    """How loud it is to the ear: the K filter of the broadcast rules, over everything."""
    y = sg.lfilter([1.53512486, -2.69169619, 1.19839281], [1, -1.69065929, 0.73248077], x, axis=0)
    y = sg.lfilter([1, -2, 1], [1, -1.99004745, 0.99007225], y, axis=0)
    return 10 * np.log10((y ** 2).mean() * 2 + 1e-12)


def loop():
    """A bar of everything twice: the same kick and hats under both."""
    n = 32 * STEP
    drums = np.zeros((n + 20000, 2))
    for b in range(0, 32, 4):
        for x, at, g in ((kick(), b * STEP, 0.75), (hat(), (b + 2) * STEP, 0.32)):
            drums[at:at + len(x)] += g * x[:, None]
    for name, parts in (('old', (('psy', -14), ('fmtab', -19), ('uni_old', -24))), ('new', (('psy_new', -14), ('fmtab_new', -19), ('uni_new', -24)))):
        y = drums[:n].copy()
        for part, to in parts:
            x = get(part)[:n]
            x = np.pad(x, ((0, n - len(x)), (0, 0)))
            y += x * 10 ** ((to - loud(x)) / 20)
        put('loop_' + name, y)


if __name__ == '__main__':
    {'prep': prep, 'new': new, 'loop': loop}[what]()
