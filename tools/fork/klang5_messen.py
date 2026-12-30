# Measures what `examples/klang5.rs` rendered (needs numpy): klang5_messen.py <folder>/
import sys
import numpy as np
W = sys.argv[1]
F = np.fft.rfftfreq(2400, 1 / 48000)
E = np.geomspace(150, 9000, 13)
def colour(x):
    s = np.abs(np.fft.rfft(x * np.hanning(len(x)))) ** 2
    s /= s.sum()
    return 10 * np.log10([s[(F >= a) & (F < b)].sum() + 1e-4 for a, b in zip(E, E[1:])])
for n in ('poly', 'poly_overlap', 'mono', 'mono_overlap', 'mono_glide', 'fine', 'drift', 'unison'):
    row = []
    for fm in '01':
        x = np.fromfile(f'{W}{n}_{fm}_0.f32', np.float32).reshape(16, -1)[4::2, 2400:4800]
        c = np.array([colour(k) for k in x])
        y = np.fromfile(f'{W}{n}_{fm}_1.f32', np.float32)[9600:9600 + 2400 * 70].reshape(-1, 2400)
        d = np.array([colour(k) for k in y])
        row.append(f'hits differ {np.ptp(c, axis=0).max():4.1f} dB, long note moves {np.ptp(d, axis=0).max():4.1f} dB')
    print(f'{n:13} no FM: {row[0]}  |  FM: {row[1]}')
