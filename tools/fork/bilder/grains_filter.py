"""Previews of GRANULAR's and Filter One's new pages, drawn over the app's own cards (target/preview, tests
`the_sampler_is_written_in_grains` and `the_filter_one_card`): grains_filter.py <folder>. Not in the app yet."""
import json
import subprocess
import sys
from base64 import b64encode
from pathlib import Path

root, out = Path(__file__).resolve().parents[3], Path(sys.argv[1])
data = lambda p: b64encode(p.read_bytes()).decode()
# name, base, page keys' names to write anew, what is chosen in the field at the left, the lower keys, which are lit, knobs
CARDS = [
    ('granular_1', 'sampler_grains', ['DENSITY', 'NO GAPS'], ['LOOP', 'REV', 'FREEZE', 'TO BEAT', 'KEY'], [4],
     [('POSITION', .42, '42 %'), ('SCAN', .5, '0 %'), ('SIZE', .35, '40 ms'), ('OVERLAP', .4, '6 x'), ('SPRAY', 0, '0'), ('PITCH RND', 0, '0')]),
    ('granular_2', 'sampler_grains_form', ['SHAPE', 'BELL'], ['GRAIN', 'TONE', 'HITS'], [0],
     [('EDGE', 0, '0'), ('JITTER', .3, '30'), ('REVERSE', 0, '0 %'), ('BURST', 0, '0'), ('GLIDE', .5, '0'), ('STEREO', .25, '25')]),
    ('granular_3', 'sampler_grains_form', ['SCALE', 'SONG'], ['GRAIN', 'TONE', 'HITS'], [1],
     [('FILTER', .45, '45'), ('EVEN', .6, '60'), ('SWARM', .3, '30'), ('FEEDBACK', 0, '0'), ('FORMANT', .5, '0'), ('ENHANCE', .35, '35')]),
    ('filter_1', 'filter_one', None, None, [], None),
    ('filter_2', 'filter_one_env', None, ['ENVELOPE', 'GROWL'], [0],
     [('AMOUNT', .8, '+60'), ('ATTACK', .02, '1 ms'), ('HOLD', .28, '10 ms'), ('DECAY', .55, '180 ms'), ('SUSTAIN', .3, '30 %'), ('RELEASE', .45, '120 ms')]),
    ('filter_3', 'filter_one_env', None, ['ENVELOPE', 'GROWL'], [1],
     [('GROWL', .55, '55'), ('PITCH', .33, '1 x'), ('KEY', 1, '100 %')]),
]
page = '''<!DOCTYPE html><meta charset=utf-8><style>@font-face{font-family:S;src:url(data:font/ttf;base64,FONT)}body{margin:0}canvas{display:block}</style><canvas id=c></canvas><script>
const C=CARD,c=document.getElementById('c'),g=c.getContext('2d'),INK='#f26a33',LIT='#f59b78';
const txt=(s,x,y,z,col,al='center')=>{g.font=z+'px S';g.fillStyle=col;g.textAlign=al;g.textBaseline='middle';g.fillText(s,x,y)};
const box=(x,y,w,h,r)=>{g.beginPath();g.roundRect(x,y,w,h,r)};
const knob=(x,y,v,name,val)=>{txt(name,x,y-65,18,'#b9bcc4');for(let k=0;k<=26;k++){const a=(135+270*k/26)*Math.PI/180;g.strokeStyle=k/26<=v&&v>0&&!(val=='0'&&v==.5)?INK:'#565a66';g.lineWidth=2.6;g.beginPath();g.moveTo(x+36*Math.cos(a),y+36*Math.sin(a));g.lineTo(x+46*Math.cos(a),y+46*Math.sin(a));g.stroke()}
 g.beginPath();g.arc(x,y,31,0,7);const q=g.createLinearGradient(0,y-31,0,y+31);q.addColorStop(0,'#43464a');q.addColorStop(1,'#1e2022');g.fillStyle=q;g.fill();g.strokeStyle='#0c0d0e';g.lineWidth=3;g.stroke();const a=(135+270*v)*Math.PI/180;g.strokeStyle='#fff';g.lineWidth=3.5;g.beginPath();g.moveTo(x+14*Math.cos(a),y+14*Math.sin(a));g.lineTo(x+26*Math.cos(a),y+26*Math.sin(a));g.stroke();txt(val,x,y+70,18,INK)};
const im=new Image;im.onload=async()=>{await document.fonts.load('16px S');c.width=im.width;c.height=im.height;g.drawImage(im,0,0);const W=im.width,H=im.height,low=H-68;
 if(C.knobs){g.fillStyle='#282b33';g.fillRect(28,H-282,W-56,170);C.knobs.forEach((k,i)=>knob(102.5+141.8*i,H-200,k[1],k[0],k[2]))}
 if(C.keys){const x0=C.field?205:35,w=W-34-x0;box(x0,H-106,w+1,76,12);g.fillStyle='#0b0c0e';g.fill();const n=C.keys.length,kw=(w-8)/n;C.keys.forEach((k,i)=>{const x=x0+5+kw*i,on=C.lit.includes(i);if(!on){box(x+1,H-101,kw-8,64,8);const q=g.createLinearGradient(0,H-101,0,H-37);q.addColorStop(0,'#5d6066');q.addColorStop(.06,'#505358');q.addColorStop(1,'#44474c');g.fillStyle=q;g.fill()}txt(k,x+kw/2-3,low,20,on?LIT:'#c4c7cc')})}
 if(C.field){box(36,H-103,160,67,9);g.fillStyle='#0b0c0e';g.fill();txt(C.field[0],46,H-85,13,'#8b8e96','left');txt(C.field[1],46,H-55,19,'#eceded','left');g.strokeStyle=INK;g.lineWidth=3;for(let k=0;k<3;k++){g.beginPath();g.moveTo(159,H-79+10*k);g.lineTo(182,H-79+10*k);g.stroke()}}
 window.done=1};im.src='data:image/png;base64,PICTURE';</script>'''
font = data(root / 'assets/fonts/OpenSans_SemiCondensed-SemiBold.ttf')
for name, base, field, keys, lit, knobs in CARDS:
    card = json.dumps(dict(field=field, keys=keys, lit=lit, knobs=knobs))
    (out / f'{name}.html').write_text(page.replace('FONT', font).replace('CARD', card).replace('PICTURE', data(root / f'target/preview/{base}.png')))
js = "const{chromium}=require('playwright');(async()=>{const b=await chromium.launch(),p=await b.newPage({viewport:{width:915,height:728}});p.on('pageerror',e=>console.log(e.message));for(const k of %s){await p.goto('file://%s/'+k+'.html');await p.waitForFunction(()=>window.done);await (await p.$('canvas')).screenshot({path:'%s/'+k+'.png'})}await b.close()})()" % (json.dumps([c[0] for c in CARDS]), out, out)
subprocess.run(['node', '-e', js], check=True)
