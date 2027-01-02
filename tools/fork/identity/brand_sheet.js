const {chromium}=require('playwright'),fs=require('fs');const d=f=>'data:image/png;base64,'+fs.readFileSync(f).toString('base64');
const n=['ichor','marrow','pulp','molt'];
(async()=>{const b=await chromium.launch(),p=await b.newPage({viewport:{width:1080,height:600},deviceScaleFactor:1.5});
const o='<i></i>'; await p.setContent(`<style>*{margin:0;box-sizing:border-box}body{width:1080px;background:linear-gradient(165deg,#4d5f78,#7d6672 60%,#3a3446);padding:70px 60px 64px;font:500 27px Roboto,Arial;color:#fff}div{display:grid;grid-template-columns:repeat(4,1fr);gap:54px 0;text-align:center}img,i{display:block;width:150px;height:150px;border-radius:38px;margin:0 auto 14px}i{background:#ffffff24}</style><div>${n.map(x=>`<span><img src="${d(`i_${x}.png`)}">${x[0].toUpperCase()+x.slice(1)}</span>`).join('')}${['Kamera','Galerie','Uhr','Musik'].map(x=>`<span>${o}${x}</span>`).join('')}</div>`);
await p.screenshot({path:'startbildschirm.png',fullPage:true});await b.close()})()
