// Draws the FLUX drafts (pictures only, no app code): node prototypes/flux/draw.js
const { U, W, X0, C, put, rect, text, line, pathd, pill, scrub, field, dice, lock, num, title, wrap, explain, page, render } = require('../kit');
const TOP = 140, H = 23.5 * U, G = 8, L = X0 - 28, R = X0 + W + 28, w4 = (W - 16 - 3 * G) / 4, w2 = (W - 16 - G) / 2;
const GENE = '#b57bff';
const SRC = [['ENV 1', '#ff9d5c'], ['ENV 2', '#ffd24d'], ['LFO 1', '#45d19a'], ['LFO 2', '#58d6e6'], ['MSEG', '#7fb0ff'], ['VEL', '#ff7fa8'], ['KEY', '#c9ccd6'], ['PRESS', '#b57bff']];
const mix = (a, b, t) => a + (b - a) * t, clamp = (v, a, b) => Math.max(a, Math.min(b, v));

// ---- the oscillator: one cycle, x 0..1. SHAPE goes sine > triangle > saw > pulse, WARP folds, SKEW leans the cycle ----
function osc(x, { shape = 0, warp = 0, skew = 0 }) {
  const c = .5 + skew * .42, p = x < c ? .5 * x / c : .5 + .5 * (x - c) / (1 - c);
  const w = [Math.sin(2 * Math.PI * p), 4 * Math.abs(((p + .75) % 1) - .5) - 1, 2 * ((p + .5) % 1) - 1, p < .5 ? .85 : -.85];
  const k = clamp(shape, 0, 1) * 3, i = Math.min(2, Math.floor(k)), v = mix(w[i], w[i + 1], k - i);
  return warp > 0 ? mix(v, Math.sin(v * (1 + warp * 7)), Math.min(1, warp * 3)) : v;
}
function cycle(x, y, w, h, o, col, sw = 3, n = 1, extra = '') {
  let d = ''; for (let i = 0; i <= 200; i++) { const p = i / 200 * n, v = osc(Math.min(.9999, p % 1 || (i == 200 ? .9999 : 0)), o); d += `${i ? 'L' : 'M'}${(x + w * i / 200).toFixed(1)} ${(y + h / 2 - v * h * .42).toFixed(1)}`; }
  pathd(d, 'none', col, sw, extra);
}

// ---- parts ----
const TABS = ['OSC', 'FILTER', 'MOD', 'PLAY', 'FX', 'GENES'];
function head(tab, preset = 'Sub Wobble') {
  let y = TOP; rect(X0, y, W, H, 14, C.card); rect(X0, y, W, 1.75 * U, 14, C.ink); text(X0 + 22, y + .87 * U, 'FLUX', 23, '#111', 'start'); text(X0 + W / 2, y + .87 * U, '<     ' + preset + '     >', 21, '#111');
  y += 1.75 * U; const w = W / 6;
  TABS.forEach((t, i) => { text(X0 + w * (i + .5), y + .65 * U, t, 20, i == tab ? C.text : C.off); rect(X0 + w * i + 2, y + 1.28 * U, w - 4, 7, 0, i == tab ? C.text : '#353841'); });
  return y + 1.65 * U;
}
// The strip of sources at the card's foot; `on` is the armed one.
function strip(on = -1) {
  const y = TOP + H - 2.15 * U, w = (W - 16 - 7 * 6) / 8;
  SRC.forEach(([n, c], i) => { const x = X0 + 8 + i * (w + 6), a = i == on; rect(x, y, w, 1.85 * U, 15, a ? c : C.dark); text(x + w / 2, y + .72 * U, n, 18, a ? '#111' : C.text); rect(x + 20, y + 1.25 * U, w - 40, 6, 3, a ? '#111' : c); });
  return y;
}
// A field with what modulates it: a band from the value to how far each source takes it.
function mfield(x, y, w, h, n, v, share, { col = C.ink, from = 0, mods = [] } = {}) {
  field(x, y, w, h, n, v, share, col, from);
  mods.forEach(([s, d], i) => { const a = clamp(share, .02, .98), b = clamp(share + d, .02, .98), yy = y + 5 + i * 8; rect(x + w * Math.min(a, b), yy, w * Math.abs(b - a), 6, 3, SRC[s][1]); });
}
const grid = (y, h, list, o = {}) => { list.forEach(([n, v, s, x = {}], i) => mfield(X0 + 8 + (i % 4) * (w4 + G), y + Math.floor(i / 4) * (h + G), w4, h, n, v, s, { ...o, ...x })); return y + Math.ceil(list.length / 4) * (h + G); };
const dot = (x, y, c, r = 17) => put(`<circle cx="${x}" cy="${y}" r="${r}" fill="${c}" stroke="#fff" stroke-width="4"/>`);
const win = (x, y, w, h) => rect(x, y, w, h, 10, C.win);

page('flux_1_osc', () => {
  title('FLUX 1/8: OSC', 'Drei Oszillatoren, dazu Sub und Rauschen. Die Welle selbst ist das Bedienfeld.');
  let y = head(0); const cy = y, w5 = (W - 16 - 4 * G) / 5;
  [['OSC 1', { shape: .5, warp: .22, skew: -.25 }, .85], ['OSC 2', { shape: .33 }, .6], ['OSC 3', { shape: .95, skew: .4 }, .35], ['SUB', {}, .5], ['NOISE', null, .15]].forEach(([n, o, l], i) => {
    const x = X0 + 8 + i * (w5 + G); rect(x, y, w5, 2.5 * U, 14, i ? C.dark : C.tile, i ? '' : `stroke="${C.ink}" stroke-width="3"`); text(x + 14, y + 20, n, 17, i ? C.dim : C.text, 'start');
    if (o) cycle(x + 16, y + 32, w5 - 32, 42, o, i ? '#a8644b' : C.ink, 3); else { let d = ''; for (let k = 0; k < 44; k++) { const a = Math.abs(Math.sin(k * 91.7) * 9871.3 % 1) * 17 + 2; d += `M${x + 18 + k * (w5 - 36) / 43} ${y + 53 - a}v${2 * a}`; } pathd(d, 'none', '#a8644b', 2); }
    rect(x + 14, y + 2.5 * U - 19, w5 - 28, 7, 3, '#484c56'); rect(x + 14, y + 2.5 * U - 19, (w5 - 28) * l, 7, 3, C.ink);
  }); y += 2.5 * U + G;
  const wy = y, wh = 8.1 * U; win(X0 + 8, y, W - 16, wh); line(X0 + 8, y + wh / 2, X0 + W - 8, y + wh / 2, '#2b2e36', 2);
  for (let i = 5; i >= 1; i--) cycle(X0 + 30, y + 16, W - 60, wh - 32, { shape: .5 + i * .06, warp: .22 + i * .03, skew: -.25 }, SRC[3][1], 2, 2, `opacity="${.5 - i * .07}"`);
  cycle(X0 + 30, y + 16, W - 60, wh - 32, { shape: .5, warp: .22, skew: -.25 }, C.ink, 6, 2);
  const fx = X0 + W * .5, fy = y + wh * .7; line(fx, y + 6, fx, y + wh - 6, '#fff', 1.5, 'opacity=".25"'); line(X0 + 14, fy, X0 + W - 14, fy, '#fff', 1.5, 'opacity=".25"'); dot(fx, fy, C.ink);
  text(X0 + W - 26, y + wh - 20, 'SHAPE >', 16, C.dim, 'end'); text(X0 + 26, y + 20, '^ WARP', 16, C.dim, 'start'); y += wh + G;
  const ty = y; scrub(X0 + 8, y, w4, 1.35 * U, 'TYPE', 'ANALOG'); scrub(X0 + 8 + w4 + G, y, w4, 1.35 * U, 'OCT', '-1'); scrub(X0 + 8 + 2 * (w4 + G), y, w4, 1.35 * U, 'UNISON', '3'); scrub(X0 + 8 + 3 * (w4 + G), y, w4, 1.35 * U, 'SYNC', 'OFF'); y += 1.35 * U + G;
  const gy = y; grid(y, 2.3 * U, [['SHAPE', '50 %', .5, { mods: [[3, .3]] }], ['WARP', '22 %', .22, { mods: [[3, .15], [0, .5]] }], ['SKEW', '-25 %', .375, { from: .5 }], ['LEVEL', '-1.4 dB', .85], ['TUNE', '0 st', .5, { from: .5 }], ['FINE', '+4 ct', .54, { from: .5 }], ['FM FROM 2', '18 %', .18, { mods: [[1, .45]] }], ['FM FROM 3', '0 %', 0]]);
  const sy = strip();
  num(L, cy + 1.2 * U, 1); num(R, wy + wh / 2, 2); num(L, wy + wh / 2, 3); num(L, ty + .7 * U, 4); num(R, gy + 1.1 * U, 5); num(L, sy + .9 * U, 6);
  return explain(TOP + H + 40, [
    ['Fünf Karten: antippen lädt sie in das große Fenster', 'In der Karte quer wischen stellt gleich die Lautstärke. So mischst du alle fünf, ohne die Seite zu wechseln.'],
    ['Die Welle ist ein XY-Feld', 'Quer ziehen morpht die Form stufenlos von Sinus über Dreieck und Säge zu Puls, hoch faltet sie (WARP). Zwei Finger spreizen kippt den Zyklus (SKEW).'],
    ['Geister-Wellen zeigen die Bewegung', 'Die türkisen Linien sind das, was LFO 2 gerade aus der Welle macht. Du siehst eine Modulation, bevor du sie hörst.'],
    ['TYPE: fünf Klangerzeuger', 'ANALOG, PHASE (FM-artig, glasig), HARMONIC (64 Sinustöne), TABLE (unsere Wavetables) und STRING (gezupfte Saite). SHAPE, WARP und SKEW gibt es überall, sie bedeuten nur jeweils etwas Passendes.'],
    ['Farbige Striche oben im Feld = Modulation', 'Von wo bis wo sich der Wert bewegt, in der Farbe der Quelle. WARP wird hier von zwei Quellen bewegt.'],
    ['Quellen-Leiste, auf jeder Klangseite gleich', 'Antippen schaltet eine Quelle scharf, dann zieht jedes Feld die Modulation statt den Wert. Siehe Bild 3.'],
  ]);
});

// ---- the filters: a two-pole state variable response, MORPH mixing low > band > high > notch ----
function resp(f, fc, q, m) {
  const r = f / fc, re = 1 - r * r, im = r / q, D = Math.hypot(re, im), k = m * 3, i = Math.min(2, Math.floor(k)), t = k - i;
  const n = [[1, 0], [0, r / q], [-r * r, 0], [1 - r * r, 0]], a = mix(n[i][0], n[i + 1][0], t), b = mix(n[i][1], n[i + 1][1], t); return Math.hypot(a, b) / D;
}
page('flux_2_filter', () => {
  title('FLUX 2/8: FILTER', 'Zwei Filter, die ineinander morphen statt umzuschalten');
  let y = head(1); const py = y; pill(X0 + 8, y, w4, 1.4 * U, 'FILTER 1', true); pill(X0 + 8 + w4 + G, y, w4, 1.4 * U, 'FILTER 2'); pill(X0 + 8 + 2 * (w4 + G), y, w4, 1.4 * U, 'LINK'); scrub(X0 + 8 + 3 * (w4 + G), y, w4, 1.4 * U, 'ROUTE', 'SERIES', C.filter); y += 1.4 * U + G;
  const wy = y, wh = 8.9 * U, x0 = X0 + 8, w = W - 16; win(x0, y, w, wh);
  const F = p => 20 * Math.pow(1000, p), X = f => x0 + w * Math.log(f / 20) / Math.log(1000), Y = g => y + wh * (.42 - clamp(20 * Math.log10(g + 1e-6), -60, 26) / 62);
  [[100, '100'], [1000, '1k'], [10000, '10k']].forEach(([f, n]) => { line(X(f), y + 4, X(f), y + wh - 4, '#2b2e36', 2); text(X(f) + 8, y + wh - 16, n, 15, C.off, 'start'); });
  const id = 'fw'; put(`<clipPath id="${id}"><rect x="${x0}" y="${y}" width="${w}" height="${wh}" rx="10"/></clipPath>`);
  const curve = (g, col, sw, fill, ex = '') => { let d = ''; for (let i = 0; i <= 240; i++) d += `${i ? 'L' : 'M'}${(x0 + w * i / 240).toFixed(1)} ${Y(g(F(i / 240))).toFixed(1)}`; if (fill) pathd(d + `V${y + wh}H${x0}Z`, col, 'none', 0, `opacity="${fill}" clip-path="url(#${id})"`); pathd(d, 'none', col, sw, `clip-path="url(#${id})" ${ex}`); };
  const A = f => resp(f, 420, 4.5, .0), B = f => resp(f, 2600, 3, .36);
  curve(B, '#8f9cff', 3, .1); for (const k of [1.6, 2.4, 3.6]) curve(f => resp(f, 420 * k, 4.5, 0), SRC[1][1], 2, 0, 'opacity=".45"'); curve(A, C.filter, 5, .2);
  dot(X(420), Y(4.5) + 4, C.filter); dot(X(2600), Y(1.08), '#8f9cff', 13); y += wh + G;
  const my = y; rect(x0, y, w, 1.8 * U, 18, C.dark); rect(x0, y, w * .02, 1.8 * U, 9, C.filter, 'opacity=".42"'); ['LOW', 'BAND', 'HIGH', 'NOTCH'].forEach((n, i) => text(x0 + 46 + (w - 92) * i / 3, y + .9 * U, n, 20, i ? C.dim : '#fff')); rect(x0 + w * .02 - 4, y + 7, 8, 1.8 * U - 14, 4, C.filter);
  text(x0 + w / 6 + 14, y + .9 * U, 'MORPH >', 15, C.off); y += 1.8 * U + G;
  const o = { col: C.filter }, gy = y; grid(y, 2.35 * U, [['CUTOFF', '420 Hz', .44, { mods: [[1, .3]] }], ['RESONANCE', '62 %', .62], ['DRIVE', '35 %', .35], ['KEY TRACK', '50 %', .5], ['SPACING', '+2.6 oct', .76, { from: .5 }], ['BALANCE', '1 = 2', .5, { from: .5 }], ['FM FROM 3', '0 %', 0], ['MODEL', 'LADDER', .4]], o);
  const sy = strip(); num(L, wy + wh / 2, 1); num(R, wy + wh * .3, 2); num(L, my + .9 * U, 3); num(R, py + .7 * U, 4); num(R, gy + 3.6 * U, 5);
  return explain(TOP + H + 40, [
    ['Punkt ziehen: quer CUTOFF, hoch RESONANCE', 'Ein Punkt pro Filter. Mit zwei Fingern bewegst du beide zugleich, für Vokal- und Phaser-Klänge.'],
    ['Gelbe Geister-Kurven', 'So weit öffnet ENV 2 den Filter. Die gezeichnete Kurve ist gerechnet, nicht gemalt: was du siehst, hörst du.'],
    ['MORPH statt Typ-Menü', 'Stufenlos von Tiefpass über Bandpass und Hochpass zu Notch. Auch das ist ein Modulationsziel, ein LFO darauf klingt lebendiger als jede Cutoff-Fahrt.'],
    ['ROUTE: SERIES, PARALLEL oder SPLIT', 'SPLIT schickt OSC 1 und SUB in Filter 1, den Rest in Filter 2. So bleibt der Bass fest, während oben alles wandert. LINK hält den Abstand der Filter beim Ziehen fest.'],
    ['MODEL', 'Sauber oder analog mit Sättigung (Ladder, Diode, Sallen-Key). Diese Modelle hat die App schon im Dual Filter.'],
  ]);
});

page('flux_3_modulieren', () => {
  title('FLUX 3/8: So modulierst du', 'Drei Handgriffe, ohne Matrix und ohne Menü');
  let y = TOP; const step = (n, t, s, fn) => { rect(X0, y, W, 300, 14, C.card); put(`<circle cx="${X0 + 34}" cy="${y + 34}" r="19" fill="${C.ink}"/>`); text(X0 + 34, y + 34, n, 21, '#111'); text(X0 + 66, y + 33, t, 25, '#fff', 'start'); text(X0 + 66, y + 66, s, 20, C.dim, 'start'); fn(y + 98); y += 318; };
  const arrow = (x1, y1, x2, y2) => { line(x1, y1, x2, y2, '#fff', 4); const t = Math.atan2(y2 - y1, x2 - x1); pathd(`M${x2 - 14 * Math.cos(t - .5)} ${y2 - 14 * Math.sin(t - .5)}L${x2} ${y2}L${x2 - 14 * Math.cos(t + .5)} ${y2 - 14 * Math.sin(t + .5)}`, 'none', '#fff', 4); };
  const chips = (yy, on) => SRC.forEach(([n, c], i) => { const w = (W - 40 - 42) / 8, x = X0 + 20 + i * (w + 6), a = i == on; rect(x, yy, w, 76, 15, a ? c : C.dark); text(x + w / 2, yy + 30, n, 18, a ? '#111' : C.text); rect(x + 18, yy + 53, w - 36, 6, 3, a ? '#111' : c); });
  step(1, 'Quelle antippen', 'LFO 1 ist jetzt scharf. Die ganze Karte bekommt seine Farbe, damit du es nicht vergisst.', b => { chips(b + 40, 2); dot(X0 + 20 + 2.5 * ((W - 82) / 8 + 6), b + 130, C.ink); });
  const fw = 250, fh = 120;
  step(2, 'Auf irgendeinem Feld ziehen', 'Der Wert bleibt stehen. Du ziehst die Tiefe, das Band zeigt sie.', b => { const x = X0 + 60; mfield(x, b + 30, fw, fh, 'CUTOFF', '420 Hz', .44); const x2 = X0 + W - 60 - fw; mfield(x2, b + 30, fw, fh, 'LFO 1 > CUTOFF', '+38 %', .44, { mods: [[2, .38]] }); rect(x2 - 5, b + 25, fw + 10, fh + 10, 18, 'none', `stroke="${SRC[2][1]}" stroke-width="4"`); arrow(x + fw + 50, b + 90, x2 - 50, b + 90); dot(x2 + fw * .82, b + 118, C.ink); });
  step(3, 'Quelle nochmal antippen: fertig', 'Lang auf ein Feld drücken zeigt alle seine Quellen, dort löschst oder verfeinerst du sie.', b => { mfield(X0 + 60, b + 30, fw, fh, 'CUTOFF', '420 Hz', .44, { mods: [[2, .38], [1, .22]] }); const x = X0 + 370; rect(x, b + 8, W - 430, 172, 16, C.dark); [[2, 'LFO 1', '+38 %', .69], [1, 'ENV 2', '+22 %', .61]].forEach(([s, n, v, q], i) => { const yy = b + 22 + i * 52; rect(x + 14, yy, W - 458, 44, 12, C.tile); rect(x + 14 + (W - 458) / 2, yy, (W - 458) * (q - .5), 44, 0, SRC[s][1], 'opacity=".4"'); text(x + 34, yy + 22, n, 19, SRC[s][1], 'start'); text(x + W - 466, yy + 22, v, 19, C.text, 'end'); }); text(x + (W - 430) / 2, b + 150, '+ SOURCE', 17, C.dim); });
  return explain(y + 24, [
    ['Alles ist ein Ziel', 'Jedes Feld in FLUX, auch in den Effekten und sogar RATE eines anderen LFO. Bis zu 32 Verbindungen pro Klang.'],
    ['Aus Versehen gezogen?', 'Doppeltippen auf ein Band löscht die Verbindung, Rückgängig holt sie zurück.'],
    ['Geht auch andersherum', 'Quelle halten und auf ein Feld ziehen verbindet sie sofort mit einer sinnvollen Tiefe.'],
  ]);
});

page('flux_4_mod', () => {
  title('FLUX 4/8: MOD', 'Eine Quelle groß, alle Verbindungen darunter');
  let y = head(2); const cy = y, w8 = (W - 16 - 42) / 8;
  SRC.forEach(([n, c], i) => { const x = X0 + 8 + i * (w8 + 6), a = i == 1; rect(x, y, w8, 1.6 * U, 14, a ? c : C.dark); text(x + w8 / 2, y + .6 * U, n, 18, a ? '#111' : C.text); rect(x + 20, y + 1.1 * U, w8 - 40, 6, 3, a ? '#111' : c); }); y += 1.6 * U + G;
  const wy = y, wh = 7.4 * U, col = SRC[1][1], x0 = X0 + 8, w = W - 16; win(x0, y, w, wh); for (let i = 1; i < 8; i++) line(x0 + w * i / 8, y + 4, x0 + w * i / 8, y + wh - 4, '#24272e', 2);
  const P = [[.03, 0], [.12, 1], [.42, .38], [.72, .38], [.97, 0]].map(([a, b]) => [x0 + w * a, y + wh - 24 - b * (wh - 52)]);
  const d = `M${P[0]}Q${P[0][0] + 20} ${P[1][1] + 20} ${P[1]}C${P[1][0] + 60} ${P[2][1] - 20} ${P[2][0] - 90} ${P[2][1]} ${P[2]}L${P[3]}C${P[3][0] + 40} ${P[4][1] - 20} ${P[4][0] - 90} ${P[4][1]} ${P[4]}`;
  pathd(d + 'Z', col, 'none', 0, 'opacity=".15"'); pathd(d, 'none', col, 5); P.slice(1).forEach(([a, b]) => dot(a, b, col, 14)); ['ATTACK', 'DECAY', 'SUSTAIN', 'RELEASE'].forEach((n, i) => text(x0 + w * [.075, .27, .57, .85][i], y + 18, n, 15, C.off)); y += wh + G;
  const gy = y; grid(y, 2.3 * U, [['ATTACK', '12 ms', .15], ['DECAY', '480 ms', .46], ['SUSTAIN', '38 %', .38, { mods: [[5, .3]] }], ['RELEASE', '620 ms', .5]], { col }); y += 2.3 * U + G;
  const sy = y; scrub(x0, y, w4, 1.3 * U, 'TRIG', 'NOTE', col); scrub(x0 + w4 + G, y, w4, 1.3 * U, 'LOOP', 'OFF', col); scrub(x0 + 2 * (w4 + G), y, w4, 1.3 * U, 'CURVE', 'SOFT', col); scrub(x0 + 3 * (w4 + G), y, w4, 1.3 * U, 'SCOPE', 'VOICE', col); y += 1.3 * U + G;
  const ry = y; [['FILTER 1  CUTOFF', '+30 %', .65], ['OSC 1  FM FROM 2', '+45 %', .72], ['FX 1  DEPTH', '-20 %', .4], ['LFO 1  RATE', '+12 %', .56]].forEach(([n, v, q], i) => { const yy = y + i * 1.55 * U; rect(x0, yy, w, 1.42 * U, 14, C.tile); rect(x0 + w * Math.min(.5, q), yy, w * Math.abs(q - .5), 1.42 * U, 0, col, 'opacity=".4"'); rect(x0 + w * q - 3, yy + 8, 6, 1.42 * U - 16, 3, col); text(x0 + 20, yy + .71 * U, n, 20, C.text, 'start'); text(x0 + w - 74, yy + .71 * U, v, 21, col, 'end'); pathd(`M${x0 + w - 42} ${yy + .71 * U - 9}l18 18m0 -18l-18 18`, 'none', C.dim, 3); });
  num(L, cy + .8 * U, 1); num(R, wy + wh / 2, 2); num(L, sy + .65 * U, 3); num(R, ry + 2.5 * U, 4);
  return explain(TOP + H + 40, [
    ['Acht Quellen, jede mit eigener Farbe', 'Zwei Hüllkurven, zwei LFOs, eine freie Kurve (MSEG), dazu Anschlag, Tonhöhe und Druck. Die Lautstärke hat ihre eigene Hüllkurve, das ist ENV 1.'],
    ['Punkte direkt anfassen', 'Zwischen zwei Punkten ziehen biegt die Kurve. Beim LFO zeichnest du genauso Form und Phase, die MSEG hat freie Punkte.'],
    ['SCOPE: VOICE oder ALL', 'VOICE: jede Note hat ihren eigenen Verlauf. ALL: alle Noten bewegen sich gemeinsam, gut für Wobble im Takt.'],
    ['Die Verbindungen dieser Quelle', 'Ziehen ändert die Tiefe, links von der Mitte ist negativ. Antippen springt zum Regler auf seiner Seite.'],
  ]);
});

page('flux_5_play', () => {
  title('FLUX 5/8: PLAY', 'Die Bühne: acht Macros und zwei XY-Pads');
  let y = head(3); const my = y, M = ['#ff9d5c', '#4ea3ff', '#45d19a', '#ff7fa8', '#ffd24d', '#58d6e6', '#b57bff', '#c9ccd6'];
  ['DARKER', 'OPEN', 'GROWL', 'WIDE', 'PUNCH', 'SPACE', 'MOVE', 'NOISE'].forEach((n, i) => { const v = [.2, .55, .7, .4, .62, .3, .8, .12][i]; field(X0 + 8 + (i % 4) * (w4 + G), y + Math.floor(i / 4) * (2.6 * U + G), w4, 2.6 * U, n, Math.round(v * 100) + ' %', v, M[i]); }); y += 2 * (2.6 * U + G);
  const py = y, ph = 10.4 * U; [['OPEN', 'GROWL', C.filter, .62, .4], ['MOVE', 'SPACE', GENE, .35, .66]].forEach(([a, b, c, px, q], i) => {
    const x = X0 + 8 + i * (w2 + G); win(x, y, w2, ph); for (let k = 1; k < 4; k++) { line(x + w2 * k / 4, y + 4, x + w2 * k / 4, y + ph - 4, '#24272e', 2); line(x + 4, y + ph * k / 4, x + w2 - 4, y + ph * k / 4, '#24272e', 2); }
    if (i) pathd(`M${x + 60} ${y + ph * .8}C${x + 80} ${y + ph * .2} ${x + w2 * .8} ${y + ph * .1} ${x + w2 * .82} ${y + ph * .5}S${x + w2 * .5} ${y + ph * .8} ${x + w2 * px} ${y + ph * q}`, 'none', c, 4, 'stroke-dasharray="3 9" opacity=".8"');
    dot(x + w2 * px, y + ph * q, c, 24); text(x + w2 - 16, y + ph - 20, a + ' >', 17, C.dim, 'end'); text(x + 16, y + 22, '^ ' + b, 17, C.dim, 'start'); if (i) { rect(x + w2 - 92, y + 12, 78, 32, 10, C.ink); text(x + w2 - 53, y + 28, 'LOOP', 16, '#111'); }
  }); y += ph + G + 4;
  const sy = y; [['VOICES', '8'], ['GLIDE', '60 ms'], ['ARP', 'UP 1/16'], ['MPE', 'ON']].forEach(([n, v], i) => scrub(X0 + 8 + i * (w4 + G), y, w4, 1.4 * U, n, v)); y += 1.4 * U + G; [['CHORD', 'OFF'], ['SCALE', 'SONG'], ['BEND', '2 st'], ['SPREAD', '35 %']].forEach(([n, v], i) => scrub(X0 + 8 + i * (w4 + G), y, w4, 1.4 * U, n, v));
  num(L, my + 1.3 * U, 1); num(L, py + ph / 2, 2); num(R, py + 30, 3); num(L, sy + .7 * U, 4);
  return explain(TOP + H + 40, [
    ['Ein Macro bewegt viele Regler', 'Macro lang drücken schaltet es scharf wie eine Quelle, dann auf den Feldern ziehen. Den Namen vergibst du selbst. Alle acht sind im Song automatisierbar.'],
    ['Große Pads für zwei Daumen', 'Jede Achse ist ein Macro. Loslassen hält den Wert, oder er federt zurück (lang drücken auf das Pad).'],
    ['LOOP merkt sich deine Bewegung', 'Einmal mit dem Finger malen, danach läuft die Bahn im Takt weiter und bewegt den Klang ohne dich.'],
    ['Spielweise', 'Stimmen, Gleiten, Arpeggio, Akkorde. MPE: jede Note bekommt eigenen Druck und eigene Tonhöhe, wenn deine Tastatur das sendet.'],
  ]);
});

page('flux_6_fx', () => {
  title('FLUX 6/8: FX', 'Vier Plätze hinter dem Klang, jeder Regler modulierbar');
  let y = head(4); const cy = y, E = [['DRIVE', C.crush, .4], ['CHORUS', '#c884ff', .35], ['DELAY', C.freeze, .45], ['REVERB', C.pan, .3]];
  E.forEach(([n, c, m], i) => { const x = X0 + 8 + i * (w4 + G), a = i == 2; rect(x, y, w4, 2.5 * U, 15, a ? C.tile : C.dark, a ? `stroke="${c}" stroke-width="3"` : ''); text(x + 16, y + .8 * U, (i + 1) + '  ' + n, 20, c, 'start'); rect(x + 16, y + 1.65 * U, w4 - 32, 8, 4, '#484c56'); rect(x + 16, y + 1.65 * U, (w4 - 32) * m, 8, 4, c); }); y += 2.5 * U + G;
  const c = C.freeze, wy = y, wh = 7.9 * U, x0 = X0 + 8, w = W - 16; win(x0, y, w, wh); for (let i = 1; i < 8; i++) line(x0 + w * i / 8, y + 4, x0 + w * i / 8, y + wh - 4, i % 2 ? '#22252b' : '#363a43', 2);
  line(x0, y + wh / 2, x0 + w, y + wh / 2, '#363a43', 2); rect(x0 + 6, y + wh * .1, 9, wh * .8, 4, C.text);
  for (let k = 1; k <= 9; k++) { const a = Math.pow(.72, k - 1) * .36 * wh, x = x0 + w * k * 3 / 32; if (x > x0 + w - 10) break; k % 2 ? rect(x - 6, y + wh / 2 - a, 12, a, 4, c, `opacity="${1 - k * .07}"`) : rect(x - 6, y + wh / 2, 12, a, 4, c, `opacity="${1 - k * .07}"`); }
  text(x0 + w - 14, y + 20, 'LEFT', 15, C.off, 'end'); text(x0 + w - 14, y + wh - 18, 'RIGHT', 15, C.off, 'end'); dot(x0 + w * 3 / 32, y + wh * .5 - .36 * wh, c); y += wh + G;
  const ty = y; [['TYPE', 'PING-PONG'], ['SYNC', '3/16'], ['FREEZE', 'OFF'], ['SLOT', 'ON']].forEach(([n, v], i) => scrub(x0 + i * (w4 + G), y, w4, 1.4 * U, n, v, c)); y += 1.4 * U + G;
  const gy = y; grid(y, 2.4 * U, [['TIME', '3/16', .5], ['FEEDBACK', '72 %', .72, { mods: [[7, .2]] }], ['LOW CUT', '180 Hz', .3], ['HIGH CUT', '6.2 kHz', .72], ['WOW', '15 %', .15], ['WIDTH', '100 %', 1], ['DUCK', '40 %', .4], ['MIX', '45 %', .45, { mods: [[2, -.25]] }]], { col: c });
  strip(); num(L, cy + 1.2 * U, 1); num(R, wy + wh / 2, 2); num(L, gy + 1.2 * U, 3); num(L, gy + 3.7 * U, 4);
  return explain(TOP + H + 40, [
    ['Vier Plätze, frei belegt und sortierbar', 'Antippen öffnet, quer wischen stellt den Anteil, lang drücken und ziehen sortiert um. Zur Wahl stehen dieselben Effekte und Farben wie bei SHARD.'],
    ['Echos zum Anfassen', 'Den Punkt quer ziehen ändert die Zeit (rastet auf den Takt), hoch die Wiederholungen.'],
    ['Effekte reagieren auf dein Spiel', 'Druck auf FEEDBACK, LFO auf MIX, Hüllkurve auf Hallgröße. In normalen Effekten hinter dem Synth geht das nicht so direkt.'],
    ['DUCK macht Platz', 'Das Echo wird leiser, solange du spielst, und kommt in den Pausen hervor.'],
  ]);
});

// ---- genes: four children at the corners, the parent in the middle, and every sound in between ----
const PARENT = { shape: .5, warp: .2, skew: -.25 }, KIDS = [{ shape: .05, warp: .75, skew: .1 }, { shape: .95, warp: 0, skew: .6 }, { shape: .66, warp: .55, skew: -.7 }, { shape: .3, warp: .05, skew: 0 }];
function gene(px, py) { // -1..1
  const m = Math.max(Math.abs(px), Math.abs(py)), a = (px + 1) / 2, b = (py + 1) / 2, k = [(1 - a) * (1 - b), a * (1 - b), (1 - a) * b, a * b], o = {};
  for (const n of ['shape', 'warp', 'skew']) o[n] = mix(PARENT[n], KIDS.reduce((s, c, i) => s + c[n] * k[i], 0), m); return o;
}
page('flux_7_genes', () => {
  title('FLUX 7/8: GENES', 'Klänge züchten: nicht vier Knöpfe, sondern eine Landkarte');
  let y = head(5, 'Sub Wobble (Gen 3)'); const ly = y, ds = 2.6 * U; dice(X0 + 8, y, ds); const lx = X0 + 8 + ds + G, lw = W - 16 - ds - G, w5 = (lw - 4 * G) / 5;
  ['OSC', 'FILTER', 'MOD', 'PLAY', 'FX'].forEach((n, i) => { const x = lx + i * (w5 + G), on = i == 1 || i == 3; rect(x, y, w5, 1.24 * U, 16, on ? C.text : C.dark); lock(x + 24, y + .6 * U, on, on ? C.dark : C.off); text(x + 44, y + .62 * U, n, 18, on ? C.dark : C.text, 'start'); });
  const w3 = (lw - 2 * G) / 3; pill(lx, y + 1.36 * U, w3, 1.24 * U, 'FROM PRESET'); pill(lx + w3 + G, y + 1.36 * U, w3, 1.24 * U, 'BREED A + B'); scrub(lx + 2 * (w3 + G), y + 1.36 * U, w3, 1.24 * U, 'SEED', '#77', GENE); y += ds + G;
  const my = y, mh = 12 * U, x0 = X0 + 8, w = W - 16; win(x0, y, w, mh); const nx = 7, ny = 5, cw = w / nx, ch = mh / ny;
  for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) { const px = i / (nx - 1) * 2 - 1, q = j / (ny - 1) * 2 - 1, corner = Math.abs(px) == 1 && Math.abs(q) == 1, mid = !px && !q, x = x0 + i * cw, yy = y + j * ch; if (corner || mid) rect(x + 5, yy + 5, cw - 10, ch - 10, 12, mid ? C.ink : GENE, 'opacity=".22"'); cycle(x + 18, yy + (corner || mid ? 26 : 18), cw - 36, ch - (corner || mid ? 40 : 36), gene(px, q), corner ? GENE : mid ? C.ink : '#767a88', corner || mid ? 4 : 2.5); if (corner || mid) text(x + cw / 2, yy + 20, mid ? 'PARENT' : 'CHILD ' + (1 + (px > 0) + 2 * (q > 0)), 15, C.text); }
  const at = (a, b) => [x0 + cw / 2 + (a + 1) / 2 * (w - cw), y + ch / 2 + (b + 1) / 2 * (mh - ch)], [ax, ay] = at(.5, -.38); pathd(`M${at(0, 0)}Q${at(.1, -.5)} ${ax} ${ay}`, 'none', '#fff', 4, 'stroke-dasharray="4 10" opacity=".8"'); dot(ax, ay, GENE, 24); y += mh + G;
  const gy = y; field(x0, y, w4, 2.5 * U, 'AMOUNT', '45 %', .45, GENE); field(x0 + w4 + G, y, w4, 2.5 * U, 'SPREAD', '60 %', .6, GENE); rect(x0 + 2 * (w4 + G), y, w4, 2.5 * U, 15, C.tile); text(x0 + 2 * (w4 + G) + w4 / 2, y + 1.25 * U, 'NEW CHILDREN', 20); rect(x0 + 3 * (w4 + G), y, w4, 2.5 * U, 15, GENE); text(x0 + 3 * (w4 + G) + w4 / 2, y + 1.25 * U, 'KEEP', 24, '#111'); y += 2.5 * U + G;
  const hy = y, hw = (w - 5 * 6) / 6; [PARENT, KIDS[3], gene(-.5, .3), gene(.5, -.38)].forEach((o, i) => { const x = x0 + i * (hw + 6), on = i == 3; rect(x, y, hw, 1.95 * U, 12, on ? '#43385a' : C.dark, on ? `stroke="${GENE}" stroke-width="3"` : ''); text(x + 14, y + 18, i, 15, C.dim, 'start'); cycle(x + 30, y + 14, hw - 44, 1.95 * U - 28, o, on ? GENE : '#8b8e98', 3); if (i) text(x - 3, y + .97 * U, '>', 15, C.dim); });
  const x4 = x0 + 4 * (hw + 6); pill(x4, y, hw, 1.95 * U, 'A / B'); pill(x4 + hw + 6, y, hw, 1.95 * U, 'SAVE');
  num(L, my + mh / 2, 1); num(R, my + mh * .3, 2); num(R, ly + .6 * U, 3); num(L, gy + 1.2 * U, 4); num(L, hy + .95 * U, 5); num(L, ly + 1.9 * U, 6);
  return explain(TOP + H + 40, [
    ['Eltern in der Mitte, vier Kinder in den Ecken', 'Jede kleine Welle ist ein echter Klang an dieser Stelle. Außen ist es fremd, innen vertraut.'],
    ['Finger auf die Karte = sofort hören', 'Der Klang gleitet stufenlos mit, während die Musik läuft. Gefällt dir eine Stelle, tippe KEEP: sie wird zum neuen Elternklang.'],
    ['Schlösser: was sich nicht ändern darf', 'Hier bleiben FILTER und PLAY, wie sie sind. Nur OSC, MOD und FX mutieren.'],
    ['AMOUNT und SPREAD', 'AMOUNT: wie weit die Kinder vom Elternklang weg sind. SPREAD: wie verschieden sie untereinander sind. Lautstärke und Tonhöhe bleiben immer brauchbar.'],
    ['Stammbaum', 'Jede Generation bleibt stehen, Antippen geht zurück. A / B vergleicht mit dem Anfang. Gleicher SEED ergibt immer dieselben Kinder.'],
    ['BREED A + B kreuzt zwei Presets', 'Zwei Ecken gehören dann dem einen, zwei dem anderen Klang. Dazwischen liegen Klänge, die keiner programmiert hat.'],
  ]);
});

page('flux_8_aufbau', () => {
  title('FLUX 8/8: Aufbau', 'Signalweg, was schon da ist und in welchen Stufen es entsteht');
  let y = TOP; rect(X0, y, W, 560, 14, C.card); const box = (x, yy, w, h, a, b, c = C.tile, t = C.text) => { rect(x, yy, w, h, 14, c); text(x + w / 2, yy + (b ? h * .36 : h / 2), a, 20, t); if (b) text(x + w / 2, yy + h * .7, b, 15, t == C.text ? C.dim : '#222'); };
  const ar = (x1, y1, x2, y2) => { line(x1, y1, x2, y2, C.dim, 3); const t = Math.atan2(y2 - y1, x2 - x1); pathd(`M${x2 - 11 * Math.cos(t - .5)} ${y2 - 11 * Math.sin(t - .5)}L${x2} ${y2}L${x2 - 11 * Math.cos(t + .5)} ${y2 - 11 * Math.sin(t + .5)}`, 'none', C.dim, 3); };
  ['OSC 1', 'OSC 2', 'OSC 3', 'SUB', 'NOISE'].forEach((n, i) => { box(X0 + 24, y + 28 + i * 66, 150, 54, n, '', i < 3 ? C.ink : '#a8644b', '#111'); line(X0 + 176, y + 55 + i * 66, X0 + 212, y + 55 + i * 66, C.dim, 3); }); line(X0 + 212, y + 55, X0 + 212, y + 319, C.dim, 3); text(X0 + 99, y + 372, 'FM zwischen allen dreien', 15, C.dim);
  ar(X0 + 212, y + 187, X0 + 250, y + 187); box(X0 + 254, y + 150, 130, 74, 'FILTER 1', '', C.filter, '#111'); ar(X0 + 386, y + 187, X0 + 416, y + 187); box(X0 + 420, y + 150, 130, 74, 'FILTER 2', '', '#8f9cff', '#111'); ar(X0 + 552, y + 187, X0 + 582, y + 187); box(X0 + 586, y + 150, 110, 74, 'AMP', 'ENV 1', '#ff9d5c', '#111'); ar(X0 + 698, y + 187, X0 + 728, y + 187); box(X0 + 732, y + 150, 104, 74, '4 x FX', 'Summe', C.freeze, '#111');
  rect(X0 + 236, y + 120, 474, 134, 16, 'none', `stroke="${C.off}" stroke-width="2" stroke-dasharray="7 7"`); text(X0 + 473, y + 100, 'pro Stimme, bis zu 16', 17, C.dim);
  SRC.forEach(([n, c], i) => { const w = (W - 48 - 42) / 8; rect(X0 + 24 + i * (w + 6), y + 430, w, 44, 12, c); text(X0 + 24 + i * (w + 6) + w / 2, y + 452, n, 17, '#111'); }); text(X0 + W / 2, y + 408, 'Quellen und acht Macros steuern jedes Feld', 18, C.text); text(X0 + W / 2, y + 512, 'GENES verändert nur Reglerwerte: es kostet im Spiel keine Rechenzeit', 18, GENE);
  y += 590; text(X0, y, 'Schon in der App', 26, '#fff', 'start'); text(X0 + w2 + 16, y, 'Neu zu bauen', 26, '#fff', 'start'); y += 28;
  const A = ['Wavetables, Unison (Wavetable Osc)', 'Filter-Modelle (Dual Filter)', 'MSEG-Kurven und Hüllkurven', 'FM zwischen Oszillatoren (FM Mod)', 'Arpeggio, viele Effekte', 'Mutation mit Seed (Sting)'], B = ['Form-Morph mit WARP und SKEW', 'HARMONIC, PHASE, STRING', 'Morph im Filter', 'Modulation pro Stimme auf jedes Feld', 'Macros, XY-Pads, Loop', 'Klang-Landkarte und Stammbaum'];
  [[A, C.pan], [B, C.ink]].forEach(([l, c], k) => l.forEach((t, i) => { const x = X0 + k * (w2 + 16); rect(x, y + i * 54, w2, 46, 12, C.card); rect(x, y + i * 54 + 9, 6, 28, 3, c); text(x + 22, y + i * 54 + 23, t, 19, C.text, 'start'); })); y += 6 * 54 + 30;
  return explain(y, [
    ['Stufe 1: spielbar', 'OSC (ANALOG und TABLE), FILTER, zwei Hüllkurven, zwei LFOs und das Modulieren per Ziehen. Damit ist FLUX schon ein vollwertiger Synth.'],
    ['Stufe 2: Bühne und Effekte', 'Macros, XY-Pads mit LOOP, vier Effektplätze, Arpeggio.'],
    ['Stufe 3: GENES', 'Landkarte, Kinder, Stammbaum, BREED. Kommt nach Stufe 2, weil es alle Regler kennen muss.'],
    ['Stufe 4: mehr Klangerzeuger', 'PHASE, HARMONIC, STRING, MSEG und MPE.'],
    ['Akku', 'Oszillatoren und Effekte mit Pegel null rechnen nicht. Wie viele Stimmen dein Handy schafft, messe ich in Stufe 1, bevor mehr dazukommt.'],
  ]);
});

render(__dirname);
