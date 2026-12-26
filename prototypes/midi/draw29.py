# Round four: mixer with small devices, name plates, browser edges, theme editor. Every colour comes from one theme.
# python3 draw29.py, node shoot.js.
import json,math,random
def rgb(c): return [int(c[i:i+2],16) for i in (1,3,5)]
def mx(a,b,t): return '#%02x%02x%02x'%tuple(round(x+(y-x)*t) for x,y in zip(rgb(a),rgb(b)))
def lum(c): r,g,b=rgb(c); return (.3*r+.59*g+.11*b)/255
W_,K_='#ffffff','#000000'
class T:
    """A look: the metal, its surface, the windows' tone and the light behind the keys."""
    def __init__(s,name,metal,mat='sand',win='#17181b',light='#e6e8ec',ink=None,tint=0):
        s.name,s.m,s.mat,s.w,s.li,s.tint=name,metal,mat,win,light,tint
        s.im=ink or ('#24262a' if lum(metal)>.42 else '#e3e5e9')
    def sh(s,t): return mx(s.m,W_ if t>0 else K_,abs(t))
    def i(s,t): return mx(s.m,s.im,t)       # ink on the metal
    def g(s,t): return mx(s.w,s.li,t)       # light in a window
PAL=dict(red='#B85C60',coral='#BD7358',orange='#BF8A4E',ochre='#BBA14E',olive='#9DA24E',grass='#6FA05A',green='#4F9F78',teal='#4A9D99',sky='#4F93B5',blue='#5A7FBD',indigo='#7272BD',violet='#9069B5',magenta='#AD64A0',rose='#B96384',sand='#A89A84',steel='#8A929C')
PLAY,REC,LOOP='#4FBF95','#CF5450','#DCAE4C'
uid=0
def u():
    global uid; uid+=1; return f'g{uid}'
FILT='''<filter id="sand" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency=".95" numOctaves="2" seed="3"/><feColorMatrix values="0 0 0 0 .5  0 0 0 0 .5  0 0 0 0 .5  .9 .9 0 0 -.62"/></filter>
<filter id="brush" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency=".0016 .95" numOctaves="3" seed="8"/><feColorMatrix values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  1.6 .6 0 0 -.92"/></filter>
<filter id="brushd" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency=".002 .9" numOctaves="3" seed="21"/><feColorMatrix values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  1.6 .6 0 0 -.92"/></filter>
<filter id="powder" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency=".42" numOctaves="2" seed="5" result="n"/><feDiffuseLighting in="n" surfaceScale=".8" lighting-color="#fff"><feDistantLight azimuth="250" elevation="58"/></feDiffuseLighting><feColorMatrix values="2.2 0 0 0 -1.36 0 2.2 0 0 -1.36 0 0 2.2 0 -1.36 0 0 0 1 0"/></filter>
<filter id="hammer" x="0" y="0" width="1" height="1"><feTurbulence type="turbulence" baseFrequency=".11" numOctaves="1" seed="14" result="n"/><feDiffuseLighting in="n" surfaceScale="1.7" lighting-color="#fff"><feDistantLight azimuth="250" elevation="60"/></feDiffuseLighting><feColorMatrix values="1.7 0 0 0 -0.97 0 1.7 0 0 -0.97 0 0 1.7 0 -0.97 0 0 0 1 0"/></filter>'''
def surf(t,x,y,w,h,r=0,a=1):
    R=f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}"'
    if t.mat=='sand': return R+f' filter="url(#sand)" opacity="{.13*a}"/>'
    if t.mat=='brush': return R+f' filter="url(#brush)" opacity="{.10*a}"/>'+R+f' filter="url(#brushd)" opacity="{.11*a}"/>'
    if t.mat=='powder': return R+f' filter="url(#powder)" style="mix-blend-mode:soft-light" opacity="{.6*a}"/>'
    if t.mat=='hammer': return R+f' filter="url(#hammer)" style="mix-blend-mode:soft-light" opacity="{.42*a}"/>'
    g=u(); return f'<defs><linearGradient id="{g}" x1="0" y1="0" x2=".5" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".10"/><stop offset=".45" stop-color="#fff" stop-opacity="0"/></linearGradient></defs>'+R+f' fill="url(#{g})"/>'
def rr(x,y,w,h,r=0,f='#000',e=''): return f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" rx="{r}" fill="{f}" {e}/>'
def gr(x,y,w,h,r,a,b,e=''):
    g=u(); return f'<defs><linearGradient id="{g}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient></defs>'+rr(x,y,w,h,r,f'url(#{g})',e)
def tx(x,y,s,t,c='#fff',a='middle',w=600,e=''): return f'<text x="{x:.1f}" y="{y:.1f}" font-size="{s}" fill="{c}" text-anchor="{a}" font-weight="{w}" {e}>{str(t).replace("&","&amp;")}</text>'
def ln(x1,y1,x2,y2,c,w=2,e=''): return f'<path d="M{x1:.1f} {y1:.1f} L{x2:.1f} {y2:.1f}" stroke="{c}" stroke-width="{w}" fill="none" {e}/>'
def sheen(x,y,w,a=.5):
    g=u(); return f'<defs><linearGradient id="{g}"><stop offset="0" stop-color="#fff" stop-opacity="{a*.12}"/><stop offset=".34" stop-color="#fff" stop-opacity="{a}"/><stop offset="1" stop-color="#fff" stop-opacity="{a*.12}"/></linearGradient></defs>'+rr(x,y,w,2,1,f'url(#{g})')
def metal(t,x,y,w,h,a=.06,b=-.1,r=0): return gr(x,y,w,h,r,t.sh(a),t.sh(b))+surf(t,x,y,w,h,r)
def joint(t,x,y,w): return rr(x,y,w,2.5,0,t.sh(-.7))+sheen(x,y+2.5,w,.3)
def well(t,x,y,w,h,r=10): # a trough or a window sunk in the metal
    return rr(x-1,y+1.5,w+2,h,r+1,'#fff','opacity=".10"')+rr(x-1,y-1,w+2,h,r+1,'#000','opacity=".45"')+gr(x,y,w,h,r,mx(t.w,K_,.28),t.w)
def cap(t,x,y,w,h,r=7): # a key that is on
    return rr(x-1,y+2,w+2,h+1,r+1,'#000','opacity=".6"')+gr(x,y,w,h,r,t.sh(.24),t.sh(.02))+surf(t,x,y,w,h,r,.7)+sheen(x+r,y,w-2*r,.55)
def front(t,x,y,w,h,r=6,a=.1,b=-.02): return rr(x-1.5,y-1,w+3,h+4,r+1,'#000','opacity=".55"')+gr(x,y,w,h,r,t.sh(a),t.sh(b))+surf(t,x,y,w,h,r)+sheen(x+r,y,w-2*r,.45)
def lit(t,c): return mx(c,W_,.38)
def capink(t,c): return lit(t,c) if lum(t.m)<.42 else mx(c,K_,.35)
def knob(t,x,y,r,v,c,bi=False):
    o=''
    for i in range(25):
        a=math.radians(-225+270*i/24); q=i/24; on=(min(v,.5)-.01<=q<=max(v,.5)+.01) if bi else q<=v
        o+=ln(x+math.cos(a)*r*1.22,y+math.sin(a)*r*1.22,x+math.cos(a)*r*1.38,y+math.sin(a)*r*1.38,c if on else t.sh(-.45 if lum(t.m)<.42 else -.3),3)
    g=u(); d=mx(t.w,W_,.13)
    o+=f'<circle cx="{x}" cy="{y+4}" r="{r+2}" fill="#000" opacity=".4"/><defs><linearGradient id="{g}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{mx(d,W_,.28)}"/><stop offset="1" stop-color="{mx(d,K_,.35)}"/></linearGradient></defs><circle cx="{x}" cy="{y}" r="{r}" fill="url(#{g})"/><circle cx="{x}" cy="{y}" r="{r*.84}" fill="{d}"/>'
    a=math.radians(-225+270*v); return o+ln(x+math.cos(a)*r*.45,y+math.sin(a)*r*.45,x+math.cos(a)*r*.8,y+math.sin(a)*r*.8,'#eceef1',3.5,'stroke-linecap="round"')
def chev(x,y,c,s=9,d=1): return f'<path d="M{x-s} {y-s*.5*d} L{x} {y+s*.5*d} L{x+s} {y-s*.5*d}" stroke="{c}" stroke-width="3" fill="none" stroke-linecap="round" stroke-linejoin="round"/>'
def play(x,y,s,c=PLAY): return f'<path d="M{x-s*.75} {y-s} L{x+s} {y} L{x-s*.75} {y+s} Z" fill="{c}"/>'
def head(t):
    o=metal(t,0,0,860,64)
    for x,w in ((8,240),(256,222),(486,366)): o+=well(t,x,8,w,48)
    o+=cap(t,10,10,98,44)+tx(68,38,15,'1/4',capink(t,PAL['green']))+f'<path d="M34 24 h-5 a8 8 0 0 0 0 16 h5" stroke="{capink(t,PAL["green"])}" stroke-width="5" fill="none"/>'
    g=t.g(.72); o+=tx(178,37,15,'+ TRACK',g)+tx(296,33,20,'120',t.g(.95))+tx(296,50,10,'BPM',t.g(.5))+tx(408,31,15,'New Song',t.g(.8))+tx(408,49,10,'0 %  98 MB',t.g(.45))
    for x,n in ((530,'AUTO'),(624,'MAP'),(716,'KEYS')): o+=tx(x,37,15,n,g)
    return o+''.join(ln(793,24+k*8,821,24+k*8,t.g(.9),3) for k in range(3))+joint(t,0,64,860)
def bar(t,on='SONG',y=1776,ink=PAL['green']):
    o=metal(t,0,y,860,104,.02,-.16)+joint(t,0,y,860)
    for x,w in ((8,372),(388,308),(704,148)): o+=well(t,x,y+12,w,72)
    for k,n in enumerate(['MIXER','SAMPLES','SONG','EDITOR','RACK']):
        x=45+k*74.5; q=n in on; c=capink(t,ink) if q else t.g(.78)
        if q: o+=cap(t,x-34,y+14,68,68)
        o+=[''.join(ln(x-10+j*10,y+26,x-10+j*10,y+50,c,2.5)+ln(x-14+j*10,y+(32,42,36)[j],x-6+j*10,y+(32,42,36)[j],c,3) for j in range(3)),''.join(ln(x-15+j*5,y+38-h,x-15+j*5,y+38+h,c,2.6) for j,h in enumerate((4,9,12,7,12,8,4))),f'<rect x="{x-15}" y="{y+27}" width="30" height="22" rx="3" fill="none" stroke="{c}" stroke-width="3"/>'+ln(x-9,y+34,x,y+34,c,3)+ln(x-1,y+42,x+9,y+42,c,3),f'<rect x="{x-15}" y="{y+27}" width="30" height="22" rx="4" fill="none" stroke="{c}" stroke-width="3"/>'+rr(x-9,y+39,18,6,1,c),rr(x-12,y+27,24,9,3,c)+rr(x-12,y+40,24,9,3,c)][k]+tx(x,y+73,10.5,n,c,w=700)
    o+=ln(414,y+28,414,y+48,t.g(.78),3)+f'<path d="M434 {y+28} v20 l-15 -10z" fill="{t.g(.78)}"/>'+tx(424,y+73,10.5,'REWIND',t.g(.7),w=700)
    o+=cap(t,466,y+14,158,68)+play(546,y+48,18)+f'<circle cx="660" cy="{y+38}" r="10" fill="{REC}"/>'+tx(660,y+73,10.5,'REC',t.g(.7),w=700)
    for x,n,a in ((742,'UNDO',.75),(816,'REDO',.28)):
        d=1 if n=='UNDO' else -1; o+=f'<path d="M{x-12*d} {y+36} q{12*d} -10 {24*d} 6 M{x-12*d} {y+36} l{9*d} -8 M{x-12*d} {y+36} l{9*d} 7" stroke="{t.g(a)}" stroke-width="2.6" fill="none"/>'+tx(x,y+73,10.5,n,t.g(a),w=700)
    return o
TR=[('Drums','red'),('Wavetable','green'),('SuperSaw','orange'),('Vocal','sky')]
def song(t,b=1776,names=TR):
    f=t.w; o=rr(0,66,860,b-66,0,f)+gr(86,66,774,56,0,mx(f,K_,.2),mx(f,K_,.05))+metal(t,0,66,86,92,.02,-.08)
    o+=tx(74,87,11,'PARTS',t.i(.6),'end',700)+tx(74,113,11,'LOOP',LOOP if lum(t.m)<.42 else mx(LOOP,K_,.45),'end',700)
    for x,w,n,c in ((88,306,'INTRO','teal'),(396,350,'VERSE','sky'),(748,112,'HOOK','ochre')): o+=rr(x,69,w,21,2,mx(PAL[c],K_,.12))+tx(x+10,85,12.5,n,'#101114','start',700)
    for k in range(17):
        x=88+k*51.5; o+=ln(x,158 if k%4 else 126,x,b,mx(f,K_,.45),1.4 if k%4 else 3)+(tx(x+6,145,14 if k%4 else 16,f'{k//4+1}.{k%4+1}' if k%4 else str(k//4+1),t.g(.55 if k%4 else .9),'start') if k else '')
    for i,(n,c) in enumerate(names):
        y=158+i*86
        if y+84>b+40: break
        C=PAL[c]; o+=rr(86,y,774,84,0,'#fff',f'opacity="{.045 if i==1 else .018}"')+metal(t,0,y,86,85,.07 if i==1 else 0,-.1)+rr(0,y,7,85,0,C)
        o+=f'<g stroke="{capink(t,C) if i==1 else mx(C,t.im,.1) if lum(t.m)<.42 else mx(C,K_,.25)}" stroke-width="3" fill="none"><rect x="31" y="{y+24}" width="26" height="24" rx="3"/><path d="M40 {y+24}v15 M49 {y+24}v15"/></g>'+rr(16,y+68,56,7,3.5,mx(t.w,K_,.4))+rr(16,y+68,34-i*5,7,3.5,mx(C,K_,.3))
        w=206+(i==3)*103; o+=rr(89,y+1,w,81,5,mx(C,f,.68))+f'<path d="M89 {y+25} v-19 a5 5 0 0 1 5 -5 h{w-10} a5 5 0 0 1 5 5 v19z" fill="{C}"/>'+tx(96,y+18,13,n,'#101114','start',700)
        random.seed(i)
        o+=''.join(rr(94+k*w/8,y+32+random.randint(0,4)*8,w/10,5,1,mx(C,W_,.08)) for k in range(8)) if i!=3 else ''.join(ln(94+k*4,y+53-abs(math.sin(k*.5)*math.cos(k*.13))*22-1,94+k*4,y+53+abs(math.sin(k*.5)*math.cos(k*.13))*22+1,mx(C,W_,.08),2.2) for k in range(int(w/4)-2))
    return o+f'<path d="M80 128 h17 v14 l-8.500 9 -8.500 -9z" fill="#d7dade"/>'+ln(88.5,150,88.5,b,'#d7dade',3.5)
def house(t,y,b=1776,r=22):
    p=f'M0 {b} V{y+r} A{r} {r} 0 0 1 {r} {y} H{860-r} A{r} {r} 0 0 1 860 {y+r} V{b}Z'; i=u()
    o=''.join(f'<path d="{p}" fill="#000" opacity=".13" transform="translate(0 {-k*3})"/>' for k in (1,2,3))
    return o+f'<clipPath id="{i}"><path d="{p}"/></clipPath><g clip-path="url(#{i})">'+metal(t,0,y,860,b-y,.1,-.14)+'</g>'+sheen(r,y,860-2*r,.75)+rr(400,y+8,60,4,2,t.sh(-.6))+rr(402,y+12,56,1.5,0,'#fff','opacity=".18"')
MT=[('MASTER','steel',.5,-.4,.80),('Drums','red',.5,0,.9),('Bass','orange',.5,-3.2,.7),('Wavetable','green',.38,-4.8,.62),('Pad','sky',.62,-9.1,.40),('Break 120','violet',.5,-5.5,.66),('SuperSaw','ochre',.5,-11.2,.30)]
DEV=[['LIMITER','EQ'],['EQ','COMP','DRIVE'],['DRIVE','EQ'],['WAVETABLE','CHORUS','DELAY','REVERB'],['GM SYNTH','REVERB'],['OTT'],['SUPERSAW','DELAY']]
def mini(n,x,y,w,h,c,g):
    P=lambda f,k=28:'M'+' L'.join(f'{x+4+(w-8)*i/k:.1f} {y+h-4-(h-8)*min(1,max(0,f(i/k))):.1f}' for i in range(k+1))
    S=lambda d,e='':f'<path d="{d}" stroke="{c}" stroke-width="2.2" fill="none" {e}/>'
    if n=='EQ': return ln(x+4,y+h/2,x+w-4,y+h/2,g,1)+S(P(lambda q:.5-.45*math.exp(-q*14)+.32*math.exp(-((q-.35)/.1)**2)-.28*math.exp(-((q-.68)/.09)**2)+.2*q))
    if n in('COMP','LIMITER'): return ln(x+4,y+h-4,x+w-4,y+4,g,1)+S(P(lambda q:q if q<.55 else .55+(q-.55)*(.3 if n=='COMP' else .02)))
    if n=='DRIVE': return S(P(lambda q:.5+.48*math.tanh((q-.5)*7)))
    if n=='CHORUS': return S(P(lambda q:.5+.4*math.sin(q*12.5)))+S(P(lambda q:.5+.4*math.sin(q*12.5+1.6)),'opacity=".45"')
    if n=='DELAY': return ''.join(ln(x+10+k*(w-20)/5,y+h-4,x+10+k*(w-20)/5,y+h-4-(h-9)*.72**k,c,3.4) for k in range(6))
    if n=='REVERB': return ''.join(ln(x+6+k*3.4,y+h-4,x+6+k*3.4,y+h-4-(h-9)*math.exp(-k/11)*(.6+.4*abs(math.sin(k*2.3))),c,1.7) for k in range(int((w-10)/3.4)))
    if n=='OTT': return ''.join(rr(x+6,y+5+k*(h-9)/3,(w-12)*q,(h-9)/3-2.5,1,c) for k,q in enumerate((.8,.55,.7)))
    if n=='SUPERSAW': return S(P(lambda q:.1+.8*((q*3)%1)))
    return S(P(lambda q:.5+.28*math.sin(q*12.5)+.17*math.sin(q*31)))
def device(t,x,y,w,n,c,on=True,h=66):
    o=front(t,x,y,w,h,4,.13,-.03)+''.join(f'<circle cx="{a}" cy="{y+h/2}" r="0" fill="none"/>' for a in(x,))
    l=mx(c,W_,.25) if on else mx(t.w,W_,.1)
    o+=f'<circle cx="{x+11}" cy="{y+12}" r="4.600" fill="#000" opacity=".5"/><circle cx="{x+11}" cy="{y+12}" r="3.400" fill="{l}"/>'+tx(x+21,y+16.500,11,n,t.i(.92 if on else .45),'start',700)
    return o+well(t,x+6,y+24,w-12,h-31,3)+(mini(n,x+6,y+24,w-12,h-31,mx(c,W_,.12),mx(t.w,W_,.16)) if on else '')
def plate_(t,x,y,w,n,c,kind):
    if kind=='A': return well(t,x,y,w,27,4)+rr(x+3,y+3,w-6,21,1.5,mx(mx(c,'#77787a',.18),t.w,.08))+gr(x+3,y+3,w-6,21,1.5,'rgba(255,255,255,.10)','rgba(0,0,0,.12)')+tx(x+w/2,y+18.500,12.5,n,'#121316',w=700)
    if kind=='B': return well(t,x,y,w,27,4)+tx(x+w/2,y+18.500,13,n,mx(c,W_,.22),w=700)
    d=lum(t.m)<.42
    return tx(x+w/2,y+15.500,13.5,n,'#fff' if d is False else '#000',w=700,e='opacity=".5"')+tx(x+w/2,y+16.800 if d else y+14.500,13.5,n,t.i(.9),w=700)+rr(x+6,y+22.500,w-12,4.500,2,'#000','opacity=".45"')+rr(x+7,y+23.500,w-14,3,1.5,c)
def db(v): return ((v+60)/66)**(1/.6)
def strip(t,i,x,y,w,fh,kind,sel=False,live=True):
    n,c,pan,lv,pk=MT[i]; C=PAL[c]; o=''
    if sel: o+=gr(x-3,y-8,w+6,fh+276,5,t.sh(.16),t.sh(.03))+surf(t,x-3,y-8,w+6,fh+276,5)+sheen(x+2,y-8,w-4,.6)
    o+=plate_(t,x,y,w,n,C,kind)+knob(t,x+w/2,y+75,25,pan,C if abs(pan-.5)>.01 else t.i(.5),True)+tx(x+w/2,y+123,12.5,'center' if pan==.5 else f'L {round((.5-pan)*200)}' if pan<.5 else f'R {round((pan-.5)*200)}',t.i(.75))
    a=y+150; X=x+w*.52; Y=lambda v:a+fh*(1-db(v)); hy=Y(lv)
    for v,q in ((6,'+6'),(0,'0'),(-6,'-6'),(-12,'-12'),(-24,'-24'),(-48,'-48')): o+=ln(X-20,Y(v),X-9,Y(v),t.i(.45 if v else .8),1.6)+tx(X-25,Y(v)+4,10.5,q,t.i(.6 if v else .95),'end')
    o+=rr(X-4,a-10,8,fh+20,4,'#fff','opacity=".09"')+rr(X-3,a-11,6,fh+20,3,mx(t.w,K_,.6))
    N=int(fh/7.4)
    o+=well(t,x+w-23,a-3,22,fh+6,2)
    for s in(0,1):
        for k in range(N):
            q=(k+.5)/N; on=live and q<pk-(.02*s); o+=rr(x+w-21+s*9.500,a+fh-(k+1)*fh/N+1.200,8.500,fh/N-2.200,.6,(REC if q>.86 else mx(C,W_,.06)) if on else mx(t.w,W_,.06))
    d=T('',mx(t.m,W_,.28) if lum(t.m)<.42 else mx(t.m,W_,.2),'sand')
    o+=rr(X-23,hy-24,46,58,5,'#000','opacity=".38"')+gr(X-22,hy-28,44,56,4,d.sh(.18),d.sh(-.3))+gr(X-20,hy-25,40,24,1,d.sh(.1),d.sh(-.12))+gr(X-20,hy+1,40,24,1,d.sh(0),d.sh(-.24))+sheen(X-18,hy-28,36,.6)
    for k in(-18,-10,10,18): o+=ln(X-15,hy+k,X+15,hy+k,'#000',1.5,'opacity=".42"')
    o+=rr(X-18,hy-1.800,36,3.600,1,C); z=a+fh+20
    o+=well(t,x,z,w,30,4)+tx(x+w/2,z+20,13,f'{lv:+.1f} dB' if lv else '0.0 dB',mx(C,W_,.25))
    z+=40
    if i==0: return o+well(t,x,z,w,52,5)+tx(x+w/2,z+19,9.5,'PEAK',t.g(.5))+tx(x+w/2,z+39,14,'-0.4',PLAY)
    for k,q in enumerate('MS'):
        kx=x+k*(w/2+1); o+=well(t,kx,z,w/2-2,52,5)
        if i==4 and q=='M': o+=cap(t,kx+2,z+2,w/2-6,48,4)+tx(kx+w/4-1,z+32,15,'M',capink(t,REC))
        else: o+=tx(kx+w/4-1,z+32,15,q,t.g(.72))
    return o
def mixer(t,y,b=1776,kind='A',racks=False,fh=500):
    o=house(t,y,b)+tx(22,y+58,20,'MIXER',t.i(.95),'start',700)+tx(108,y+58,15,'Wavetable',mx(PAL['green'],t.im,.15),'start')
    o+=well(t,540,y+28,200,46,7)+tx(640,y+57,13,'UNSOLO ALL',t.g(.35))+well(t,750,y+28,94,46,7)+chev(797,y+51,t.g(.85))
    for i in range(7):
        x=12+i*121+(6 if i else 0); w=106; o+=strip(t,i,x,y+98,w,fh,kind,i==3)
        if i==0: o+=rr(x+w+9,y+90,2.500,b-y-96,0,t.sh(-.6))+rr(x+w+11.500,y+90,1.500,b-y-96,0,'#fff','opacity=".12"')
        if racks:
            z=y+98+fh+282; H=b-z-16; o+=well(t,x-3,z,w+6,H,4); n=int((H-6)//73); st=(H-8)/n
            for k in range(n):
                q=z+5+k*st; c=PAL[MT[i][1]]
                if k<len(DEV[i]): o+=device(t,x,q,w,DEV[i][k],c,not(i==4 and k==1),st-7)
                else:
                    o+=front(t,x,q,w,st-7,4,-.02,-.1)
                    if k==len(DEV[i]): o+=ln(x+w/2-10,q+33,x+w/2+10,q+33,t.i(.75),3.5)+ln(x+w/2,q+23,x+w/2,q+43,t.i(.75),3.5)
                    else: o+=''.join(rr(x+16+j*13,q+24,6,18,3,mx(t.w,K_,.35)) for j in range(6))
    return o
def phone(s,x,y,w,c=''): return f'<svg x="{x}" y="{y}" width="{w}" height="{1880*w/860:.0f}" viewBox="0 0 860 1880">{s}</svg><rect x="{x}" y="{y}" width="{w}" height="{1880*w/860:.0f}" rx="4" fill="none" stroke="#4a4d52" stroke-width="2"/>'
S=[]
def sheet(n,w,h,o):
    S.append([n,w,h]); open(n+'.html','w').write(f'<meta charset="utf-8"><style>@font-face{{font-family:N;src:url(../../assets/fonts/OpenSans_SemiCondensed-SemiBold.ttf);font-weight:400 800}}body{{margin:0;background:#101114}}text{{font-family:N,"Noto Sans",sans-serif}}</style><svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><defs>{FILT}</defs><rect width="{w}" height="{h}" fill="#101114"/>{o}</svg>')
def cap_(x,y,h,ls): return tx(x,y,28,h,'#f0c257','start',800)+''.join(tx(x,y+36+k*31,21,l,'#d5d8de','start',500) for k,l in enumerate(ls))
GRAPH=T('Graphite','#3a3d42')

TH=[T('Graphite','#3a3d42','sand'),T('Session Gray','#a3a6aa','sand','#222427','#eceef0'),T('Studio Silver','#bcbdbf','brush','#1a1b1e','#e8ecf0'),T('Champagne','#bda988','brush','#1f1a14','#f4e6c6'),T('Ivory','#d3cdbf','powder','#26241f','#f2ead8'),
T('Midnight','#2b3853','powder','#10151f','#dbe6f7'),T('Petrol','#29494d','hammer','#0f1819','#d9efec'),T('Olive','#4c523f','powder','#171911','#eee6c8'),T('Bordeaux','#54272d','bake','#1a1012','#f3dfd6'),T('Bronze','#614a38','hammer','#19130f','#f3dfc3'),T('Black Desk','#232528','powder','#0f1012','#e6e8ec'),T('Plum','#46385a','sand','#16121c','#ece2f4')]
MATN=dict(sand='Sandblasted',brush='Brushed',powder='Powder coat',hammer='Hammertone',bake='Bakelite')
def demo(t,kind='A'): return song(t)+head(t)+mixer(t,760,1776,kind,False,592)+bar(t,('MIXER',))
