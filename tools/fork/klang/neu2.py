"""The second listening page: neu2.py src|new <folder>. `src` makes the sounds that go in, `new` the drafts, after
`klang7 <folder> liste2.txt` has rendered today's. Needs ladder.so and kerne.so there. All of it is ours."""
import ctypes
import sys
from pathlib import Path

exec((Path(__file__).parent / 'neu.py').read_text().split("if __name__")[0])
S = STEP
C = ctypes.POINTER(ctypes.c_double)
T = lambda n: np.arange(n) / R
osc = lambda f, n, p=0.0: np.sin(2 * np.pi * (f * T(n) + p))
db = lambda v: 10 ** (v / 20)


def cc(name, x, *more):
    lib = ctypes.CDLL(F + 'kerne.so')
    y, keep, out = np.zeros(len(x)), [], []
    arr = lambda v: np.ascontiguousarray(np.broadcast_to(v, len(x)), float)
    put_ = lambda v: (keep.append(v), v.ctypes.data_as(C))[1]
    out = [put_(arr(x))]
    for m in more:
        out += [put_(y), len(x)] if m is None else [put_(arr(m[0]))] if isinstance(m, list) else [ctypes.c_int(m) if isinstance(m, int) else ctypes.c_double(m)]
    getattr(lib, name)(*out)
    return y


def over(f, x, k=4):
    """`f` at `k` times the rate."""
    return sg.resample_poly(f(sg.resample_poly(x, k, 1, axis=0)), 1, k, axis=0)


wide = lambda v, k=4: np.interp(np.arange(len(v) * k) / k, np.arange(len(v)), v)
svf = lambda x, f, mode=0.0, damp=1.0, drive=1.0: sg.resample_poly(cc('svf', sg.resample_poly(x, 4, 1), [wide(np.broadcast_to(f, len(x)))], [wide(np.broadcast_to(mode, len(x)))], None, 4.0 * R, float(damp), float(drive)), 1, 4)
ring = lambda x, length, back, low=1.0, high=0.0, drive=0.0: cc('loop', x, [length], None, float(back), float(low), float(high), float(drive))
phase = lambda x, f, stages, back: cc('phaser', x, [f], None, float(R), int(stages), float(back))
filt = lambda x, f, kind='low', n=2: sg.sosfilt(sg.butter(n, f, kind, fs=R, output='sos'), x, axis=0)
two = lambda f, x: np.stack([f(x[:, 0], 0), f(x[:, 1], 1)], 1)
follow = lambda x, up, down: _follow(np.abs(x), np.exp(-1 / (up * R)), np.exp(-1 / (down * R)))


def _follow(x, a, b):
    # Rises quick, falls slow: the larger of two smoothers is near enough.
    q = sg.lfilter([1 - a], [1, -a], x)
    s = sg.lfilter([1 - b], [1, -b], x)
    return np.maximum(q, s * 1.0)


def noise(n, seed):
    return np.random.default_rng(seed).normal(size=n)


def like(old, dry, wet):
    """`wet` beside `dry`, as loud against it as today's room is against its own."""
    n = min(len(old), len(dry), len(wet))
    old, dry, wet = old[:n], dry[:n], wet[:n]
    g = (old * dry).sum() / (dry ** 2).sum()
    rest = np.sqrt(((old - g * dry) ** 2).mean()) / max(abs(g), 1e-3)
    return dry + wet * rest / np.sqrt((wet ** 2).mean())


def conv(x, ir):
    return np.stack([sg.fftconvolve(x[:, c], ir[:, c])[:len(x)] for c in (0, 1)], 1)


def tail(secs, seed, bands=((60, 1.1), (250, 1.0), (1000, 0.85), (3500, 0.55), (9000, 0.25)), build=0.004, late=0.0):
    """A room's end out of noise: every band dies in its own time, the first milliseconds grow dense."""
    n = int((secs * 1.15 + late) * R)
    t, out = T(n), []
    for c in (0, 1):
        x, y = noise(n, seed + c), 0
        edges = [30] + [np.sqrt(a[0] * b[0]) for a, b in zip(bands, bands[1:])] + [17000]
        for (_, part), lo, hi in zip(bands, edges, edges[1:]):
            y = y + filt(x, [lo, hi], 'band', 1) * np.exp(-6.9 * t / (secs * part))
        out.append(np.pad(y * (1 - np.exp(-t / build)), (int(late * R), 0))[:n])
    return np.stack(out, 1)


def early(walls, seed, dull=6000):
    """The first echoes of a room of so many metres, each side its own."""
    g, out = np.random.default_rng(seed), np.zeros((int(0.12 * R), 2))
    for c in (0, 1):
        for m in walls:
            for k in range(1, 4):
                at = int((m * k * g.uniform(0.9, 1.12)) / 343 * R)
                if at < len(out):
                    out[at, c] += 0.75 ** k * g.choice([-1, 1]) / (1 + m * k / 12)
    return filt(out, dull, 'low', 1)


def env(n, at, dec, curve=1.0):
    t = T(n)
    return np.minimum(t / at, 1) * np.exp(-(t / dec) ** curve)


def pad_to(x, n):
    x = x if x.ndim == 2 else np.stack([x, x], 1)
    return np.pad(x[:n], ((0, max(0, n - len(x))), (0, 0)))


# --- what goes in --------------------------------------------------------------------------------------------------------

def hit(name):
    x = np.fromfile(f'{F}{name}.f32', np.float32).astype(float)
    return sg.resample_poly(x, 160, 147)


def place(rows, n=32 * S, extra=0):
    out = np.zeros((n + extra, 2))
    for x, steps, g in rows:
        x = x if x.ndim == 2 else np.stack([x, x], 1)
        for s in steps:
            a = int(s * S)
            m = min(len(x), len(out) - a)
            out[a:a + m] += g * x[:m]
    return out


BEAT = lambda k, s, h, o: ((k, [0, 4, 8, 11, 12, 16, 20, 24, 27, 28], 0.8), (s, [4, 12, 20, 28], 0.6), (h, [i for i in range(32) if i % 4 != 2], 0.22), (o, [2, 6, 10, 14, 18, 22, 26, 30], 0.25))


def chord(keys, n, cut=(5000, 600, 0.12), seed=0):
    g, out = np.random.default_rng(seed), np.zeros((n, 2))
    for k in keys:
        for c in (0, 1):
            for d in (-8, 0, 7):
                out[:, c] += tone(k, n, SAW, start=g.uniform(), cents=d + g.uniform(-2, 2))
    f = cut[1] + (cut[0] - cut[1]) * np.exp(-T(n) / cut[2])
    return two(lambda x, c: svf(x, f, damp=1.1), out) / (3 * len(keys)) ** 0.5


def src():
    save = lambda name, x: (put('src_' + name, x), wav(name, pad_to(x, len(x))))
    norm = lambda x, p=0.6: x * p / np.abs(x).max()
    kit = [hit(f'Foundry_{p}') for p in ('Kick', 'Snare', 'Closed_Hat', 'Open_Hat')]
    save('drums', norm(place(BEAT(*kit))))
    save('snare', norm(place([(hit('Foundry_Snare'), [0, 8, 14, 16, 24], 1)], extra=12 * S)))
    st = chord([53, 56, 60, 65], 3 * S) * env(3 * S, 0.001, 0.13)[:, None]
    save('stab', norm(place([(st, [0, 6, 16, 19, 22], 1)], extra=12 * S)))
    save('one', norm(place([(st, [0, 12], 1)], extra=14 * S)))
    save('pad', norm(np.concatenate([chord(k, 16 * S, (2600, 1500, 0.4), i) * np.minimum(1, np.minimum(T(16 * S) / 0.03, (16 * S / R - T(16 * S)) / 0.03))[:, None] for i, k in enumerate(([41, 53, 56, 60], [37, 53, 56, 61], [44, 51, 60, 63]))]), 0.5))
    lead = line(LEAD * 2, lambda k: pluck(S + 600, 0.2) * svf(saw(k, S + 600) + 0.5 * saw(k, S + 600, cents=9), fall(S + 600, 700, 3.2, 0.09), damp=0.7))
    save('lead', norm(lead))
    save('bass', norm(get('psy_new')))
    long = [29, 0, 29, 32, 0, 29, 36, 34]
    save('sine', norm(line(long * 2, lambda k: pluck(2 * S, 0.5, 0.002, 0.95) * tone(k + 12, 2 * S, SINE), 2 * S)))
    save('sub', norm(line(long * 2, lambda k: pluck(2 * S, 0.6, 0.004, 0.95) * tone(k, 2 * S, SINE), 2 * S)))
    save('sawlong', norm(np.concatenate([tone(k, 8 * S, SAW) for k in (41, 44, 36, 41)]), 0.5))
    save('noise', norm(noise(32 * S, 9) * 1.0, 0.5))
    # A voice of our own: pulses through moving formants.
    n = 5 * R
    f = 118 * (1 + 0.02 * osc(5.2, n)) * 2 ** (np.interp(T(n), [0, 0.8, 0.9, 1.9, 2.0, 3.1, 3.2, 5], [0, 2, 5, 3, 7, 5, 0, -2]) / 12)
    p = np.cumsum(f) / R
    buzz = np.diff(((p % 1) - 0.5) ** 3 * 8, prepend=0) * 6 + 0.02 * noise(n, 4)
    vow = np.array([[730, 1090, 2440], [270, 2290, 3010], [300, 870, 2240], [530, 1840, 2480], [570, 840, 2410], [270, 2290, 3010]])
    y = 0
    for k in range(3):
        y = y + svf(buzz, np.interp(T(n), np.linspace(0, 5, 11), np.repeat(vow[:, k], 2)[:11]), 1.0, 0.09) * (1, 0.6, 0.35)[k]
    gate = np.interp(T(n) % 0.832, [0, 0.02, 0.6, 0.72, 0.832], [0, 1, 0.9, 0, 0])
    save('voice', norm(y * gate))
    save('tex', texture())
    save('mix', norm(get('loop_new')[:32 * S], 0.7))
    save('both', norm(pad_to(lead, 32 * S) * 0.45 + pad_to(get('src_bass'), 32 * S) * 0.9))
    wav('m_wide_src', norm(pad_to(lead, 32 * S) + pad_to(get('src_pad'), 32 * S) * 0.7))


# --- the drafts ----------------------------------------------------------------------------------------------------------

def new():
    s = lambda name: get('src_' + name)
    drums, lead, bass, pad, stab = map(s, ('drums', 'lead', 'bass', 'pad', 'stab'))
    n32 = 32 * S
    tex, voice = s('tex'), s('voice')
    both = s('both')

    # DISTORTION
    def tube(x, c):
        sag = 1 / (1 + 1.6 * follow(x, 0.004, 0.09))
        y = over(lambda v: np.tanh(2.6 * v + 0.35) - np.tanh(0.35), filt(x, 40, 'high', 1) * 1.6 * sag)
        y = filt(y, 25, 'high', 1)
        return filt(over(lambda v: np.where(v > 0, np.tanh(1.5 * v), np.tanh(2.4 * v) / 1.4), y), 11000, 'low', 1)
    put('d_tube', two(tube, both))

    def punch(x, c):
        quick, slow = follow(x, 0.0006, 0.012), follow(x, 0.02, 0.09)
        clean = np.clip((quick / (slow + 1e-4) - 1.6) / 2.5, 0, 1)
        clean = sg.lfilter([0.02], [1, -0.98], clean)
        return over(lambda v: np.clip(6 * v, -1, 1), x) * 0.55 * (1 - clean) + 1.7 * x * clean
    put('d_punch', two(punch, drums))

    def fuzz(x, c):
        e = follow(x, 0.002, 0.06)
        # A starved transistor lets only the tops through: what gets quiet sputters and tears.
        th = 0.22 * np.abs(x).max()
        starve = e / (e.max() + 1e-9)
        y = over(lambda v: np.tanh(14 * np.sign(v) * np.maximum(0, np.abs(v) - th)), x)
        y = y - sg.lfilter([0.002], [1, -0.998], y)
        return (y - 0.6 * filt(y, [450, 1100], 'band', 1)) * np.clip(starve * 3, 0, 1)
    put('d_fuzz', two(lambda x, c: filt(fuzz(x, c), 6500, 'low', 1), lead))

    def fold(x, c):
        e = 1 + 7 * (0.5 - 0.5 * np.cos(2 * np.pi * T(len(x)) / (16 * S / R)))
        def f(v):
            g, y = wide(e, 8), 0
            for k, a in enumerate((1.0, 0.75, 0.5, 0.33)):
                y = y + a * np.sin(np.pi / 2 * np.clip(v * g - 1.6 * k, -2, 2) + 0.25)
            return y - 2.58 * np.sin(0.25)
        return filt(over(f, x * 1.6, 8), 20, 'high', 1)
    put('d_fold', two(fold, s('sine')))

    def bits(x, key):
        # The sample rate sings: it stands in a fixed ratio to the key, so that what folds back is in tune.
        f = hz(key) * 16
        t = np.arange(len(x)) * f / R
        hold = np.interp(np.floor(t) / f * R, np.arange(len(x)), x)
        return np.round(hold * 10) / 10
    y = np.zeros((n32, 2))
    for i, k in enumerate(LEAD * 2):
        y[i * S:(i + 1) * S] = bits(pad_to(lead, n32)[i * S:(i + 1) * S, 0], k)[:, None]
    put('d_bits', y)

    box = np.zeros(2048)
    for f, a, d in ((95, 0.25, 0.009), (210, 0.25, 0.005), (480, 0.3, 0.003), (1350, 0.8, 0.0022), (2600, 1.4, 0.0016), (3700, 1.4, 0.0012)):
        box += a * np.sin(2 * np.pi * f * T(2048) + f) * np.exp(-T(2048) / d)
    box = filt(np.concatenate([[1.2], box[1:]]), 6800, 'low', 2)
    def amp(x, c):
        y = over(lambda v: np.tanh(9 * v + 0.2) - np.tanh(0.2), filt(x, 120, 'high', 1) + 0.6 * filt(x, [600, 2500], 'band', 1))
        y = over(np.tanh, 1.8 * (y - 0.35 * filt(y, [350, 700], 'band', 1)))
        return sg.fftconvolve(y, box)[:len(x)]
    put('d_amp', filt(two(amp, lead), 70, 'high'))

    def glue(x, c):
        head = x + 0.45 * filt(x, [45, 110], 'band', 1)
        top = filt(head, 5000, 'high', 1)
        e = follow(top, 0.001, 0.05)
        y = head - top + top / (1 + 7 * e)
        return over(lambda v: np.tanh(1.7 * v + 0.05) - np.tanh(0.05), y * 1.2)
    put('d_glue', two(glue, s('mix')))

    def howl(x, c):
        m = len(x)
        key = np.repeat(hz(np.array(LEAD * 2) + 12), S)[:m]
        key = sg.lfilter([0.002], [1, -0.998], np.pad(key, (0, m - len(key)), 'edge') - key[0]) + key[0]
        return over(np.tanh, 2.2 * (x * 1.6 + 0.8 * ring(x * 1.5, R / key, 1.08, 0.5, 0.01, 1.3)))
    put('d_howl', two(howl, lead))

    # FILTER
    def comb(x, c):
        key = np.repeat([41, 48, 53, 60, 53, 56, 48, 41], 4 * S)
        glide = sg.lfilter([0.0006], [1, -0.9994], hz(key) - hz(41)) + hz(41)
        return ring(x * 0.6, (R / glide)[:len(x)] * (1 + 0.002 * c), 0.985, 0.45, 0.004, 0.9) + 0.25 * x
    put('f_comb', two(comb, drums))

    def vowel(x, c):
        tab = np.array([[700, 1150, 2600, 3300, 4200], [400, 2000, 2750, 3400, 4300], [280, 2250, 2950, 3500, 4400], [420, 800, 2500, 3200, 4100], [310, 700, 2400, 3100, 4000], [700, 1150, 2600, 3300, 4200]])
        w, y = np.linspace(0, 5, len(x)), 0
        w = np.floor(w) + np.clip((w % 1 - 0.35) / 0.4, 0, 1)
        for k, (g, bw) in enumerate(((1, 80), (0.7, 95), (0.45, 130), (0.28, 150), (0.15, 200))):
            f = np.interp(w, range(6), tab[:, k])
            y = y + g * svf(x, f, 1.0, bw / f.mean())
        return y
    put('f_vowel', two(vowel, s('sawlong')))
    slow = lambda n, lo, hi, secs, p=0.0: lo * (hi / lo) ** (0.5 - 0.5 * np.cos(2 * np.pi * (T(n) / secs + p)))
    put('f_phaser', two(lambda x, c: phase(x, slow(len(x), 160, 3800, 4.0, 0.12 * c), 8, 0.86), pad))

    g = np.random.default_rng(12)
    body = np.zeros((R, 2))
    for k in range(26):
        f, d = 174.6 * (1 + 0.93 * k) ** 1.16, 0.45 / (1 + 0.12 * k)
        for c in (0, 1):
            body[:, c] += np.sin(2 * np.pi * f * (1 + 0.0015 * c) * T(R) + g.uniform(0, 6)) * np.exp(-T(R) / d) * g.uniform(0.3, 1) / (1 + 0.02 * k)
    put('f_reso', conv(drums, body) * 0.006 + 0.6 * drums)
    sweep = lambda n, lo, hi: lo * (hi / lo) ** (0.5 + 0.5 * osc(R / (32 * S), n))
    put('f_high', two(lambda x, c: over(np.tanh, 1.6 * svf(x, sweep(len(x), 90, 5000), 2.0, 0.09, 1.6)), drums))

    def growl(x, c):
        m, y = len(x), []
        for k, a in enumerate((41, 44, 36, 41)):
            part = x[k * 8 * S:(k + 1) * 8 * S]
            f = 750 * 2 ** (1.7 * osc(hz(a) * 0.5, len(part)) * (0.55 + 0.45 * osc(3.6, len(part), 0.75)))
            y.append(svf(part, f, 0.8, 0.28, 2.2))
        return over(np.tanh, 1.5 * np.concatenate(y))
    put('f_growl', two(growl, s('sawlong')))
    put('f_morph', two(lambda x, c: svf(x, slow(len(x), 350, 1800, 16 * S / R), 1 - np.cos(2 * np.pi * T(len(x)) / (32 * S / R)), 0.22, 1.3), pad))

    # Twenty-eight all-passes at one place: the click of a drum turns into a drop.
    def drop(x, c):
        a = (np.tan(np.pi * 260 / R) - 1) / (np.tan(np.pi * 260 / R) + 1)
        w = 2 * np.pi * 320 / R
        al = np.sin(w) / 1.4
        y = x
        for _ in range(28):
            y = sg.lfilter([1 - al, -2 * np.cos(w), 1 + al], [1 + al, -2 * np.cos(w), 1 - al], y)
        return y
    put('f_drop', two(drop, drums))

    # ROOM
    room = lambda name, out, dry, wet: put(out, like(get(name), dry, wet))
    ir = np.zeros((int(0.6 * R), 2))
    e = early((2.4, 3.1, 4.3, 5.2), 3)
    ir[:len(e)] += e * 1.6
    t = tail(0.42, 11, late=0.012)
    ir[:min(len(ir), len(t))] += 0.16 * t[:len(ir)]
    room('r_room_o', 'r_room_n', drums, conv(drums, ir))
    sn, one = s('snare'), s('one')
    plate = tail(1.7, 31, ((60, 0.55), (250, 0.8), (1000, 1.0), (3500, 0.95), (9000, 0.6)), 0.0015)
    room('r_plate_o', 'r_plate_n', sn, conv(sn, plate))
    hall = conv(filt(stab, 90, 'high', 1), np.concatenate([early((9, 13, 17, 21), 6) * 0.5, np.zeros((1, 2))]))
    big = conv(stab, tail(3.2, 41, ((60, 0.9), (250, 1.1), (1000, 1.0), (3500, 0.6), (9000, 0.25)), 0.05, 0.028))
    drift = lambda x, c, deep, f: np.interp(np.arange(len(x)) - deep * (1 + osc(f, len(x), 0.25 * c)) * R / 1000, np.arange(len(x)), x)
    big = 0.6 * big + 0.4 * two(lambda x, c: drift(x, c, 1.4, 0.6), big[:, ::-1])
    room('r_hall_o', 'r_hall_n', stab, big + hall * 0.6)

    def blur(x, secs, seed):
        """Everything of the last seconds at once: many windows of it, their phases thrown."""
        size, out = 16384, np.zeros((len(x) + 32768, 2))
        w, g = np.hanning(size), np.random.default_rng(seed)
        for c in (0, 1):
            held = np.zeros(size // 2 + 1)
            for a in range(0, len(x), size // 4):
                now = np.abs(np.fft.rfft(w * np.pad(x[a:a + size, c], (0, max(0, size - len(x[a:a + size]))))))
                held = np.maximum(held * np.exp(-size / 4 / R / secs * 2.3), now)
                out[a:a + size, c] += w * np.fft.irfft(held * np.exp(2j * np.pi * g.uniform(size=len(held))), size)
        return np.pad(out, ((size // 2, 0), (0, 0)))[:len(x)]
    room('r_cloud_o', 'r_cloud_n', one, blur(one, 4.0, 2))
    up = lambda x: np.concatenate([grains(np.pad(x, ((0, 3 * R), (0, 0))), len(x), 24, lambda t: t, 3, 2.0)])
    base = conv(one, tail(4.5, 51, build=0.06))
    high = conv(up(base), tail(5.0, 61, build=0.1))
    top = conv(up(high), tail(5.0, 71, build=0.1))
    unit = lambda x: x / np.sqrt((x ** 2).mean())
    room('r_shim_o', 'r_shim_n', one, unit(base) + 1.0 * unit(filt(high, 7000)) + 0.6 * unit(filt(top, 8000)))
    dense = tail(6.0, 81, ((60, 0.5), (250, 1), (1000, 1), (3500, 1), (9000, 1)), 0.002)[:int(0.3 * R)]
    dense *= np.interp(T(len(dense)), [0, 0.02, 0.24, 0.27, 0.3], [0.7, 1, 0.75, 0.05, 0])[:, None]
    room('r_gate_o', 'r_gate_n', sn, two(lambda x, c: np.tanh(x / np.abs(x).max() * 2), conv(sn, dense)))
    spring = np.zeros((int(1.6 * R), 2))
    for c in (0, 1):
        for k, (d, a) in enumerate(((0.037, 1), (0.083, -0.75), (0.121, 0.55), (0.166, -0.45), (0.209, 0.35), (0.25, -0.28), (0.292, 0.2))):
            m = int((0.03 + 0.03 * k) * R)
            f0 = np.linspace(0, 1, m)
            chirp = np.sin(2 * np.pi * np.cumsum(4200 * f0 ** 0.6 + 80) / R) * np.exp(-1.5 * f0) * np.hanning(m)
            at = int(d * (1 + 0.06 * c) * R)
            spring[at:at + m, c] += a * chirp
    spring = spring + 0.05 * pad_to(filt(tail(1.2, 91), [150, 3800], 'band', 2), len(spring))
    room('r_spring_o', 'r_spring_n', stab, conv(stab, spring))

    dly = 3 * S
    def tape(x, c):
        wow = dly * (1 + 0.0022 * osc(0.7, len(x), 0.2 * c) + 0.0006 * osc(6.3, len(x)))
        return ring(x * 1.3, wow, 0.72, 0.28, 0.012, 1.5)
    room('e_tape_o', 'e_tape_n', one, two(tape, one))
    wet, x = 0, one
    def smear(x, c):
        # All-passes: they blur without making any pitch louder, so the echoes can only die away.
        for ms in (3.1, 7.3, 13.7, 23.9):
            d = int((ms + 0.37 * c) * R / 1000)
            x = sg.lfilter(np.r_[0.62, np.zeros(d - 1), 1], np.r_[1, np.zeros(d - 1), 0.62], x)
        return x
    for k in range(1, 15):
        x = filt(two(smear, np.pad(x, ((dly, 0), (0, 0)))[:len(one)]), 5200, 'low', 1)[:, ::-1]
        wet = wet + 0.74 ** k * x
    room('e_soft_o', 'e_soft_n', one, wet)

    # The room comes before the hit: each stab's own tail, turned round, into it.
    dry, back_ = np.concatenate([np.zeros((12 * S, 2)), one])[:len(one)], np.zeros_like(one)
    for at_, m in ((12 * S, 10 * S), (24 * S, 9 * S)):
        grown = conv(np.pad(one[:3 * S], ((0, m), (0, 0))), tail(m / R, 111))[:m][::-1]
        back_[at_ - m:at_] += grown / np.abs(grown).max() * 0.35
    put('r_back', dry + back_), put('r_back_o', dry)

    # GRANULAR
    def cloud(x, n, rate, seed, make, long=0.08):
        """Grains one by one: `make(t, g)` gives place, pitch, pan and a change of the grain itself."""
        g, out, t = np.random.default_rng(seed), np.zeros((n + 2 * R, 2)), 0.0
        while t < n / R:
            at_, ratio, pan, change = make(t, g)
            m = int((long(t) if callable(long) else long) * R)
            p = at_ * R + np.cumsum(np.broadcast_to(ratio, m)) if np.ndim(ratio) else at_ * R + np.arange(m) * ratio
            y = np.stack([np.interp(p, np.arange(len(x)), x[:, c]) for c in (0, 1)], 1) * np.hanning(m)[:, None]
            y = change(y, t, g) if change else y
            a = int(t * R)
            out[a:a + m] += y * np.array([min(1, 1 - pan), min(1, 1 + pan)])
            t += 1 / rate if not callable(rate) else 1 / rate(t)
        return out[:n]
    n5 = 5 * R
    def coloured(y, t, g):
        f = 300 * 2 ** g.uniform(0, 4.6)
        z = np.stack([svf(y[:, c], f, 1.0, 0.09) for c in (0, 1)], 1)
        return z * min(6, 0.12 / (np.sqrt((z ** 2).mean()) + 1e-4))
    put('g_filter', cloud(tex, n5, 26, 1, lambda t, g: (1.5 + 0.2 * t + g.uniform(0, 0.1), 1.0, g.uniform(-0.8, 0.8), coloured), 0.12))
    even = lambda y, t, g: y * min(14, 0.12 / (np.sqrt((y ** 2).mean()) + 1e-3))
    put('g_even', np.tanh(cloud(voice, n5, 45, 2, lambda t, g: (0.05 + 0.9 * t + g.uniform(0, 0.02), 1.0, g.uniform(-0.3, 0.3), even), 0.09)))
    raw = cloud(tex, n5, 9, 3, lambda t, g: (1 + 0.5 * t, 1.0, g.uniform(-0.7, 0.7), None), 0.07)
    put('g_back', raw + 0.9 * two(lambda x, c: ring(ring(x, (3300 + 500 * c) * (1 + 0.25 * T(len(x)) % 0.8), 0.86, 0.35, 0.01, 1.4), 1187 + 90 * c, 0.6, 0.5, 0.01, 1.2), raw))
    def dive(t, g):
        m = int(0.16 * R)
        return 1.2 + 0.3 * t + g.uniform(0, 0.2), 2 ** (np.linspace(1.6, -0.6, m) * g.choice([1, 1, -1])), g.uniform(-0.8, 0.8), None
    put('g_dive', cloud(tex, n5, 14, 4, dive, 0.16))
    starts = [i * S / R for i in range(32) if i % 2 == 0 or i in (11, 27)]
    snap = lambda y, t, g: y / np.hanning(len(y)).clip(1e-3)[:, None] * np.minimum(1, np.minimum(np.arange(len(y)) / 40, (len(y) - np.arange(len(y))) / 600))[:, None]
    put('g_hits', cloud(drums, 32 * S, lambda t: R / S * (2 if int(t * R / S) % 8 in (5, 7) else 1), 5, lambda t, g: (starts[g.integers(len(starts))], g.choice([1, 1, 1, 0.75, 1.5]), g.uniform(-0.4, 0.4), snap), 0.1))
    put('g_swarm', sum(cloud(tex, n5, 40, 60 + k, lambda t, g, k=k: (2.0 + 0.1 * t + g.uniform(0, 0.25), 2 ** (((k - 1.5) * 0.09 + (12 if k == 3 else 0) * 0) / 12), (-1, -0.35, 0.35, 1)[k], None), 0.22) for k in range(4)))
    m = 0.5 - 0.5 * np.cos(2 * np.pi * T(n5) / 5)
    mix2 = lambda t, g: t
    a = lambda t: 0.5 - 0.5 * np.cos(2 * np.pi * t / 5)
    ga = [cloud(q, n5, 60, 70, (lambda t, g, q=q, k=k: (0.4 + 0.75 * t + g.uniform(0, 0.03), 1.0, g.uniform(-0.5, 0.5), (lambda y, t, g, k=k: y * ((g.uniform() < a(t)) == bool(k))))), 0.07) for k, q in enumerate((voice, tex))]
    put('g_two', np.tanh(0.35 * (ga[0] / ga[0].std() + ga[1] / ga[1].std())))

    def paul(x, slow_, n, size=9600):
        out, g = np.zeros((n + size, 2)), np.random.default_rng(8)
        w = np.sqrt(np.hanning(size))
        for c in (0, 1):
            for k in range(0, n, size // 4):
                b = int(k / slow_ + 0.3 * R)
                f = np.fft.rfft(w * x[b:b + size, c])
                out[k:k + size, c] += w * np.fft.irfft(np.abs(f) * np.exp(2j * np.pi * g.uniform(size=len(f))), size)
        return out[:n]
    put('g_slow', paul(voice, 6.0, n5))

    # DRUMS
    def psykick():
        n = int(0.34 * R)
        t = T(n)
        f = 46 + 95 * np.exp(-t / 0.045) + 900 * np.exp(-t / 0.006) + 4200 * np.exp(-t / 0.0009)
        x = np.sin(2 * np.pi * np.cumsum(f) / R)
        x = over(lambda v: np.tanh(1.9 * v), x) * np.exp(-(t / 0.2) ** 2.4)
        return x + 0.12 * filt(noise(n, 1), 3500, 'high') * np.exp(-t / 0.0025)
    four = [0, 4, 8, 12, 16, 20, 24, 28]
    put('k_kick_o', place([(hit('Foundry_Kick'), four, 0.8)])), put('k_kick_n', place([(psykick(), four, 0.8)]))

    def clap():
        n = int(0.4 * R)
        t = T(n)
        b = np.sin(2 * np.pi * np.cumsum(185 + 120 * np.exp(-t / 0.012)) / R) * np.exp(-t / 0.055)
        w = np.stack([noise(n, 5 + c) for c in (0, 1)], 1)
        crack = filt(w, 2500, 'high') * np.exp(-t / 0.012)[:, None]
        wires = filt(w, [900, 9000], 'band') * (0.7 * np.exp(-t / 0.085) + 0.12 * np.exp(-t / 0.2))[:, None]
        return over(np.tanh, 1.6 * (0.9 * b[:, None] + 0.8 * crack + 0.75 * wires)) * np.minimum(1, (n - np.arange(n)) / (0.2 * R))[:, None]
    put('k_snare_o', place([(hit('Foundry_Snare'), [4, 12, 20, 28], 0.8)])), put('k_snare_n', place([(clap(), [4, 12, 20, 28], 0.6)]))

    def metal(dec, seed):
        n = int(max(0.12, dec * 5) * R)
        t, g, out = T(n), np.random.default_rng(seed), []
        for c in (0, 1):
            x = sum(np.sin(2 * np.pi * f * t + 5.5 * np.sin(2 * np.pi * f * r * t + g.uniform(0, 6)) + g.uniform(0, 6)) for f, r in ((2170, 1.42), (3390, 0.77), (4830, 1.31), (6210, 0.63)))
            x = 0.3 * x + 0.45 * noise(n, seed + 9 + c)
            out.append(filt(x, 5200 + 300 * c, 'high', 2) * np.exp(-t / dec) * (1 + 1.5 * np.exp(-t / 0.002)))
        return np.stack(out, 1)
    closed, opened = [i for i in range(32) if i % 4 != 2], [2, 6, 10, 14, 18, 22, 26, 30]
    put('k_hat_o', place([(hit('Foundry_Closed_Hat'), closed, 0.35), (hit('Foundry_Open_Hat'), opened, 0.4)]))
    # No two hits quite the same: length and loudness breathe.
    g = np.random.default_rng(4)
    put('k_hat_n', place([(metal(0.018 + 0.012 * g.uniform(), 40 + i % 5), [i], (0.3 if i % 4 else 0.42) * g.uniform(0.75, 1)) for i in closed] + [(metal(0.085, 60 + i), [i], 0.4) for i in opened]))
    def snapx(x, c):
        q, w = follow(x, 0.0004, 0.01), follow(x, 0.018, 0.12)
        g_ = np.clip((q + 1e-4) / (w + 1e-4), 0.7, 4) ** 1.0
        g_ = sg.lfilter([0.06], [1, -0.94], g_)
        return over(np.tanh, 1.1 * x * g_)
    put('k_punch', two(snapx, drums))
    def bus(x, c):
        m = follow(drums.mean(1), 0.012, 0.11)
        y = x * np.minimum(1, (0.09 / (m + 1e-5)) ** 0.7) * 3
        crushed = x * np.minimum(12, 0.16 / (follow(drums.mean(1), 0.0008, 0.05) + 1e-3))
        return over(np.tanh, 1.1 * y + 0.35 * crushed) + 0.25 * filt(x, [50, 95], 'band', 1)
    put('k_bus', two(bus, drums))

    # BASS AND STRINGS
    def reese(key, n):
        out = np.zeros((n, 2))
        for i, d in enumerate((-17, -6, 5, 16)):
            for c in (0, 1):
                out[:, c] += tone(key + 12, n, SAW, cents=d * (1 if c else -0.93), start=PHASES[i + c])
        out = filt(out, 130, 'high')
        out = two(lambda x, c: phase(svf(x, slow(n, 380, 1700, 1.66, 0.1 * c), 0.0, 0.5, 1.6), slow(n, 300, 1500, 2.3, 0.3 * c), 4, 0.5), out)
        return over(np.tanh, 1.5 * out) + 0.55 * tone(key + 12, n, SINE)[:, None]
    put('b_reese', np.concatenate([reese(k, 8 * S) for k in (29, 32, 24, 27)]))
    def pluckstring(key):
        n = 6 * S
        x = noise(n, key) * (T(n) < 1 / hz(key)) * 0.8
        x = filt(x, 5200, 'low', 1)
        p = R / hz(key)
        # Struck at a fifth of its length, two strings a hair apart, and the wood around them.
        x = x - np.interp(np.arange(n) - p / 5, np.arange(n), x)
        y = np.stack([ring(x, p * (1 + d) - 0.9, 0.9965, 0.62) for d in (0.0006, -0.0007)], 1)
        wood = sum(a * np.sin(2 * np.pi * f * T(3000)) * np.exp(-T(3000) / 0.012) for f, a in ((110, 1), (207, 0.8), (415, 0.5), (690, 0.3)))
        return filt(y + 0.12 * conv(y, np.stack([wood, wood], 1)), 60, 'high') * 0.2
    notes = [41, 48, 53, 56, 60, 56, 53, 48, 37, 44, 53, 56, 61, 56, 53, 44]
    put('b_string', place([(pluckstring(k), [2 * i], 0.5) for i, k in enumerate(notes)], extra=4 * S))
    sub = s('sub')
    def small(x, c):
        low = filt(x, 120)
        h = over(lambda v: np.tanh(3.5 * v + 0.7) - np.tanh(0.7), low / 0.6)
        return x + 0.5 * filt(filt(h, 110, 'high'), 900, 'low')
    put('b_small', two(small, sub))

    # LOUDNESS, MOTION, WIDTH
    def upward(x):
        edges, y = (0, 110, 500, 2300, 6500, 0), 0
        for lo, hi in zip(edges, edges[1:]):
            b = x if not lo else filt(x, lo, 'high', 2)
            b = b if not hi else filt(b, hi, 'low', 2)
            e = np.sqrt(sg.lfilter([0.0015], [1, -0.9985], (b ** 2).mean(1)) + 1e-9)
            goal = np.sqrt((b ** 2).mean()) * db({0: 0, 110: 0, 500: 3, 2300: 7, 6500: 6}[lo])
            # Quiet parts come up by half, loud ones go down by two thirds, never by more than 12 dB.
            g_ = np.where(e < goal, (goal / e) ** 0.5, (goal / e) ** 0.66)
            y = y + b * np.clip(g_, 0.25, 4)[:, None]
        return y
    gate = np.interp((T(len(pad)) * R / S) % 16, np.arange(0, 16.01, 0.25), np.repeat([1, 0.2, 0.6, 0.9, 0.1, 1, 0.3, 0.7, 1, 0.1, 0.8, 0.4, 1, 0.5, 0.2, 0.8, 1], 4)[:65])
    gate = sg.lfilter([0.004], [1, -0.996], gate)
    gated = two(lambda x, c: svf(x, 110 * 2 ** (6.0 * gate), 0.0, 0.45, 1.3), pad)
    put('m_gate', gated * (0.25 + 0.75 * gate)[:, None])
    def dim(x):
        m, out = x.mean(1), np.zeros_like(x)
        for k, (d, f) in enumerate(((7.1, 0.31), (11.3, 0.23), (14.9, 0.41), (18.7, 0.17))):
            y = np.interp(np.arange(len(m)) - (d + 1.3 * osc(f, len(m), k * 0.25)) * R / 1000, np.arange(len(m)), m)
            y = filt(y, 170, 'high', 1)
            out[:, k % 2] += 0.55 * y
            out[:, 1 - k % 2] -= 0.22 * y
        return x + out
    put('m_chorus', dim(pad))
    def flang(x, c):
        d = 4.2 * (0.5 - 0.5 * np.cos(2 * np.pi * (T(len(x)) / 6.6 + 0.03 * c))) * R / 1000
        # Both ways late: the sweep goes through nothing, where all cancels.
        return ring(x, d + 4, 0) - 0.92 * ring(x, 1.6 * R / 1000 + 4, 0)
    put('m_flang', two(flang, drums + 0.0))
    def widen(x):
        m, side = x.mean(1), 0
        y = m
        for f, q in ((210, 0.6), (520, 0.7), (1150, 0.7), (2600, 0.8), (5200, 0.8), (9000, 0.8)):
            w = 2 * np.pi * f / R
            al = np.sin(w) / (2 * q)
            y = sg.lfilter([1 - al, -2 * np.cos(w), 1 + al], [1 + al, -2 * np.cos(w), 1 - al], y)
        side = filt(y, 180, 'high') * 0.75
        return np.stack([m + side, m - side], 1)
    put('m_wide', widen(pad_to(lead, n32) + pad_to(pad, n32) * 0.7))
    def tapeold(x, c):
        n = len(x)
        r = np.random.default_rng(3)
        walk = sg.filtfilt(*sg.butter(1, 2.0, fs=R), r.normal(size=n)) * 260
        d = (4 + walk.clip(-3, 3) + 0.9 * osc(0.55, n) + 0.09 * osc(9.3, n)) * R / 1000
        y = np.interp(np.arange(n) - d, np.arange(n), x)
        drop = 1 - 0.55 * np.clip(sg.filtfilt(*sg.butter(1, 5.0, fs=R), noise(n, 6 + c)) * 60 - 0.55, 0, 1)
        y = over(lambda v: np.tanh(1.8 * v + 0.12) - np.tanh(0.12), y * drop)
        return filt(filt(y, 7800, 'low', 2), 60, 'high', 1) + 0.0022 * filt(noise(n, 8 + c), 900, 'high', 1)
    put('m_tape', two(tapeold, pad))
    # The voice bends the chord: 22 bands of one on the other.
    car = pad_to(np.concatenate([chord([41, 53, 56, 60, 65], 24 * S, (16000, 15000, 1), 5), chord([37, 53, 56, 61, 65], 26 * S, (16000, 15000, 1), 6)]), len(voice)) + 0.03 * noise(len(voice), 3)[:, None]
    v, y = voice.mean(1), 0
    for lo, hi in zip(np.geomspace(110, 9000, 23), np.geomspace(110, 9000, 23)[1:]):
        e = follow(filt(v, [lo, hi], 'band', 2), 0.003, 0.018)
        b = filt(car, [lo, hi], 'band', 2)
        y = y + b / np.sqrt((b ** 2).mean()) * e[:, None] * (lo / 110) ** 0.22
    put('x_voc', y)
    q = s('mix')
    air = filt(q, 3200, 'high', 2)
    put('x_air', q + 0.55 * filt(over(lambda v: np.tanh(5 * v + 0.3) - np.tanh(0.3), air), 7000, 'high', 2))
    y = upward(q) * 0.45 + q * 0.75
    y = filt(y, 28, 'high')
    m, sd = y.mean(1), filt((y[:, 0] - y[:, 1]) / 2, 130, 'high')
    y = np.stack([m + 1.25 * sd, m - 1.25 * sd], 1)
    y = over(lambda v: np.where(np.abs(v) < 0.5, v, np.sign(v) * (0.5 + 0.48 * np.tanh((np.abs(v) - 0.5) / 0.48))), y / np.abs(y).max() * 1.7)
    put('x_master', y)


if __name__ == '__main__':
    {'src': src, 'new': new}[what]()
