// The DECK's parts: one device drawn from a case, a glass display, knobs, keys and rubber pads, in a light and a dark finish.
const { put, rect, text, line, pathd } = require('../kit');
const K = { light: { text: '#33322e', soft: '#6e6b63', case: 'url(#alu)', key: 'url(#keyL)', keyEdge: '#8e8a7f', cap: 'url(#capD)', groove: '#a9a59a', hollow: '#b8b4a9', pad: 'url(#padL)', padEdge: '#96928a', padText: '#55524b', acc: '#f0642d' },
  dark: { text: '#dcdeda', soft: '#8c9094', case: 'url(#gra)', key: 'url(#keyD)', keyEdge: '#0b0c0d', cap: 'url(#capG)', groove: '#17191b', hollow: '#1b1d1f', pad: 'url(#padD)', padEdge: '#0a0b0c', padText: '#9aa0a3', acc: '#ff7a3d' } };
const g = (id, a, b, v = 1) => `<linearGradient id="${id}" x1="0" y1="0" x2="${v ? 0 : 1}" y2="1"><stop offset="0" stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient>`;
const defs = () => put('<defs>' + g('alu', '#e4e1d9', '#c5c1b6') + g('gra', '#3a3d41', '#26282b') + g('keyL', '#fbfaf5', '#dedacf') + g('keyD', '#4b4f54', '#34373b') + g('capD', '#55585c', '#232527') + g('capG', '#6b7076', '#2c2f32') + g('padL', '#f3f0e8', '#dcd8cd') + g('padD', '#3e4246', '#303337') + g('glass', '#151b19', '#0c100f') + g('shine', '#ffffff', '#ffffff')
  + '<radialGradient id="lit" cx=".5" cy=".42" r=".75"><stop offset="0" stop-color="#fff" stop-opacity=".55"/><stop offset=".55" stop-color="#fff" stop-opacity=".08"/><stop offset="1" stop-color="#000" stop-opacity=".16"/></radialGradient><radialGradient id="dish" cx=".36" cy=".28" r=".9"><stop offset="0" stop-color="#fff" stop-opacity=".30"/><stop offset=".5" stop-color="#fff" stop-opacity=".03"/><stop offset="1" stop-color="#000" stop-opacity=".35"/></radialGradient>'
  + '<filter id="drop" x="-40%" y="-40%" width="180%" height="190%"><feDropShadow dx="0" dy="7" stdDeviation="6" flood-color="#000" flood-opacity=".38"/></filter><filter id="soft" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="13"/></filter></defs>');
const circ = (x, y, r, f, e = '') => put(`<circle cx="${x}" cy="${y}" r="${r}" fill="${f}" ${e}/>`);
const shell = (T, x, y, w, h, r = 40) => { rect(x - 12, y - 12, w + 24, h + 24, r + 12, '#050505'); rect(x, y, w, h, r, T.case); rect(x + 1.5, y + 1.5, w - 3, h - 3, r, 'none', 'stroke="#fff" stroke-opacity=".28" stroke-width="3"'); };
// A key with an edge: it sits up, or down and lit.
function key(T, x, y, w, h, s, { on, c, size = 20, icon, sub } = {}) {
  const f = on ? c || T.acc : T.key, d = on ? 2 : 6; rect(x, y + 6, w, h, 12, T.keyEdge); rect(x, y + 6 - d, w, h, 12, f); if (on) rect(x, y + 6 - d, w, h, 12, 'url(#lit)'); rect(x + 1.5, y + 7.5 - d, w - 3, h - 3, 11, 'none', `stroke="#fff" stroke-opacity="${on ? .35 : T == K.light ? .8 : .12}" stroke-width="2"`);
  const tc = on ? '#141414' : T.text, cy = y + 6 - d + h / 2; if (icon) icon(x + w / 2, cy, tc); else { text(x + w / 2, sub ? cy - 10 : cy, s, size, tc); if (sub) text(x + w / 2, cy + 15, sub, 15, on ? '#3a2015' : T.soft); }
}
const I = { play: (x, y, c) => pathd(`M${x - 11} ${y - 16}l27 16l-27 16Z`, c), rec: (x, y) => circ(x, y, 14, '#e5342c'), undo: (x, y, c) => pathd(`M${x - 14} ${y - 4}h19a10 10 0 0 1 0 20h-9M${x - 14} ${y - 4}l9 -9M${x - 14} ${y - 4}l9 9`, 'none', c, 4.5), cap: (x, y, c) => { pathd(`M${x - 17} ${y - 5}v-9h9M${x + 17} ${y - 5}v-9h-9M${x - 17} ${y + 5}v9h9M${x + 17} ${y + 5}v9h-9`, 'none', c, 4.5); circ(x, y, 5, c); } };
const pt = (x, y, r, a) => [x + Math.sin(a) * r, y - Math.cos(a) * r], A = 2.45;
const arc = (x, y, r, a, b, c, w, e = '') => { if (b < a) [a, b] = [b, a]; const p = pt(x, y, r, a), q = pt(x, y, r, b); pathd(`M${p[0]} ${p[1]}A${r} ${r} 0 ${b - a > Math.PI ? 1 : 0} 1 ${q[0]} ${q[1]}`, 'none', c, w, e); };
// A knob: label, a lit ring in a groove, a turned cap. `lock`: this step's own value; `mod`: how far a modulator moves it.
function knob(T, x, y, r, s, v, { c = T.acc, val, from = 0, lock, mod, hot, off } = {}) {
  const a = q => -A + 2 * A * q; text(x, y - r - (mod ? 34 : 24), s, Math.round(13 + r * .13), off ? T.soft : T.text);
  arc(x, y, r, -A, A, T.groove, 11); if (hot) [34, 26, 18].forEach(w => arc(x, y, r, a(from), a(v), c, w, 'opacity=".16"')); if (Math.abs(v - from) > .01 && !off) arc(x, y, r, a(from), a(v), c, 8); if (mod) { arc(x, y, r + 12, a(mod[0]), a(mod[1]), '#4ea3ff', 6); }
  circ(x, y + 3, r - 11, '#000', 'filter="url(#drop)" opacity=".55"'); circ(x, y, r - 11, T.cap); for (let i = 0; i < 30; i++) { const q = i / 30 * 6.283, m = pt(x, y, r - 12, q), n = pt(x, y, r - 17, q); line(...m, ...n, '#000', 2, 'opacity=".35"'); } circ(x, y, r - 19, T.cap); circ(x, y, r - 19, 'url(#dish)');
  const p = pt(x, y, r * .28, a(v)), q = pt(x, y, r - 22, a(v)); line(...p, ...q, off ? '#9a9a98' : '#fff', 6.5, 'stroke-linecap="round"');
  if (lock) { const m = pt(x, y, r, a(lock)); circ(...m, 10, '#fff', `stroke="${c}" stroke-width="4"`); const X = x + r * .82, Y = y + r * .78; circ(X, Y, 17, '#fff', 'filter="url(#drop)"'); pathd(`M${X - 5} ${Y - 2}v-4a5 5 0 0 1 10 0v4`, 'none', '#222', 3); rect(X - 7.5, Y - 2, 15, 11, 3, '#222'); }
  if (val) text(x, y + r + 15, val, 18, T.soft);
}
// A rubber pad: dark until it means something, lit from inside when it does.
function pad(T, x, y, w, h, { l, s, on = 0, c, dot, held, dim, now, lock, icon } = {}) {
  if (held) { rect(x - 4, y - 4, w + 8, h + 8, 20, '#fff', 'filter="url(#soft)" opacity=".9"'); } else if (on > .8) rect(x, y, w, h, 16, c, 'filter="url(#soft)" opacity=".45"');
  const d = held ? 1 : 6; rect(x, y + 7, w, h, 16, T.padEdge); rect(x, y + 7 - d, w, h, 16, T.pad); if (on) { rect(x, y + 7 - d, w, h, 16, c, `opacity="${on}"`); rect(x, y + 7 - d, w, h, 16, 'url(#lit)', `opacity="${on > .45 ? 1 : on}"`); } rect(x + 1.5, y + 8.5 - d, w - 3, h - 3, 15, 'none', `stroke="#fff" stroke-opacity="${T == K.light ? .6 : .13}" stroke-width="2"`); if (held || now) rect(x + 3, y + 10 - d, w - 6, h - 6, 14, 'none', `stroke="#fff" stroke-width="${held ? 7 : 5}"`);
  const tc = on > .45 ? '#141414' : on && T == K.dark ? '#f0f2f0' : dim ? T.soft : T.padText, cy = y + 7 - d + h / 2; if (icon) icon(x + w / 2, cy - (l ? 14 : 0), tc); if (l) text(x + w / 2, icon ? cy + 28 : s ? cy - 10 : cy, l, icon ? 17 : 24, tc); if (s) text(x + w / 2, cy + 20, s, 16, on > .45 ? '#2b2b2b' : T.soft); if (dot) rect(x + w / 2 - 16, y + 7 - d + h - 16, 32, 5, 3, c); if (lock) circ(x + w - 20, y + 7 - d + 20, 7.5, '#fff', 'stroke="#222" stroke-width="2.5"');
}
const pads = (T, x, y, w, h, list, n = 4) => list.forEach((p, i) => { const cw = (w + 12) / n, rh = (h + 14) / Math.ceil(list.length / n); pad(T, x + i % n * cw, y + (i / n | 0) * rh, cw - 12, rh - 14, p); });
// The glass: everything one looks at lives behind it.
let uid = 0;
function glass(x, y, w, h, fn, r = 24) { const id = 'gl' + uid++; rect(x - 5, y - 5, w + 10, h + 10, r + 5, '#2a2c2b'); rect(x - 5, y - 4, w + 10, h + 10, r + 5, 'none', 'stroke="#fff" stroke-opacity=".5" stroke-width="2"'); rect(x, y, w, h, r, 'url(#glass)'); put(`<clipPath id="${id}"><rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${r}"/></clipPath><g clip-path="url(#${id})">`); fn(x, y, w, h); pathd(`M${x} ${y}H${x + w * .62}L${x + w * .3} ${y + h}H${x}Z`, '#fff', 'none', 0, 'opacity=".022"'); rect(x, y, w, 5, 0, '#000', 'opacity=".6"'); put('</g>'); }
const at = (x, y, s, fn) => { put(`<g transform="translate(${x} ${y}) scale(${s})">`); fn(); put('</g>'); };
const VIEWS = ['SONG', 'NOTES', 'SOUND', 'MIX'], D = { t: '#e3e9e2', d: '#7f8a85', l: '#26302d', p: '#1b2321' };
const TR = [['Drums', '#ee2b37'], ['Velvet Sub', '#2cf0a8'], ['Glass Tines', '#eae53c'], ['Skyline', '#6fd84c'], ['Reverb', '#f028b4']];
// The whole device: display, knob pages, eight knobs, transport, sixteen pads.
function device(T, x, y, o, content) {
  const c = o.c || TR[o.track][1], W = 860; shell(T, x, y, W, 1880);
  glass(x + 18, y + 18, 824, 768, (X, Yy, w, h) => { VIEWS.forEach((v, i) => { const on = v == o.view, vx = X + 14 + i * 122; if (on) rect(vx, Yy + 12, 114, 42, 9, D.t); text(vx + 57, Yy + 33, v, 19, on ? '#111614' : D.d); }); text(X + w - 20, Yy + 33, o.info || '108.0   3.2', 21, D.t, 'end'); content(X, Yy + 66, w, h - 66 - 62); TR.forEach(([n, tc], i) => { const cw = (w - 28) / 5, on = i == o.track, cx = X + 14 + i * cw; rect(cx, Yy + h - 54, cw - 6, 42, 9, on ? tc : D.p); if (!on) rect(cx, Yy + h - 54, 6, 42, 3, tc); text(cx + cw / 2, Yy + h - 33, n, 18, on ? '#111614' : D.d); }); });
  const n = o.pages.length, pw = (824 + 8) / n; o.pages.forEach((p, i) => key(T, x + 18 + i * pw, y + 804, pw - 8, 50, p, { on: i == o.page, c: i ? c : T.acc, size: n > 6 ? 17 : 19 }));
  o.knobs.forEach(([s, v, val, e], i) => knob(T, x + 121 + i % 4 * 206, y + 952 + (i >> 2) * 176, 50, s, v, { c, val, ...e }));
  const ty = y + 1222; key(T, x + 18, ty, 128, 74, '', { icon: I.play, on: o.play !== 0, c: T.acc }); key(T, x + 154, ty, 86, 74, '', { icon: I.rec, on: o.rec, c: '#ffd9d4' }); key(T, x + 248, ty, 86, 74, '', { icon: I.cap, on: o.cap, c: '#fff' }); key(T, x + 342, ty, 86, 74, '', { icon: I.undo }); ['PLAY', 'STEPS', 'EDIT'].forEach((m, i) => key(T, x + 446 + i * 98, ty, 90, 74, m, { on: o.mode == m, c, size: 18 })); key(T, x + 748, ty, 94, 74, 'MOD', { on: o.mod, c: '#4ea3ff', size: 19 });
  if (o.pads) pads(T, x + 18, y + 1316, 824, 546, o.pads); if (o.foot) o.foot(x + 18, y + 1316, 824, 546);
}
const touch = (x, y) => { circ(x, y, 62, '#000', 'opacity=".16"'); circ(x, y, 44, '#fff', 'opacity=".34"'); circ(x, y, 44, 'none', 'stroke="#fff" stroke-width="4"'); circ(x, y, 49, 'none', 'stroke="#000" stroke-opacity=".4" stroke-width="3"'); };
module.exports = { K, D, TR, I, defs, circ, shell, key, knob, pad, pads, glass, at, arc, device, touch };
