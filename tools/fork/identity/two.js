// Flat signs for Knurl and Detent as zwei_*.png into the current folder: node two.js
const {chromium}=require('playwright'),fs=require('fs');
const F='/home/user/honeydew/assets/fonts/',face=(n,f)=>`@font-face{font-family:${n};src:url(data:font/ttf;base64,${fs.readFileSync(F+f).toString('base64')})}`;
const fonts=face('Barlow','BarlowSemiCondensed-SemiBold.ttf')+face('Raj','Rajdhani-Bold.ttf')+face('Open','OpenSans_SemiCondensed-SemiBold.ttf');
const P=(r,d,cx=50,cy=50)=>[cx+r*Math.sin(d*Math.PI/180),cy-r*Math.cos(d*Math.PI/180)].map(v=>+v.toFixed(2));
const L=(a,b,w,c,cap='round')=>`<line x1="${a[0]}" y1="${a[1]}" x2="${b[0]}" y2="${b[1]}" stroke="${c}" stroke-width="${w}" stroke-linecap="${cap}"/>`;
const rr=(x,y,w,h,r,c)=>`<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${r}" fill="${c}"/>`;
const wheel=(n,R,a)=>{let d='';for(let i=0;i<n*16;i++){const t=i/(n*16)*360,s=Math.cos(t/360*2*Math.PI*n),q=P(R+a*Math.sign(s)*Math.abs(s)**.5,t);d+=(i?'L':'M')+q}return d+'Z'};
// f figure, a lit, g ground
const knurl=[
 ['Der Knopf','Von oben, mit geriffelter Kante und Zeiger.',(f,a,g)=>`<path d="${wheel(30,36.5,1.7)}" fill="${f}"/>`+L(P(11,38),P(25,38),8,a)],
 ['Das K','Der Stamm des K ist geriffelt wie die Kante.',(f,a,g)=>[0,1,2,3,4,5,6].map(i=>rr(19,16+i*10,17,6.6,2.2,f)).join('')+`<path d="M42 50 62 16H82L62 50Z" fill="${f}"/><path d="M42 50H62L82 82.6H62Z" fill="${a}"/>`],
 ['Die Rauten','Das echte Muster einer Rändelung, eine Raute leuchtet.',(f,a,g)=>{let s='';for(let r=-2;r<=2;r++)for(let c=-2;c<=2;c++){if(Math.abs(r)+Math.abs(c)>2)continue;const x=50+(c-r)*12.2,y=50+(c+r)*12.2;s+=`<rect x="${x-7.3}" y="${y-7.3}" width="14.6" height="14.6" rx="2.6" transform="rotate(45 ${x} ${y})" fill="${r==-1&&c==0?a:f}"/>`}return s}]];
const detent=[
 ['Die Skala','Neun Stellungen, eine ist eingerastet.',(f,a,g)=>`<g transform="translate(0 8)">${[-4,-3,-2,-1,0,1,2,3,4].map(i=>L(P(i==2?17:25,i*30),P(38,i*30),i==2?8.4:6,i==2?a:f)).join('')}<circle cx="50" cy="50" r="7.5" fill="${f}"/></g>`],
 ['Das D','Stamm und Skala ergeben ein D.',(f,a,g)=>rr(19,15,13,70,4,f)+[0,1,2,3,4,5,6].map(i=>{const d=6+i*28,on=i==2;return L(P(on?15:22,d,41,50),P(36,d,41,50),on?9:8,on?a:f,'butt')}).join('')],
 ['Der Schritt','Gleiche Schritte, einer klickt heraus.',(f,a,g)=>[0,1,2,3,4].map(i=>rr(15+i*14.8,i==3?18:34,10.8,i==3?64:32,3.4,i==3?a:f)).join('')]];
const K={n:'Knurl',font:'Barlow',s:knurl,c:['#d9744f','#17181b','#f6ece2'],c2:['#1d1e21','#f1ece7','#e07f5a']},
 D={n:'Detent',font:'Raj',s:detent,c:['#15343f','#e9f0ef','#f08a5d'],c2:['#e9f0ef','#15343f','#e3703f']};
const svg=(s,c,px)=>`<svg width="${px}" height="${px}" viewBox="0 0 100 100"><rect width="100" height="100" rx="23" fill="${c[0]}"/><g transform="translate(50 50) scale(.8) translate(-50 -50)">${s[2](c[1],c[2],c[0])}</g></svg>`;
const page=b=>`<style>${fonts}*{box-sizing:border-box;margin:0}body{width:1080px;background:#0c0d0f;color:#f2f1ef;font:28px/1.35 Open}section{display:grid;grid-template-columns:400px 1fr;gap:0 44px;padding:44px 52px;border-bottom:2px solid #212327;align-items:center}svg{display:block}.w{display:flex;align-items:center;gap:20px;border-radius:24px;padding:20px 26px;margin-bottom:22px;font:92px/1 ${b.font}}h2{font:34px/1.2 ${b.font};margin-bottom:4px}p{color:#a8abb0}.t{display:flex;gap:16px;align-items:flex-end;margin-top:18px}</style>`+b.s.map((s,i)=>`<section>${svg(s,b.c,400)}<div><div class=w style="background:${b.c2[0]};color:${b.c2[1]}"><svg width="112" height="112" viewBox="10 10 80 80">${s[2](b.c2[1],b.c2[2],b.c2[0])}</svg>${b.n}</div><h2>${i+1}. ${s[0]}</h2><p>${s[1]}</p><div class=t>${svg(s,b.c,108)}${svg(s,b.c2,108)}${svg(s,b.c,60)}</div></div></section>`).join('');
(async()=>{const b=await chromium.launch();await Promise.all([K,D].map(async x=>{const p=await b.newPage({viewport:{width:1080,height:800},deviceScaleFactor:1.5});await p.setContent(page(x));await p.evaluate(()=>document.fonts.ready);await p.screenshot({path:`zwei_${x.n.toLowerCase()}.png`,fullPage:true})}));await b.close()})()
