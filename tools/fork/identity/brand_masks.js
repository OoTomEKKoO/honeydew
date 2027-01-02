const {chromium}=require('playwright'),fs=require('fs');
const ff=(n,p)=>`@font-face{font-family:${n};src:url(data:font/woff2;base64,${fs.readFileSync(`f/${p}`).toString('base64')})}`;
const css=ff('Unb','unbounded/package/files/unbounded-latin-900-normal.woff2')+ff('Syne','syne/package/files/syne-latin-800-normal.woff2')+ff('Bowl','bowlby-one/package/files/bowlby-one-latin-400-normal.woff2')+ff('Dela','dela-gothic-one/package/files/dela-gothic-one-latin-400-normal.woff2');
const t=(w,f,s,y,ls=0)=>`<text x="540" y="${y}" text-anchor="middle" font-family="${f}" font-size="${s}" letter-spacing="${ls}" fill="#fff">${w}</text>`;
// signs live in a 1000 box
const ring=(r,w,seed)=>{let d='';for(const[R,s]of[[r+w/2,1],[r-w/2,-1]]){for(let i=0;i<=180;i++){const a=s*i/180*2*Math.PI,k=R*(1+.055*Math.sin(2*a+seed)+.035*Math.sin(3*a+1.7*seed)+.016*Math.sin(5*a+seed*3));d+=(i?'L':'M')+(500+k*Math.cos(a)*1.0).toFixed(1)+' '+(500+k*Math.sin(a)*.93).toFixed(1)}d+='Z'}return `<path fill-rule="evenodd" fill="#fff" d="${d}"/>`};
const M={
 ichor_s:`<path fill="#fff" fill-rule="evenodd" d="M500 30C590 235 850 400 850 625a350 345 0 0 1-700 0C150 400 410 235 500 30ZM500 790C540 700 640 660 640 565a140 138 0 0 0-280 0C360 660 460 700 500 790Z"/>`,
 ichor_w:t('ichor','Syne',190,250,-5)+`<g fill="#fff" opacity="0"><rect x="176" y="225" width="30" height="120" rx="15"/><circle cx="191" cy="352" r="24"/><rect x="584" y="225" width="26" height="70" rx="13"/><rect x="880" y="230" width="28" height="92" rx="14"/><circle cx="894" cy="410" r="17"/></g>`,
 marrow_s:ring(335,165,1.1), marrow_c:`<ellipse cx="505" cy="500" rx="205" ry="188" fill="#fff"/>`,
 marrow_w:t('marrow','Syne',148,250,-4),
 pulp_s:`<path fill="#fff" fill-rule="evenodd" d="M500 90C735 90 900 235 900 440C900 660 735 770 560 770C500 770 470 790 470 830C470 905 420 945 345 945C250 945 205 885 205 790V400C205 215 320 90 500 90ZM545 320C470 320 425 370 425 440C425 510 470 555 545 555C625 555 668 510 668 440C668 370 625 320 545 320Z"/>`,
 pulp_w:t('pulp','Bowl',270,250,-4),
 molt_s:[195,125,55].map(r=>[305,695].map(c=>`<path fill="none" stroke="#fff" stroke-width="50" stroke-linecap="round" d="M${c-r} 800V${390}A${r} ${r} 0 0 1 ${c+r} 390V800"/>`).join('')).join(''),
 molt_w:t('molt','Unb',210,250,-10)};
(async()=>{const b=await chromium.launch();await Promise.all(Object.entries(M).map(async([k,v])=>{const w=k.endsWith('_w');const p=await b.newPage({viewport:{width:w?1080:1000,height:w?460:1000}});await p.setContent(`<style>${css}*{margin:0}body{background:#000}</style><svg width="${w?1080:1000}" height="${w?460:1000}">${v}</svg>`);await p.evaluate(()=>document.fonts.ready);await p.waitForTimeout(200);await p.screenshot({path:`m_${k}.png`})}));await b.close()})()
