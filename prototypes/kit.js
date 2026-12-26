// Shared by the prototype drawings (pictures only, no app code): the palette, the app's controls, and the page around them.
const { chromium } = require('playwright');
const fs = require('fs'), path = require('path');
const FONT = path.join(__dirname, '../assets/fonts/OpenSans_SemiCondensed-SemiBold.ttf');
const U = 43, W = 20 * U, PW = 1000, X0 = 70;
const C = { page: '#111217', card: '#262931', group: '#2e313a', tile: '#363a45', dark: '#1f2125', win: '#17191d', text: '#cdd0da', dim: '#8b8e98', off: '#5b5e68', ink: '#ec5b29', inkDark: '#7a3a26',
  filter: '#4ea3ff', reso: '#8f9cff', pan: '#45d19a', crush: '#f3c14b', delay: '#c884ff', freeze: '#58d6e6' };
let out = [];
const put = s => out.push(s);
const esc = s => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;');
const rect = (x, y, w, h, r, f, extra = '') => out.push(`<rect x="${x}" y="${y}" width="${Math.max(0, w)}" height="${Math.max(0, h)}" rx="${r}" fill="${f}" ${extra}/>`);
const text = (x, y, s, size = 22, f = C.text, a = 'middle', extra = '') => out.push(`<text x="${x}" y="${y + size * .36}" font-size="${size}" fill="${f}" text-anchor="${a}" ${extra}>${esc(s)}</text>`);
const line = (x1, y1, x2, y2, c, w = 2, extra = '') => out.push(`<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="${c}" stroke-width="${w}" ${extra}/>`);
const pathd = (d, f, s = 'none', w = 0, extra = '') => out.push(`<path d="${d}" fill="${f}" stroke="${s}" stroke-width="${w}" stroke-linejoin="round" stroke-linecap="round" ${extra}/>`);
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
function page(name, fn, w = PW) { out = []; const h = fn(); pages[name] = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${Math.round(h)}" font-family="App"><rect width="100%" height="100%" fill="${C.page}"/>${out.join('')}</svg>`; }
// Writes every page (or those whose name holds the first argument) next to the script.
async function render(dir) {
  const b = await chromium.launch(), only = process.argv[2];
  const font = fs.readFileSync(FONT).toString('base64');
  for (const [n, svg] of Object.entries(pages)) {
    if (only && !n.includes(only)) continue;
    const w = +svg.match(/width="(\d+)"/)[1], h = +svg.match(/height="(\d+)"/)[1], p = await b.newPage({ viewport: { width: w, height: h }, deviceScaleFactor: +process.env.SCALE || 2 });
    await p.setContent(`<style>@font-face{font-family:App;src:url(data:font/ttf;base64,${font})}body{margin:0}svg{display:block}</style>${svg}`);
    await p.evaluate(() => document.fonts.load('20px App')); await p.screenshot({ path: path.join(process.env.OUT || dir, n + '.png') }); await p.close(); console.log(n, h);
  }
  await b.close();
}
module.exports = { U, W, PW, X0, C, put, rect, text, line, pathd, pill, scrub, field, knob, lock, dice, num, title, wrap, explain, page, render };
