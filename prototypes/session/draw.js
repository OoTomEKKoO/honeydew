// Draws the SESSION drafts into real frames of the app (`app/*.png`, 860 x 1880 and 1880 x 860): node prototypes/session/draw.js
const { C, put, rect, text, line, pathd, knob, num, wrap, page, render } = require('../kit');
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
const mark = (x, y, n) => { put(`<circle cx="${x}" cy="${y}" r="25" fill="#fff" stroke="#111" stroke-width="5"/>`); text(x, y, n, 27, '#111'); };

page('session_1_szenen', () => {
  defs(); head('IDEE 1: Szenen statt Zeit', 'Deine Playlist bleibt. Ein Knopf tauscht nur, was die Spalten bedeuten: Takte oder Szenen.');
  const y = 260, a = 50, b = 1040; cap(a, 184, 'Heute: Zeit', 'echter Bildschirm der App'); cap(b, 184, 'Neu: Szenen', 'gleiche Spuren, gleiche Clips, unten derselbe Editor');
  phone(a, y); crop('drums', 0, 0, 860, 1880, a, y); phone(b, y); crop('drums', 0, 0, 860, 1880, b, y); scenes(b, y, 860, 1020); crop('drums', 0, 1022, 860, 148, b, y + 1022); sceneButton(b + 338, y + 1132, true);
  mark(b + 338, y + 1078, 1); mark(b - 14, y + 300, 2); mark(b + 878, y + 300, 3); mark(b - 14, y + 1500, 4); mark(b + 878, y + 54, 5); mark(b + 338 - 60, y + 1000, 6);
  return points(y + 1950, [
    ['Ein Knopf in deiner Leiste', 'Zeit und Szenen sind zwei Ansichten derselben Playlist. Die Spuren stehen exakt gleich, Farben, Icons, Menüs und Gesten auch.'],
    ['Köpfe bleiben Köpfe', 'Spur wählen, gruppieren, stumm, Lang-Drücken-Menü: alles wie jetzt. Du musst nichts neu lernen.'],
    ['Clips sind echte Clips', 'Tippen startet am Taktende, der weiße Strich zeigt die Stelle. Leere Zelle mit Quadrat = Spur stoppt in dieser Szene. Doppeltipp öffnet den Editor.'],
    ['Unten arbeitest du weiter', 'Der Editor zeigt den gewählten Clip. Du baust an der nächsten Drum-Variante, während die Szene läuft.'],
    ['Szenen, die weiterdenken', 'Jede Szene hat Länge, Wiederholungen und Folgeszene: 2x, dann Break. So läuft ein ganzer Song aus Szenen von selbst. Auf Wunsch mit Zufall zwischen zwei Zielen.'],
    ['Aufnehmen macht daraus den Song', 'REC an, Szenen und Clips starten: alles schreibt sich als normale Clips in die Zeit-Ansicht. Dort arrangierst du fertig.'],
  ]);
}, 1960);

// The rack in the panel: the chain, the picked module's real card, and the macros.
function rackPanel(x, y, w, h) {
  rect(x, y, w, h, 0, BG); const mods = [['Arp', 0], ['MiniSynth', 1], ['Dual Filter', 0], ['Trance Delay', 0], ['+', 0]], ws = [100, 180, 190, 210, 84].map(q => q * (w - 28 - 72) / 764); let X = x + 14;
  mods.forEach(([m, on], i) => { rect(X, y + 12, ws[i], 62, 10, on ? M : SEL); text(X + ws[i] / 2, y + 43, m, 20, on ? '#17181b' : C.text); if (i < 4) { X += ws[i]; line(X + 3, y + 43, X + 15, y + 43, '#6c7079', 3); X += 18; } });
  crop('rack', 60, 58, 740, 374, x + 12, y + 88, w - 24); const cy = y + 88 + (w - 24) * 374 / 740;
  const ky = cy + 10, kh = y + h - ky; if (kh > 120) { rect(x + 14, ky, w - 28, kh - 12, 14, SEL); ['CUTOFF', 'GROWL', 'DECAY', 'SPACE', 'WIDTH', 'DIRT'].forEach((n, i) => knob(x + 14 + (w - 28) * (i + .5) / 6, ky + kh * .58, Math.min(42, kh * .27), n, [.62, .3, .45, .2, .5, .35][i], M)); }
}
page('session_2_rack', () => {
  defs(); head('IDEE 2: Der Rack zieht nach unten', 'Klang ändern, ohne den Song zu verlieren. Das untere Panel bekommt ein drittes Gesicht.');
  const y = 260, a = 50, b = 1040; cap(a, 184, 'Heute: Rack deckt alles zu', 'echter Bildschirm der App'); cap(b, 184, 'Neu: Rack im unteren Panel', 'deine echte MiniSynth-Karte, der Song bleibt sichtbar');
  phone(a, y); crop('rack', 0, 0, 860, 1880, a, y); phone(b, y); crop('roll', 0, 0, 860, 1880, b, y); rackPanel(b, y + 1170, 860, 710);
  rect(b + 226, y + 1092, 76, 78, 0, ROW); crop('drums', 150, 1094, 76, 76, b + 150, y + 1094); crop('closed', 156, 1740, 70, 76, b + 156, y + 1096); crop('closed', 230, 1740, 70, 76, b + 230, y + 1096); // the clip editor's button unlit
  put(`<circle cx="${b + 338}" cy="${y + 1132}" r="31" fill="${INK}"/>`); rect(b + 322, y + 1115, 32, 14, 5, ROW); rect(b + 322, y + 1134, 32, 14, 5, ROW);
  mark(b + 338, y + 1078, 1); mark(b - 16, y + 1213, 2); mark(b + 878, y + 1400, 3); mark(b - 16, y + 1800, 4); mark(b + 878, y + 285, 5);
  return points(y + 1950, [
    ['TASTEN, CLIP, RACK: drei Knöpfe, ein Platz', 'Unten spielst du, bearbeitest du oder drehst du am Klang. Nochmal antippen springt zum vorigen zurück, so wechselst du blitzschnell zwischen Noten und Klang.'],
    ['Die Kette als Leiste', 'Alle Module der Spur nebeneinander. Tippen zeigt die Karte, wischen blättert, ziehen sortiert um, + fügt ein.'],
    ['Deine Karten, unverändert', 'Sting, Trance Gate, Dual Filter: kein Umbau nötig. Hohe Karten scrollen, oder du ziehst das Panel hoch.'],
    ['Macros pro Spur', 'Sechs Regler, die mehrere Parameter quer durch die ganze Kette bewegen. Sie bleiben stehen, egal welches Modul gerade offen ist.'],
    ['Andere Spur antippen = anderer Klang', 'Der Rack folgt der Auswahl oben. Kein Schließen, kein Öffnen.'],
  ]);
}, 1960);

page('session_3_aufklappen', () => {
  defs(); head('IDEE 3: Spuren aufklappen', 'Kein Editor-Wechsel: der Clip wird direkt in seiner Spur bearbeitet, die Nachbarn bleiben sichtbar.');
  const y = 260, a = 50, b = 1040; cap(a, 184, 'Heute: zwei Ansichten übereinander', 'oben Playlist, unten Editor, jede mit eigener Zeit'); cap(b, 184, 'Neu: eine Zeit für alles', 'Drums aufgeklappt, der Rest läuft darunter weiter');
  phone(a, y); crop('drums', 0, 0, 860, 1880, a, y); phone(b, y); crop('closed', 0, 0, 860, 1880, b, y); rect(b, y + 156, 860, 1504, 0, BG);
  // The step editor's own ruler and rows in the timeline's place; the other tracks stand on the same grid.
  const x0 = 135, st = 32.6, hh = 600, dy = y + 156; rect(b, y, 860, 160, 0, BG); crop('drums', 0, 1170, 860, 70, b, y);
  const row = (yy, r, c, name, notes) => { rect(b, yy, x0 - 2, 84.5, 0, SEL); crop('drums', 12, 72 + r * 86, 62, 78, b + 34, yy + 3); rect(b + x0, yy, 860 - x0, 84.5, 0, ROW); for (let k = 0; k * st < 860 - x0; k++) line(b + x0 + k * st, yy, b + x0 + k * st, yy + 84, BG, k % 4 ? 1 : 3); if (!notes) return; rect(b + x0, yy + 2, 860 - x0, 80, 0, c, 'opacity=".22"'); text(b + x0 + 10, yy + 18, name, 18, c, 'start'); for (const [at, l, v] of notes) if (at * st < 860 - x0) rect(b + x0 + at * st, yy + 34 + (1 - v) * 38, Math.min(l * st, 860 - x0 - at * st) - 3, 6, 1, c); };
  row(y + 70, 0, L); crop('drums', 0, 1240, 860, hh, b, dy); rect(b + 6, dy + hh - 50, 90, 50, 0, BG); rect(b + 700, dy + hh - 50, 160, 50, 0, ROW); line(b, dy + hh, b + 860, dy + hh, BG, 4);
  const steps = [0, 3, 6, 8, 10, 12, 16, 19], ry = k => dy + hh + 2 + k * 86; row(ry(0), 2, M, 'Velvet Sub', steps.map((q, k) => [q, k % 3 == 2 ? 2 : 1.6, [.3, .3, .6, .1, .8, .5, .4, .4][k]])); row(ry(1), 3, Y, 'Glass Tines', [0, 6, 10, 16].flatMap((q, k) => [.1, .4, .65, .9].map(v => [q, [5, 4, 6, 6][k], v - (k % 2) * .1]))); row(ry(2), 4, P); row(ry(3), 5, GR, 'Skyline', [2, 5, 7, 11, 14, 18].map((q, k) => [q, 1.6, Math.abs(Math.sin(k * 2.1))])); crop('closed', 380, 610, 100, 105, b + 380, ry(4) + 24); rect(b, y + 1650, 860, 12, 0, ROW);
  line(b + x0 - 1, y + 70, b + x0 - 1, ry(4), INK, 4);
  mark(b - 16, dy + 42, 1); mark(b + 878, dy + 250, 2); mark(b + 878, ry(0) + 42, 3); mark(b + 878, y + 36, 4);
  return points(y + 1950, [
    ['Spurkopf doppelt tippen klappt auf', 'Drums werden zu Schritten, Synths zu Noten, Audio zur Wellenform mit WARP und SLICE. Nochmal tippen klappt zu.'],
    ['Dieselben Schritte wie im Editor', 'Alles, was der Step-Sequencer kann, nur an seinem Platz im Song. Das untere Panel bleibt frei für Tasten oder Rack.'],
    ['Du siehst, wozu du programmierst', 'Der Bass steht genau unter der Kick. Lücken und Überschneidungen fallen sofort auf.'],
    ['Ein Lineal, ein Zoom', 'Beim Aufklappen zoomt die Ansicht auf den Clip, beim Zuklappen zurück. Kein doppeltes Lineal mehr.'],
  ]);
}, 1960);

page('session_4_zusammen', () => {
  defs(); head('Alles zusammen: 1 + 2', 'Szenen oben, Rack unten. So sähe deine App beim Jammen aus.');
  const y = 260, a = 50; cap(a, 184, 'Hochformat', 'Szene GROOVE läuft, DROP kommt als Nächstes, du drehst am Bass'); phone(a, y); crop('roll', 0, 0, 860, 1880, a, y); scenes(a, y, 860, 1020, { sel: 2, icons: 'roll' }); crop('drums', 0, 1022, 860, 148, a, y + 1022); rackPanel(a, y + 1170, 860, 710);
  rect(a + 150, y + 1092, 230, 78, 0, ROW); crop('closed', 156, 1740, 70, 76, a + 156, y + 1096); crop('closed', 230, 1740, 70, 76, a + 230, y + 1096); put(`<circle cx="${a + 338}" cy="${y + 1132}" r="31" fill="${INK}"/>`); rect(a + 322, y + 1115, 32, 14, 5, ROW); rect(a + 322, y + 1134, 32, 14, 5, ROW); sceneButton(a + 412, y + 1132, true);
  const x = 1000; text(x, y + 20, 'Was das ändert', 40, '#fff', 'start'); let Y = y + 90; [['Klang ändern', 'Heute: Rack auf, Song weg, Rack zu.', 'Neu: Regler ist schon da.'], ['Variante bauen', 'Heute: Clip kopieren, hinschieben, Loop umsetzen.', 'Neu: leere Zelle antippen, weiterspielen.'], ['Songteil wechseln', 'Heute: Loop-Bereich neu ziehen.', 'Neu: Szene antippen, sie kommt im Takt.'], ['Arrangieren', 'Heute: alles von Hand legen.', 'Neu: einmal live spielen, dann feilen.']].forEach(([t, o, nn]) => { rect(x, Y, 910, 214, 18, C.card); text(x + 32, Y + 44, t, 32, '#fff', 'start'); text(x + 32, Y + 104, o, 26, C.dim, 'start'); text(x + 32, Y + 158, nn, 28, M, 'start'); Y += 234; });
  text(x, Y + 40, 'Was gleich bleibt', 40, '#fff', 'start'); Y += 96; ['Deine Playlist, Farben, Icons und Themes', 'Alle Module und ihre Karten', 'Piano Roll, Step-Sequencer, Audio-Editor', 'Automation: Regler bewegen mit REC'].forEach(t => { rect(x, Y - 12, 8, 34, 4, M); text(x + 30, Y + 5, t, 28, C.text, 'start'); Y += 62; });
  // Lying: scenes on the left, the rack beside them, the real bar at the foot.
  const ly = y + 2060; cap(50, ly - 70, 'Querformat (und DeX, dort mit Editor darunter)', 'Szenen links, Rack rechts, deine Leiste unten'); phone(50, ly, 1860, 851); rect(50, ly, 1860, 851, 0, BG); scenes(50, ly, 1130, 762, { sel: 2, icons: 'roll', rh: 109 }); rect(1184, ly, 726, 762, 0, BG); rackPanel(1184, ly, 726, 762); crop('lying', 0, 606, 1880, 88, 50, ly + 764, 1860); rect(50 + 182, ly + 766, 84, 84, 0, ROW); crop('closed', 156, 1741, 70, 72, 50 + 184, ly + 770, 74); sceneButton(50 + 486, ly + 807, true); put(`<circle cx="${50 + 570}" cy="${ly + 807}" r="31" fill="${INK}"/>`); rect(50 + 554, ly + 790, 32, 14, 5, ROW); rect(50 + 554, ly + 809, 32, 14, 5, ROW);
  return ly + 900;
}, 1960);

render(__dirname);
