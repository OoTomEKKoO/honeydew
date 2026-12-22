// Draws the GROOVE drafts (pictures only, no app code): node prototypes/groove/draw.js
const { U, W, X0, C, put, rect, text, line, pathd, scrub, num, title, wrap, explain, page, render } = require('../kit');
const G = 8, BG = '#121317';
const PARTS = [['KICK', '#ff5a3c', 'x...x...x...x...'], ['CLAP', '#ffb02e', '....x.......x...'], ['HAT', '#ffe14d', '..x...x...x...xx'], ['PERC', '#7be04b', '...x..x....x..x.'], ['BASS', '#2ed8b6', '..xx..x...xx..x.'], ['STAB', '#45a6ff', '...x......x.....'], ['PAD', '#9b7bff', 'x...............'], ['VOX', '#ff6fb0', '..........x.....']];
const tint = (c, o) => `opacity="${o}"`;
const hits = p => [...PARTS[p][2]].map(c => c == 'x');

// ---- the pieces; each fills the box it is given, so upright, lying and DeX share them ----
function bar(x, y, w, h, wide) {
  rect(x, y, w, h, 0, '#1b1d22'); const cy = y + h / 2, b = h - 16;
  rect(x + 8, y + 8, b * 1.5, b, 18, '#7be04b'); pathd(`M${x + 8 + b * .62} ${cy - 18}l30 18l-30 18Z`, '#111'); rect(x + 16 + b * 1.5, y + 8, b, b, 18, C.tile); put(`<circle cx="${x + 16 + b * 2}" cy="${cy}" r="13" fill="#ff4a4a"/>`);
  text(x + 40 + b * 2.5, cy - 12, '128', 30, C.text, 'start'); text(x + 40 + b * 2.5, cy + 18, 'BPM', 14, C.dim, 'start');
  const nx = x + 120 + b * 2.5; text(nx, cy - 12, 'NIGHT BUS', 22, C.text, 'start'); text(nx, cy + 17, 'SCENE A   BAR 2 / 4', 15, C.dim, 'start');
  const sw = wide ? 300 : 250, sx = x + w - sw - 8; rect(sx, y + 8, sw, b, 18, C.dark); rect(sx, y + 8, sw / 2, b, 18, C.text); text(sx + sw / 4, cy, 'GROOVE', 19, '#111'); text(sx + sw * .75, cy, 'SONG', 19, C.dim);
}
function parts(x, y, w, h, cols, sel, step = 6) {
  const rows = 8 / cols, tw = (w - (cols - 1) * G) / cols, th = (h - (rows - 1) * G) / rows;
  PARTS.forEach(([n, c], i) => {
    const X = x + (i % cols) * (tw + G), Y = y + Math.floor(i / cols) * (th + G), on = i == sel, m = i == 7; rect(X, Y, tw, th, 16, m ? '#1b1d22' : c, m ? '' : on ? '' : 'opacity=".24"'); if (!on && !m) rect(X, Y, 7, th, 3, c);
    text(X + 20, Y + th * .3, n, Math.min(25, th * .24), on ? '#111' : m ? C.off : C.text, 'start'); if (m) text(X + tw - 14, Y + th * .3, 'MUTE', 14, C.off, 'end');
    const dw = (tw - 40) / 16; hits(i).forEach((a, k) => rect(X + 20 + k * dw, Y + th * .62, dw - 3, th * .2, 2, on ? '#111' : c, a ? m ? 'opacity=".3"' : k == step ? '' : 'opacity=".85"' : 'opacity=".18"'));
  });
}
function sound(x, y, w, h, c) {
  rect(x, y, w, h, 16, '#0d0e11'); let d = '', e = ''; const n = 110, top = y + 58, hh = h - 58 - 34;
  for (let i = 0; i < n; i++) { const t = i / n, a = Math.exp(-t * 3.4) * (.45 + .55 * Math.abs(Math.sin(i * 47.3) * 917.7 % 1)) * hh / 2 + 2, X = x + 18 + i * (w - 36) / n; d += `M${X} ${top + hh / 2 - a}v${2 * a}`; }
  pathd(d, 'none', c, (w - 36) / n * .55, 'opacity=".55"');
  for (let i = 0; i <= 60; i++) { const f = i / 60, r = Math.pow(30, f - .58), g = 1 / Math.hypot(1 - r * r, r / 2.6); e += `${i ? 'L' : 'M'}${x + f * w} ${Math.min(y + h - 4, top + hh * (.52 - .2 * Math.log2(g)))}`; }
  pathd(e, 'none', '#fff', 5); const px = x + w * .58, py = top + hh * (.52 - .2 * Math.log2(2.6)); put(`<circle cx="${px}" cy="${py}" r="25" fill="${c}" stroke="#fff" stroke-width="5"/>`);
  text(x + 20, y + 30, '<', 28, C.dim, 'start'); text(x + 52, y + 30, 'RUBBER BASS', 23, C.text, 'start'); text(x + 218, y + 30, '>', 28, C.dim, 'start');
  text(x + w - 20, y + h - 18, 'CUTOFF >', 15, C.dim, 'end'); text(x + 20, y + h - 18, '^ RESO', 15, C.dim, 'start');
  for (const [i, n] of ['DICE', 'EDIT'].entries()) { rect(x + w - 208 + i * 102, y + 10, 94, 42, 13, C.tile); text(x + w - 161 + i * 102, y + 31, n, 18); }
}
const FIELDS = [['TUNE', '0', .5], ['DECAY', '340', .55], ['DRIVE', '40', .4], ['ACCENT', '65', .65], ['SLIDE', '20', .2], ['DELAY', '15', .15], ['REVERB', '8', .08], ['LEVEL', '-3', .8]];
function values(x, y, w, h, cols, c) {
  const rows = 8 / cols, fw = (w - (cols - 1) * G) / cols, fh = (h - (rows - 1) * G) / rows;
  FIELDS.forEach(([n, v, q], i) => { const X = x + (i % cols) * (fw + G), Y = y + Math.floor(i / cols) * (fh + G); rect(X, Y, fw, fh, 15, '#25272e'); rect(X, Y + fh * (1 - q), fw, fh * q, 12, c, 'opacity=".38"'); rect(X + 10, Y + fh * (1 - q) - 2, fw - 20, 5, 2, c); text(X + fw / 2, Y + fh * .32, n, 16, C.dim); text(X + fw / 2, Y + fh * .66, v, 27, C.text); });
}
const MODES = ['STEPS', 'KEYS', 'SCENES', 'PUNCH'];
function modes(x, y, w, h, on, column) {
  const mw = column ? w : (w - 3 * G) / 4, mh = column ? (h - 3 * G) / 4 : h;
  MODES.forEach((n, i) => { const X = column ? x : x + i * (mw + G), Y = column ? y + i * (mh + G) : y; rect(X, Y, mw, mh, 16, i == on ? C.text : '#25272e'); text(X + mw / 2, Y + mh / 2, n, 20, i == on ? '#111' : C.text); });
}
function buttons(x, y, w, h, cols, mode, sel = 4, step = 6) {
  const rows = 16 / cols, bw = (w - (cols - 1) * G) / cols, bh = (h - (rows - 1) * G) / rows, c = PARTS[sel][1], f = Math.min(24, bh * .26);
  for (let i = 0; i < 16; i++) {
    const X = x + (i % cols) * (bw + G), Y = y + Math.floor(i / cols) * (bh + G), box = (col, o = 1, s = '') => rect(X, Y, bw, bh, 18, col, `opacity="${o}" ${s}`), mid = [X + bw / 2, Y + bh / 2];
    if (mode == 0) { const a = hits(sel)[i], v = [.95, .6, .8, .5][i % 4]; box(Math.floor(i / 4) % 2 ? '#22242a' : '#2c2f37'); if (a) { rect(X, Y, bw, bh, 18, c); rect(X + 14, Y + bh - 18, (bw - 28) * v, 7, 3, '#111', 'opacity=".55"'); text(...mid, ['C2', 'C2', 'G1', 'A#1'][i % 4], f, '#111'); } else text(X + 16, Y + 20, i + 1, 15, C.off, 'start'); if (i == step) rect(X + 3, Y + 3, bw - 6, bh - 6, 16, 'none', 'stroke="#fff" stroke-width="6"'); }
    if (mode == 1) { const N = ['C', 'D', 'D#', 'F', 'G', 'G#', 'A#'], k = cols == 4 ? (3 - Math.floor(i / 4)) * 4 + i % 4 : i, root = k % 7 == 0; box(root ? c : k == 4 ? '#fff' : C.tile, root ? 1 : 1); text(...mid, N[k % 7] + (2 + Math.floor(k / 7)), f, root || k == 4 ? '#111' : C.text); }
    if (mode == 2) { const S = [['A', 'INTRO', 1], ['B', 'GROOVE', 2], ['C', 'BREAK', 1], ['D', 'DROP', 3]][i]; if (S) { box(i == 1 ? '#7be04b' : C.tile, 1, i == 3 ? 'stroke="#7be04b" stroke-width="5" stroke-dasharray="14 9"' : ''); text(X + 18, Y + bh * .28, S[0], f * 1.3, i == 1 ? '#111' : '#fff', 'start'); text(X + 18, Y + bh * .56, S[1], f * .75, i == 1 ? '#111' : C.dim, 'start'); PARTS.slice(0, [3, 6, 4, 8][i]).forEach(([, q], k) => rect(X + 18 + k * (bw - 36) / 8, Y + bh * .76, (bw - 36) / 8 - 4, 9, 3, i == 1 ? '#111' : q)); } else { box('#1b1d22'); text(...mid, '+', 32, C.off); } }
    if (mode == 3) { const P = ['ROLL 8', 'ROLL 16', 'ROLL 32', 'TRIPLET', 'LOW CUT', 'HIGH CUT', 'PHASER', 'CRUSH', 'TAPE STOP', 'REVERSE', 'SCRATCH', 'FREEZE', 'ECHO OUT', 'BIG ROOM', 'KICK OUT', 'SILENCE'], q = ['#ff5a3c', '#45a6ff', '#9b7bff', '#2ed8b6'][Math.floor(i / 4)]; i == 1 || i == 5 ? box(q) : (box('#25272e'), rect(X + 16, Y + bh - 16, bw - 32, 5, 2, q)); text(...mid, P[i], Math.min(19, bw * .13), i == 1 || i == 5 ? '#111' : C.text); }
  }
}
// Upright: 860 x 1880, as the phone holds it.
function upright(x, y) {
  rect(x - 8, y - 8, W + 16, 1896, 34, '#000'); rect(x, y, W, 1880, 26, BG); const w = W - 16, X = x + 8; let Y = y; const at = { bar: y + 45 };
  bar(x, Y, W, 92); Y += 100; at.parts = Y + 60; parts(X, Y, w, 236, 4, 4); Y += 244; at.sound = Y + 180; sound(X, Y, w, 380, PARTS[4][1]); Y += 388; at.values = Y + 60; values(X, Y, w, 272, 4, PARTS[4][1]); Y += 280; at.modes = Y + 40; modes(X, Y, w, 84, 0); Y += 92; at.pads = Y + 280; buttons(X, Y, w, y + 1880 - 8 - Y, 4, 0); return at;
}
const caption = (x, y, a, b, s = 1) => { text(x, y, a, 26 * s, '#fff', 'start'); if (b) text(x, y + 34 * s, b, 20 * s, C.dim, 'start'); };

page('groove_1_hoch', () => {
  title('GROOVE 1/4: ein Bildschirm, alles da', 'Hochformat, ein Daumen reicht. Der Loop läuft immer weiter, egal was du tust.');
  const top = 150, a = upright(X0, top), L = X0 - 36, R = X0 + W + 36;
  num(L, a.parts, 1); num(R, a.sound, 2); num(L, a.values, 3); num(R, a.modes, 4); num(L, a.pads, 5); num(R, a.bar, 6);
  return explain(top + 1880 + 50, [
    ['Acht Parts: tippen spielt und wählt', 'Der gewählte Part färbt den ganzen Bildschirm. Runter wischen macht stumm, zwei Parts mit zwei Fingern halten = Solo. Die Striche zeigen, was jeder gerade spielt.'],
    ['Der Klang als großes XY-Feld', 'Kein Rack öffnen: Cutoff und Resonanz sofort unter dem Finger. Die Pfeile wechseln den Sound, während der Loop läuft. DICE würfelt ihn, EDIT öffnet das volle Rack mit allem, was du gebaut hast.'],
    ['Acht Werte, immer an derselben Stelle', 'Hoch und runter ziehen, irgendwo auf dem Feld. Welche acht das sind, bestimmt das Modul: seine besten. Mit REC wird jede Bewegung zur Automation, wie bisher.'],
    ['Vier Bedeutungen für dieselben 16 Tasten', 'STEPS, KEYS, SCENES, PUNCH. Halten schaltet nur kurz um, loslassen springt zurück. Siehe Bild 2.'],
    ['Tasten so groß wie bei echter Hardware', 'Tippen setzt, hoch/runter ziehen ändert die Note, quer die Länge. Mehrere halten und ziehen ändert alle zusammen. Kein Popup, kein kleiner Griff.'],
    ['GROOVE oder SONG', 'SONG ist deine heutige Timeline mit allen Editoren. Nichts davon geht verloren, sie ist nur nicht mehr das Erste, was du siehst.'],
  ]);
});

page('groove_2_tasten', () => {
  title('GROOVE 2/4: 16 Tasten, vier Bedeutungen', 'Der Platz bleibt gleich, deine Finger lernen ihn auswendig');
  let y = 150; const w2 = (W - 24) / 2;
  [['STEPS', 'Der Rhythmus des gewählten Parts'], ['KEYS', 'Spielen, nur Töne der Tonart'], ['SCENES', 'Teile des Songs umschalten'], ['PUNCH', 'Effekte, solange du hältst']].forEach(([n, s], i) => { const x = X0 + (i % 2) * (w2 + 24), Y = y + Math.floor(i / 2) * 530; rect(x, Y, w2, 510, 20, BG); text(x + 18, Y + 30, n, 26, '#fff', 'start'); text(x + 18, Y + 62, s, 18, C.dim, 'start'); buttons(x + 12, Y + 90, w2 - 24, 408, 4, i); });
  return explain(y + 1060 + 26, [
    ['STEPS', 'Länger als 16? Nach links wischen blättert, die Seiten klappen automatisch mit. Euclid, Random und Länge kommen aus deinem Step-Sequencer.'],
    ['KEYS', 'Kein falscher Ton möglich, der Grundton leuchtet. Mit REC landet alles im Raster. Für Drums werden daraus Rolls: je höher auf der Taste, desto lauter.'],
    ['SCENES', 'Tippen wechselt am Taktende (gestrichelt = kommt gleich). Leere Taste mit + kopiert die laufende Szene, dann änderst du zwei Dinge und hast den nächsten Teil.'],
    ['PUNCH', 'Rolls, Filter, Tape Stop, Echo Out auf den ganzen Mix. Nur solange der Finger liegt. Hier würde später SHARD sein Zuhause finden.'],
  ]);
});

page('groove_3_quer', () => {
  const x = 40, P = 1920; text(x, 60, 'GROOVE 3/4: Querformat und DeX', 60, '#fff', 'start'); text(x, 122, 'Dieselben Teile, nur anders angeordnet. Nichts neu lernen.', 34, C.dim, 'start');
  let y = 180; rect(x - 8, y - 8, 1896, 876, 34, '#000'); rect(x, y, 1880, 860, 26, BG); bar(x, y, 1880, 84, true); let Y = y + 92; const X = x + 8;
  parts(X, Y, 452, 470, 2, 4); sound(X + 460, Y, 690, 470, PARTS[4][1]); values(X + 1158, Y, 706, 470, 4, PARTS[4][1]); Y += 478; modes(X, Y, 200, 282, 0, true); buttons(X + 208, Y, 1656, 282, 8, 0);
  y += 920; text(x, y, 'Quer: 16 Tasten in zwei Reihen für beide Daumen, Parts links, Werte rechts', 34, C.text, 'start'); y += 70;
  // DeX: the same pieces around every part's steps, with the timeline under them.
  rect(x - 8, y - 8, 1896, 1096, 14, '#000'); rect(x, y, 1880, 1080, 6, BG); bar(x, y, 1880, 78, true); Y = y + 86; const gw = 1130, rh = 63;
  PARTS.forEach(([n, c], i) => { const yy = Y + i * (rh + 6), on = i == 4; rect(X, yy, 190, rh, 12, on ? c : '#25272e'); if (!on) rect(X, yy, 7, rh, 3, c); text(X + 24, yy + rh / 2, n, 21, on ? '#111' : C.text, 'start'); for (let k = 0; k < 16; k++) { const w = (gw - 198) / 16, xx = X + 198 + k * w; rect(xx, yy, w - 5, rh, 10, hits(i)[k] ? c : Math.floor(k / 4) % 2 ? '#1d1f24' : '#282b32', hits(i)[k] && !on ? 'opacity=".8"' : ''); if (k == 6) rect(xx + 1, yy + 1, w - 7, rh - 2, 10, 'none', 'stroke="#fff" stroke-width="3"'); } });
  sound(X + gw + 10, Y, 724, 270, PARTS[4][1]); values(X + gw + 10, Y + 278, 724, 268, 4, PARTS[4][1]); Y += 8 * (rh + 6) + 6;
  modes(X, Y, 190, 200, 2, true); buttons(X + 198, Y, 1666, 200, 8, 2); Y += 208; rect(X, Y, 1864, y + 1072 - Y, 10, '#0d0e11'); text(X + 16, Y + 22, 'SONG', 18, C.dim, 'start');
  [['A', 4, 3], ['B', 8, 6], ['C', 4, 4], ['D', 8, 8], ['B', 8, 6]].reduce((q, [n, len, k]) => { const w = 1840 / 32 * len; rect(X + 12 + q, Y + 40, w - 4, 26, 6, C.tile); text(X + 24 + q, Y + 53, n, 17, C.text, 'start'); PARTS.slice(0, k).forEach(([, c], j) => rect(X + 12 + q, Y + 72 + j * 14, w - 4, 11, 3, c, 'opacity=".75"')); return q + w; }, 0);
  y += 1140; text(x, y, 'DeX: alle acht Parts auf einmal, Klang rechts, die Timeline darunter. Maus, Mausrad und Tastatur.', 34, C.text, 'start');
  return y + 70;
}, 1960);

page('groove_4_weg', () => {
  title('GROOVE 4/4: Die erste Minute', 'Vom Öffnen bis zum Loop, der dir gefällt');
  let y = 150; const box = (n, t, l1, l2) => { rect(X0, y, W, 150, 16, C.card); text(X0 + 74, y + 75, t, 32, n ? PARTS[n + 1][1] : '#7be04b'); text(X0 + 160, y + 46, l1, 26, '#fff', 'start'); wrap(l2, 66).forEach((l, i) => text(X0 + 160, y + 82 + i * 28, l, 20, '#b4b7c1', 'start')); y += 162; };
  box(0, '0:00', 'App öffnen: es ist schon ein Kit geladen', 'Acht Parts mit Sound, ein einfacher Beat. PLAY, und es groovt. Oder du wischst durch die Starter: Techno, House, Trap, Psy, leer.');
  box(1, '0:10', 'Tippen, was dir nicht passt', 'Kick wählen, Schritte umsetzen, mit den Pfeilen durch die Sounds gehen. Alles, während es läuft.');
  box(2, '0:25', 'Bass einspielen', 'BASS antippen, KEYS halten, vier Töne spielen, fertig. Falsche Töne gibt es nicht.');
  box(3, '0:40', 'Szene kopieren', 'SCENES, auf das +, Hats und Bass stumm: schon hast du ein Intro.');
  box(4, '0:55', 'Song aufnehmen', 'REC drücken und zwischen den Szenen wechseln. Die Timeline füllt sich von selbst, dort feilst du weiter.');
  y += 30; caption(X0, y, 'Was davon schon da ist'); y += 40; const w2 = (W - 16) / 2;
  const A = ['Kanäle, Sounds, Presets, Effekte', 'Drum- und Step-Sequencer-Technik', 'Abschnitte (Sections) und Loop', 'Automation aufnehmen', 'Zufall und Euclid', 'Alle deine Module'], B = ['Der GROOVE-Bildschirm selbst', 'Acht beste Werte je Modul festlegen', 'Szenenwechsel genau am Taktende', 'Starter-Kits, die sofort gut klingen', 'PUNCH-Effekte auf den Mix', 'Quer- und DeX-Anordnung'];
  [[A, '#7be04b'], [B, C.ink]].forEach(([l, c], k) => l.forEach((t, i) => { const x = X0 + k * (w2 + 16); rect(x, y + i * 54, w2, 46, 12, C.card); rect(x, y + i * 54 + 9, 6, 28, 3, c); text(x + 22, y + i * 54 + 23, t, 20, C.text, 'start'); })); y += 6 * 54 + 34;
  return explain(y, [
    ['Eine Szene ist ein Abschnitt deiner Timeline', 'So brauchen wir kein zweites Song-System daneben. Was du in GROOVE baust, steht in SONG an seinem Platz, und umgekehrt.'],
    ['Stufe 1: nur der Bildschirm mit STEPS', 'Parts, XY-Feld, acht Werte, 16 Tasten, ein Starter-Kit. Klein genug, um nach einem Build zu spüren, ob der Funke zurückkommt.'],
    ['Erst danach', 'KEYS und SCENES, dann PUNCH, dann Querformat und DeX. Jede Stufe nur, wenn die vorige Spaß macht.'],
  ]);
});

render(__dirname);
