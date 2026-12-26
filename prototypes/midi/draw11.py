# The head of the playlist without hardware, three rulers, the same ruler in the roll, GROOVE from what there is today.
# python3 draw11.py, node shoot.js.
exec(open('draw10.py').read().split("S=[one_('19_")[0])
FL='#141518'
def flatmenu(y): return icn('auto',700,y,.75,.62)+icn('map',756,y,.75,.66)+f'<path d="M800 {y-8} h24 M800 {y} h24 M800 {y+8} h24" stroke="#c9ccd2" stroke-width="3" stroke-linecap="round"/>'
def parts(y,x0,px):
    o=''
    for a,b,t,c in ((0,1,'INTRO','#b5575b'),(1,2.0,'VERSE',TC)): xa=x0+a*px; o+=rr(xa+2,y+33,(b-a)*px-6,3,1.5,c)+tx(xa+6,y+24,15,t,'#b9bdc5','start',700)
    return o
def flatrule(kind,y,x0,px,h=40,bars=1,now=0,loop=(1,5),snap='1/4',x1=860,div=4):
    top={'A':FL,'B':'#25272b','C':FL}[kind]; o=rr(0,y,x1,h+6,0,FL); a,b=x0+loop[0]*px,x0+loop[1]*px; bb=min(b,x1)
    if kind=='B': o+=rr(0,y,x1,h,0,top)
    if kind=='C': o+=rr(x0,y+3,x1-x0+20,h-6,9,'#25272b')
    # the loop: a quiet field in the ruler itself, to the very edge when it goes on
    ly,lh=(y+4,h-8) if kind!='B' else (y,h)
    o+=rr(a,ly,bb-a+(20 if b>x1 else 0),lh,8 if kind!='B' else 0,TC,'opacity=".2"')+rr(a,ly,9,lh,4,TC)+(rr(bb-9,ly,9,lh,4,TC) if b<=x1 else '')
    n=int((x1-x0)/px*div)+1
    for i in range(n):
        xx=x0+i*px/div; bar=i%div==0
        if xx>x1: break
        if kind=='A': o+=f'<circle cx="{xx+(0 if not bar else 0)}" cy="{y+h/2}" r="2" fill="#6d7076"/>' if not bar else ''
        else: o+=f'<path d="M{xx:.1f} {y+(h-9 if not bar else h-16)} V{y+h-(4 if kind=="C" else 0)}" stroke="#fff" opacity="{.4 if bar else .16}"/>'
        if bar: o+=tx(xx+(16 if loop[0]*div==i or i==now*div else 9 if kind!='A' else 6),y+h/2+6,17,str(i//div+1) if bars else ('1' if i==0 else f'1.{i//div+1}' if i//div<4 else '2'),'#dfe2e7' if bars or i%16==0 else '#a9adb3','start',700)
    o+=rr(0,y,x0-2,h,0,top)+tx(x0/2,y+h/2+6,16,snap,'#a9adb3',w=700)
    nx=x0+now*px; return o+f'<path d="M{nx-10} {y+4} h20 v{h-18} l-10 12 l-10 -12 z" fill="#e2e5ea" stroke="{FL}" stroke-width="2"/>'
def pl(kind,y0,hh):
    x0,px=229,206.5; rh=40; g=40+rh+6; o=rr(0,0,860,hh,0,FL)+parts(0,x0,px)+rr(676,0,184,38,0,FL)+flatmenu(20)
    o+=img('app_playlist',0,123,860,hh-g,0,g,860,hh-g,860,1880)
    cy=g+209-123
    for j in range(2):
        x=x0+206+j*206; o+=rr(x+1,cy,203,84,6,'#4d1f22')+rr(x+1,cy,203,24,6,AR)+tx(x+9,cy+18,14.5,'Break 120','#1a0c0d','start',700)
        for i in range(33): a=max(1.6,26*amp((i+.5)/33)); o+=f'<path d="M{x+6+i*6} {cy+54-a:.1f} V{cy+54+a:.1f}" stroke="#e07a7d" stroke-width="3.6" stroke-linecap="round"/>'
    return o+flatrule(kind,40,x0,px,rh)
def crop(o,y,h): return f'<svg x="0" y="{y}" width="860" height="{h}" viewBox="0 0 860 {h}">{o}</svg>'
def rulers():
    o=rr(0,0,860,1500,0,'#0f1013')
    for i,(k,t) in enumerate((('A','A  Nur Zahlen, kein Streifen'),('B','B  Flacher Streifen'),('C','C  Schmale Leiste mit runden Enden'))): o+=tx(10,36+i*500,22,t,'#e2e5ea','start',700)+crop(pl(k,0,410),54+i*500,410)
    return o
def full(kind):
    y=1478; o=pl(kind,0,y)+img('app_playlist',0,1380,860,70,0,y-70,860,70,860,1880)+rr(8,40+46+86*4+8,214,46,9,'none','stroke="#3a3d42" stroke-width="1.5"')+tx(115,40+46+86*4+38,16,'+ TRACK','#8f9297',w=700)
    return o+barD(y)+img('app_playlist',0,1586,860,294,0,y+BH,860,318,860,1880)+icn('keys',833,y+BH+28,.75,.66)+icn('hide',833,y+BH+72,.75,.66)
def rollq(kind,b,sel=(3,2,5)):
    y=300; by=1580; e=y+BH; px=(860-KW)/4.05; g=46
    o=rr(0,0,860,y,0,FL)+pl(kind,0,y)+barD(y)+flatrule(kind,e,KW,px,40,0,1.8,(0,8),'1/16')
    return o+roll(e+g,by-e-g,67,px,1.8,sel=sel,ghost=False)+b(by)
def groove(y):
    NAMES[:]=TN; o=base(y,'GROOVE','3 notes'); w=(832-3*8)/4
    for i,n in enumerate(('QUANT','LEGATO','DOUBLE','HUMANIZE','LENGTH','SCALE','SLICE','TRANSPOSE')): x=14+i%4*(w+8); yy=y+82+i//4*104; o+=cellw(x,yy,w,96,12)+tx(x+w/2,yy+54,17.5,n,'#c9ccd2',w=700)
    return o
S=[one_('26_lineal',rulers(),860,1500),one_('27_playlist',full('A')),one_('28_piano_roll',rollq('A',bnote)),one_('29_groove',rollq('A',groove))]
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
