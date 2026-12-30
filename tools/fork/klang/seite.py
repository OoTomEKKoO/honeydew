"""Levels the sounds of the listening page, and writes them with their pictures: seite.py <folder> <cards.json> <out>."""
import json
import subprocess
import sys
from base64 import b64encode
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import signal as sg

sys.argv, (F, cards, out) = ['x', 'none', sys.argv[1]], sys.argv[1:4]
exec((Path(__file__).parent / 'neu.py').read_text().split('if __name__')[0])
out = Path(out)
work = out / 'work'
work.mkdir(parents=True, exist_ok=True), (out / 'a').mkdir(exist_ok=True)
HP = sg.butter(2, 22, 'high', fs=R, output='sos')


def picture(x, to):
    """Low below, high above, bright is loud."""
    m = x.mean(1)
    f, _, s = sg.stft(m, R, nperseg=2048, noverlap=2048 - max(1, len(m) // 500), boundary=None)
    row = np.geomspace(16000, 40, 110)
    p = 20 * np.log10(np.array([np.interp(row, f, c) for c in np.abs(s).T]).T + 1e-7)
    p = np.clip((p - p.max() + 62) / 62, 0, 1)[..., None]
    lo, mid, hi = (np.array(c, float) for c in ((23, 14, 38), (222, 62, 92), (255, 236, 170)))
    rgb = np.where(p < 0.6, lo + (mid - lo) * p / 0.6, mid + (hi - mid) * (p - 0.6) / 0.4)
    Image.fromarray(rgb.astype(np.uint8)).resize((640, 150)).save(to, quality=80)


all_, jobs = json.loads(Path(cards).read_text()), []
for c in all_:
    xs = [sg.sosfilt(HP, get(v['f']), axis=0) for v in c['v']]
    n = min(map(len, xs))
    xs = [x[:n] for x in xs]
    want = min(-16 - loud(x) for x in xs) if c.get('raw') else None
    xs = [x * 10 ** ((want if c.get('raw') else -16 - loud(x)) / 20) for x in xs]
    # Together lower, where one of them would clip: they stay as loud as each other.
    g = min(1.0, 0.9 / max(np.abs(x).max() for x in xs))
    c['s'] = round(n / R, 4)
    for k, (v, x) in enumerate(zip(c['v'], xs)):
        x = x * g
        ramp = np.minimum(1, np.minimum(np.arange(n), n - 1 - np.arange(n)) / 96)[:, None]
        name = f"{c['id']}{k}"
        picture(x, work / f'{name}.jpg')
        p = subprocess.Popen(['ffmpeg', '-v', 'error', '-y', '-f', 'f32le', '-ar', str(R), '-ac', '2', '-i', '-', '-c:a', 'libmp3lame', '-b:a', '224k', str(work / f'{name}.mp3')], stdin=subprocess.PIPE)
        p.stdin.write((x * ramp).astype('<f4').tobytes()), p.stdin.close()
        jobs.append(p)
        v['f'] = name
    print(f"{c['id']:9} {c['s']:.1f}s", ' '.join(f'{loud(x * g):.1f}' for x in xs))
assert not any(p.wait() for p in jobs)
for c in all_:
    coded = lambda end: [b64encode((work / f"{v['f']}.{end}").read_bytes()).decode() for v in c['v']]
    (out / 'a' / f"{c['id']}.json").write_text(json.dumps({'p': coded('jpg'), 'a': coded('mp3')}))
# Each page keeps its own answers in the browser.
page = (Path(__file__).parent / 'page.html').read_text().replace("'klang-v1'", f"'klang-{Path(cards).stem}'" if Path(cards).stem != 'cards' else "'klang-v1'")
(out / 'index.html').write_text(page.replace('/*CARDS*/[]', json.dumps(all_, ensure_ascii=False).replace('<', '\\u003c')))
