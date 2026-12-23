// Small changes to the app as it is: every picture is the real app; only what changes is drawn over it. node prototypes/polish/draw.js
const fs = require('fs'), path = require('path');
const { C, put, rect, text, line, pathd, page, render } = require('../kit'), { points, head } = require('../session/parts');
const src = n => 'data:image/jpeg;base64,' + fs.readFileSync(path.join(__dirname, 'heute', n + '.jpg')).toString('base64');
let id = 0; const RED = '#ee2b37', GRN = '#2cf0a8', BAR = '#202226', BG = '#17191d';
const at = (x, y, fn) => { put(`<g transform="translate(${x} ${y})">`); fn(); put('</g>'); };
const phone = (x, y, n, fn) => { const k = 'p' + id++; put(`<clipPath id="${k}"><rect x="${x}" y="${y}" width="860" height="1880" rx="34"/></clipPath><g clip-path="url(#${k})"><image href="${src(n)}" x="${x}" y="${y}" width="860" height="1880"/>`); if (fn) at(x, y, fn); put('</g>'); rect(x - 2, y - 2, 864, 1884, 36, 'none', 'stroke="#3a3d45" stroke-width="4"'); };
// A round piece of the real picture `n` around (sx, sy), put down at (x, y).
const bit = (n, sx, sy, r, x, y, s = 1) => { const k = 'b' + id++; put(`<clipPath id="${k}"><circle cx="${sx}" cy="${sy}" r="${r}"/></clipPath><g transform="translate(${x - sx * s} ${y - sy * s}) scale(${s})"><g clip-path="url(#${k})"><image href="${src(n)}" width="860" height="1880"/></g></g>`); };
const cap = (x, a, b) => { text(x, 196, a, 32, '#fff', 'start'); text(x, 238, b, 24, C.dim, 'start'); };
const pair = (a, b, now, then) => { cap(50, 'JETZT', a); cap(1010, 'BESSER', b); phone(52, 274, ...now); phone(1012, 274, ...then); };
const mark = (x, y, n) => { put(`<circle cx="${x}" cy="${y}" r="25" fill="#fff" stroke="#111217" stroke-width="5"/>`); text(x, y, n, 27, '#111'); };
page('polish_1_drums', () => {
  head('1  DRUMS: mehr Platz für die Finger', 'Gleicher Bildschirm, gleiche Anordnung. Nur die Flächen werden genutzt.');
  pair('rechts und unten bleibt Platz leer', 'ein Takt füllt die Breite, große Pads', ['s_drums'], ['n_drums', () => {
    rect(0, 1636, 860, 244, 0, '#1d2024'); ['Kick', 'Snare', 'Clap', 'Closed Hat', 'Open Hat', 'Tom', 'Perc', 'Crash'].forEach((n, i) => { const x = 12 + i % 4 * 210, y = 1646 + (i >> 2) * 116, on = i == 0; rect(x, y, 204, 108, 14, on ? '#5c2a30' : '#33363d'); rect(x + 14, y + 11, 176, 6, 3, RED, on ? '' : 'opacity=".7"'); text(x + 16, y + 44, n, 23, '#fff', 'start'); });
  }]); mark(1000, 1330, 1); mark(1000, 2030, 2);
  return points(2230, [['Der Takt füllt die Breite', 'Beim Öffnen passt sich das Raster an, so wie es die Noten heute schon tun. Jeder Schritt wird 40 Prozent breiter. Zwei Finger zoomen weiter wie bisher.'], ['Acht große Pads statt kleiner Waben', 'Bei bis zu acht Klängen füllen sie die ganze Fläche. Hat ein Kit mehr, werden es wieder mehr und kleinere.']]);
}, 1930);
page('polish_2_neue_spur', () => {
  head('2  NEUE SPUR: schneller zum ersten Ton', 'Links die Liste nach dem Plus, rechts mit Flächen, die man trifft.');
  const T = (x, y, w, h, n, c, ic) => { rect(x, y, w, h, 18, '#3a3e48'); if (ic) bit('s_playlist', 43, ic, 22, x + w / 2, y + h * .36, 1.5); text(x + w / 2, y + h * .76, n, 25, '#fff'); };
  pair('21 Textzeilen, jede nur halb so hoch wie nötig', 'Häufiges groß, der Rest in Tasten', ['s_add'], ['s_add', () => {
    rect(16, 560, 828, 880, 26, '#2a2d35'); rect(16, 560, 828, 880, 26, 'none', 'stroke="#454954" stroke-width="2"');
    [['Drums', 197], ['Instrument', 369]].forEach(([n, ic], i) => T(40 + i * 394, 586, 384, 150, n, 0, ic)); [['Audio', 0], ['Aufnahme', 1]].forEach(([n], i) => { const x = 40 + i * 394; rect(x, 746, 384, 92, 18, '#3a3e48'); if (i) put(`<circle cx="${x + 96}" cy="792" r="15" fill="#e5342c"/>`); else [10, 22, 34, 18, 28, 12].forEach((h, q) => rect(x + 84 + q * 9, 792 - h / 2, 5, h, 2, '#cdd0da')); text(x + 212, 792, n, 25, '#fff'); });
    text(42, 878, 'SYNTHS', 20, C.dim, 'start'); ['Wavetable Osc', 'Sting', 'SuperSaw', 'MiniSynth', 'Transistor Bass', '3x Osc', 'DW Sampler', 'GMSynth', 'Slicer', 'SoundFont'].forEach((n, i) => { const x = 40 + i % 2 * 394, y = 902 + (i >> 1) * 82; rect(x, y, 384, 74, 16, '#33363f'); text(x + 24, y + 37, n, 25, '#fff', 'start'); });
    ['Effektspur', 'Rack', 'Plugins (5)'].forEach((n, i) => { const x = 40 + i * 263; rect(x, 1334, 253, 74, 16, '#2f323a'); text(x + 126, 1371, n, 23, '#cdd0da'); });
  }]); mark(1000, 1060, 1);
  return points(2230, [['Treffen statt zielen', 'Alle Einträge von heute sind noch da. Drums und Instrument stehen vorn, weil fast jeder Song damit beginnt.'], ['Der neue leere Clip öffnet groß (Bild 3)', 'Heute zeigt er über 30 Tonreihen, weil er leer ist und sich an nichts anpassen kann.']]);
}, 1930);
page('polish_3_leerer_clip', () => {
  head('3  LEERER CLIP: sofort groß', 'Beides echte Bilder der App, rechts mit geändertem Startzoom.');
  pair('schmale Reihen, erst zoomen, dann zeichnen', 'ein Takt, 18 Reihen, gleich loslegen', ['s_newsynth'], ['n_newsynth']); return 2210;
}, 1930);
page('polish_4_rack', () => {
  head('4  KLANG: Spur wechseln, ohne das Rack zu schließen', 'Der bunte Balken oben zeigt heute nur den Namen.');
  pair('zumachen, Spur antippen, wieder öffnen', 'ein Tipp auf ‹ oder ›, oder wischen', ['s_rack'], ['s_rack', () => {
    rect(63, 0, 732, 53, 0, GRN); [0, 1, 2].forEach(i => rect(82, 18 + i * 8, 22, 3, 1, '#17191d')); pathd('M150 15l-12 11l12 11M744 15l12 11l-12 11', 'none', '#17191d', 5); text(166, 26, 'Drums', 20, '#1f6d52', 'start'); text(728, 26, 'SuperSaw', 20, '#1f6d52', 'end'); text(430, 26, 'Wavetable Osc', 25, '#17191d');
  }]); mark(1000, 330, 1);
  return points(2230, [['Der Balken wird zum Umschalter', 'Drei Handgriffe werden zu einem. So hörst du den Beat laufen und drehst nacheinander an Drums, Bass und Fläche.']]);
}, 1930);
page('polish_5_leiste', () => {
  head('5  LEISTE: beschriften und ordnen', 'Heute sehen fast alle Knöpfe gleich wichtig aus, und viele haben keinen Namen.');
  pair('sechs runde Symbole ohne Namen', 'oben spielen, unten Ansichten mit Namen', ['s_playlist'], ['s_playlist', () => {
    const n = 's_playlist', Y1 = 1520, Y2 = 1588; rect(0, 1484, 860, 150, 0, BAR); rect(0, 1484, 860, 1, 0, '#3a3d45');
    const I = [[279, 1511, 'REC'], [355, 1511, 'REWIND']]; bit(n, 279, 1511, 16, 74, 1512, 1.35); text(74, 1541, 'REC', 13, C.text); bit(n, 355, 1511, 16, 176, 1512, 1.35); text(176, 1541, 'REWIND', 13, C.text);
    rect(352, 1494, 156, 62, 31, '#e4e6ec'); pathd('M418 1509l30 16l-30 16Z', '#17191d'); text(600, 1514, '120', 27, C.text); text(600, 1541, 'BPM', 13, C.text); bit(n, 596, 1595, 26, 706, 1512, 1.1); text(706, 1541, 'UNDO', 13, C.text); bit(n, 670, 1595, 26, 798, 1512, 1.1); text(798, 1541, 'REDO', 13, C.dim);
    line(20, 1564, 840, 1564, '#3a3d45', 2); [[37, 1520, 'SAMPLES'], [37, 1595, 'MIXER'], [112, 1595, 'KEYS'], [187, 1595, 'EDITOR'], [263, 1595, 'AUTO']].forEach(([x, y, s], i) => { const X = 74 + i * 142.4; bit(n, x, y, 25, X, 1592, .95); text(X, 1623, s, 13, C.text); }); [0, 1, 2].forEach(i => put(`<circle cx="${775 + i * 12}" cy="1592" r="4" fill="${C.text}"/>`)); text(787, 1623, 'MORE', 13, C.text);
  }]); mark(1000, 1794, 1); mark(1000, 1866, 2);
  return points(2230, [['Oben: alles, was man beim Spielen braucht', 'Play wird größer. Undo rückt nach oben, denn das brauchst du ständig.'], ['Unten: wohin will ich', 'Jede Ansicht hat einen Namen. Seltenes (Control, Sprungpfeile, Navigator, Solo Clip, CPU-Anzeige, Ausblenden) wandert hinter MORE. Es fällt nichts weg.']]);
}, 1930);
render(__dirname);
