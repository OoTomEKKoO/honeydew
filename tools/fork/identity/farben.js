// The K of Knurl in eight colourings as knurl_farben.png into the current folder: node farben.js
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
const k=knurl[1];
// ground, stem and upper arm, lit arm
const C=[['Kupfer','#d9744f','#17181b','#f6ece2'],['Graphit','#1d1e21','#f1ece7','#e07f5a'],['Blech','#dcdbd7','#1d1e21','#d9633c'],['Petrol','#15343f','#e9f0ef','#f08a5d'],
['Ocker','#dda936','#1b1a17','#fbf1d6'],['Stahlblau','#4a92b2','#10212a','#f2f6f5'],['Flaschengrün','#1d3d31','#ece9dc','#e3a63f'],['Ziegelrot','#b23a2e','#1a1212','#f4e6d8']];
const svg=(c,px)=>`<svg width="${px}" height="${px}" viewBox="0 0 100 100"><rect width="100" height="100" rx="23" fill="${c[1]}"/><g transform="translate(50 50) scale(.8) translate(-50 -50)">${k[2](c[2],c[3],c[1])}</g></svg>`;
const page=`<style>${fonts}*{box-sizing:border-box;margin:0}body{width:1080px;background:#0c0d0f;color:#f2f1ef;font:30px/1.3 Barlow;padding:52px}.g{display:grid;grid-template-columns:1fr 1fr;gap:56px 48px}svg{display:block}.r{display:flex;align-items:flex-end;gap:20px}.w{display:flex;align-items:center;gap:18px;border-radius:24px;padding:16px 24px;margin:20px 0 14px;font-size:88px;line-height:1;box-shadow:0 0 0 2px #2a2c30}.h{margin-top:64px;border-radius:38px;padding:40px 30px;background:linear-gradient(165deg,#4d5f78,#7d6672 60%,#3a3446);display:grid;grid-template-columns:repeat(4,1fr);gap:34px 0;justify-items:center;text-align:center;font-size:25px}.h svg{margin-bottom:10px}</style><div class=g>${C.map((c,i)=>`<div><div class=r>${svg(c,300)}${svg(c,84)}</div><div class=w style="background:${c[1]};color:${c[2]}"><svg width="100" height="100" viewBox="14 12 72 74">${k[2](c[2],c[3],c[1])}</svg>Knurl</div>${i+1}. ${c[0]}</div>`).join('')}</div><div class=h>${C.map((c,i)=>`<div>${svg(c,142)}${i+1}</div>`).join('')}</div>`;
(async()=>{const b=await chromium.launch(),p=await b.newPage({viewport:{width:1080,height:800},deviceScaleFactor:2});await p.setContent(page);await p.evaluate(()=>document.fonts.ready);await p.screenshot({path:'knurl_farben.png',fullPage:true});await b.close()})()
