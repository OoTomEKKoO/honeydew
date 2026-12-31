"""The last previews of the sound build: the one look every envelope gets (Wavetable Osc, Sampler, Filter One, FM), FM with a
wavetable, SPECTRAL's second page, MORPH and DROPS. Drawn over the app's own pictures in target/preview (tests `the_plates_show`,
`the_wavetable_osc`, `the_sampler_is_written`, `the_filter_one_card`): rest.py <folder>. Not in the app yet."""
import subprocess
import sys
from base64 import b64encode
from pathlib import Path

root, out = Path(__file__).resolve().parents[3], Path(sys.argv[1]).resolve()
data = lambda p: b64encode(p.read_bytes()).decode()
CARDS = {
    'osc_env': ('wavetable_osc_envelope', '''env(124,110,664,176,INK,13);cover(768,374,121,144);txt('HOLD',826,389,20,'#b9bcc4');dial(826,462,.28,36)'''),
    'sampler_env': ('sampler_amp', '''env(52,162,812,186,INK,14);'''),
    'filter_env': ('filter_one_env', '''env(52,112,812,226,INK,14);row([['AMOUNT',.8,'+60'],['ATTACK',.02,'1 ms'],['HOLD',.28,'10 ms'],['DECAY',.55,'180 ms'],['SUSTAIN',.3,'30 %'],['RELEASE',.45,'120 ms']]);rail(35,848,['ENVELOPE','GROWL'],0)'''),
    'filter_morph': ('filter_one', '''field('MORPH',38);lamps(f=>{const b=Math.exp(-Math.pow((f-.565)/.1,2))*.62,l=f<.56?.5:.5-(f-.56)*3.4;return Math.max(b,.42*l+.58*b)});one(2,.3,'MORPH','LOW > BAND')'''),
    'filter_drops': ('filter_one', '''field('DROPS',38);lamps(f=>.1+.62*Math.exp(-Math.pow((f-.565)/.085,2)));one(1,.45,'PINCH','45 %');one(2,1,'MIX','100 %');rail(35,848,['SHORT','MID','LONG'],1)'''),
    'spectral_1': ('sampler_spectral', ''),
    'spectral_2': ('sampler_spectral_form', '''rail(205,676,['SHAPE','SPACE'],0)'''),
    'spectral_3': ('sampler_spectral_form', '''row([['LIFE',.4,'40'],['RELEASE',.5,'1.2 s'],['DELAY',.35,'180 ms'],['LOW / HIGH',.5,'0'],['FEEDBACK',.3,'30'],['ENHANCE',.35,'35']]);rail(205,676,['SHAPE','SPACE'],1)'''),
    'fm_tone': ('mod_plate_fm', '''plate();land(38,1180,784,172);picks([['WAVE','VOWELS'],['TYPE','FM'],['INTO','MINISYNTH'],['MULTIPLIER','1x'],['ANTI-ALIAS','4x']]);small([['AMOUNT',.3,'30'],['RATIO',.75,'7 : 1'],['FINE',.5,'0 ct'],['POSITION',.4,'40 %'],['FEEDBACK',0,'0'],['BITE',.35,'35']])'''),
    'fm_time': ('mod_plate_fm', '''plate();env(42,1172,776,188,PINK,14);picks([['WAVE','VOWELS'],['TYPE','FM'],['INTO','MINISYNTH'],['MULTIPLIER','1x'],['ANTI-ALIAS','4x']]);small([['VELOCITY',.5,'50'],['KEY TRACK',0,'0'],['ATTACK',.02,'1 ms'],['HOLD',.28,'10 ms'],['DECAY',.55,'180 ms'],['SUSTAIN',.4,'40']]);foot()'''),
}
page = '''<!DOCTYPE html><meta charset=utf-8><style>@font-face{font-family:S;src:url(data:font/ttf;base64,FONT)}body{margin:0}canvas{display:block}</style><canvas id=c></canvas><script>
const c=document.getElementById('c'),g=c.getContext('2d'),INK='#f26a33',LIT='#f59b78',PINK='#bf5f88';let W,H;
const txt=(s,x,y,z,col,al='center')=>{g.font=z+'px S';g.fillStyle=col;g.textAlign=al;g.textBaseline='middle';g.fillText(s,x,y)};
const box=(x,y,w,h,r)=>{g.beginPath();g.roundRect(x,y,w,h,r)};
const cover=(x,y,w,h)=>{g.fillStyle='#282b33';g.fillRect(x,y,w,h)};
const metal=(x,y,w,h)=>{box(x,y,w,h,8);const q=g.createLinearGradient(0,y,0,y+h);q.addColorStop(0,'#5d6066');q.addColorStop(.06,'#505358');q.addColorStop(1,'#44474c');g.fillStyle=q;g.fill()};
const dial=(x,y,v,r=31,col=INK)=>{for(let k=0;k<=26;k++){const a=(135+270*k/26)*Math.PI/180;g.strokeStyle=k/26<=v&&v>0&&v!=.5?col:'#6a6d75';g.lineWidth=2.6;g.beginPath();g.moveTo(x+(r+5)*Math.cos(a),y+(r+5)*Math.sin(a));g.lineTo(x+(r+14)*Math.cos(a),y+(r+14)*Math.sin(a));g.stroke()}
 g.beginPath();g.arc(x,y,r,0,7);const q=g.createLinearGradient(0,y-r,0,y+r);q.addColorStop(0,'#43464a');q.addColorStop(1,'#1e2022');g.fillStyle=q;g.fill();g.strokeStyle='#0c0d0e';g.lineWidth=3;g.stroke();const a=(135+270*v)*Math.PI/180;g.strokeStyle='#fff';g.lineWidth=3.5;g.beginPath();g.moveTo(x+.45*r*Math.cos(a),y+.45*r*Math.sin(a));g.lineTo(x+.82*r*Math.cos(a),y+.82*r*Math.sin(a));g.stroke()};
const knob=(x,v,n,s)=>{txt(n,x,H-265,18,'#b9bcc4');dial(x,H-200,v);txt(s,x,H-130,18,INK)};
const one=(i,v,n,s)=>{cover(34+141.8*i,H-282,138,170);knob(102.5+141.8*i,v,n,s)};
const row=l=>{cover(28,H-282,W-56,170);l.forEach((k,i)=>knob(102.5+141.8*i,k[1],k[0],k[2]))};
const rail=(x0,w,l,on)=>{box(x0,H-106,w,76,12);g.fillStyle='#0b0c0e';g.fill();const kw=(w-8)/l.length;l.forEach((k,i)=>{const x=x0+5+kw*i;if(i!=on)metal(x+1,H-101,kw-8,64);txt(k,x+kw/2-3,H-68,20,i==on?LIT:'#c4c7cc')})};
const field=(s)=>{g.fillStyle='#0c0d0f';g.fillRect(44,398,112,30);txt(s,46,411,20,'#eceded','left')};
// The response in Filter One's own lamps.
const lamps=f=>{g.fillStyle='#0b0c0e';g.fillRect(48,122,824,186);for(let x=0;x<162;x++)for(let y=0;y<36;y++){g.fillStyle=y/36<f(x/162)?'#7d3a22':'#17181b';g.fillRect(53+5*x,302-5*y,3.6,3.6)}
 g.fillStyle='#b9bbbe';g.fillRect(509,122,3,186);box(503,120,15,32,4);g.fill();g.fillStyle=INK;g.fillRect(509,125,3,22);txt('998 HZ   B6',529,136,17,INK,'left')};
// The one look of every envelope: ruler, grid, bars, points to drag, rings to bend, where the sound is.
function env(L,Y,w,H,col,z){box(L-14,Y,w+28,H,6);g.fillStyle='#0d0e10';g.fill();const T=Y+32,h=H-44,A=.045,Ho=.13,D=.56,R=.7,S=.4,k=5;
 const e=t=>(Math.exp(-k*t)-Math.exp(-k))/(1-Math.exp(-k)),f=x=>x<A?x/A:x<Ho?1:x<D?S+(1-S)*e((x-Ho)/(D-Ho)):x<R?S:S*e((x-R)/(1-R));
 g.fillStyle='#151719';g.fillRect(L,T,w,h);for(let k=0;k<=4;k++){g.fillStyle=k%2?'#ffffff0c':'#ffffff1c';g.fillRect(L,T+h*k/4,w,1.5)}
 [[0,'0',1],[.148,'10 ms'],[.28,'50'],[.42,'100'],[.56,'200 ms',1],[.86,'+100 ms']].forEach(([x,s,b])=>{g.fillStyle=b?'#ffffff30':'#ffffff10';g.fillRect(L+w*x,T-10,1.5,h+10);txt(s,L+w*x+6,T-15,z,b?'#cfd1d4':'#85888e','left')});
 g.fillStyle=col+'1c';g.fillRect(L+w*D,T,w*(R-D),h);
 for(let x=2;x<w;x+=6){const v=f(x/w);g.fillStyle=col+(x/w<=.33?'66':'2a');g.fillRect(L+x,T+h*(1-v),3.4,h*v)}
 g.strokeStyle=col;g.lineWidth=4;g.lineJoin='round';g.beginPath();for(let x=0;x<=w;x+=.5)g.lineTo(L+x,T+h*(1-f(x/w)));g.stroke();
 g.fillStyle='#ffffff70';g.fillRect(L+w*.33,T,2,h);
 [.215,.78].forEach(x=>{g.beginPath();g.arc(L+w*x,T+h*(1-f(x)),7,0,7);g.fillStyle='#101112';g.fill();g.strokeStyle=col;g.lineWidth=3;g.stroke()});
 [[A,1],[Ho,1],[D,S],[R,S],[1,0]].forEach(([x,v])=>{const X=L+w*x,y=T+h*(1-v),q=g.createRadialGradient(X-3,y-5,1,X,y,10);q.addColorStop(0,'#fff8');q.addColorStop(1,col);g.beginPath();g.arc(X,y,10,0,7);g.fillStyle=col;g.fill();g.fillStyle=q;g.fill();g.strokeStyle='#0a0b0c';g.lineWidth=2.5;g.stroke()})}
// FM's plate: its picks and knobs anew on the plate's own metal.
const plate=()=>{g.drawImage(im,0,1432,860,6,0,1364,860,218);box(26,1174,808,184,8);g.fillStyle='#0c0d0e';g.fill()};
const picks=l=>{l.forEach(([a,b],i)=>{const x=25+147*i;box(x,1372,141,54,9);g.fillStyle='#0c0d0e';g.fill();txt(a,x+57,1386,13,'#8b8e93');txt(b,x+57,1408,17,'#eceded');g.strokeStyle=PINK;g.lineWidth=2.6;for(let k=0;k<3;k++){g.beginPath();g.moveTo(x+113,1390+9*k);g.lineTo(x+132,1390+9*k);g.stroke()}});box(761,1372,76,54,9);g.fillStyle='#0c0d0e';g.fill();txt('ON',799,1399,18,PINK)};
const small=l=>l.forEach(([n,v,s],i)=>{const x=88+137*i;txt(n,x,1450,16,'#b9bcc1');dial(x,1508,v,26,PINK);txt(s,x,1566,16,PINK)});
const foot=()=>{box(22,1589,816,60,10);g.fillStyle='#17181a';g.fill();metal(26,1593,216,50);txt('TONE',133,1618,18,'#b9bcc1');box(252,1591,356,56,8);g.fillStyle='#0c0d0e';g.fill();txt('OVER TIME',430,1618,18,'#e4a5c0');metal(619,1593,214,50);txt('DELETE',727,1618,18,'#c5534c')};
// A wavetable as lines one behind the other, the one that sounds in front (as the Wavetable Osc shows it).
const land=(L,Y,w,h)=>{const f=(x,p)=>{let v=0;for(let n=1;n<24;n++)v+=Math.sin(2*Math.PI*n*x)*(Math.exp(-Math.pow((n-2-5*p)/1.6,2))+.6*Math.exp(-Math.pow((n-9-8*p)/2,2)))/1.6;return v};
 const line=(p,col,lw,X,y,ww,a)=>{g.strokeStyle=col;g.lineWidth=lw;g.lineJoin='round';g.beginPath();for(let x=0;x<=1;x+=.002)g.lineTo(X+ww*x,y-a*f(x,p));g.stroke()};
 for(let k=11;k>=0;k--){const t=k/11,X=L+20+150*t;line(k/11,PINK+(k%3?'55':'88'),2,X,Y+h-46-86*t,w-190,18)}
 const t=.4;line(t,'#ffd3e4',4,L+20+150*t,Y+h-46-86*t,w-190,24);txt('VOWELS',L+4,Y+12,17,'#eceded','left')};
const im=new Image;im.onload=async()=>{await document.fonts.load('16px S');W=c.width=im.width;H=c.height=im.height;g.drawImage(im,0,0);DRAW;window.done=1};im.src='data:image/png;base64,PICTURE';</script>'''
font = data(root / 'assets/fonts/OpenSans_SemiCondensed-SemiBold.ttf')
for name, (base, draw) in CARDS.items():
    html = page.replace('DRAW;', draw + ';').replace('FONT', font).replace('PICTURE', data(root / f'target/preview/{base}.png'))
    (out / f'{name}.html').write_text(html)
js = "const{chromium}=require('playwright');(async()=>{const b=await chromium.launch(),p=await b.newPage();p.on('pageerror',e=>console.log(e.message));for(const k of %s){await p.goto('file://%s/'+k+'.html');await p.waitForFunction(()=>window.done);await(await p.$('canvas')).screenshot({path:'%s/'+k+'.png'})}await b.close()})()" % (list(CARDS), out, out)
subprocess.run(['node', '-e', js], check=True)

from PIL import Image  # noqa: E402

SHEETS = {
    'blatt_envelope': ['osc_env', 'sampler_env', 'filter_env'],
    'blatt_spectral': ['spectral_1', 'spectral_2', 'spectral_3'],
    'blatt_filter': ['filter_morph', 'filter_drops'],
    'blatt_fm': ['fm_tone', 'fm_time'],
}
for name, parts in SHEETS.items():
    parts = [Image.open(out / f'{p}.png') for p in parts]
    parts = [p.crop((0, 1090, 860, 1665) if p.height > 1000 else (0, 24, p.width, p.height)) for p in parts]
    sheet = Image.new('RGB', (parts[0].width, sum(p.height + 14 for p in parts)))
    y = 0
    for p in parts:
        sheet.paste(p, (0, y))
        y += p.height + 14
    sheet.save(out / f'{name}.png')
