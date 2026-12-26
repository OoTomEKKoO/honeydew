// One screen, nothing to switch: steps and pads together, eight knobs that never change their place, a display that follows the finger. node prototypes/deck/one.js
const { C, put, rect, text, line, pathd, page, render } = require('../kit');
const S = require('../session/parts'), { points, head } = S, { arc, circ, at, I } = require('./hw'), { defs, img } = require('./look');
const K = require('./skin'), { SOFT: P, TC, TX, key, knob, pad, glass, shell } = K; K.soft();
const TR = ['Drums', 'Velvet Sub', 'Glass Tines', 'Skyline'], KN = ['PITCH', 'COLOR', 'CUTOFF', 'RESO', 'ATTACK', 'DECAY', 'SPACE', 'LEVEL'];
const VAL = [[.5, '0', { from: .5 }], [.34, '34 %'], [.62, '1.8 kHz'], [.3, '30 %'], [.06, '4 ms'], [.45, '380 ms'], [.25, '25 %'], [.8, '-1 dB']];
// The loop: [step, length, pitch 0..1, loudness].
const LOOP = [[0, 2, .1, 1], [2, 1, .1, .5], [3, 1, .45, .7], [4, 2, .3, .8], [6, 1, .6, .55], [8, 2, .1, 1], [10, 1, .1, .4], [12, 1, .45, .75], [13, 1, .3, .35], [14, 2, .75, .6]];
// The drums' loop: one row for each sound; the steps show the kick's.
const BEAT = [[0, 1, .02, 1], [4, 1, .02, .9], [8, 1, .02, 1], [11, 1, .02, .5], [12, 1, .02, .9], [4, 1, .34, .9], [12, 1, .34, 1], ...[0, 2, 4, 6, 8, 10, 12, 14].map(i => [i, 1, .66, i % 4 ? .8 : .4]), [15, 1, .98, .7]];
const big = (X, Y, s, v) => { text(X + 24, Y + 34, s, 19, P.lo, 'start'); text(X + 24, Y + 76, v, 46, '#fff', 'start'); };
const finger = (x, y) => { circ(x, y, 40, '#fff', 'opacity=".2"'); circ(x, y, 27, '#fff', 'opacity=".34" stroke="#fff" stroke-width="3"'); };
// The notes of the loop, always at the top of the display.
function notes(X, Y, w, h, c, { sel, now = 8.5, loop = LOOP } = {}) {
  rect(X, Y, w, h, 0, '#1f2124'); const cw = w / 16; for (let i = 0; i <= 16; i++) line(X + i * cw, Y, X + i * cw, Y + h, i % 4 ? '#2a2d31' : '#3c4046', 2);
  loop.forEach(([a, n, p, v]) => { const on = sel === a, y = Y + h - 34 - p * (h - 56); rect(X + a * cw + 3, y, n * cw - 6, 19, 6, on ? '#fff' : c, `opacity="${on ? 1 : .35 + v * .65}"`); });
  line(X + now * cw, Y, X + now * cw, Y + h, '#fff', 3);
}
const PIC = {
  wave: (X, Y, w, h, c, ti) => { img(`wt_${ti ? 'cya' : 'rot'}.jpg`, X, Y, w, h); rect(X, Y, w, h, 0, '#8d95a0', 'opacity=".09"'); big(X, Y, 'COLOR · Wavetable', '34 %'); },
  filter: (X, Y, w, h, c) => { const m = X + w * .66, b = Y + h - 40, t = Y + h * .52; let d = `M${X} ${t}L${m - 150} ${t}C${m - 60} ${t} ${m - 34} ${Y + h * .3} ${m} ${Y + h * .3}C${m + 34} ${Y + h * .3} ${m + 60} ${b} ${m + 130} ${b + 30}`; for (let i = 1; i < 8; i++) line(X + i * w / 8, Y, X + i * w / 8, Y + h, '#303338', 2); pathd(d + `L${X} ${b + 30}Z`, c, 'none', 0, 'opacity=".16"'); pathd(d, 'none', c, 5); line(m, Y + h * .3, m, Y + h, '#fff', 2, 'opacity=".3"'); circ(m, Y + h * .3, 15, '#fff'); big(X, Y, 'CUTOFF · Dual Filter', '1.8 kHz'); },
  env: (X, Y, w, h, c) => { const b = Y + h - 34, a = X + 60, t = Y + 120, k = X + w * .5, s = Y + h * .66; pathd(`M${a - 30} ${b}L${a + 24} ${t}Q${a + 110} ${s - 6} ${k} ${s}L${X + w * .74} ${s}Q${X + w * .8} ${b - 6} ${X + w - 50} ${b}Z`, c, 'none', 0, 'opacity=".16"'); pathd(`M${a - 30} ${b}L${a + 24} ${t}Q${a + 110} ${s - 6} ${k} ${s}L${X + w * .74} ${s}Q${X + w * .8} ${b - 6} ${X + w - 50} ${b}`, 'none', c, 5); circ(k, s, 15, '#fff'); text(X + w - 24, Y + 34, 'DECAY · Hüllkurve', 19, P.lo, 'end'); text(X + w - 24, Y + 76, '380 ms', 46, '#fff', 'end'); },
  step: (X, Y, w, h, c) => { big(X, Y, 'SCHRITT 5', 'D#3'); [['Lautstärke', .8, '80 %'], ['Länge', .25, '2 Schritte'], ['COLOR', .72, '72 %, nur hier']].forEach(([n, v, s], i) => { const y = Y + 146 + i * 84; text(X + 24, y, n, 22, P.mid, 'start'); rect(X + 190, y - 9, 380, 18, 9, '#1c1e21'); rect(X + 190, y - 9, 380 * v, 18, 9, i == 2 ? '#fff' : c); text(X + w - 24, y, s, 22, '#fff', 'end'); }); },
  gate: (X, Y, w, h, c) => { const cw = (w - 48) / 16; [1, .6, 0, .8, 1, 0, .5, .9, 1, .4, 0, .7, 1, 0, .8, .6].forEach((v, i) => { const H = 24 + v * (h - 170); rect(X + 24 + i * cw + 4, Y + h - 30 - H, cw - 8, H, 8, c, `opacity="${v ? .35 + v * .6 : .14}"`); }); big(X, Y, 'TRANCE GATE', 'Pattern 3'); },
  song: (X, Y, w, h) => { const H = (h - 30) / 4; TR.forEach((n, i) => { const y = Y + 30 + i * H; rect(X, y, w, H - 3, 0, i == 1 ? '#33363b' : '#2a2c30'); rect(X, y, 8, H - 3, 0, TC[i]); text(X + 26, y + H / 2, n, 21, i == 1 ? '#fff' : P.mid, 'start'); [[0, 1, 2, 3, 4, 5], [1, 2, 3, 4, 5], [2, 3, 5], [0, 1, 4, 5]][i].forEach(b => { const x = X + 170 + b * 109; rect(x + 3, y + 9, 103, H - 21, 9, TC[i], 'opacity=".5"'); for (let q = 0; q < 6; q++) rect(x + 12 + q * 15, y + 24 + (q * 7 + i * 5 + b) % 5 * (H - 60) / 5, 11, 6, 2, '#fff', 'opacity=".75"'); }); }); for (let b = 0; b < 6; b++) text(X + 180 + b * 109, Y + 14, String(b * 4 + 1), 17, P.lo, 'start'); line(X + 170 + 2.6 * 109, Y, X + 170 + 2.6 * 109, Y + h, '#fff', 3); },
};
const N12 = ['C3', 'D3', 'D#3', 'F3', 'F2', 'G2', 'G#2', 'A#2', 'C2', 'D2', 'D#2', 'F2'], KIT = ['Open Hat', 'Tom', 'Perc', 'Crash', 'Rim', 'Clap 2', 'Shaker', 'Ride', 'Kick', 'Snare', 'Clap', 'Hat'];
function device(x, y, o = {}) {
  const { ti = 1, pic = 'wave', hot = 1, held, mode, play = -1, names = KN, vals = VAL, lift = 0 } = o, c = TC[ti]; shell(x, y, 860, 1880, P.sr);
  const dh = lift ? 1016 : 672; glass(x + 16, y + 16, 828, dh, (X, Y, w, h) => { if (o.tabs) TR.forEach((n, i) => { const cw = w / 4; if (i == ti) rect(X + i * cw, Y, cw, 58, 0, P.sel); rect(X + i * cw, Y + 53, cw, 5, 0, TC[i], i == ti ? '' : 'opacity=".45"'); text(X + (i + .5) * cw, Y + 28, n, 20, i == ti ? '#fff' : P.tab); }); else { circ(X + 30, Y + 30, 8, c); text(X + 50, Y + 30, TR[ti], 21, '#fff', 'start'); text(X + w / 2, Y + 30, 'Takt 1 von 4', 18, P.lo); text(X + w - 20, Y + 30, '108.0', 19, P.lo, 'end'); }
    if (lift) { PIC.song(X, Y + 60, w, h - 60); rect(X + w / 2 - 50, Y + h - 16, 100, 7, 3, '#777c83'); return; }
    notes(X, Y + 60, w, 172, c, { sel: held, loop: ti ? LOOP : BEAT }); PIC[pic](X, Y + 235, w, h - 235, c, ti); rect(X + w / 2 - 50, Y + h - 16, 100, 7, 3, '#777c83'); });
  if (!lift) names.forEach((s, i) => { const [v, val, e] = vals[i] || [0, '']; if (s) knob(x + 121 + i % 4 * 206, y + 806 + (i >> 2) * 166, 48, s, v, { c: o.deep ? '#fff' : c, val, hot: i == hot, ...e, ...(o.lock === i ? { lock: v } : {}) }); });
  const ky = y + 1072; [[I.play, '#2fe05a'], [I.rec], [I.undo]].forEach(([ic, col], i) => key(x + 16 + i * 104, ky, 100, 72, '', { icon: ic, ic: col || TX })); ['TRACK', 'SOUND', 'COPY', 'CLEAR'].forEach((m, i) => key(x + 328 + i * 130, ky, 126, 72, m, { on: mode == m, c: '#fff', size: 18 }));
  for (let q = 0; q < 2; q++) for (let i = 0; i < 16; i++) { const n = (ti ? LOOP : BEAT.slice(0, 5)).find(l => l[0] == i), it = { l: String(i + 1), v: n ? n[3] : 0, c, now: i == 8 && n, held: held === i }; if (!!(it.now || it.held) != !!q) continue; pad('leiste', x + 18 + i % 8 * 103.4, y + 1160 + (i >> 3) * 108, 99, 102, { ...it, s: 1, lock: i == 4 && o.lock != null }); }
  for (let q = 0; q < 2; q++) for (let i = 0; i < 12; i++) { let it = { l: ti ? N12[i] : KIT[i], v: ti ? (N12[i][0] == 'C' ? .001 : 0) : .001, c, now: i == play };
    if (it.v || it.now) it.v = 1; if (mode == 'TRACK') it = i > 7 && i < 12 ? { l: TR[i - 8], v: [.8, .75, .5, .62][i - 8], s: 1, c: TC[i - 8], held: i == 9 } : i == 4 ? { l: '+ Spur' } : { l: '' };
    if (mode == 'SOUND') it = { l: { 8: 'Arp', 9: 'Wavetable', 10: 'Dual Filter', 11: 'Trance Gate', 4: 'Reverb', 5: '+ Modul' }[i] || '', v: i > 7 || i == 4 ? 1 : 0, c, held: i == 11 };
    if (!!(it.now || it.held) != !!q) continue; pad('leiste', x + 20 + i % 4 * 206.6, y + 1392 + (i >> 2) * 156, 199, 148, it); }
}
const cap = (x, y, a, b) => { text(x, y, a, 31, '#fff', 'start'); text(x, y + 39, b, 23, C.dim, 'start'); };
const tag = (x, y, n) => { circ(x, y, 25, '#fff', 'stroke="#111217" stroke-width="5"'); text(x, y, n, 27, '#111'); };
const start = (a, b) => { S.defs(); defs(); K.own(); head(a, b); };
page('one_1_ein_bildschirm', () => {
  start('EIN BILDSCHIRM', 'Links dein jetziger Build, rechts der Vorschlag. Nichts muss umgeschaltet werden, um einen Beat zu bauen.');
  cap(50, 190, 'JETZT', 'vier Reihen Tabs, Modul doppelt'); put(`<clipPath id="oldc"><rect x="60" y="262" width="860" height="1880" rx="44"/></clipPath><g clip-path="url(#oldc)">`); img('build1_sound.jpg', 60, 262, 860, 1880); put('</g>');
  [[697, 84], [779, 84], [860, 90], [950, 80]].forEach(([y, h]) => rect(68, 262 + y, 844, h, 14, '#ff2d20', 'opacity=".16"') || rect(68, 262 + y, 844, h, 14, 'none', 'stroke="#ff5a4e" stroke-width="4"'));
  cap(1010, 190, 'VORSCHLAG', 'eine Tastenreihe, Schritte und Pads zugleich'); device(1020, 262, { play: 2 }); [[990, 390], [990, 680], [990, 1140], [990, 1370], [990, 1530], [990, 1880]].forEach(([x, y], i) => tag(x, y, i + 1));
  return points(2220, [['Noten sind immer da', 'Der Loop der Spur läuft oben mit. Du musst nicht zu einer Notenansicht wechseln, um zu sehen, was spielt.'], ['Das Bild folgt der Hand', 'Es zeigt groß, was du zuletzt gedreht hast. Bild 2 zeigt das an vier Beispielen.'], ['Acht Regler, die nie ihren Platz wechseln', 'In jeder Spur dieselben acht. Nur COLOR ist je Instrument etwas anderes: beim Wavetable die Position, bei Drums der Klang des Samples.'], ['Eine Reihe Tasten', 'Start, Aufnahme, zurück. TRACK, SOUND, COPY und CLEAR wirken nur, solange du sie hältst.'], ['Die 16 Schritte', 'Immer sichtbar, immer bedienbar. Der alte Umschalter PLAY / STEPS / EDIT fällt weg.'], ['Zwölf Pads', 'Spielen Töne oder Drums. Bei Drums zeigen die Schritte den Klang, den du zuletzt gespielt hast.']]);
}, 1960);
const four = (y, list) => list.forEach(([a, b, o, f], i) => { const x = 50 + i % 2 * 960, Y = y + (i >> 1) * 2040; cap(x, Y, a, b); at(x + 10, Y + 82, .98, () => { device(0, 0, o); if (f) f.forEach(p => finger(...p)); }); });
page('one_2_display_folgt', () => {
  start('DAS DISPLAY FOLGT DEM FINGER', 'Vier Momente beim Bauen. Unten bleibt alles stehen, nur das Bild wechselt von selbst.');
  four(200, [['Spielen', 'das Pad klingt, die Wavetable läuft', { play: 2 }, [[540, 1470]]], ['CUTOFF drehen', 'das Bild wird zur Filterkurve', { pic: 'filter', hot: 2 }, [[548, 830]]], ['DECAY drehen', 'das Bild wird zur Hüllkurve', { pic: 'env', hot: 5 }, [[340, 996]]], ['Schritt 5 halten und COLOR drehen', 'gilt nur für diesen Schritt, weißer Punkt', { pic: 'step', hot: 1, held: 4, lock: 1, vals: VAL.map((v, i) => i == 1 ? [.72, '72 %'] : v) }, [[480, 1218], [340, 830]]]]);
  return 4290;
}, 1960);
const G = [['SPEED', 'DEPTH', 'SHAPE', 'SWING', 'ATTACK', 'RELEASE', 'PATTERN', 'MIX'], [[.5, '1/16'], [.8, '80 %'], [.3, 'Weich'], [.2, '20 %'], [.1, '2 ms'], [.3, '30 ms'], [.35, '3'], [1, '100 %']]];
page('one_3_halten', () => {
  start('HALTEN STATT WECHSELN', 'Spuren, Lautstärken, Module und der ganze Song, ohne diesen Bildschirm zu verlassen.');
  four(200, [['TRACK halten', 'Pads sind die Spuren: tippen wählt, hoch und runter ist laut und leise', { mode: 'TRACK' }, [[390, 1108], [330, 1790]]], ['SOUND halten', 'Pads sind die Module, die Regler werden weiß und gehören dem Modul', { mode: 'SOUND', pic: 'gate', hot: 6, deep: 1, names: G[0], vals: G[1] }, [[520, 1108], [740, 1790]]], ['Display nach unten ziehen', 'der ganze Song, zum Anordnen; Schritte und Pads bleiben', { lift: 1 }, [[430, 1016]]], ['Andere Spur: Drums', 'dieselben Regler an denselben Plätzen', { ti: 0, play: 8, hot: 5, pic: 'env' }, [[130, 1790]]]]);
  return 4290;
}, 1960);
page('one_4_spuren', () => {
  start('WIE WECHSELST DU DIE SPUR?', 'Alles andere ist gleich.');
  four(200, [['A  Spuren immer sichtbar', 'ein Tipp ganz oben im Display', { tabs: 1, play: 2 }, [[130, 46]]], ['B  Nur mit TRACK', 'Taste halten, Pad tippen, Display bleibt ruhiger', { mode: 'TRACK' }, [[390, 1108], [330, 1790]]]]);
  return 2230;
}, 1960);
render(__dirname);
