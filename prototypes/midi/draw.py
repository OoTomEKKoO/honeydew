# Drafts of the piano roll and the audio editor. python3 draw.py, node shoot.js writes the PNGs. The backgrounds in img/ are
# pictures of the real app (src/app/tests/pictures.rs).
import json, math, random, re
exec(open('../menus/draw.py').read().split("# ---------- 1 browser")[0])
C='#35c08c'; RED='#c9565a'; IW,IH=860,1880; RH=46; HD=124
TOP=470; BAR=104; ED=TOP+BAR
def back(n='app_roll_below'): return img(n,0,0,860,TOP,0,0,860,TOP,860,1880)+img(n,0,1483,860,BAR,0,TOP,860,BAR,860,1880)
def knob(cx,cy,r,v,c,name,val,bi=False):
    o=''; a0=-225; n=23; z=.5 if bi else 0
    for i in range(n):
        t=i/(n-1); a=math.radians(a0+270*t); on=(min(z,v)-.02<=t<=max(z,v)+.02) and abs(v-z)>.01
        x,y=math.cos(a),math.sin(a); o+=f'<path d="M{cx+x*(r+8):.1f} {cy+y*(r+8):.1f} L{cx+x*(r+16):.1f} {cy+y*(r+16):.1f}" stroke="{c if on else "#4a4d56"}" stroke-width="2.6"/>'
    a=math.radians(a0+270*v); x,y=math.cos(a),math.sin(a)
    o+=f'<circle cx="{cx}" cy="{cy+3}" r="{r}" fill="#000" opacity=".4"/><circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#up)" stroke="#0e0f12" stroke-width="2"/><path d="M{cx+x*r*.45:.1f} {cy+y*r*.45:.1f} L{cx+x*r*.82:.1f} {cy+y*r*.82:.1f}" stroke="#eef0f4" stroke-width="3.4" stroke-linecap="round"/>'
    return o+tx(cx,cy-r-28,15,name,'#a9aeb8',w=700)+tx(cx,cy+r+36,16,val,c,w=700)
def knobs(y,ks,c,x=0,w=860,r=27):
    s=w/len(ks); return ''.join(knob(x+s*(i+.5),y,r,v,c,n,t,b) for i,(n,v,t,b) in enumerate(ks))
def keysrow(x,y,w,h,ks,c,s=15.5):
    # (name, on, weight, danger)
    tot=sum(k[2] if len(k)>2 else 1 for k in ks); o=''; g=8; u=(w-g*(len(ks)-1))/tot; xx=x
    for k in ks:
        ww=u*(k[2] if len(k)>2 else 1); on=k[1]
        o+=(key(xx,y,ww,h,c) if on else glass(xx,y,ww,h,11))+tx(xx+ww/2,y+h/2+6,s,k[0],'#fff' if on else '#e27a72' if len(k)>3 else '#b9bdc5',w=700); xx+=ww+g
    return o
def fields(x,y,w,h,fs,c):
    o='';g=8;u=(w-g*(len(fs)-1))/len(fs)
    for i,(n,v) in enumerate(fs):
        xx=x+i*(u+g); o+=glass(xx,y,u,h,11)+tx(xx+u/2,y+h*.38,13,n,DIM,w=700)+tx(xx+u/2-6,y+h*.76,19,v,INK,w=700)+dn(xx+u-17,y+h*.68)
    return o
def rule(y,x0,px,n,now,x=0,w=860,hd=HD,div=4,close=False):
    keys=glass(x+8,y+7,HD-16,50,11)+key(x+11,y+10,50,44,None)+ic('snap',x+36,y+32,INK,.72)+ic('play',x+HD-34,y+32,INK,.85); o=plate(x,y,w,64)
    for i in range(int((w-hd)/px*4)+1):
        xx=x+hd+i*px/4; big=i%4==0
        if hd<HD and xx<x+HD: continue
        o+=f'<path d="M{xx:.1f} {y+(36 if big else 50)} V{y+64}" stroke="#fff" opacity="{.5 if big else .2}"/>'
        if big and xx<x+w-60: o+=tx(xx+8,y+27,16,('%d'%(1+i//16)) if i%16==0 else f'{1+i//16}.{i//4%4+1}',INK if i%16==0 else '#8b9099','start',700)
    o+=keys; nx=x+hd+now*px
    if now>=0: o+=f'<path d="M{nx-14} {y+4} h28 v40 l-14 18 l-14 -18 z" fill="#d9dce2" stroke="#15161a" stroke-width="2"/><path d="M{nx-4} {y+14} v22 M{nx+4} {y+14} v22" stroke="#4b4e57" stroke-width="2.5"/>'
    if close: o+=key(x+w-78,y+8,64,48)+dn(x+w-46,y+32,INK)
    return o
def light(nx,y0,y1,x0): return f'<rect x="{max(x0,nx-110)}" y="{y0}" width="{nx-max(x0,nx-110)}" height="{y1-y0}" fill="url(#ph)" opacity=".5"/><path d="M{nx} {y0} V{y1}" stroke="#e6e8ed" stroke-width="4"/>'
BLK={1,3,6,8,10}; NN=['C','C#','D','D#','E','F','F#','G','G#','A','A#','B']; SCL={0,2,3,5,7,8,10}
NOTES=[(48,0,1,.9),(51,.5,.5,.55),(55,1,.75,.8),(60,1.5,1,1),(58,2.5,.5,.5),(55,3,1,.7),(48,2,.9,.85),(53,3.5,.45,.4),(63,2.75,.25,.6),(51,4,.8,.8),(56,4.5,.5,.6)]
def roll(y,h,top,px,now,x=0,w=860,sel=(),ghost=True,rh=RH,hd=HD):
    n=math.ceil(h/rh); cid=f'cl{int(x)}_{int(y)}_{int(h)}'; o=f'<clipPath id="{cid}"><rect x="{x}" y="{y}" width="{w}" height="{h}"/></clipPath><g clip-path="url(#{cid})">'
    snd={k for k,s,l,v in NOTES if s<=now<s+l}
    for r in range(n):
        k=top-r; yy=y+r*rh; inn=k%12 in SCL
        o+=rr(x+hd,yy,w-hd,rh-2,0,'#24262c' if inn else '#1a1b20')
        if k%12==0: o+=f'<path d="M{x+hd} {yy+rh-1} H{x+w}" stroke="#fff" opacity=".22"/>'
    for i in range(int((w-hd)/px*4)+1):
        xx=x+hd+i*px/4; o+=f'<path d="M{xx:.1f} {y} V{y+h}" stroke="#0d0e11" stroke-width="{3 if i%16==0 else 2 if i%4==0 else 1}" opacity="{.95 if i%4==0 else .55}"/>'
    if ghost:
        for k,s,l in ((60,0,.7),(63,0,.7),(55,2,.7),(58,2,.7),(62,2,.7)): o+=rr(x+hd+s*px+2,y+(top-k)*rh+3,l*px-4,rh-8,6,'none','stroke="#c9b84a" stroke-opacity=".45" stroke-width="1.6"')
    nx=x+hd+now*px; o+=light(nx,y,y+h,x+hd)
    for i,(k,s,l,v) in enumerate(NOTES):
        a,b,ww,hh=x+hd+s*px+2,y+(top-k)*rh+3,l*px-4,rh-8; on=s<=now<s+l
        if on: o+=rr(a,b,ww,hh,6,C,'filter="url(#gw)" opacity=".95"')
        o+=rr(a,b,ww,hh,6,'#17181c')+rr(a,b,ww,hh,6,C,f'opacity="{1 if on else .3+.6*v}"')+rr(a,b,ww,hh,6,'url(#sh)',f'opacity=".8"')+rr(a+8,b+5,max(4,(ww-16)*v),3.6,1.8,'#fff',f'opacity="{.95 if on else .6}"')
        if i in sel: o+=rr(a-1,b-1,ww+2,hh+2,7,'none','stroke="#fff" stroke-width="2.6"')
    if sel:
        S=[NOTES[i] for i in sel]; a=x+hd+min(q[1] for q in S)*px-6; e=x+hd+max(q[1]+q[2] for q in S)*px+6; t=y+(top-max(q[0] for q in S))*rh-6; b=y+(top-min(q[0] for q in S)+1)*rh+2
        o+=rr(a,t,e-a,b-t,10,'#fff','opacity=".07"')+rr(a,t,e-a,b-t,10,'none','stroke="#fff" stroke-opacity=".5" stroke-width="1.6" stroke-dasharray="7 6"')
        o+=rr(e+9,(t+b)/2-30,20,60,10,'#e8eaee','stroke="#15161a" stroke-width="2"')+f'<path d="M{e+19} {(t+b)/2-14} v28" stroke="#5b5e67" stroke-width="3"/>'
    o+=rr(x,y,hd,h,0,'#0f1013')
    for r in range(n):
        k=top-r; yy=y+r*rh; bl=k%12 in BLK; on=k in snd
        if bl: o+=rr(x+4,yy+1,hd*.62,rh-4,5,C if on else '#b9bcc4')+rr(x+hd*.62+2,yy+rh/2-1,hd*.38-8,1.5,0,'#34363d')
        else:
            o+=rr(x+4,yy+1,hd-10,rh-4,5,C if on else 'url(#pd)','' if on else 'stroke="#000" stroke-opacity=".5"')
        if k%12==0: o+=tx(x+hd-20,yy+rh/2+6,16,f'C{k//12-1}','#0d2a1e' if on else C,'end',700)
        elif on: o+=tx(x+hd-20,yy+rh/2+6,16,NN[k%12],'#0d2a1e','end',700)
    return o+'</g>'
def values(x,y,w,h,px,now,hd=HD,k='VEL'):
    o=glass(x+8,y,w-16,h,12)
    for i,(n,on) in enumerate((('VEL',k=='VEL'),('PAN',k=='PAN'))):
        yy=y+10+i*(h-20)/2; hh=(h-20)/2-6; o+=(key(x+18,yy,hd-34,hh,C) if on else '')+tx(x+18+(hd-34)/2,yy+hh/2+6,16,n,'#fff' if on else DIM,w=700)
    for f in (.25,.5,.75): o+=f'<path d="M{x+hd} {y+12+(h-24)*f} H{x+w-14}" stroke="#fff" opacity=".07"/>'
    for kk,s,l,v in sorted(NOTES,key=lambda q:q[1]):
        a=x+hd+s*px+2; 
        if a>x+w-30: continue
        ww=min(24,l*px-6); H=(h-30)*v; on=s<=now<s+l; b=y+h-14
        o+=(rr(a,b-H,ww,H,3,C,'filter="url(#gw)" opacity=".8"') if on else '')+rr(a,b-H,ww,H,3,C,f'opacity="{1 if on else .35+.5*v}"')+rr(a-2,b-H-3,ww+4,6,3,'#e8eaee')
    return o
def blockhead(y,names,on,label,x=0,w=860,c=C): return rr(x,y-6,w,6,0,'#0c0d10')+tabs(x,y,w,74,names,on,c,label)
RT_=['EDIT','VALUES','CREATE']
EDK=[('VELOCITY',.72,'+12 %',True),('PAN',.5,'0',True),('LENGTH',.62,'+1/16',True),('TIMING',.45,'-4 ms',True),('PITCH',.5,'0',True),('HUMAN',.2,'8 %',False)]
def edit(x,y,w,c=C):
    o=knobs(y+88,EDK,c,x,w)
    o+=keysrow(x+12,y+172,w-24,62,[('-12',0),('-1',0),('+1',0),('+12',0),('QUANT',0,1.35),('SCALE',0,1.35),('SLICE',0,1.35)],c)
    return o+keysrow(x+12,y+242,w-24,62,[('SLIDE',1),('COPY',0),('PASTE',0),('ALL',0),('DELETE',0,1,1)],c)
def create(x,y,w,c=C):
    o=fields(x+12,y+12,w-24,74,[('PRESET','Lo-fi'),('BARS','4'),('LEAD','Chords'),('KEY','C'),('SCALE','Minor')],c)
    o+=fields(x+12,y+94,w-24,74,[('CHORDS','Rolled'),('ARP','1/16'),('LENGTH','1/8'),('RESTS','Few'),('OCTAVE','0')],c)
    dice=lambda cx,cy: rr(cx-17,cy-17,34,34,8,'none',f'stroke="{INK}" stroke-width="3"')+''.join(f'<circle cx="{cx+a*8}" cy="{cy+b*8}" r="3.2" fill="{INK}"/>' for a,b in ((-1,-1),(1,1),(0,0),(1,-1),(-1,1)))
    o+=key(x+12,y+180,250,124,c)+dice(x+62,y+242)+l(x+98,y+249,20,'NEW IDEA',INK,700)
    return o+keysrow(x+272,y+180,w-284,58,[('KEEP',0),('UNDO',0)],c)+keysrow(x+272,y+246,w-284,58,[('CHORDS',1),('MELODY',1)],c)
def roll_up(tab):
    top=71 if tab=='VALUES' else 69; bh=74+(230 if tab=='VALUES' else 316); gy=ED+64; by=1880-bh; now=1.8; px=(860-HD)/4.6
    o=back()+rule(ED,0,px,4,now)+roll(gy,by-6-gy,top,px,now,sel=(3,2,5) if tab=='EDIT' else ())+blockhead(by,RT_,tab,{'EDIT':'3 Notes','VALUES':'C Minor','CREATE':'C Minor'}[tab])
    y=by+74
    return o+{'VALUES':lambda:values(0,y+8,860,212,px,now),'EDIT':lambda:edit(0,y,860),'CREATE':lambda:create(0,y,860)}[tab]()
def roll_free():
    now=1.8; px=(860-HD)/4.6; gy=ED+64; o=back()+rule(ED,0,px,4,now)+roll(gy,1880-gy,75,px,now,sel=(3,2,5))
    y=1880-172; o+=sheetp(y-22)
    return o+keysrow(12,y+6,836,72,[('-1',0),('+1',0),('LEN',0),('VEL',0),('COPY',0),('SLICE',0),('DEL',0,1,1)],C)+keysrow(12,y+88,836,72,[('EDIT',1),('VALUES',0),('CREATE',0)],C)
LB=770
def roll_side(tab):
    gw=1250; now=1.8; px=(gw-HD)/4.6; x=gw+8; w=1880-x
    o=rr(0,0,1880,860,0,'#14151a')+rule(0,0,px,4,now,w=gw)+roll(64,LB-64,65,px,now,w=gw,sel=(3,2,5) if tab=='EDIT' else ())
    o+=rr(gw,0,8,LB,0,'#0c0d10')+rr(x,0,w,LB,0,'#26282e')+tabs(x,0,w-86,74,RT_,tab,C)+plate(x+w-86,0,86,74)+key(x+w-76,12,64,50)+dn(x+w-44,37,INK)
    if tab=='EDIT':
        o+=knobs(180,EDK[:3],C,x,w,34)+knobs(362,EDK[3:],C,x,w,34)
        o+=keysrow(x+12,478,w-24,64,[('-12',0),('-1',0),('+1',0),('+12',0)],C)+keysrow(x+12,550,w-24,64,[('QUANT',0),('SCALE',0),('SLICE',0),('SLIDE',1)],C)+keysrow(x+12,622,w-24,64,[('COPY',0),('PASTE',0),('ALL',0),('DELETE',0,1,1)],C)+tx(x+w/2,734,17,'3 Notes selected',C,w=700)
    return o+img('app_roll_side',0,390,1880,90,0,LB,1880,90,1880,860)
# ---------- audio
AR=RED; HITS_=[0,.12,.25,.375,.44,.5,.625,.75,.87,.94]
def amp(t):
    e=0
    for i,h in enumerate(HITS_):
        if t>=h: e=max(e,(1 if i%3==0 else .62 if i%2 else .8)*math.exp(-(t-h)*(17 if i%2 else 12)))
    return e
def wave(x,y,w,h,now,c=AR,env=None,step=9,shift=None):
    n=int(w/step); r=random.Random(4); o=''
    for i in range(n):
        t=(i+.5)/n; a=amp(t)*(.8+.2*r.random()); e=env(t) if env else 1; H=max(2.5,a*h/2); d=now-t; li=0 if d<0 else math.exp(-d*w/90)
        xx=x+i*step+step/2; q=lambda hh,col,ex='': f'<path d="M{xx:.1f} {y+h/2-hh:.1f} V{y+h/2+hh:.1f}" stroke="{col}" stroke-width="{step*.58:.1f}" stroke-linecap="round" {ex}/>'
        o+=q(H,c,'opacity=".22"')
        if li>.05: o+=q(max(2.5,H*e),c,f'filter="url(#gw)" opacity="{li:.2f}"')
        o+=q(max(2.5,H*e),c,f'opacity="{.8+.2*li:.2f}"')
        if li>.05: o+=q(max(2.5,H*e),'#fff',f'opacity="{.85*li*li:.2f}"')
    return o
def adot(x,y,c=AR,on=False): return (f'<circle cx="{x}" cy="{y}" r="22" fill="{c}" opacity=".3"/>' if on else '')+f'<circle cx="{x}" cy="{y}" r="{15 if on else 12}" fill="{c if on else "#17181c"}" stroke="{"#fff" if on else c}" stroke-width="3"/>'
AT=['CLIP','WARP','SLICE']
def audio_area(x,y,w,h,mode,now):
    o=rr(x,y,w,h,0,'#17181d'); wx,ww=x+20,w-60; bnd=64
    for i in range(5): o+=f'<path d="M{wx+ww*i/4:.1f} {y} V{y+h}" stroke="#fff" opacity="{.16 if i%4==0 else .08}"/>'
    if mode=='CLIP':
        P=[(0,.0),(.06,1),(.42,.86),(.6,.45),(.8,.9),(.93,.9),(1,0)]
        def env(t):
            for (a,b),(c_,d) in zip(P,P[1:]):
                if a<=t<=c_: return b+(d-b)*(t-a)/max(1e-6,c_-a)
            return 0
        o+=wave(wx,y+50,ww,h-90,now,env=env); Y=lambda v:y+h-30-(h-70)*v
        o+=f'<path d="M'+' L'.join(f'{wx+ww*a:.1f} {Y(b):.1f}' for a,b in P)+f'" fill="none" stroke="#eef0f4" stroke-width="3.5" stroke-linejoin="round"/>'
        o+=''.join(adot(wx+ww*a,Y(b),on=i==2) for i,(a,b) in enumerate(P[1:-1]))
        for t,q in ((.06,'FADE IN'),(.93,'FADE OUT')): o+=rr(wx+ww*t-46,y+4,92,30,8,'url(#up)','stroke="#6b707a"')+tx(wx+ww*t,y+25,13.5,q,INK,w=700)
        o+=rr(wx+ww*.6-78,Y(.45)+26,156,38,9,'#0e0f12','stroke="#4b4e57"')+tx(wx+ww*.6,Y(.45)+51,17,'LEVEL -6.9 dB',INK,w=700)
    if mode=='WARP':
        o+=wave(wx,y+bnd+10,ww,h-bnd-30,now)+glass(x+8,y+6,w-16,bnd-10,10)
        for i,t in enumerate(HITS_):
            xx=wx+ww*t; pin=i in (0,2,5,7)
            if pin: o+=f'<path d="M{xx:.1f} {y+34} V{y+h}" stroke="#fff" stroke-width="2.4" opacity=".75"/><path d="M{xx-15} {y+14} h30 v20 l-15 16 l-15 -16 z" fill="{AR}" stroke="#fff" stroke-width="2.4"/>'
            else: o+=f'<circle cx="{xx}" cy="{y+33}" r="7" fill="#8b9099"/><path d="M{xx} {y+60} v14" stroke="#8b9099" stroke-width="2"/>'
        lx,ly,lw,lh=wx+ww*.5-190,y+130,380,230; xx=wx+ww*.5
        o+=rr(lx,ly,lw,lh,18,'#101115','stroke="#e8eaee" stroke-width="3"')+f'<clipPath id="ln{int(x)}"><rect x="{lx+4}" y="{ly+4}" width="{lw-8}" height="{lh-8}" rx="15"/></clipPath><g clip-path="url(#ln{int(x)})">'
        for i in range(26):
            a=(8 if i<12 else 88*math.exp(-(i-12)*.13)); o+=f'<path d="M{lx+12+i*14.5} {ly+lh/2+8-a} v{2*a}" stroke="{AR}" stroke-width="8.5" stroke-linecap="round" opacity="{.35 if i<12 else .95}"/>'
        o+=f'<path d="M{lx+lw*.47} {ly} v{lh}" stroke="#fff" stroke-width="3"/><path d="M{lx+lw*.56} {ly} v{lh}" stroke="{G}" stroke-width="2.5" stroke-dasharray="8 7"/></g>'+tx(lx+16,ly+30,17,'-6 ms early',INK,'start',700)+tx(lx+lw-16,ly+30,17,'1.3',G,'end',700)
    if mode=='SLICE':
        S=HITS_+[1]
        for i,(a,b) in enumerate(zip(S,S[1:])):
            xa,xb=wx+ww*a,wx+ww*b; on=i==5
            o+=rr(xa+2,y+8,xb-xa-4,h-16,9,'#2a2c33' if i%2 else '#22242a',f'stroke="{"#fff" if on else "#3a3d45"}" stroke-width="{2.6 if on else 1.2}"')+(rr(xa+2,y+8,xb-xa-4,h-16,9,AR,'opacity=".16"') if on else '')
            o+=rr(xa+7,y+13,min(38,xb-xa-14),32,7,AR if on else '#3c3f48')+tx(xa+7+min(38,xb-xa-14)/2,y+35,16,str(i+1),'#fff',w=700)
        o+=wave(wx,y+54,ww,h-80,now)
    return o+rr(wx+ww+10,y+h/2-34,20,68,10,'#e8eaee')+f'<path d="M{wx+ww+20} {y+h/2-16} v32" stroke="#5b5e67" stroke-width="3"/>'
def ablock(x,y,w,mode):
    c=AR
    if mode=='CLIP':
        o=keysrow(x+12,y+10,w-24,58,[('LEVEL',1),('PAN',0),('SPEED',0)],c)+knobs(y+152,[('LEVEL',.75,'0.0 dB',False),('PAN',.5,'center',True),('SPEED',.5,'1.00',True),('PITCH',.5,'0 st',True)],c,x,w)
        return o+keysrow(x+12,y+232,w-24,62,[('LOAD',0),('REVERSE',0),('NORMALIZE',0),('LOOP',1)],c)
    if mode=='WARP':
        o=fields(x+12,y+10,(w-24)*.5-4,64,[('MODE','Beats'),('CLIP BPM','120')],c)+keysrow(x+12+(w-24)*.5+4,y+10,(w-24)*.5-4,64,[('SYNC',1),('FIT BARS',0)],c)
        o+=knobs(y+156,[('TIGHTEN',.6,'60 %',False),('SWING',.25,'12 %',False),('HITS',.4,'10',False)],c,x,w)
        return o+keysrow(x+12,y+232,w-24,62,[('PIN ALL',0),('UNPIN',0),('CLEAR',0,1,1)],c)
    o=fields(x+12,y+10,(w-24)*.5-4,64,[('CUT AT','Hits'),('FADE','5 ms')],c)+keysrow(x+12+(w-24)*.5+4,y+10,(w-24)*.5-4,64,[('SPLIT',0),('JOIN',0)],c)
    o+=knobs(y+156,[('GAIN',.6,'+2 dB',True),('PITCH',.5,'0 st',True),('HITS',.4,'10',False)],c,x,w)
    return o+keysrow(x+12,y+232,w-24,62,[('REVERSE',0),('SHUFFLE',0),('TO CLIPS',0),('TO PADS',0)],c)
def audio_up(mode):
    by=1880-74-306; now=.53; o=img('tools_warp',0,0,860,0,0,0,860,1,860,1880); px=(860-60)/4
    o=back('app_roll_below')
    o+=rule(ED,0,(860-60)/4,4,-9,hd=20)
    y=ED+64
    o+=audio_area(0,y,860,by-6-y,mode,now)+blockhead(by,AT,mode,{'CLIP':'Break 120','WARP':'4 Markers','SLICE':'Slice 6 of 10'}[mode],c=AR)
    return o+ablock(0,by+74,860,mode)
def audio_side(mode):
    gw=1250; x=gw+8; w=1880-x; now=.53
    o=rr(0,0,1880,860,0,'#14151a')+rule(0,0,(gw-60)/4,4,-9,w=gw,hd=20)+audio_area(0,64,gw,LB-64,mode,now)
    o+=rr(gw,0,8,LB,0,'#0c0d10')+rr(x,0,w,LB,0,'#26282e')+tabs(x,0,w-86,74,AT,mode,AR)+plate(x+w-86,0,86,74)+key(x+w-76,12,64,50)+dn(x+w-44,37,INK)
    o+=f'<svg x="{x}" y="180" width="{w}" height="430" viewBox="0 0 {w} 430">{ablock(0,20,w,mode)}</svg>'
    return o+img('app_roll_side',0,390,1880,90,0,LB,1880,90,1880,860)
DEFS=DEFS.replace('</defs>','<linearGradient id="sheet" x2="0" y2="1"><stop offset="0" stop-color="#33363d"/><stop offset=".12" stop-color="#2a2c33"/><stop offset="1" stop-color="#22242a"/></linearGradient></defs>')
S=[('1_piano_roll',)+sheet('1_piano_roll',[('A  VALUES: Anschlag und Pan',roll_up('VALUES')),('A  EDIT: Auswahl bearbeiten',roll_up('EDIT')),('A  CREATE: Ideen erzeugen',roll_up('CREATE')),('B  Raster groß, Blatt nur bei Auswahl',roll_free())],860,1880),
 ('2_audio_editor',)+sheet('2_audio_editor',[('CLIP: Hüllkurve und Fades',audio_up('CLIP')),('WARP: Marker mit Lupe',audio_up('WARP')),('SLICE: Stücke',audio_up('SLICE'))],860,1880),
 ('3_quer',)+stack('3_quer',[('Piano Roll im Querformat',roll_side('EDIT')),('Audio-Editor im Querformat',audio_side('SLICE'))],1880,860)]
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
