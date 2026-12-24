// What the drawings of small improvements share: the phone with a real picture in it, and pieces laid over it.
const fs = require('fs'), path = require('path');
const { C, put, rect, text, line, pathd, page, render } = require('../kit'), { head } = require('../session/parts');
const src = n => 'data:image/jpeg;base64,' + fs.readFileSync(path.join(__dirname, 'heute', n + '.jpg')).toString('base64');
let id = 0; const RED = '#ee2b37', GRN = '#2cf0a8', YEL = '#ece32c', LIM = '#6fee2c', BAR = '#202226', CARD = '#2a2d35', KEY = '#3a3e48', INK = '#17191d';
const circ = (x, y, r, f, e = '') => put(`<circle cx="${x}" cy="${y}" r="${r}" fill="${f}" ${e}/>`);
const at = (x, y, fn) => { put(`<g transform="translate(${x} ${y})">`); fn(); put('</g>'); };
const phone = (x, y, n, fn) => { const k = 'p' + id++; put(`<clipPath id="${k}"><rect x="${x}" y="${y}" width="860" height="1880" rx="34"/></clipPath><g clip-path="url(#${k})"><image href="${src(n)}" x="${x}" y="${y}" width="860" height="1880"/>`); if (fn) at(x, y, fn); put('</g>'); rect(x - 2, y - 2, 864, 1884, 36, 'none', 'stroke="#3a3d45" stroke-width="4"'); };
// The rectangle (sx, sy, w, h) of the real picture `n`, put down at (x, y), `s` times its size.
const cut = (n, sx, sy, w, h, x, y, s = 1, r = 0) => { const k = 'b' + id++; put(`<clipPath id="${k}"><rect x="${sx}" y="${sy}" width="${w}" height="${h}" rx="${r}"/></clipPath><g transform="translate(${x - sx * s} ${y - sy * s}) scale(${s})"><g clip-path="url(#${k})"><image href="${src(n)}" width="860" height="1880"/></g></g>`); };
const finger = (x, y) => { circ(x, y, 42, '#fff', 'opacity=".2"'); circ(x, y, 28, '#fff', 'opacity=".34" stroke="#fff" stroke-width="3"'); };
const card = (x, y, w, h) => { rect(x + 4, y + 10, w - 8, h, 26, '#000', 'opacity=".4"'); rect(x, y, w, h, 24, CARD); rect(x, y, w, h, 24, 'none', 'stroke="#4a4e59" stroke-width="2"'); };
const tri = (x, y, a, c = '#fff', s = 1) => put(`<path d="M0 -13L13 11H-13Z" fill="${c}" transform="translate(${x} ${y}) rotate(${a}) scale(${s})"/>`);
const two = (title, sub, a, b, list) => { head(title, sub); [a, b].forEach(([t, s, n, fn], i) => { const x = 50 + i * 960; text(x, 196, t, 32, '#fff', 'start'); text(x, 238, s, 24, C.dim, 'start'); phone(x + 2, 274, n, fn); }); const num = [a, b].map(q => q[0].split(' ')[0]); let Y = 2230; list.forEach(([t, d], i) => { circ(74, Y + 6, 25, '#fff'); text(74, Y + 6, num[i], 25, '#111'); text(122, Y + 6, t, 34, '#fff', 'start'); Y += 50; let l = ''; const out = t => { text(122, Y, t, 28, '#b4b7c1', 'start'); Y += 40; }; for (const w of d.split(' ')) { if ((l + w).length > 122) { out(l); l = ''; } l += w + ' '; } out(l); Y += 24; }); return Y + 10; };
module.exports = { C, put, rect, text, line, pathd, page, render, circ, at, phone, cut, finger, card, tri, two, RED, GRN, YEL, LIM, BAR, CARD, KEY, INK };
