// Draws the drafts of a name, sign and credits for the fork as name_*.png into the current folder: node make.js
// (needs target/preview/app_comp_three.png, which the unit tests write).
const {chromium}=require('playwright'),fs=require('fs');
const F='/home/user/honeydew/assets/fonts/',b64=p=>fs.readFileSync(p).toString('base64');
const face=(n,f)=>`@font-face{font-family:${n};src:url(data:font/ttf;base64,${b64(F+f)})}`;
const fonts=face('Barlow','BarlowSemiCondensed-SemiBold.ttf')+face('Chakra','ChakraPetch-SemiBold.ttf')+face('Raj','Rajdhani-Bold.ttf')+face('Open','OpenSans_SemiCondensed-SemiBold.ttf');
const shot='data:image/png;base64,'+b64('/home/user/honeydew/target/preview/app_comp_three.png');
const pol=(r,a)=>[50+r*Math.sin(a),50-r*Math.cos(a)];
const line=(r1,r2,a,w,c)=>{const[x,y]=pol(r1,a),[u,v]=pol(r2,a);return `<line x1="${x}" y1="${y}" x2="${u}" y2="${v}" stroke="${c}" stroke-width="${w}" stroke-linecap="round"/>`};
const rad=d=>d*Math.PI/180;
// Each sign in two tones: f = figure, a = the one lit part.
const knurl=(f,a,g)=>{let d='';const n=36;for(let i=0;i<n*16;i++){const t=i/(n*16)*2*Math.PI;const s=Math.cos(t*n);const r=34.4+1.25*Math.sign(s)*Math.pow(Math.abs(s),.55);const[x,y]=pol(r,t);d+=(i?'L':'M')+x.toFixed(2)+' '+y.toFixed(2)}
 return `<path d="${d}Z" fill="${f}"/><circle cx="50" cy="50" r="27" fill="none" stroke="${g}" stroke-width="2.6"/>`+line(8,21,rad(38),7.4,a)};
const detent=(f,a)=>{let s='';for(let i=-4;i<=4;i++){const on=i==2;s+=line(on?17:25,37,rad(i*30),on?8:5.6,on?a:f)}return `<g transform="translate(0 8)">${s}<circle cx="50" cy="50" r="7.5" fill="${f}"/></g>`};
const bezel=(f,a,g)=>{const h=[10,22,34,16,26,9];return `<rect x="15" y="21" width="70" height="58" rx="15" fill="${f}"/><rect x="23.5" y="29.5" width="53" height="41" rx="8" fill="${g}"/>`+h.map((v,i)=>`<rect x="${30.4+i*7}" y="${50-v/2}" width="4.2" height="${v}" rx="2.1" fill="${a}"/>`).join('')};
const chassis=(f,a,g)=>`<path d="M32 17H68a15 15 0 0 1 15 15v4H66v-2H34v32h32v-2h17v4a15 15 0 0 1-15 15H32a15 15 0 0 1-15-15V32a15 15 0 0 1 15-15Z" fill="${f}"/>`+[[25.5,25.5],[74.5,25.5],[25.5,74.5],[74.5,74.5]].map(([x,y])=>`<circle cx="${x}" cy="${y}" r="3.1" fill="${g}"/>`).join('')+`<rect x="42" y="45" width="21" height="10" rx="5" fill="${a}"/>`;
const B=[
 {k:'1_knurl',n:'Knurl',font:'Barlow',ls:'-.01em',sz:150,sign:knurl,ico:['#d9744f','#17181b','#f6ece2','#d9744f'],pal:[['Kupfer','#d9744f'],['Graphit','#17181b'],['Stahl','#55575d'],['Papier','#f6ece2']],ink:'#17181b',acc:'#d9744f',
  why:'Die geriffelte Kante eines Drehknopfs, damit der Finger nicht abrutscht.',claim:'Get a grip on your sound.',pro:'Kurz, selten, passt zu Knobs und Haptik. Ausgesprochen „Nörl“, das K ist stumm.'},
 {k:'2_detent',n:'Detent',font:'Raj',ls:'.01em',sz:158,sign:detent,ico:['#15343f','#e9f0ef','#f08a5d','#15343f'],pal:[['Petrol','#15343f'],['Blau','#4a92b2'],['Glut','#f08a5d'],['Nebel','#e9f0ef']],ink:'#e9f0ef',acc:'#f08a5d',
  why:'Der spürbare Klick, wenn ein Regler in seiner Stellung einrastet.',claim:'Every step clicks.',pro:'Genau das Gefühl der App: Raster und Haptik. Auf Deutsch klingt es etwas technisch.'},
 {k:'3_bezel',n:'Bezel',font:'Chakra',ls:'-.01em',sz:146,sign:bezel,ico:['#e3b23c','#1b1a17','#e3b23c','#37332a'],pal:[['Ocker','#e3b23c'],['Ruß','#1b1a17'],['Glas','#37332a'],['Sand','#f3ead2']],ink:'#1b1a17',acc:'#e3b23c',
  why:'Der Rahmen um ein Display oder ein Instrument.',claim:'The studio in the frame.',pro:'Leicht zu schreiben und zu sprechen. Der Name meint vor allem Uhren und Handys.'},
 {k:'4_chassis',n:'Chassis',font:'Open',ls:'-.025em',sz:138,sign:chassis,ico:['#d8d9d6','#26282c','#d84b3a','#d8d9d6'],pal:[['Blech','#d8d9d6'],['Anthrazit','#26282c'],['Signal','#d84b3a'],['Grau','#8c8f93']],ink:'#26282c',acc:'#d84b3a',
  why:'Das Gehäuse, in dem alles sitzt: Rack, Mixer, Editor.',claim:'Everything bolts in.',pro:'Versteht jeder, auch auf Deutsch. Ein häufiges Wort, im Netz schwerer zu finden.'}];
const svg=(b,px,c,r)=>`<svg width="${px}" height="${px}" viewBox="0 0 100 100" style="display:block"><rect width="100" height="100" rx="${r??23}" fill="${c[0]}"/>${b.sign(c[1],c[2],c[3])}</svg>`;
const bare=(b,px,f,a,g)=>`<svg width="${px}" height="${px}" viewBox="0 0 100 100" style="display:block">${b.sign(f,a,g)}</svg>`;
const sc=(b)=>{const g='#1d1f23',light='#e9e9ea';const t=b.acc;return `
<div class="app"><div class="bar">${bare(b,54,light,t,'#33353a')}<b style="font-family:${b.font}">${b.n}</b><i>0.6.0</i></div>
<h4>About</h4><p>A music studio for Android.<br>Free and open source, GPL-3.0-or-later.</p>
<h4 style="color:${t}">Based on Honeydew by daijro</h4><p>The engine, the editors and the song format began there. Without Honeydew this app would not exist. Thank you, daijro.</p><u>github.com/daijro/honeydew</u>
<h4>Made in this fork</h4><p>Housing look, COMP, FLIP, Sting, Room One, Filter One, Distortion One, EQ One, Limiter One, Analyzer, Sampler, MSEG, CAPTURE</p>
<div class="keys"><span>SOURCE CODE</span><span>LICENSES</span><span>SOUNDS</span></div></div>`};
const page=b=>`<!doctype html><meta charset=utf-8><style>${fonts}
*{box-sizing:border-box;margin:0}body{width:1080px;background:#101114;color:#eee;font:30px/1.38 Open}
.hero{background:${b.ico[0]};color:${b.ink};padding:84px 72px 64px;position:relative;overflow:hidden;height:800px}
.big{position:absolute;right:-150px;top:-90px}.hero h1{font:${b.sz}px/1 ${b.font};letter-spacing:${b.ls};position:absolute;left:68px;bottom:128px}
.hero p{position:absolute;left:72px;bottom:66px;font-size:38px}
.sec{padding:56px 72px 0}.sec h2{font:34px/1.2 ${b.font};color:#fff;margin-bottom:26px}
.row{display:flex;gap:34px;align-items:flex-end}.row figure{text-align:center;font-size:22px;color:#aeb0b5}.row figcaption{margin-top:12px}
.home{background:linear-gradient(160deg,#3b4a5a,#5b4a52);border-radius:38px;padding:40px 44px;display:flex;justify-content:space-between}
.home div{width:170px;text-align:center;font-size:24px;color:#fff}.home svg,.home s{margin:0 auto 14px}.home s{display:block;width:142px;height:142px;border-radius:33px;background:#ffffff2e}
.two{display:grid;grid-template-columns:1fr 1fr;gap:36px}.app{background:#26282d;border-radius:30px;padding:30px 32px;height:850px;font-size:24px;line-height:1.36;color:#c9cacd}
.bar{display:flex;align-items:center;gap:14px;font-size:40px;color:#fff;border-bottom:2px solid #141518;padding-bottom:18px}.bar b{font-weight:400}.bar i{margin-left:auto;font:22px Open;color:#999}
.app h4{font:26px Open;color:#fff;margin:22px 0 6px}.app u{color:#c9cacd;font-size:22px}.keys{display:flex;gap:10px;margin-top:26px}.keys span{flex:1;background:linear-gradient(#5c5e64,#45474c);border-radius:10px;text-align:center;font-size:17px;padding:16px 0;color:#eee;box-shadow:0 0 0 3px #121316}
.shot{height:850px;border-radius:30px;overflow:hidden;background:url(${shot}) bottom/cover}
.pal{display:grid;grid-template-columns:repeat(4,1fr);border-radius:26px;overflow:hidden}.pal div{height:150px;padding:20px 22px;font-size:24px;line-height:1.3;display:flex;flex-direction:column;justify-content:flex-end}
.why{padding-bottom:70px}.why p{margin-bottom:16px;color:#dcdde0;font-size:32px}
</style><div class="hero"><div class="big">${bare(b,820,b.ico[1],b.ico[2],b.ico[3])}</div><h1>${b.n}</h1><p>${b.claim}</p></div>
<div class="sec"><h2>Was der Name bedeutet</h2><div class="why" style="padding:0"><p>${b.why}</p><p style="color:#aeb0b5">${b.pro}</p></div></div>
<div class="sec"><h2>App-Symbol</h2><div class="row"><figure>${svg(b,300,b.ico)}<figcaption>Android</figcaption></figure><figure>${svg(b,230,b.ico,50)}<figcaption>rund</figcaption></figure><figure>${svg(b,96,b.ico)}<figcaption>klein</figcaption></figure><figure>${bare(b,150,'#fff',b.n=='Knurl'||b.n=='Bezel'&&0?'#101114':'#fff','#101114')}<figcaption>einfarbig</figcaption></figure></div></div>
<div class="sec"><h2>Auf deinem Startbildschirm</h2><div class="home"><div><s></s>Kamera</div><div>${svg(b,142,b.ico)}${b.n}</div><div><s></s>Galerie</div><div><s></s>Uhr</div></div></div>
<div class="sec"><h2>In der App</h2><div class="two">${sc(b)}<div class="shot"></div></div></div>
<div class="sec" style="padding-bottom:72px"><h2>Farben</h2><div class="pal">${b.pal.map(([n,c])=>{const l=parseInt(c.slice(1,3),16)*.3+parseInt(c.slice(3,5),16)*.59+parseInt(c.slice(5),16)*.11;return `<div style="background:${c};color:${l>125?'#16171a':'#fff'}">${n}<br>${c}</div>`}).join('')}</div></div>`;
(async()=>{const br=await chromium.launch(),p=await br.newPage({viewport:{width:1080,height:1000},deviceScaleFactor:1.5});
for(const b of B){await p.setContent(page(b));await p.evaluate(()=>document.fonts.ready);await p.screenshot({path:`name_${b.k}.png`,fullPage:true})}
await p.setContent(`<style>${fonts}body{margin:0;background:#101114;width:1080px;color:#fff;display:grid;grid-template-columns:1fr 1fr}div{height:560px;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:34px}</style>`+B.map(b=>`<div>${svg(b,300,b.ico)}<span style="font:${b.sz*.5}px ${b.font};letter-spacing:${b.ls}">${b.n}</span></div>`).join(''));
await p.screenshot({path:'name_0_alle.png',fullPage:true});await br.close()})()
