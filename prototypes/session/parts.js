// The app's real frames (`app/*.png`, 860 x 1880 and 1880 x 860) and the pieces drawn into them, shared by `session` and `play`.
const { C, put, rect, text, line, pathd, knob, wrap } = require('../kit');
const fs = require('fs'), path = require('path');
const BG = '#17181b', ROW = '#202226', SEL = '#292c31', BOX = '#33373d', INK = '#c9cdd3';
const R = '#ee2b37', M = '#2cf0a8', Y = '#eae53c', P = '#f028b4', GR = '#2ff048', L = '#7ff02c';
const FRAMES = { keys: 'big_keys', drums: 'big_drums', roll: 'big_roll', closed: 'closed', rack: 'rack', lying: 'lying' };
const defs = () => { for (const [k, f] of Object.entries(FRAMES)) put(`<defs><image id="${k}" href="data:image/png;base64,${fs.readFileSync(path.join(__dirname, 'app', f + '.png')).toString('base64')}" width="${k == 'lying' ? 1880 : 860}" height="${k == 'lying' ? 860 : 1880}"/></defs>`); };
// Part `sx sy sw sh` of a frame, drawn at `x y` (scaled to `w`).
const crop = (f, sx, sy, sw, sh, x, y, w = sw) => put(`<svg x="${x}" y="${y}" width="${w}" height="${w * sh / sw}" viewBox="${sx} ${sy} ${sw} ${sh}"><use href="#${f}"/></svg>`);
const tri = (x, y, s, c) => pathd(`M${x - s * .4} ${y - s * .5}l${s} ${s * .5}l${-s} ${s * .5}Z`, c);
const phone = (x, y, w = 860, h = 1880) => rect(x - 10, y - 10, w + 20, h + 20, 30, '#000');

// ---- the song: what each track holds in each scene ----
const n = (...a) => a; // note: [at 0..1, length, height 0..1]
const DR = d => [...Array(16).keys()].flatMap(i => [i % 4 == 0 ? [i / 16, .05, .2] : 0, d > 1 && i % 8 == 4 ? [i / 16, .05, .5] : 0, d > 0 && i % 2 ? [i / 16, .05, .8] : 0].filter(Boolean));
const BA = k => [0, 3, 6, 10, 12].map((s, i) => [s / 16, i == 4 ? .24 : .15, [.3, .3, .6, .1 + k * .2, .8 - k * .3][i]]);
const CH = k => [0, 1, 2].flatMap(c => [.2, .4, .6, .75].map(h => [c * .34, .29, h * .8 + (c % 2) * .12 + k * .05]));
const LE = k => [0, 2, 5, 7, 10, 13].map((s, i) => [s / 16, .1, Math.abs(Math.sin(i * 2.1 + k)) * .9]);
const TRACKS = [['MASTER', L, 0], ['Drums', R, 1], ['Velvet Sub', M, 2], ['Glass Tines', Y, 3], ['Reverb', P, 4], ['Skyline', GR, 5]];
const SCENES = [['INTRO', '4 BARS'], ['GROOVE', '8 BARS'], ['BREAK', '4 BARS'], ['DROP', '8 BARS']];
const GRID = [null, [['Drums', DR(0)], ['Drums 2', DR(2)], null, ['Drums 3', DR(2)]], [null, ['Velvet Sub', BA(0)], null, ['Velvet Sub 2', BA(1)]], [['Glass Tines', CH(0)], ['Glass Tines', CH(0)], ['Glass Tines 2', CH(1)], ['Glass Tines', CH(0)]], [null, null, ['Reverb', 'auto'], null], [null, null, ['Skyline', LE(0)], ['Skyline 2', LE(1)]]];
const THEN = ['1x  > 2', '2x  > 3', '1x  > 4', 'LOOP'];

// A clip as the timeline draws it; `on` 0..1 is how far it has played, `next` it starts at the bar's end.
function clip(x, y, w, h, [name, notes], c, { on, next, sel } = {}) {
  rect(x, y, w, h, 7, BG); rect(x, y, w, h, 7, c, `opacity="${on !== undefined ? .4 : .2}"`); rect(x + .75, y + .75, w - 1.5, h - 1.5, 7, 'none', `stroke="${sel ? '#fff' : c}" stroke-width="${sel ? 3 : 1.5}" ${sel ? '' : 'opacity=".7"'}`);
  text(x + 8, y + 17, name, 18, c, 'start'); const ny = y + 40, nh = h - 56;
  if (notes == 'auto') pathd(`M${x + 3} ${ny + nh}C${x + w * .5} ${ny + nh} ${x + w * .6} ${ny + 6} ${x + w - 3} ${ny + 4}`, 'none', c, 3.5); else for (const [a, l, v] of notes) rect(x + 5 + a * (w - 10), ny + (1 - v) * nh, l * (w - 10), 5, 1, c);
  if (on !== undefined) line(x + on * w, y + 2, x + on * w, y + h - 2, INK, 5);
  if (next) { rect(x + w - 42, y + 7, 34, 28, 6, BOX); tri(x + w - 28, y + 21, 15, c); }
}
// The scenes in the timeline's place: the same heads and rows, a scene in place of the ruler's bars.
function scenes(x, y, w, h, { head = 86, rh = 124, top = 108, play = 1, next = 3, sel = 1, icons = 'drums' } = {}) {
  rect(x, y, w, h, 0, BG); rect(x + head, y, w - head, top - 5, 0, ROW); rect(x + head, y + top - 5, w - head, 3, 0, BOX); crop('closed', 8, 0, 72, 68, x + (head - 72) / 2, y + (top - 68) / 2);
  const cw = (w - head - 4) / 4, X = i => x + head + 6 + i * cw;
  SCENES.forEach(([s, len], i) => { const on = i == play; rect(X(i), y + 5, cw - 6, top - 14, 8, on ? INK : BOX); tri(X(i) + 25, y + 31, 24, on ? '#17181b' : INK); text(X(i) + 46, y + 32, s, 20, on ? '#17181b' : C.text, 'start'); text(X(i) + 14, y + 74, len, 15, on ? '#454952' : C.dim, 'start'); text(X(i) + cw - 20, y + 74, THEN[i], 15, on ? '#454952' : C.dim, 'end'); if (i == next) rect(X(i) + 1.5, y + 6.5, cw - 9, top - 17, 8, 'none', `stroke="${INK}" stroke-width="3" stroke-dasharray="9 7"`); });
  TRACKS.forEach(([, c, r], i) => {
    const Y = y + top + i * rh, on = i == sel; rect(x, Y, head, rh - 1.5, 0, on ? c : SEL); crop(icons, 12, 72 + r * 86, 62, 78, x + (head - 62) / 2, Y + rh / 2 - 39); rect(x + head, Y, w - head, rh - 1.5, 0, on ? SEL : ROW);
    SCENES.forEach((_, k) => { const g = GRID[i] && GRID[i][k], cx = X(k), box = [cx, Y + 4, cw - 6, rh - 10]; if (g) clip(...box, g, c, { on: k == play ? .42 : undefined, next: k == next, sel: on && k == play }); else if (i) rect(cx + (cw - 6) / 2 - 7, Y + rh / 2 - 7, 14, 14, 2, '#43474f'); else text(cx + (cw - 6) / 2, Y + rh / 2, ['108', '108', '108 > 112', '112'][k] + ' BPM', 17, k == play ? c : '#6c7079'); });
  });
  line(x + head + 1, y, x + head + 1, y + top + 6 * rh, BG, 4); return y + top + 6 * rh;
}
// The scenes button beside the bar's others, lit while the scenes show.
function sceneButton(x, y, on) { put(`<circle cx="${x}" cy="${y}" r="31" fill="${on ? INK : 'none'}" stroke="${INK}" stroke-width="2.5"/>`); for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) rect(x - 18 + i * 13, y - 14 + j * 10.5, 10, 7, 1.5, on ? ROW : INK); }
const head = (t, s) => { text(50, 62, t, 54, '#fff', 'start'); text(50, 122, s, 31, C.dim, 'start'); };
const cap = (x, y, t, s) => { text(x, y, t, 34, '#fff', 'start'); if (s) text(x, y + 44, s, 25, C.dim, 'start'); };
function points(y, list, w = 1960) { list.forEach(([a, b], i) => { put(`<circle cx="74" cy="${y + 6}" r="25" fill="#fff"/>`); text(74, y + 6, i + 1, 27, '#111'); text(122, y + 6, a, 34, '#fff', 'start'); y += 50; for (const l of wrap(b, 122)) { text(122, y, l, 28, '#b4b7c1', 'start'); y += 40; } y += 24; }); return y + 10; }
const mark = (x, y, n) => { if (process.env.PLAIN) return; put(`<circle cx="${x}" cy="${y}" r="25" fill="#fff" stroke="#111" stroke-width="5"/>`); text(x, y, n, 27, '#111'); };

// The rack in the panel: the chain, the picked module's real card, and the macros.
function rackPanel(x, y, w, h) {
  rect(x, y, w, h, 0, BG); const mods = [['Arp', 0], ['MiniSynth', 1], ['Dual Filter', 0], ['Trance Delay', 0], ['+', 0]], ws = [100, 180, 190, 210, 84].map(q => q * (w - 28 - 72) / 764); let X = x + 14;
  mods.forEach(([m, on], i) => { rect(X, y + 12, ws[i], 62, 10, on ? M : SEL); text(X + ws[i] / 2, y + 43, m, 20, on ? '#17181b' : C.text); if (i < 4) { X += ws[i]; line(X + 3, y + 43, X + 15, y + 43, '#6c7079', 3); X += 18; } });
  crop('rack', 60, 58, 740, 374, x + 12, y + 88, w - 24); const cy = y + 88 + (w - 24) * 374 / 740;
  const ky = cy + 10, kh = y + h - ky; if (kh > 120) { rect(x + 14, ky, w - 28, kh - 12, 14, SEL); ['CUTOFF', 'GROWL', 'DECAY', 'SPACE', 'WIDTH', 'DIRT'].forEach((n, i) => knob(x + 14 + (w - 28) * (i + .5) / 6, ky + kh * .58, Math.min(42, kh * .27, w * .058), n, [.62, .3, .45, .2, .5, .35][i], M)); }
}
const DARK = '#17181b', DIM = '#6c7079';
const dot = (x, y, r, f, extra = '') => put(`<circle cx="${x}" cy="${y}" r="${r}" fill="${f}" ${extra}/>`);
// Where a finger rests.
const finger = (x, y) => { dot(x, y, 54, '#fff', 'opacity=".10"'); dot(x, y, 38, '#fff', 'opacity=".22"'); dot(x, y, 38, 'none', 'stroke="#fff" stroke-width="3"'); };
const rep = (notes, k) => [...Array(k).keys()].flatMap(i => notes.map(([a, l, v]) => [(a + i) / k, l / k, v]));

// A track's icon from a frame that shows it unselected; the selected ones the frames lack are drawn.
function icon(i, x, y, c, on) {
  if (!on) return crop(i == 1 ? 'roll' : 'drums', 12, 72 + i * 86, 62, 78, x + 12, y); if (i == 1 || i == 2) return crop(i == 1 ? 'drums' : 'roll', 12, 72 + i * 86, 62, 78, x + 12, y);
  if (!i) return [14, 26, 10, 18].forEach((h, k) => rect(x + 30 + k * 7, y + 52 - h, 4, h, 1, DARK)); rect(x + 29, y + 26, 28, 26, 3, DARK); for (let k = 0; k < 3; k++) rect(x + 32 + k * 8, y + 38, 6, 11, 1, c); 
}
// The timeline with a full song, as the app draws it.
function timeline(x, y, w, { sel = 1, bars = 4, at = .4, extra, clips } = {}) {
  const B = (w - 90) / bars, X = b => x + 88 + b * B; rect(x, y, w, 72, 0, ROW); rect(x, y, 86, 72, 0, BG); crop('closed', 8, 0, 72, 68, x + 7, y + 2);
  for (let i = 0; i < bars * 4; i++) line(X(i / 4), y + (i % 4 ? 50 : 14), X(i / 4), y + 68, BOX, 2); for (let i = 0; i < bars; i++) text(X(i) + 12, y + 24, i + 1, 19, C.dim, 'start'); rect(x + 86, y + 68, w - 86, 3, 0, BOX);
  TRACKS.forEach(([, c, r], i) => { const Y = y + 72 + i * 86, on = i == sel; rect(x, Y, 86, 84.5, 0, on ? c : SEL); icon(i, x, Y + 3, c, on); rect(x + 86, Y, w - 86, 84.5, 0, on ? SEL : ROW); for (let k = 0; k < bars * 4; k++) line(X(k / 4), Y, X(k / 4), Y + 84, BG, k % 4 ? 1 : 3); });
  const put1 = (t, a, b, name, notes, c, o) => clip(X(a) + 2, y + 72 + t * 86 + 2, (b - a) * B - 4, 80, [name, notes], c, o);
const all = clips || [[1, 0, 2, 'Drums', rep(DR(2), 2), R], [1, 2, 4, 'Drums 2', rep(DR(2), 2), R], [2, 0, 4, 'Velvet Sub', rep(BA(0), 4), M], [3, 0, 4, 'Glass Tines', rep(CH(0), 2), Y], [4, 1, 2, 'Reverb', 'auto', P], ...extra ? [] : [[5, 2, 4, 'Skyline', rep(LE(0), 2), GR]]]; all.forEach(c => put1(...c)); if (extra) extra(put1, X, i => y + 72 + i * 86);
  line(X(at * bars), y, X(at * bars), y + 72 + 6 * 86, INK, 4); return y + 72 + 6 * 86;
}
const barRow = (x, y) => { crop('drums', 0, 1022, 860, 148, x, y); rect(x + 150, y + 70, 76, 78, 0, ROW); crop('closed', 156, 1740, 70, 76, x + 156, y + 74); };
module.exports = { DARK, DIM, dot, finger, rep, icon, timeline, barRow, BG, ROW, SEL, BOX, INK, R, M, Y, P, GR, L, DR, BA, CH, LE, TRACKS, defs, crop, tri, phone, clip, scenes, sceneButton, head, cap, points, mark, rackPanel };
