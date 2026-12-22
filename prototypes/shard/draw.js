// Draws the SHARD drafts (pictures only, no app code): node prototypes/shard/draw.js
const { chromium } = require('playwright');
const fs = require('fs'), path = require('path');
const FONT = path.join(__dirname, '../../assets/fonts/OpenSans_SemiCondensed-SemiBold.ttf');
const U = 43, W = 20 * U, PW = 1000, X0 = 70;
const C = { page: '#111217', card: '#262931', group: '#2e313a', tile: '#363a45', dark: '#1f2125', win: '#17191d', text: '#cdd0da', dim: '#8b8e98', off: '#5b5e68', ink: '#ec5b29', inkDark: '#7a3a26',
  filter: '#4ea3ff', reso: '#8f9cff', pan: '#45d19a', crush: '#f3c14b', delay: '#c884ff', freeze: '#58d6e6' };
let out = [];
const esc = s => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;');
const rect = (x, y, w, h, r, f, extra = '') => out.push(`<rect x="${x}" y="${y}" width="${Math.max(0, w)}" height="${Math.max(0, h)}" rx="${r}" fill="${f}" ${extra}/>`);
const text = (x, y, s, size = 22, f = C.text, a = 'middle', extra = '') => out.push(`<text x="${x}" y="${y + size * .36}" font-size="${size}" fill="${f}" text-anchor="${a}" ${extra}>${esc(s)}</text>`);
const line = (x1, y1, x2, y2, c, w = 2, extra = '') => out.push(`<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="${c}" stroke-width="${w}" ${extra}/>`);
const pathd = (d, f, s = 'none', w = 0, extra = '') => out.push(`<path d="${d}" fill="${f}" stroke="${s}" stroke-width="${w}" stroke-linejoin="round" stroke-linecap="round" ${extra}/>`);

// ---- the model: what a slice reads ----
// The input: four on the floor with an off-beat hat and a clap, t in beats.
function src(t) {
  const f = ((t % 1) + 1) % 1, b = ((Math.floor(t) % 4) + 4) % 4;
  let a = 1.0 * Math.exp(-f * 5.2);
  if (f >= .5) a += .5 * Math.exp(-(f - .5) * 11);
  if (b % 2 == 1) a += .3 * Math.exp(-f * 9);
  if (f >= .75 && b == 3) a += .4 * Math.exp(-(f - .75) * 14);
  return Math.min(1, a + .03);
}
const S = (at, len, o = {}) => ({ at, len, back: 0, speed: 1, rep: 1, accel: 0, slope: 0, curve: 0, dry: false, ...o });
// Place p (0..1) of a slice: which repeat, and how far through it.
function sub(s, p) {
  const e = Math.pow(2, s.accel); // >1: the repeats get shorter
  const k = Math.min(s.rep - 1, Math.floor(Math.pow(p, e) * s.rep));
  // Each repeat plays from the start at its own speed, however short it is.
  return { k, q: (p - Math.pow(k / s.rep, 1 / e)) * s.rep };
}
function read(s, p) {
  const { q } = sub(s, p), seg = s.len / s.rep;
  if (s.stop) return s.at - s.back + seg * (q - q * q / 2);
  return s.at - s.back + s.speed * q * seg - (s.speed < 0 ? .004 : 0);
}
function env(s, p) {
  const c = Math.pow(2, s.curve * 2);
  if (s.slope > 0) return 1 - s.slope + s.slope * Math.pow(p, c);
  if (s.slope < 0) return 1 + s.slope * Math.pow(p, 1 / c);
  return 1;
}
const wiggle = i => .55 + .45 * Math.abs(Math.sin(i * 12.9898) * 43758.5453 % 1);
function wave(s, x, w, y, h, col) {
  let d = '';
  for (let i = 0; i < w; i += 2.5) {
    const p = i / w, a = src(read(s, p)) * env(s, p) * wiggle(Math.round((read(s, p) + 64) * 160)) * h / 2;
    d += `M${(x + i).toFixed(1)} ${(y + h / 2 - a).toFixed(1)}V${(y + h / 2 + a).toFixed(1)}`;
  }
  pathd(d, 'none', col, 1.5);
}
const BAR = [S(0, 1, { dry: true }), S(1, .5, { rep: 2 }), S(1.5, .5, { back: 0, speed: -1 }), S(2, .75, { slope: .8, curve: .4, back: 1 }), S(2.75, .25, {}), S(3, 1, { rep: 8, accel: .55, slope: -.35 })];

// ---- parts of the card ----
const pill = (x, y, w, h, s, on = false, size = 21) => { rect(x, y, w, h, 16, on ? C.text : C.dark); text(x + w / 2, y + h / 2, s, size, on ? C.dark : C.text); };
const scrub = (x, y, w, h, n, v, col = C.ink) => { rect(x, y, w, h, 18, C.dark); text(x + 18, y + h / 2, n, 17, C.dim, 'start'); text(x + w - 18, y + h / 2, v, 21, col, 'end'); };
function field(x, y, w, h, n, v, share, col = C.ink, from = 0) {
  const id = 'c' + out.length;
  out.push(`<clipPath id="${id}"><rect x="${x}" y="${y}" width="${w}" height="${h}" rx="15"/></clipPath>`);
  rect(x, y, w, h, 15, C.tile);
  const a = Math.min(from, share), b = Math.max(from, share);
  rect(x + w * a, y, w * (b - a), h, 0, col, `opacity=".42" clip-path="url(#${id})"`);
  rect(x + Math.min(w - 9, Math.max(3, w * share - 3)), y + h * .72, 6, h * .22, 3, col);
  text(x + w / 2, y + h * .26, n, 16, C.dim); text(x + w / 2, y + h * .56, v, 25, C.text);
}
function knob(cx, cy, r, n, v, col = C.ink) {
  text(cx, cy - r - 20, n, 19, '#a5a8b2');
  const at = (a, q) => [cx + Math.sin(a) * q, cy - Math.cos(a) * q], A = -2.8, B = 2.8, m = A + (B - A) * v;
  const arc = (a, b, c) => { const [x1, y1] = at(a, r), [x2, y2] = at(b, r); pathd(`M${x1} ${y1}A${r} ${r} 0 ${b - a > Math.PI ? 1 : 0} 1 ${x2} ${y2}`, 'none', c, 5.5); };
  arc(A, B, '#484c56'); if (v > .01) arc(A, m, col);
  out.push(`<circle cx="${cx}" cy="${cy}" r="${r - 8}" fill="#373a43" stroke="#17181c" stroke-width="4"/>`);
  const [x1, y1] = at(m, r * .28), [x2, y2] = at(m, r * .62); line(x1, y1, x2, y2, C.text, 5, 'stroke-linecap="round"');
}
function lock(x, y, on, col) {
  pathd(`M${x - 6} ${y - 2}v-6a6 6 0 0 1 12 0${on ? 'v6' : 'v1'}`, 'none', col, 3); rect(x - 10, y - 2, 20, 15, 4, col);
}
function dice(x, y, s) {
  rect(x, y, s, s, 24, C.dark); const p = s * .2, q = s - 2 * p;
  rect(x + p, y + p, q, q, 13, 'none', `stroke="${C.ink}" stroke-width="6"`);
  for (const [a, b] of [[.26, .26], [.74, .26], [.5, .5], [.26, .74], [.74, .74]]) out.push(`<circle cx="${x + p + q * a}" cy="${y + p + q * b}" r="6.5" fill="${C.ink}"/>`);
}
const TABS = ['CUT', 'FX', 'GEN', 'LIVE'];
// The card's frame down to the actions row; returns the y under it.
function head(y, tab, h, locks = [0, 0, 0, 0]) {
  rect(X0, y, W, h, 14, C.card); rect(X0, y, W, 1.75 * U, 14, C.ink); text(X0 + W / 2, y + .87 * U, 'SHARD', 23, '#111');
  y += 1.75 * U;
  TABS.forEach((t, i) => { const w = W / 4; text(X0 + w * (i + .5), y + .65 * U, t, 22, i == tab ? C.text : C.off); rect(X0 + w * i + 2, y + 1.28 * U, w - 4, 7, 0, i == tab ? C.text : '#353841'); });
  y += 1.65 * U;
  if (tab == 3) return y;
  dice(X0 + 6, y, 2.6 * U);
  const lx = X0 + 6 + 2.6 * U + 12, lw = W - 2.6 * U * 2 - 36, names = ['CUTS', 'TIME', 'SHAPE', 'FX'];
  names.forEach((n, i) => { const w = (lw - 24) / 4, x = lx + i * (w + 8), on = locks[i]; rect(x, y, w, 1.24 * U, 16, on ? C.text : C.dark); lock(x + 25, y + .6 * U, on, on ? C.dark : C.off); text(x + 46, y + .62 * U, n, 19, on ? C.dark : C.text, 'start'); });
  const y2 = y + 1.36 * U, w3 = (lw - 16) / 3;
  pill(lx, y2, w3, 1.24 * U, 'MUTATE'); scrub(lx + w3 + 8, y2, w3, 1.24 * U, 'SLOT', '2'); scrub(lx + 2 * (w3 + 8), y2, w3, 1.24 * U, 'SEED', '#214');
  const ex = X0 + W - 2.6 * U - 6; rect(ex, y, 2.6 * U, 2.6 * U, 24, C.dark);
  const c = [ex + 1.3 * U, y + 1.3 * U]; for (const a of [-1, 1]) for (const b of [-1, 1]) pathd(`M${c[0] + a * 6} ${c[1] + b * 14}h${a * 9}v${-b * 9}`, 'none', C.text, 3.5);
  return y + 2.75 * U;
}
// The slice window over one bar: flags, waves, repeats.
function windowOf(y, h, slices, sel, o = {}) {
  const x0 = X0 + 8, w = W - 16, fl = o.flags === false ? 0 : 1.15 * U, bx = b => x0 + b / 4 * w;
  rect(x0, y, w, fl + h, 8, C.win);
  for (let i = 0; i < 17; i++) line(bx(i / 4), y + fl, bx(i / 4), y + fl + h, i % 4 ? '#22252b' : '#363a43', i % 4 ? 1.5 : 2);
  slices.forEach((s, i) => {
    const x = bx(s.at), sw = s.len / 4 * w, on = i === sel;
    if (on) rect(x, y + fl, sw, h, 0, C.ink, 'opacity=".22"'); else if (i % 2) rect(x, y + fl, sw, h, 0, '#fff', 'opacity=".025"');
    for (let k = 1, last = 0; s.rep > 1 && k < 400; k++) { const q = sub(s, k / 400).k; if (q != last) { line(x + sw * k / 400, y + fl + 6, x + sw * k / 400, y + fl + h - 6, on ? C.ink : '#777b86', 1.8, 'stroke-dasharray="7 6"'); last = q; } }
    wave(s, x + 2, sw - 4, y + fl + 6, h - 12, s.dry ? '#6d717c' : on ? C.ink : '#c9896f');
    if (s.slope) { let d = ''; for (let k = 0; k <= 40; k++) d += `${k ? 'L' : 'M'}${x + sw * k / 40} ${y + fl + h / 2 - env(s, k / 40) * (h / 2 - 12)}`; pathd(d, 'none', C.text, 3); }
    line(x, y, x, y + fl + h, on ? C.ink : C.text, 2.5);
    if (fl) {
      rect(x, y, Math.min(1.02 * U, sw - 2), fl - 4, 5, on ? C.ink : C.text); text(x + Math.min(1.02 * U, sw - 2) / 2, y + fl / 2 - 2, i + 1, 19, on ? '#fff' : '#17181c');
      if (sw > 2.6 * U) { const tag = s.dry ? 'DRY' : [s.rep > 1 ? 'x' + s.rep : '', s.speed < 0 ? 'REV' : '', s.slope > 0 ? 'SWELL' : ''].filter(Boolean).join(' '); text(x + 1.2 * U, y + fl / 2 - 2, tag, 17, on ? C.ink : C.dim, 'start'); }
    }
  });
  if (o.head !== undefined) { const x = bx(o.head); line(x, y, x, y + fl + h, '#fff', 3); }
  return y + fl + h;
}
// The phrase as four small bars.
function phrase(y, open, fills) {
  const w = (W - 16 - 18) / 4;
  fills.forEach((f, b) => {
    const x = X0 + 8 + b * (w + 6); rect(x, y, w, .95 * U, 8, b == open ? '#3b3f4a' : C.dark, b == open ? `stroke="${C.text}" stroke-width="2"` : '');
    text(x + 13, y + .47 * U, b + 1, 15, C.dim); let q = 0;
    f.forEach(([len, rep]) => { const px = x + 28 + (w - 36) * q / 16, pw = (w - 36) * len / 16; for (let k = 0; k < rep; k++) rect(px + pw * k / rep, y + .22 * U, pw / rep - 2, .5 * U, 2, rep > 1 ? C.ink : '#767a85'); q += len; });
  });
  return y + 1.05 * U;
}
const FILLS = [[[4, 1], [4, 1], [4, 1], [4, 1]], [[4, 1], [4, 1], [4, 1], [2, 1], [2, 2]], [[4, 1], [2, 2], [2, 1], [3, 1], [1, 1], [4, 1]], [[4, 1], [2, 2], [2, 1], [3, 1], [1, 1], [4, 8]]];

// ---- the page around it: a title, numbers on the card, and what they mean ----
let notes = [];
const num = (x, y, n) => { out.push(`<circle cx="${x}" cy="${y}" r="19" fill="#fff" stroke="#111217" stroke-width="4"/>`); text(x, y, n, 21, '#111'); };
function title(t, s) { text(X0, 52, t, 38, '#fff', 'start'); text(X0, 98, s, 23, C.dim, 'start'); }
function wrap(s, max) { const r = ['']; for (const w of s.split(' ')) (r[r.length - 1] + ' ' + w).length > max ? r.push(w) : r[r.length - 1] += (r[r.length - 1] ? ' ' : '') + w; return r; }
function explain(y, list) {
  list.forEach(([h, t], i) => {
    num(X0 + 20, y + 14, i + 1); text(X0 + 56, y + 13, h, 25, '#fff', 'start'); y += 46;
    for (const l of wrap(t, 78)) { text(X0 + 56, y, l, 22, '#b4b7c1', 'start'); y += 31; } y += 20;
  }); return y;
}
const pages = {};
function page(name, fn) { out = []; const h = fn(); pages[name] = `<svg xmlns="http://www.w3.org/2000/svg" width="${PW}" height="${Math.round(h)}" font-family="App"><rect width="100%" height="100%" fill="${C.page}"/>${out.join('')}</svg>`; }

page('shard_1_cut', () => {
  title('SHARD 1/6: CUT', 'Zeit-Ebene: jede Scherbe liest anders aus dem Puffer');
  const top = 140; let y = head(top, 0, 23.5 * U); const wy = y;
  y = windowOf(y, 7.4 * U, BAR, 5, { head: 1.72 }) + 8; const py = y; y = phrase(y, 3, FILLS) + 4;
  const g = 8, w5 = (W - 16 - 4 * g) / 5; const by = y;
  ['REVERSE', 'DRY', 'SPLIT', 'JOIN', 'COPY'].forEach((n, i) => { rect(X0 + 8 + i * (w5 + g), y, w5, 1.65 * U, 15, C.tile); text(X0 + 8 + i * (w5 + g) + w5 / 2, y + .82 * U, n, 19); });
  y += 1.65 * U + g; const fy = y, w4 = (W - 16 - 3 * g) / 4, F = [['REPEAT', 'x8', .47], ['ACCEL', '+55 %', .78, .5], ['READ', 'LIVE', 0], ['SPEED', '1.0x', .75, .75], ['SLOPE', 'FADE 35 %', .33, .5], ['CURVE', '0', .5, .5], ['DROP', '0 st', .5, .5], ['MIX', '100 %', 1]];
  F.forEach(([n, v, s, f], i) => field(X0 + 8 + (i % 4) * (w4 + g), y + Math.floor(i / 4) * (2.6 * U + g), w4, 2.6 * U, n, v, s, C.ink, f || 0));
  const L = X0 - 28, R = X0 + W + 28; num(L, wy + .5 * U, 1); num(R, wy + 4.5 * U, 2); num(L, wy + 4.5 * U, 3); num(R, py + .5 * U, 4); num(R, fy + 2.6 * U, 5);
  return explain(top + 23.5 * U + 40, [
    ['Fahnen = Schnitte', 'Fahne ziehen verschiebt den Schnitt (rastet ein), nach oben wegziehen löscht ihn. Tipp ins Fahnenband setzt einen neuen. Gleiche Bedienung wie SLICE im Audio-Editor.'],
    ['In der Scherbe hoch wischen = mehr Repeats', 'x1 bis x16, die gestrichelten Linien zeigen sie sofort. Tippen wählt aus, die großen Felder unten gelten dann für diese Scherbe.'],
    ['Graue Scherben sind DRY', 'Hier läuft der Groove unberührt durch. Alles Farbige ist verändert. So siehst du auf einen Blick, wie viel vom Original übrig ist.'],
    ['Phrase aus 1, 2, 4 oder 8 Takten', 'Tippen öffnet den Takt oben. Orange Striche sind Repeats: hier baut sich der Takt 4 zum Turnaround auf.'],
    ['Acht Werte pro Scherbe', 'ACCEL macht die Repeats immer schneller oder langsamer, DROP stimmt jeden Repeat tiefer oder höher, READ springt bis zu 2 Takte zurück, SPEED geht bis Tape-Stop, MIX blendet nur diese Scherbe.'],
  ]);
});

page('shard_2_funktion', () => {
  title('SHARD 2/6: So liest eine Scherbe', 'Oben: Leseposition im Puffer über die Zeit. Unten: was du hörst.');
  const T = [
    ['DRY', 'Leseposition läuft mit der Zeit mit', S(4, 1)], ['REPEAT x4', 'springt 4-mal an den Anfang zurück', S(4, 1, { rep: 4 })],
    ['REPEAT x8 + ACCEL', 'Sprünge werden immer dichter', S(4, 1, { rep: 8, accel: .8 })], ['REVERSE', 'läuft ab dem Schnitt rückwärts', S(4, 1, { speed: -1 })],
    ['SPEED 0.5x', 'halbes Tempo, eine Oktave tiefer', S(4, 1, { speed: .5 })], ['TAPE STOP', 'wird langsamer, bis das Band steht', S(4, 1, { stop: true })],
    ['READ -1 BEAT', 'spielt den Schlag davor noch einmal', S(4, 1, { back: 1 })], ['SWELL 90 %', 'schwillt an statt hart zu schneiden', S(4, 1, { back: 0, rep: 4, slope: .9, curve: .4 })],
  ];
  const w = (W - 20) / 2, h = 330; let y0 = 140;
  T.forEach(([n, t, s], i) => {
    const x = X0 + (i % 2) * (w + 20), y = y0 + Math.floor(i / 2) * (h + 18); rect(x, y, w, h, 14, C.card);
    text(x + 20, y + 30, n, 24, C.ink, 'start'); text(x + 20, y + 60, t, 19, C.dim, 'start');
    const gx = x + 20, gw = w - 40, gy = y + 84, gh = 120; rect(gx, gy, gw, gh, 6, C.win);
    const Y = v => gy + gh * (1 - (v - 3) / 2); // beats 3..5 of the input
    line(gx, Y(4), gx + gw, Y(4), '#3a3e48', 1.5, 'stroke-dasharray="5 6"'); line(gx, Y(4), gx + gw, Y(5), '#565a66', 2, 'stroke-dasharray="3 6"');
    let d = '', last = -1; for (let k = 0; k < 400; k++) { const p = k / 400, q = sub(s, p).k; d += `${q != last ? 'M' : 'L'}${(gx + gw * p).toFixed(1)} ${Y(read(s, p)).toFixed(1)}`; last = q; } pathd(d, 'none', C.ink, 4);
    text(gx + 8, gy + gh - 14, 'früher', 14, C.off, 'start'); text(gx + 8, gy + 14, 'jetzt', 14, C.off, 'start');
    rect(gx, gy + gh + 10, gw, 96, 6, C.win); wave(s, gx + 2, gw - 4, gy + gh + 12, 92, '#c9896f');
    if (s.slope) { let e = ''; for (let k = 0; k <= 40; k++) e += `${k ? 'L' : 'M'}${gx + gw * k / 40} ${gy + gh + 58 - env(s, k / 40) * 42}`; pathd(e, 'none', C.text, 3); }
  });
  return explain(y0 + 4 * (h + 18) + 24, [
    ['Der Puffer kennt nur die Vergangenheit', 'Die gestrichelte Schräge ist „jetzt“. Schneller als 1x würde sie überholen: dann startet die Scherbe von selbst weit genug davor.'],
    ['Kein Knacken', 'An jedem Schnitt und jedem Sprung blenden zwei Leseköpfe ineinander (einstellbar 0 bis 20 ms, Standard 3 ms). Bei sehr kurzen Repeats wird die Blende automatisch kürzer.'],
    ['SLOPE ist eine echte Hüllkurve, kein Gate', 'Links FADE, rechts SWELL, dazu CURVE für die Biegung. Sie gilt wahlweise für die ganze Scherbe oder für jeden Repeat einzeln.'],
  ]);
});

const FX = [['FILTER', C.filter, [[.95, .95], [.95, .5], [.3, .9], [.15, .85], null, [1, .12]]], ['RESO', C.reso, [null, [.2, .5], null, [.3, .8], null, [.3, .9]]], ['PAN', C.pan, [null, [.1, .1], [.05, .95], null, [.9, .9], [.5, .5, 1]]], ['CRUSH', C.crush, [null, null, null, null, [.7, .7], [0, .8]]], ['DELAY', C.delay, [null, null, null, [0, .6], null, null]], ['FREEZE', C.freeze, [null, null, null, null, null, [0, .55]]]];
function lane(y, h, [n, col, v], big, sel) {
  const lx = 3.1 * U, x0 = X0 + 8 + lx, w = W - 16 - lx; rect(X0 + 8, y, lx - 5, h, 8, big ? col : C.dark); text(X0 + 8 + (lx - 5) / 2, y + h / 2, n, 18, big ? '#111' : col); rect(x0, y, w, h, 6, C.win);
  BAR.forEach((s, i) => {
    const x = x0 + s.at / 4 * w, sw = s.len / 4 * w; line(x, y, x, y + h, '#363a43', 1.5); if (i == sel) rect(x, y, sw, h, 0, col, 'opacity=".12"');
    if (!v[i]) { line(x + 8, y + h / 2, x + sw - 8, y + h / 2, '#3b3f49', 2, 'stroke-dasharray="4 6"'); return; }
    const [a, b, alt] = v[i], Y = q => y + h - 7 - q * (h - 14); let d = '', f = '';
    if (alt) { for (let k = 0; k < 8; k++) { const p0 = Math.pow(k / 8, 1 / Math.pow(2, .55)), p1 = Math.pow((k + 1) / 8, 1 / Math.pow(2, .55)), q = k % 2 ? .5 + k * .065 : .5 - k * .065; d += `${k ? 'L' : 'M'}${x + sw * p0} ${Y(q)}L${x + sw * p1} ${Y(q)}`; } }
    else for (let k = 0; k <= 24; k++) { const p = k / 24, q = a + (b - a) * (big ? Math.pow(p, .55) : p); d += `${k ? 'L' : 'M'}${x + 3 + (sw - 6) * p} ${Y(q)}`; }
    if (!alt) pathd(d + `L${x + sw - 3} ${y + h - 3}L${x + 3} ${y + h - 3}Z`, col, 'none', 0, 'opacity=".16"'); pathd(d, 'none', col, big ? 4.5 : 3);
    if (big && i == sel) { for (const [px, q] of [[x + 12, a], [x + sw - 12, b]]) out.push(`<circle cx="${px}" cy="${Y(q)}" r="11" fill="${col}" stroke="#fff" stroke-width="3"/>`); }
  });
}
page('shard_3_fx', () => {
  title('SHARD 3/6: FX', 'Effekt-Ebene: dieselben Scherben, jede mit eigener Rampe');
  const top = 140; let y = head(top, 1, 23.5 * U, [1, 1, 0, 0]);
  y += 2; const wy = y; const lx = 3.1 * U, x0 = X0 + 8 + lx, w = W - 16 - lx; rect(x0, y, w, 1.7 * U, 6, C.win); text(X0 + 8 + lx / 2, y + .85 * U, 'CUTS', 17, C.dim);
  BAR.forEach((s, i) => { const x = x0 + s.at / 4 * w, sw = s.len / 4 * w; if (i == 5) rect(x, y, sw, 1.7 * U, 0, C.ink, 'opacity=".2"'); wave(s, x + 2, sw - 4, y + 4, 1.7 * U - 8, s.dry ? '#6d717c' : '#c9896f'); line(x, y, x, y + 1.7 * U, C.text, 2); });
  y += 1.8 * U; const ly = y; lane(y, 5.3 * U, FX[0], true, 5); y += 5.4 * U; const l2 = y;
  FX.slice(1).forEach(l => { lane(y, 1.02 * U, l, false, 5); y += 1.1 * U; }); y += 6;
  const g = 8, w4 = (W - 16 - 3 * g) / 4, sy = y; scrub(X0 + 8, y, w4 * 2 + g, 1.4 * U, 'RAMP', 'ACROSS SLICE', C.filter); scrub(X0 + 8 + 2 * (w4 + g), y, w4, 1.4 * U, 'TYPE', 'LP 24', C.filter); scrub(X0 + 8 + 3 * (w4 + g), y, w4, 1.4 * U, 'LANE', 'ON', C.filter); y += 1.4 * U + g; const fy = y;
  [['FROM', '18.0 kHz', 1], ['TO', '140 Hz', .12], ['CURVE', '+40 %', .7, .5], ['AMOUNT', '100 %', 1]].forEach(([n, v, s, f], i) => field(X0 + 8 + i * (w4 + g), y, w4, 2.55 * U, n, v, s, C.filter, f || 0));
  const L = X0 - 28, R = X0 + W + 28; num(L, l2 + 2.7 * U, 1); num(R, ly + 2.6 * U, 2); num(R, l2 + 1.6 * U, 3); num(L, sy + .7 * U, 4); num(L, top + 4.0 * U, 5);
  return explain(top + 23.5 * U + 40, [
    ['Sechs Effekt-Spuren', 'Antippen macht eine Spur groß. FILTER, RESO, PAN, CRUSH (Bit + Samplerate), DELAY (kurz, auf Töne der Tonart gestimmt), FREEZE (hält den Klang als Fläche).'],
    ['Mit Finger oder S Pen einzeichnen', 'Ein Strich über mehrere Scherben zeichnet alle Rampen auf einmal. Die zwei Punkte der gewählten Scherbe sind Start und Ende, dazwischen ziehen biegt die Kurve.'],
    ['Beispiel: Panorama-Fahrt rückwärts', 'Scherbe 3 läuft rückwärts und wandert dabei von links nach rechts. Schnitt und Effekt gehören immer zusammen, auch beim Verschieben.'],
    ['RAMP: drei Arten', 'ACROSS SLICE: eine Fahrt über die ganze Scherbe. STAIRS: jeder Repeat hält seinen eigenen Wert (siehe PAN in Scherbe 6). EACH REPEAT: die Rampe startet bei jedem Repeat neu.'],
    ['Schlösser immer sichtbar', 'Hier sind CUTS und TIME gesperrt. Der Würfel erfindet nur Hüllkurven und Effekte neu, der Stutter-Groove bleibt genau so.'],
  ]);
});

page('shard_4_gen', () => {
  title('SHARD 4/6: GEN', 'Generator-Ebene: würfeln, aber musikalisch');
  const top = 140; let y = head(top, 2, 23.5 * U, [0, 0, 0, 1]);
  const wy = y; y = windowOf(y, 4.7 * U, BAR, undefined, { head: 2.3 }) + 8; const py = y; y = phrase(y, 3, FILLS) + 6;
  const my = y; rect(X0 + 8, y, W - 16, 1.75 * U, 18, C.dark); rect(X0 + 8, y, (W - 16) * .38, 1.75 * U, 18, C.ink, 'opacity=".42"'); rect(X0 + 8 + (W - 16) * .38 - 4, y + 8, 8, 1.75 * U - 16, 4, C.ink);
  text(X0 + 28, y + .87 * U, 'NOW', 20, C.text, 'start'); text(X0 + W / 2, y + .87 * U, 'MORPH 38 %', 22); text(X0 + W - 28, y + .87 * U, 'NEW', 20, C.text, 'end'); y += 1.75 * U + 8;
  const ky = y; rect(X0 + 8, y, W - 16, 6.4 * U, 26, C.group);
  [['DENSITY', .55], ['REPEATS', .6], ['REVERSE', .25], ['FILL BIAS', .85], ['SWELL', .62], ['TIME JUMP', .2], ['MOTION', .7], ['SWING', .1]].forEach(([n, v], i) => knob(X0 + W / 8 + (i % 4) * W / 4, y + 1.95 * U + Math.floor(i / 4) * 3.05 * U, 37, n, v)); y += 6.4 * U + 8;
  const sy = y, w3 = (W - 32) / 3; scrub(X0 + 8, y, w3, 1.45 * U, 'ANCHOR', 'BEAT 1'); scrub(X0 + 16 + w3, y, w3, 1.45 * U, 'NEW', 'EVERY 4 BARS'); scrub(X0 + 24 + 2 * w3, y, w3, 1.45 * U, 'STYLE', 'ROLLS');
  const L = X0 - 28, R = X0 + W + 28; num(L, top + 4.7 * U, 1); num(L, my + .87 * U, 2); num(R, ky + 1.9 * U, 3); num(R, py + .5 * U, 3); num(L, ky + 5 * U, 4); num(L, sy + .7 * U, 5);
  return explain(top + 23.5 * U + 40, [
    ['Würfel und MUTATE', 'Der Würfel macht ein neues Muster, MUTATE ändert nur ein bis drei Scherben. Gesperrte Ebenen bleiben unberührt. Gleicher SEED und gleiche Regler ergeben immer dasselbe Muster.'],
    ['MORPH: vom alten zum neuen Muster', 'Werte gleiten, Schnitte kippen einzeln um, die am Phrasenende zuerst. Bei 38 % ist der Groove noch deiner, nur der Turnaround ist schon neu. Automatisierbar.'],
    ['FILL BIAS schiebt Repeats ans Phrasenende', 'Bei 0 % verteilen sie sich gleichmäßig, bei 100 % liegen sie nur im letzten Takt. So entstehen Turnarounds von selbst, der Hauptgroove läuft sauber durch.'],
    ['SWELL statt Gate', 'Neue Scherben bekommen passende Hüllkurven: links abfallend, rechts anschwellend. Für Spannung in dunklem Techno und Psytrance.'],
    ['ANCHOR schützt den Kick', 'Die gewählten Schläge bleiben immer DRY (aus, 1, 1+3 oder alle vier). NEW würfelt auf Wunsch von selbst alle paar Takte.'],
  ]);
});

page('shard_5_live', () => {
  title('SHARD 5/6: LIVE', 'Acht Muster als Performance-Bänke');
  const top = 140; let y = head(top, 3, 23.5 * U); y += 4; const g = 10, w2 = (W - 16 - g) / 2, ph = 3.65 * U, py = y;
  const P = [['1', 'MICRO GROOVE', 25, [[4, 1], [2, 1], [2, 2], [4, 1], [3, 1], [1, 2]]], ['2', 'STUTTER FILL', 80, [[4, 1], [2, 2], [2, 1], [4, 4], [4, 8]]], ['3', 'BUFFER TEAR', 100, [[2, 4], [2, 1], [4, 8], [1, 1], [3, 3], [4, 16]]], ['4', 'REVERSE SWELL', 70, [[4, 1], [4, 'up'], [2, 1], [6, 'up']]], ['5', 'FILTER WALK', 60, [[4, 'dn', C.filter], [4, 'up', C.filter], [4, 'dn', C.filter], [4, 'up', C.filter]]], ['6', 'TAPE STOP', 100, [[4, 1], [4, 1], [2, 1], [6, 'dn']]], ['7', 'EMPTY', 0, []], ['8', 'EMPTY', 0, []]];
  P.forEach(([n, t, m, f], i) => {
    const x = X0 + 8 + (i % 2) * (w2 + g), yy = y + Math.floor(i / 2) * (ph + g), on = i == 1, nx = i == 2, e = !f.length;
    rect(x, yy, w2, ph, 18, on ? C.ink : e ? C.dark : C.tile, nx ? `stroke="${C.ink}" stroke-width="4" stroke-dasharray="14 9"` : ''); const c = on ? '#111' : e ? C.off : C.text;
    text(x + 22, yy + 32, n, 30, c, 'start'); text(x + 56, yy + 32, t, 21, c, 'start'); if (!e) text(x + w2 - 20, yy + 32, m + ' %', 20, on ? '#111' : C.dim, 'end');
    let q = 0; const fx = x + 20, fw = w2 - 40; f.forEach(([len, rep, col]) => { const px = fx + fw * q / 16, pw = fw * len / 16, t = yy + 64, b = yy + ph - 24; if (rep == 'up') pathd(`M${px + 2} ${b - 5}L${px + pw - 5} ${t + 2}V${b - 2}H${px + 2}Z`, col || C.ink); if (rep == 'dn') pathd(`M${px + 2} ${t + 2}L${px + pw - 5} ${b - 5}V${b - 2}H${px + 2}Z`, col || C.ink); for (let k = 0; k < rep; k++) rect(px + pw * k / rep, yy + 64, pw / rep - 3, ph - 88, 4, on ? '#3a1a0e' : rep > 1 ? C.ink : '#7b7f8b'); q += len; });
    if (nx) text(x + w2 / 2, yy + ph - 12, 'NEXT BAR', 15, C.ink); if (e) text(x + w2 / 2, yy + ph / 2 + 14, '+', 40, C.off);
  }); y += 4 * (ph + g) + 2;
  const sy = y, w4 = (W - 16 - 24) / 4; scrub(X0 + 8, y, w4, 1.5 * U, 'START', 'BAR'); scrub(X0 + 16 + w4, y, w4, 1.5 * U, 'PADS', 'HOLD'); pill(X0 + 24 + 2 * w4, y, w4, 1.5 * U, 'CHAIN'); pill(X0 + 32 + 3 * w4, y, w4, 1.5 * U, 'BYPASS'); y += 1.5 * U + 8;
  const fy = y; field(X0 + 8, y, w2, 2.6 * U, 'MODULE MIX', '80 %', .8); field(X0 + 8 + w2 + g, y, w2, 2.6 * U, 'LOW KEEP', '120 Hz', .35);
  const L = X0 - 28, R = X0 + W + 28; num(L, py + ph / 2, 1); num(L, py + ph * 1.5 + g, 2); num(L, sy + .75 * U, 3); num(R, fy + 1.3 * U, 4);
  return explain(top + 23.5 * U + 40, [
    ['Jedes Muster hat seinen eigenen MIX', 'Leise Mikro-Grooves auf 1, Stutter-Fill auf 2, kompletter Puffer-Abriss auf 3. Beim Umschalten blendet SHARD kurz über, nichts knackt.'],
    ['Gestrichelt = kommt als Nächstes', 'START legt fest, wann gewechselt wird: sofort, zum Schlag, Takt oder Phrasenende. Du tippst locker vorher, der Wechsel sitzt trotzdem.'],
    ['PADS: HOLD oder LATCH', 'HOLD spielt das Muster nur, solange dein Finger liegt, danach läuft das vorige weiter. LATCH bleibt an. CHAIN reiht Muster auf, wie bei Sting. Das Muster ist auch automatisierbar.'],
    ['LOW KEEP hält den Bass sauber', 'Alles unter dieser Frequenz geht unberührt vorbei. Kick und Bass bleiben fest, während oben alles zerbricht. Auf 0 ist es aus.'],
  ]);
});

page('shard_6_aufbau', () => {
  title('SHARD 6/6: Touch und Technik', 'Alle Gesten auf einen Blick, und was im Motor passiert');
  let y = 140; const G = [['Tippen', 'Scherbe wählen', 'tap'], ['Hoch / runter', 'Repeats (CUT) oder Wert (FX)', 'v'], ['Quer zeichnen', 'Verlauf über viele Scherben', 'h'], ['Fahne ziehen', 'Schnitt verschieben', 'flag'], ['Fahne hoch weg', 'Schnitt löschen', 'up'], ['Halten + ziehen', 'Scherbe umsortieren', 'hold']];
  const w3 = (W - 24) / 3; G.forEach(([a, b, k], i) => {
    const x = X0 + (i % 3) * (w3 + 12), yy = y + Math.floor(i / 3) * 232; rect(x, yy, w3, 220, 14, C.card); const cx = x + w3 / 2, cy = yy + 74; rect(x + 24, yy + 22, w3 - 48, 104, 8, C.win);
    const dot = (a, b) => out.push(`<circle cx="${a}" cy="${b}" r="15" fill="${C.ink}" stroke="#fff" stroke-width="3"/>`), ar = (x1, y1, x2, y2) => { line(x1, y1, x2, y2, '#fff', 4, 'stroke-linecap="round"'); const t = Math.atan2(y2 - y1, x2 - x1); pathd(`M${x2 - 13 * Math.cos(t - .5)} ${y2 - 13 * Math.sin(t - .5)}L${x2} ${y2}L${x2 - 13 * Math.cos(t + .5)} ${y2 - 13 * Math.sin(t + .5)}`, 'none', '#fff', 4); };
    if (k == 'tap') { rect(cx - 40, yy + 22, 80, 104, 0, C.ink, 'opacity=".25"'); dot(cx, cy); }
    if (k == 'v') { for (const d of [-24, 0, 24]) line(cx - 30 + d, yy + 30, cx - 30 + d, yy + 118, C.ink, 2, 'stroke-dasharray="6 5"'); dot(cx + 40, cy + 26); ar(cx + 40, cy + 4, cx + 40, cy - 36); }
    if (k == 'h') { pathd(`M${x + 44} ${cy + 30}C${cx - 30} ${cy + 26} ${cx} ${cy - 40} ${x + w3 - 62} ${cy - 24}`, 'none', C.filter, 5); dot(x + w3 - 56, cy - 24); }
    if (k == 'flag' || k == 'up') { line(cx, yy + 22, cx, yy + 126, C.text, 3); rect(cx, yy + 24, 36, 34, 4, C.text); if (k == 'flag') { dot(cx + 18, yy + 42); ar(cx + 44, yy + 42, cx + 84, yy + 42); } else { dot(cx + 18, yy + 70); ar(cx + 18, yy + 50, cx + 18, yy + 8); } }
    if (k == 'hold') { line(cx + 74, yy + 22, cx + 74, yy + 126, C.ink, 5); rect(cx - 50, yy + 34, 62, 82, 8, C.inkDark, `stroke="${C.ink}" stroke-width="3"`); dot(cx - 19, cy); ar(cx + 22, cy, cx + 60, cy); }
    text(cx, yy + 154, a, 22, '#fff'); wrap(b, 26).forEach((l, j) => text(cx, yy + 182 + j * 22, l, 18, C.dim));
  }); y += 2 * 232 + 18;
  text(X0, y + 14, 'Signalweg', 27, '#fff', 'start'); y += 46;
  const box = (x, y, w, h, a, b, col = C.tile, tc = C.text) => { rect(x, y, w, h, 12, col); text(x + w / 2, y + (b ? h * .36 : h / 2), a, 20, tc); if (b) text(x + w / 2, y + h * .7, b, 15, tc == C.text ? C.dim : tc); };
  const arrow = (x1, y1, x2, y2) => { line(x1, y1, x2, y2, C.dim, 3); const t = Math.atan2(y2 - y1, x2 - x1); pathd(`M${x2 - 10 * Math.cos(t - .5)} ${y2 - 10 * Math.sin(t - .5)}L${x2} ${y2}L${x2 - 10 * Math.cos(t + .5)} ${y2 - 10 * Math.sin(t + .5)}`, 'none', C.dim, 3); };
  rect(X0, y, W, 390, 14, C.card); const a = X0 + 20;
  box(a, y + 30, 120, 74, 'INPUT'); arrow(a + 122, y + 67, a + 166, y + 67); box(a + 170, y + 30, 170, 74, 'LOW KEEP', 'Weiche'); arrow(a + 342, y + 67, a + 386, y + 67); box(a + 390, y + 30, 200, 74, 'RINGPUFFER', 'feste Größe'); arrow(a + 592, y + 67, a + 636, y + 67); box(a + 640, y + 30, 180, 74, '2 LESEKÖPFE', 'Slice, Repeat, Speed', C.ink, '#111');
  arrow(a + 730, y + 106, a + 730, y + 146); box(a + 640, y + 150, 180, 74, 'SLOPE', 'Hüllkurve', C.ink, '#111');
  const f = [['CRUSH', C.crush], ['FILTER', C.filter], ['DELAY', C.delay], ['FREEZE', C.freeze], ['PAN', C.pan]]; f.forEach(([n, c], i) => { const x = a + 514 - i * 126; box(x, y + 150, 106, 74, n, '', c, '#111'); arrow(i ? x + 124 : a + 638, y + 187, x + 109, y + 187); });
  arrow(a + 62, y + 226, a + 62, y + 286); box(a, y + 290, 170, 74, 'MIX', 'Scherbe x Muster'); arrow(a + 172, y + 327, a + 636, y + 327); box(a + 640, y + 290, 180, 74, 'OUTPUT');
  pathd(`M${a + 255} ${y + 106}V${y + 127}H${a - 9}V${y + 306}H${a - 2}`, 'none', C.off, 3, 'stroke-dasharray="6 6"'); text(a + 270, y + 126, 'Bass unberührt', 15, C.off, 'start');
  y += 420;
  return explain(y, [
    ['Echtzeit-sicher', 'Der Puffer wird einmal beim Laden angelegt. Im Audio-Thread wird nichts angelegt und nichts gesperrt. Der Half-Time-Effekt in der App arbeitet schon nach diesem Prinzip.'],
    ['Sparsam', 'Jeden Effekt gibt es genau einmal, die Scherben steuern ihn nur. Acht Muster kosten deshalb nicht mehr Akku als eins. Unbenutzte Effekte schlafen.'],
    ['Taktgenau', 'Die Scherben hängen am Songtakt. Der Loop klingt deshalb in jedem Durchlauf gleich. Beim Start mitten im Song ist der Puffer noch leer: bis er gefüllt ist, läuft DRY.'],
    ['S Pen', 'Zeichnet wie der Finger, nur genauer. Stifttaste als Radierer ist eine Idee, die ich auf deinem Gerät erst prüfen muss.'],
  ]);
});

(async () => {
  const b = await chromium.launch(), only = process.argv[2];
  const font = fs.readFileSync(FONT).toString('base64');
  for (const [n, svg] of Object.entries(pages)) {
    if (only && !n.includes(only)) continue;
    const h = +svg.match(/height="(\d+)"/)[1], p = await b.newPage({ viewport: { width: PW, height: h }, deviceScaleFactor: 2 });
    await p.setContent(`<style>@font-face{font-family:App;src:url(data:font/ttf;base64,${font})}body{margin:0}svg{display:block}</style>${svg}`);
    await p.evaluate(() => document.fonts.load('20px App')); await p.screenshot({ path: path.join(__dirname, n + '.png') }); await p.close(); console.log(n, h);
  }
  await b.close();
})();
