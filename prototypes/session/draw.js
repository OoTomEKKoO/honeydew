// Draws the SESSION drafts into real frames of the app: node prototypes/session/draw.js
const { C, put, rect, text, line, pathd, page, render } = require('../kit');
const { BG, ROW, SEL, INK, R, M, Y, P, GR, L, defs, crop, phone, scenes, sceneButton, head, cap, points, mark, rackPanel } = require('./parts');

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
