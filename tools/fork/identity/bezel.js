// Draws the logo and colour drafts of Bezel as bezel_*.png into the current folder: node bezel.js
const {chromium}=require('playwright'),fs=require('fs');
const F='/home/user/honeydew/assets/fonts/',face=(n,f)=>`@font-face{font-family:${n};src:url(data:font/ttf;base64,${fs.readFileSync(F+f).toString('base64')})}`;
const fonts=face('Barlow','BarlowSemiCondensed-SemiBold.ttf')+face('Open','OpenSans_SemiCondensed-SemiBold.ttf');
const rr=(x,y,w,h,r,c,e='')=>`<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${r}" fill="${c}" ${e}/>`;
const P=(r,d)=>[50+r*Math.sin(d*Math.PI/180),50-r*Math.cos(d*Math.PI/180)];
const arc=(r,a,b,w,c)=>{const[x,y]=P(r,a),[u,v]=P(r,b);return `<path d="M${x} ${y}A${r} ${r} 0 ${b-a>180?1:0} 1 ${u} ${v}" fill="none" stroke="${c}" stroke-width="${w}" stroke-linecap="butt"/>`};
// f figure, a lit, g ground, d a quieter tone
const S=[
 ['Das B als Gerät','Ein B, dessen zwei Löcher Displays sind. Im unteren läuft Pegel.',(f,a,g,d)=>`<path d="M27 16H55a18 18 0 0 1 0 36H21V22a6 6 0 0 1 6-6ZM21 46H60a19 19 0 0 1 0 38H27a6 6 0 0 1-6-6Z" fill="${f}"/>`+rr(34,28,25,13,5,g)+rr(34,54,29,18,5,g)+rr(38.5,58.5,3.6,9,1.8,a)+rr(45.2,60.8,3.6,6.7,1.8,a)+rr(51.9,57.5,3.6,10,1.8,a)],
 ['Der Ring','Die Einfassung eines Instruments. Ein Stück leuchtet wie am Knob.',(f,a,g,d)=>arc(31,52,308,11,f)+arc(31,318,402,11,a)+`<circle cx="50" cy="50" r="15" fill="${f}"/>`],
 ['Licht in der Fuge','Glas in einem Rahmen, unten dringt Licht durch die Fuge.',(f,a,g,d)=>rr(15,15,70,70,19,f)+rr(23,23,54,54,12,g)+rr(28,28,44,38,8,d)+rr(28,70,44,3.6,1.8,a)],
 ['Offener Rahmen','Zwei Winkel fassen den Klang ein, in der Mitte die Nadel.',(f,a,g,d)=>`<path d="M44 20H32a12 12 0 0 0-12 12V68a12 12 0 0 0 12 12H44M56 20H68a12 12 0 0 1 12 12V68a12 12 0 0 1-12 12H56" fill="none" stroke="${f}" stroke-width="10.5"/>`+rr(46.6,31,6.8,38,3.4,a)],
 ['Pads im Rahmen','Vier Felder in einer Fassung, eines spielt.',(f,a,g,d)=>rr(15,15,70,70,19,f)+[[25,25],[52,25],[25,52],[52,52]].map(([x,y],i)=>rr(x,y,23,23,i==1?11.5:6,i==1?a:g)).join('')],
 ['B aus Clips','Eine Spur und zwei Clips ergeben zusammen ein B.',(f,a,g,d)=>rr(20,17,14,66,5,f)+`<path d="M43 17H55a14.5 14.5 0 0 1 0 29H43a5 5 0 0 1-5-5V22a5 5 0 0 1 5-5Z" fill="${f}"/><path d="M43 50H62a16.5 16.5 0 0 1 0 33H43a5 5 0 0 1-5-5V55a5 5 0 0 1 5-5Z" fill="${a}"/>`]];
const C=[ // ground, figure, lit, quiet, name, words
 ['#16171a','#f2f0ee','#e58a6c','#2e3035','Studio','Schwarz, Weiß, Kupferrosa. Die Farben der App.'],
 ['#e58a6c','#1c1716','#fff6ef','#b8664b','Kupferrosa','Warm und gut zu sehen auf dem Startbildschirm.'],
 ['#e9e8e6','#1b1c1f','#e0563f','#c9c7c4','Hardware','Helles Blech, Schwarz, ein roter Punkt.'],
 ['#1f1a3a','#efeaff','#ff9a76','#3a3264','Nacht','Tiefes Violettblau mit warmem Licht.'],
 ['#0f2b2a','#e6f2ec','#56c99a','#1f4542','Grün an','Dunkles Grün mit dem Grün der Play-Taste.'],
 ['#3a3c41','#f4f4f5','#74c3e0','#54575e','Stahl','Gehäusegrau mit kühlem Blau.']];
const svg=(s,c,px,r=23)=>`<svg width="${px}" height="${px}" viewBox="0 0 100 100"><rect width="100" height="100" rx="${r}" fill="${c[0]}"/><g transform="translate(50 50) scale(.86) translate(-50 -50)">${s[2](c[1],c[2],c[0],c[3])}</g></svg>`;
const css=`<style>${fonts}*{box-sizing:border-box;margin:0}body{width:1080px;background:#08090a;color:#f4f3f2;font:28px/1.35 Open;padding:56px 60px}h1{font:56px/1.1 Barlow;margin-bottom:44px}.g{display:grid;grid-template-columns:1fr 1fr;gap:52px 56px}.r{display:flex;align-items:flex-end;gap:22px;margin-bottom:20px}h2{font:36px/1.2 Barlow;margin-bottom:6px}p{color:#a9abb0}svg{display:block}</style>`;
const ring='';
(async()=>{const b=await chromium.launch(),p=await b.newPage({viewport:{width:1080,height:800},deviceScaleFactor:2});
const shot=async(h,n)=>{await p.setContent(css+h);await p.evaluate(()=>document.fonts.ready);await p.screenshot({path:n,fullPage:true})};
const lit=['#24262a',...C[0].slice(1,3),'#3a3d43'];
await shot(`<h1>Bezel: welches Logo?</h1><div class=g>${S.map((s,i)=>`<div><div class=r>${svg(s,lit,300)}${svg(s,lit,84)}</div><h2>${i+1}. ${s[0]}</h2><p>${s[1]}</p></div>`).join('')}</div>`,'bezel_logos.png');
await shot(`<h1>Bezel: welche Farben?</h1><div class=g>${C.map((c,i)=>`<div><div style="background:${c[0]};border-radius:30px;padding:34px 30px;display:flex;align-items:center;gap:24px;box-shadow:0 0 0 2px #2b2d31;margin-bottom:20px"><svg width="128" height="128" viewBox="12 12 76 76">${S[0][2](c[1],c[2],c[0],c[3])}</svg><span style="font:92px/1 Barlow;color:${c[1]};letter-spacing:-.015em">Bezel</span></div><div style="display:flex;gap:14px;margin-bottom:16px">${S.slice(1).map(s=>svg(s,c,79)).join('')}</div><h2>${'ABCDEF'[i]}. ${c[4]}</h2><p>${c[5]}</p></div>`).join('')}</div>`,'bezel_farben.png');await b.close()})()
