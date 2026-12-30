"""Previews of the new ENVELOPE and MSEG plates, drawn over the app's own pictures (target/preview, test `the_plates_show`):
envelope_mseg.py <folder>. Nothing of it is in the app yet."""
import json
import subprocess
import sys
from base64 import b64encode
from pathlib import Path

root, out = Path(__file__).resolve().parents[3], Path(sys.argv[1])
data = lambda p: b64encode(p.read_bytes()).decode()
font = data(root / 'assets/fonts/OpenSans_SemiCondensed-SemiBold.ttf')
page = '''<!DOCTYPE html><meta charset=utf-8><style>@font-face{font-family:S;src:url(data:font/ttf;base64,FONT)}body{margin:0;background:#111}canvas{display:block}</style><canvas id=c width=860 height=1880></canvas><script>
const c=document.getElementById('c'),g=c.getContext('2d'),KIND='KINDNAME',UP=KIND=='mseg'?314:250;
const txt=(s,x,y,z,col,al='center')=>{g.font=z+'px S';g.fillStyle=col;g.textAlign=al;g.textBaseline='middle';g.fillText(s,x,y)};
const box=(x,y,w,h,r)=>{g.beginPath();g.roundRect(x,y,w,h,r)};
const cap=(x,y,w,h,on)=>{box(x,y,w,h,9);if(on){g.fillStyle='#0c0d0e';g.fill();g.strokeStyle='#0008';g.lineWidth=2;g.stroke()}else{const q=g.createLinearGradient(0,y,0,y+h);q.addColorStop(0,'#5b5e63');q.addColorStop(.08,'#4d5054');q.addColorStop(1,'#3d4044');g.fillStyle=q;g.fill();g.strokeStyle='#15161a';g.lineWidth=3;g.stroke()}};
const grip=(x,y,r,col)=>{g.beginPath();g.arc(x,y,r,0,7);const q=g.createRadialGradient(x-r/3,y-r/2,1,x,y,r);q.addColorStop(0,'#fff8');q.addColorStop(1,col);g.fillStyle=col;g.fill();g.fillStyle=q;g.fill();g.strokeStyle='#0a0b0c';g.lineWidth=2.5;g.stroke()};
const ring=(x,y,col)=>{g.beginPath();g.arc(x,y,7,0,7);g.fillStyle='#101112';g.fill();g.strokeStyle=col;g.lineWidth=3;g.stroke()};
const knob=(x,y,v,name,val,col)=>{txt(name,x,y-58,16,'#b9bcc1');for(let k=0;k<=26;k++){const a=(135+270*k/26)*Math.PI/180;g.strokeStyle=k/26<=v&&v>0?col:'#74777c';g.lineWidth=2.6;g.beginPath();g.moveTo(x+31*Math.cos(a),y+31*Math.sin(a));g.lineTo(x+40*Math.cos(a),y+40*Math.sin(a));g.stroke()}
 g.beginPath();g.arc(x,y,26,0,7);const q=g.createLinearGradient(0,y-26,0,y+26);q.addColorStop(0,'#43464a');q.addColorStop(1,'#1e2022');g.fillStyle=q;g.fill();g.strokeStyle='#0c0d0e';g.lineWidth=3;g.stroke();const a=(135+270*v)*Math.PI/180;g.strokeStyle='#fff';g.lineWidth=4;g.beginPath();g.moveTo(x+12*Math.cos(a),y+12*Math.sin(a));g.lineTo(x+21*Math.cos(a),y+21*Math.sin(a));g.stroke();txt(val,x,y+58,16,col)};
const pick=(x,y,w,name,val,col)=>{cap(x,y,w,54,true);txt(name,x+(w-28)/2,y+16,13,'#8b8e94');txt(val,x+(w-28)/2,y+38,18,'#e8e9ea');g.strokeStyle=col;g.lineWidth=2.6;for(let k=0;k<3;k++){g.beginPath();g.moveTo(x+w-32,y+19+8*k);g.lineTo(x+w-13,y+19+8*k);g.stroke()}};
const im=new Image;im.onload=async()=>{await document.fonts.load('16px S');
 g.drawImage(im,0,0);
 // The plate comes up: its head is moved, and metal goes on below it.
 g.drawImage(im,0,1090,860,82,0,1090-UP,860,82);g.drawImage(im,0,1432,860,6,0,1172-UP,860,500+UP);
 g.drawImage(im,0,1580,860,92,0,1580,860,92);
 const X=20,Y=1172-UP,W=820,HH=404;box(X,Y,W,HH,10);g.fillStyle='#0c0d0e';g.fill();g.strokeStyle='#0007';g.lineWidth=3;g.stroke();
 (KIND=='envelope'?env:mseg)(X+18,Y,W-36,HH);window.done=1};
function field(L,T,w,h,col,xs,labels){g.fillStyle='#151719';g.fillRect(L,T,w,h);for(let k=0;k<=4;k++){g.fillStyle=k%2?'#ffffff0c':'#ffffff1c';g.fillRect(L,T+h*k/4,w,1.5)}xs.forEach(([x,s,strong])=>{g.fillStyle=strong?'#ffffff30':'#ffffff10';g.fillRect(L+w*x,T-(s?10:0),1.5,h+(s?10:0));if(s)txt(s,L+w*x+6,T-15,14,strong?'#cfd1d4':'#85888e','left')})}
function wave(L,T,w,h,f,col,edge,past){for(let x=2;x<w;x+=6){const v=f(x/w);g.fillStyle=col+(x/w<=past?'66':'2a');const a=T+h*(1-v),b=T+h*(1-edge);g.fillRect(L+x,Math.min(a,b),3.4,Math.abs(a-b))}g.strokeStyle=col;g.lineWidth=4;g.lineJoin='round';g.beginPath();for(let x=0;x<=w;x+=.5){const y=T+h*(1-f(x/w));x?g.lineTo(L+x,y):g.moveTo(L,y)}g.stroke()}
function env(L,Y,w,H){const col='#6fa8c9',T=Y+44,h=H-92,A=.045,Ho=.13,D=.56,R=.7,S=.4,k=5;
 const f=x=>x<A?x/A:x<Ho?1:x<D?S+(1-S)*(Math.exp(-k*(x-Ho)/(D-Ho))-Math.exp(-k))/(1-Math.exp(-k)):x<R?S:Math.max(0,S*(Math.exp(-k*(x-R)/(1-R))-Math.exp(-k))/(1-Math.exp(-k)));
 field(L,T,w,h,col,[[0,'0',1],[.13,'10 ms'],[.28,'50'],[.42,'100'],[.56,'200 ms'],[.86,'+100 ms']]);
 g.fillStyle=col+'1c';g.fillRect(L+w*D,T,w*(R-D),h);
 wave(L,T,w,h,f,col,0,.33);
 [[A,1],[Ho,1],[D,S],[R,S],[1,0]].forEach(([x,v])=>grip(L+w*x,T+h*(1-v),11,col));
 ring(L+w*.215,T+h*(1-f(.215)),col);ring(L+w*.78,T+h*(1-f(.78)),col);
 const px=L+w*.33,py=T+h*(1-f(.33));g.fillStyle='#ffffff70';g.fillRect(px,T,2,h);grip(px,py,7,'#e9f4fa');
 const b=T+h+22;[['A',0,Ho*.55],['HOLD',.055,.16],['DECAY',.3,.4],['SUSTAIN 40',.63,.63],['RELEASE',.85,.85]].forEach(([s,,x])=>txt(s,L+w*(s=='A'?.018:s=='HOLD'?.09:x),b,14,s=='DECAY'?'#fff':'#94979c'));
 // The part in hand says what it is.
 box(L+w*.36,T+22,238,46,8);g.fillStyle='#000c';g.fill();g.strokeStyle=col+'88';g.lineWidth=1.5;g.stroke();txt('DECAY  180 ms    40 %',L+w*.36+119,T+45,17,'#eef3f6');
 const y=1340;pick(25,y,250,'SWINGS','UP',col);pick(285,y,250,'STARTS','EACH NOTE',col);pick(545,y,190,'SHAPES','PLUCK',col);cap(745,y,92,54,true);txt('ON',791,y+27,18,col);
 ['ATTACK,.02,1 ms','HOLD,.28,10 ms','DECAY,.55,180 ms','SUSTAIN,.4,40','RELEASE,.45,120 ms','SKEW DEC,.5,0','DEPTH,1,100'].forEach((s,i)=>{const q=s.split(',');knob(76+118*i,1494,+q[1],q[0],q[2],col)})}
function mseg(L,Y,w,H){const col='#4da87d',T=Y+92,h=H-116,N=[[0,.15,.5],[.125,.95,.5],[.25,.35,.5],[.375,.35,.5],[.4375,.8,.5],[.625,.12,.5],[.75,.62,.5],[1,.15,.5]],B=[2.2,-3.5,0,2,-3,1.6,-2.4];
 const f=x=>{let k=0;while(k<N.length-2&&x>N[k+1][0])k++;const a=N[k],b=N[k+1],t=Math.min(1,(x-a[0])/(b[0]-a[0])),q=B[k];const e=q?(1-Math.exp(q*t))/(1-Math.exp(q)):t;return a[1]+(b[1]-a[1])*e};
 box(L-6,Y+12,w+12,30,6);g.fillStyle='#070808';g.fill();g.fillStyle='#d8a63c';box(L+w*.25,Y+16,w*.5,22,3);g.fill();txt('LOOP',L+w*.5,Y+27,14,'#1a1405');
 const xs=[];for(let k=0;k<16;k++)xs.push([k/16,k%4?'':'1'+(k?'.'+(k/4+1):''),k%4==0]);field(L,T,w,h,col,xs);
 for(const x of [.25,.75]){g.fillStyle='#d8a63c99';g.fillRect(L+w*x,Y+42,2,T+h-Y-42);box(L+w*x-5,Y+12,11,30,4);g.fillStyle='#c9ccd0';g.fill()}
 wave(L,T,w,h,f,col,.5,.52);
 for(let k=0;k<B.length;k++){const x=(N[k][0]+N[k+1][0])/2;if(N[k+1][0]-N[k][0]>.07)ring(L+w*x,T+h*(1-f(x)),col)}
 N.forEach(([x,v],i)=>{if(i==4){g.beginPath();g.arc(L+w*x,T+h*(1-v),20,0,7);g.fillStyle=col+'44';g.fill()}grip(L+w*x,T+h*(1-v),i==4?13:11,i==4?'#c8f0dc':col)});
 g.fillStyle='#ffffff70';g.fillRect(L+w*.52,T,2,h);
 box(L+w*.47,T+12,150,42,8);g.fillStyle='#000c';g.fill();g.strokeStyle=col+'88';g.lineWidth=1.5;g.stroke();txt('1.2.4    80 %',L+w*.47+75,T+33,17,'#eefaf3');
 const y=1276;['POINTS','DRAW','STEPS'].forEach((s,i)=>{const on=i==0;cap(25+112*i,y,106,54,on);txt(s,78+112*i,y+27,17,on?col:'#c9cbce')});
 pick(365,y,150,'SNAP','1/16',col);pick(523,y,150,'SHAPES','MY PLUCK',col);cap(681,y,72,54);txt('EDIT',717,y+27,17,'#c9cbce');cap(761,y,76,54,true);txt('ON',799,y+27,18,col);
 const z=1340;pick(25,z,262,'LOOP','PART',col);pick(299,z,262,'SWINGS','BOTH WAYS',col);pick(573,z,264,'RUNS','ON NOTE',col);
 ['LENGTH,.31,1 BAR','DEPTH,1,100','SMOOTH,0,0','FADE IN,0,OFF'].forEach((s,i)=>{const q=s.split(',');knob(122+205*i,1494,+q[1],q[0],q[2],col)})}
im.src='data:image/png;base64,PICTURE';</script>'''
for kind in ('envelope', 'mseg'):
    html = page.replace('FONT', font).replace('KINDNAME', kind).replace('PICTURE', data(root / f'target/preview/mod_plate_{kind}.png'))
    (out / f'{kind}.html').write_text(html)
js = "const{chromium}=require('playwright');(async()=>{const b=await chromium.launch(),p=await b.newPage({viewport:{width:860,height:1880}});p.on('pageerror',e=>console.log(e.message));for(const k of ['envelope','mseg']){await p.goto('file://%s/'+k+'.html');await p.waitForFunction(()=>window.done);await p.screenshot({path:'%s/neu_'+k+'.png'})}await b.close()})()" % (out, out)
subprocess.run(['node', '-e', js], check=True)
