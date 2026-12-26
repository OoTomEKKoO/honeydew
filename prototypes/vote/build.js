// Cuts each card's picture out of its drawing and writes the page: node prototypes/vote/build.js
const { chromium } = require('playwright'), fs = require('fs'), path = require('path'), cards = require('./cards');
// The drawings again without their numbers, which a crop would cut in half.
const plain = fs.mkdtempSync(path.join(require('os').tmpdir(), 'vote-'));
for (const d of ['session', 'play', 'deep', 'groove']) require('child_process').execFileSync('node', [path.join(__dirname, '..', d, 'draw.js')], { env: { ...process.env, PLAIN: '1', OUT: plain } });
(async () => {
  const b = await chromium.launch();
  for (const [id, , , , src, [x, y, w, h]] of cards) {
    const f = path.join(plain, src.split('/')[1] + '.png'), k = Math.min(2, 1400 / w), p = await b.newPage({ viewport: { width: Math.round(w), height: Math.round(h) }, deviceScaleFactor: k }), W = fs.readFileSync(f).readUInt32BE(16) / 2;
    await p.goto('file://' + __dirname + '/cards.js'); await p.setContent(`<body style="margin:0;overflow:hidden"><img src="data:image/png;base64,${fs.readFileSync(f).toString('base64')}" style="position:absolute;left:${-x}px;top:${-y}px;width:${W}px">`);
    await p.screenshot({ path: path.join(__dirname, 'img', id + '.jpg'), type: 'jpeg', quality: 84 }); await p.close();
  }
  await b.close();
  const data = cards.map(([id, group, title, text, , [, , w, h], ask]) => ({ id, group, title, text, w, h, ask: ask && { q: ask[0], many: !!ask[1], o: ask[2] } }));
  fs.writeFileSync(path.join(__dirname, 'index.html'), fs.readFileSync(path.join(__dirname, 'page.html'), 'utf8').replace('/*CARDS*/[]', JSON.stringify(data, null, 1).replace(/</g, '\\u003c')));
})();
