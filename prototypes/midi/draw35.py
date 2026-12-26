# Round two of the housing drafts: solid themes, module symbols, everything opens at one module's height. The kit of sheets 89 to 92.
exec(open('draw29.py').read())
BOT=1776; H1=682; H2=1271 # the opening height and the one of two modules
class T2(T):
    """A solid look: finish only as light (matt, satin, brushed), bars of an own metal, own knobs and caps."""
    def __init__(s,name,m,fin='matt',win='#17181b',li='#e6e8ec',bars=None,kn=None,cp=None):
        T.__init__(s,name,m,'x',win,li); s.fin=fin; s.kn=kn or '#2a2c30'; s.cp=cp
        s.b=T2(name,bars,fin,win,li,None,kn,cp) if bars else s
def surf(t,x,y,w,h,r=0,a=1):
    R=f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}"'
    f=getattr(t,'fin','matt'); o=R+f' filter="url(#sand)" opacity="{.055*a}"/>'
    if f=='brush': o+=R+f' filter="url(#brush)" opacity="{.035*a}"/>'+R+f' filter="url(#brushd)" opacity="{.04*a}"/>'
    if f!='matt' and w>600 and h>60:
        g=u(); q=.06 if f=='satin' else .05
        o+=f'<defs><linearGradient id="{g}" x1="0" y1="0" x2="1" y2=".18"><stop offset="0" stop-color="#000" stop-opacity="{q*.5}"/><stop offset=".34" stop-color="#fff" stop-opacity="{q}"/><stop offset=".62" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity="{q*.6}"/></linearGradient></defs>'+R+f' fill="url(#{g})"/>'
    return o
def house(t,y,b=1776,r=22,foot=None):
    p=f'M0 {b} V{y+r} A{r} {r} 0 0 1 {r} {y} H{860-r} A{r} {r} 0 0 1 860 {y+r} V{b}Z'; i=u(); g=u()
    o=''.join(f'<path d="{p}" fill="#000" opacity=".10" transform="translate(0 {-k*3})"/>' for k in (1,2,3,4))
    # a massive plate: a lit bevel of its own thickness, then the face
    o+=f'<defs><linearGradient id="{g}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{t.sh(.34)}"/><stop offset="1" stop-color="{t.sh(.12)}"/></linearGradient></defs><path d="{p}" fill="{t.sh(-.32)}"/><path d="M1.5 {y+60} V{y+r} A{r} {r} 0 0 1 {r} {y+1} H{860-r} A{r} {r} 0 0 1 858.5 {y+r} V{y+60}" fill="none" stroke="url(#{g})" stroke-width="3"/>'
    return o+f'<clipPath id="{i}"><path d="{p}"/></clipPath><g clip-path="url(#{i})">'+metal(t,4,y+4,852,b-y,.05,-.07,18)+'</g>'+rr(400,y+10,60,4,2,t.sh(-.6))+rr(402,y+14,56,1.5,0,'#fff','opacity=".18"')
def knob(t,x,y,r,v,c,bi=False,ticks=True):
    o=''
    if ticks:
        for i in range(25):
            a=math.radians(-225+270*i/24); q=i/24; on=(min(v,.5)-.01<=q<=max(v,.5)+.01) if bi else q<=v
            o+=ln(x+math.cos(a)*r*1.22,y+math.sin(a)*r*1.22,x+math.cos(a)*r*1.38,y+math.sin(a)*r*1.38,c if on else t.sh(-.45 if lum(t.m)<.42 else -.3),3)
    g=u(); h=u(); d=getattr(t,'kn','#2a2c30')
    o+=f'<ellipse cx="{x}" cy="{y+r*.2}" rx="{r*1.03}" ry="{r*1.02}" fill="#000" opacity=".38"/><defs><linearGradient id="{g}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{mx(d,W_,.32)}"/><stop offset="1" stop-color="{mx(d,K_,.42)}"/></linearGradient><linearGradient id="{h}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{mx(d,W_,.10)}"/><stop offset="1" stop-color="{mx(d,K_,.10)}"/></linearGradient></defs><circle cx="{x}" cy="{y}" r="{r}" fill="url(#{g})"/><circle cx="{x}" cy="{y}" r="{r*.84}" fill="url(#{h})"/>'
    a=math.radians(-225+270*v); return o+ln(x+math.cos(a)*r*.42,y+math.sin(a)*r*.42,x+math.cos(a)*r*.78,y+math.sin(a)*r*.78,'#eceef1' if lum(d)<.5 else '#26282c',3.5,'stroke-linecap="round"')
_h,_b=head,bar
def head(t): return _h(getattr(t,'b',t))
def bar(t,on=('SONG',),y=1776): return _b(getattr(t,'b',t),on,y)
PLA=lambda t,x,y,w,n,c:plate_(t,x,y,w,n,c,'A')
def db(v): return ((v+60)/66)**(1/.6)
def strip(t,i,x,y,w,fh,sel=False):
    n,c,pan,lv,pk=MT[i]; C=PAL[c]; o=''
    if sel: o+=gr(x-4,y-7,w+8,fh+292,5,t.sh(.13),t.sh(.05))+surf(t,x-4,y-7,w+8,fh+292,5)+sheen(x+2,y-7,w-4,.45)
    o+=PLA(t,x,y,w,n,C)+knob(t,x+w/2,y+72,25,pan,C if abs(pan-.5)>.01 else t.i(.5),True)+tx(x+w/2,y+119,12.5,'center' if pan==.5 else f'L {round((.5-pan)*200)}' if pan<.5 else f'R {round((pan-.5)*200)}',t.i(.75))
    a=y+146; X=x+w*.52; Y=lambda v:a+fh*(1-db(v)); hy=Y(lv)
    for v,q in ((6,'+6'),(0,'0'),(-6,'-6'),(-12,'-12'),(-24,'-24'),(-48,'-48')): o+=ln(X-20,Y(v),X-9,Y(v),t.i(.45 if v else .8),1.6)+tx(X-25,Y(v)+4,10.5,q,t.i(.6 if v else .95),'end')
    o+=rr(X-4,a-10,8,fh+20,4,'#fff','opacity=".09"')+rr(X-3,a-11,6,fh+20,3,mx(t.w,K_,.6)); N=int(fh/7.4)
    o+=well(t,x+w-23,a-3,22,fh+6,2)
    for s in(0,1):
        for k in range(N):
            q=(k+.5)/N; on=q<pk-(.02*s); o+=rr(x+w-21+s*9.5,a+fh-(k+1)*fh/N+1.2,8.5,fh/N-2.2,.6,(REC if q>.86 else mx(C,W_,.06)) if on else mx(t.w,W_,.06))
    d=T('',t.cp or (mx(t.m,W_,.28) if lum(t.m)<.42 else mx(t.m,W_,.2)))
    o+=rr(X-23,hy-24,46,58,5,'#000','opacity=".38"')+gr(X-22,hy-28,44,56,4,d.sh(.18),d.sh(-.3))+gr(X-20,hy-25,40,24,1,d.sh(.1),d.sh(-.12))+gr(X-20,hy+1,40,24,1,d.sh(0),d.sh(-.24))+sheen(X-18,hy-28,36,.6)
    for k in(-18,-10,10,18): o+=ln(X-15,hy+k,X+15,hy+k,'#000',1.5,'opacity=".42"')
    o+=rr(X-18,hy-1.8,36,3.6,1,C); z=a+fh+18
    o+=well(t,x,z,w,30,4)+tx(x+w/2,z+20,13,f'{lv:+.1f} dB' if lv else '0.0 dB',mx(C,W_,.25)); z+=38
    if i==0: return o+well(t,x,z,w,50,5)+tx(x+w/2,z+18,9.5,'PEAK',t.g(.5))+tx(x+w/2,z+38,14,'-0.4',PLAY)
    for k,q in enumerate('MS'):
        kx=x+k*(w/2+1); o+=well(t,kx,z,w/2-2,50,5)
        o+=cap(t,kx+2,z+2,w/2-6,46,4)+tx(kx+w/4-1,z+31,15,'M',capink(t,REC)) if i==4 and q=='M' else tx(kx+w/4-1,z+31,15,q,t.g(.72))
    return o
# ---- the modules' symbols, 40 x 40 around (0,0), each in the colour of its kind
KC=dict(tone='sky',dyn='ochre',dirt='coral',move='violet',time='blue',room='indigo',inst='green',note='rose',gate='teal',util='sand')
def P(d,w=3.2): return f'<path d="{d}" fill="none" stroke="C" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"/>'
def D(x,y,r=3.4): return f'<circle cx="{x}" cy="{y}" r="{r}" fill="C"/>'
def wv_(f,a=-18,b=18,n=36): return 'M'+' L'.join(f'{a+(b-a)*i/n:.1f} {f(i/n):.1f}' for i in range(n+1))
SY={'EQ':('tone',P('M-18 6 H-11 C-6 6 -7 -11 -2 -11 C3 -11 2 11 8 11 C12 11 12 2 18 2')+D(-2,-11)+D(8,11)),
'DUAL FILTER':('tone',P('M-18 -9 H-4 C4 -9 5 -13 8 -8 L15 13')+P('M-18 13 L-11 -1',2.2)),
'COMP':('dyn',P('M-13 -17 V-6 M-17.5 -10 L-13 -5.500 L-8.500 -10 M-13 17 V6 M-17.500 10 L-13 5.500 L-8.500 10')+P('M-1 -7 V7 M5 -12 V12 M11 -5 V5 M17 -9 V9')),
'LIMITER':('dyn',P('M-18 -12 H18')+P('M-18 12 L-11 -5 H-6 L0 12 L6 -5 H11 L18 12')),
'OTT':('dyn',P('M-12 -15 V15 M0 -15 V15 M12 -15 V15',2)+P('M-16 -5 H-8 M-16 5 H-8 M-4 -10 H4 M-4 1 H4 M8 -2 H16 M8 9 H16',4)),
'DRIVE':('dirt',P('M-18 11 H-12 L-7 -11 H-1 L4 11 H10 L15 -11 H18',3.6)),
'BITCRUSH':('dirt',P('M-18 9 H-12 V0 H-6 V-10 H0 V-3 H6 V9 H12 V2 H18')),
'CHORUS':('move',P(wv_(lambda q:-4+9*math.sin(q*9.4)))+f'<g opacity=".5">{P(wv_(lambda q:5+9*math.sin(q*9.4+.9)))}</g>'),
'PHASER':('move',P('M-18 -8 C-14 -8 -14 10 -10 10 C-6 10 -7 -8 -2 -8 C3 -8 2 10 6 10 C10 10 9 -8 18 -8')),
'FLANGER':('move',P('M-16 -12 V12 M-11 -9 V9 M-5.500 -12 V12 M1 -7 V7 M8 -12 V12 M16 -5 V5')),
'DELAY':('time',D(-13,0,6)+f'<g opacity=".75">{D(0,0,4.4)}</g><g opacity=".5">{D(9.500,0,3.200)}</g><g opacity=".3">{D(17,0,2.200)}</g>'),
'TRANCE DELAY':('time',P('M-16 -13 V13',4.6)+P('M-6 -9 V9',3.8)+f'<g opacity=".65">{P("M4 -6 V6")}</g><g opacity=".4">{P("M14 -3 V3",2.600)}</g>'),
'REVERB':('room',D(-13,0,3.600)+P('M-6 -7 A10 10 0 0 1 -6 7')+f'<g opacity=".7">{P("M1 -12 A17 17 0 0 1 1 12")}</g><g opacity=".4">{P("M9 -16 A24 24 0 0 1 9 16")}</g>'),
'TRANCE GATE':('gate',''.join(f'<rect x="{x}" y="{-h}" width="6" height="{h+12}" rx="1.500" fill="C" opacity="{o}"/>' for x,h,o in((-18,12,1),(-10,2,.45),(-2,12,1),(6,12,1),(14,2,.45)))),
'WAVETABLE':('inst',''.join(f'<g transform="translate({k*4-4} {k*-7+8})" opacity="{1-k*.3}">{P(wv_(lambda q:6*math.sin(q*6.3),-14,14))}</g>' for k in range(3))),
'SUPERSAW':('inst',P('M-18 9 L-6 -11 V9 L6 -11 V9 L18 -11 V9')),
'STING':('inst',P('M4 -17 L-9 3 H0 L-5 17 L10 -4 H1 Z',2.8)),
'GM SYNTH':('inst',P('M-16 -12 H16 V12 H-16 Z M-5.500 -12 V12 M5.500 -12 V12',2.6)+'<rect x="-9" y="-12" width="7" height="13" fill="C"/><rect x="2" y="-12" width="7" height="13" fill="C"/>'),
'SAMPLER':('inst',''.join(P(f'M{x} {-h} V{h}',3) for x,h in((-15,3),(-9,13),(-3,8),(3,11),(9,5),(15,2)))),
'DRUMS':('inst',''.join(f'<rect x="{x}" y="{y}" width="14" height="12" rx="3" fill="C" opacity="{o}"/>' for x,y,o in((-16,-14,1),(2,-14,.5),(-16,2,.5),(2,2,1)))),
'ARP':('note',''.join(f'<rect x="{x}" y="{y}" width="8" height="5" rx="1.500" fill="C"/>' for x,y in((-18,9),(-9,2),(0,-5),(9,-12)))),
'SNAKE':('note',P('M-17 11 H-6 V0 H5 V-11 H14',4)+D(16,-11,4)),
'LFO':('util',P(wv_(lambda q:-10*math.sin(q*6.28)))+D(-9,-10)),
'GAIN':('util',P('M-14 12 A18 18 0 1 1 14 12')+P('M0 2 L9 -8',3.6))}
def sym(t,n,x,y,s=1,on=True):
    k,g=SY[n]; c=mx(PAL[KC[k]],W_,.10) if on else mx(t.w,t.li,.22); return f'<g transform="translate({x:.1f} {y:.1f}) scale({s})">'+g.replace('"C"',f'"{c}"')+'</g>'
DEV=[['LIMITER','EQ'],['EQ','COMP','DRIVE'],['DRIVE','EQ'],['WAVETABLE','CHORUS','DELAY','REVERB'],['GM SYNTH','REVERB'],['OTT'],['SUPERSAW','DELAY']]
def device(t,x,y,w,n,on=True,h=84):
    return front(t,x,y,w,h,5,.14,-.02)+well(t,x+6,y+6,w-12,h-30,4)+sym(t,n,x+w/2,y+6+(h-30)/2,.98,on)+tx(x+w/2,y+h-8,11.5 if len(n)<10 else 10,n,t.i(.92 if on else .5),w=700)
def fh_(y): # the faders grow with the pull up to their full length, then the racks under them come out
    return min(640,BOT-y-398)
def mixer(t,y,b=1776):
    fh=fh_(y); o=house(t,y,b)+tx(22,y+56,20,'MIXER',t.i(.95),'start',700)+tx(108,y+56,15,'Wavetable',mx(PAL['green'],t.im,.15),'start')
    o+=well(t,540,y+26,200,46,7)+tx(640,y+55,13,'UNSOLO ALL',t.g(.35))+well(t,750,y+26,94,46,7)+chev(797,y+49,t.g(.85)); s=y+94
    for i in range(7):
        x=14+i*120.5+(6 if i else 0); w=105; o+=strip(t,i,x,s,w,fh,i==3)
        if i==0: o+=rr(x+w+7,y+88,2.5,b-y-94,0,t.sh(-.6))+rr(x+w+9.5,y+88,1.5,b-y-94,0,'#fff','opacity=".12"')
        z=s+fh+300; e=u()
        if z<b-20:
            o+=f'<clipPath id="{e}"><rect x="0" y="0" width="860" height="{b}"/></clipPath><g clip-path="url(#{e})">'+well(t,x-3,z,w+6,max(b-14-z,5+5*91),6)
            for k,n in enumerate(DEV[i]): o+=device(t,x+1,z+5+k*91,w-2,n,not(i==4 and k==1))
            q=z+5+len(DEV[i])*91+42; o+=ln(x+w/2-10,q,x+w/2+10,q,t.g(.5),3)+ln(x+w/2,q-10,x+w/2,q+10,t.g(.5),3)+'</g>'
    return o
G_=T2('Graphite','#3a3d42','satin')
TH2=[('Dunkles Studio',[G_,T2('Black Desk','#212326','matt','#0f1012',cp='#4a4d52'),T2('Night Shift','#2f333a','satin','#101216',bars='#1c1e22',cp='#b9bcc2')]),
('Helles Studio',[T2('Session Gray','#a3a6aa','matt','#222427'),T2('Silver Deck','#b4b7ba','brush','#1a1b1e',bars='#3a3d42',kn='#2a2c30'),T2('White Room','#cfd0cf','matt','#25272a',bars='#a9abad')]),
('Vintage',[T2('Cream','#c9c1ae','matt','#26231e','#f4e9d2',bars='#3b3732',kn='#3a322b'),T2('Champagne','#ab9d86','brush','#211d18','#f4e6c6',kn='#2b2622'),T2('Espresso','#463c35','satin','#181412','#f3e3cd',kn='#cfc4ae',cp='#cfc4ae')]),
('Gedeckte Farbe',[T2('Slate Blue','#3b4553','satin','#12161c','#e2eaf4'),T2('Forest','#3c4640','matt','#131816','#e8efe6',kn='#26302b'),T2('Oxblood','#4c3135','satin','#191113','#f3e2dd',cp='#b9aaa6')])]
def demo(t,y=BOT-H1): return song(t)+head(t)+mixer(t,y)+bar(t,('MIXER',))
def rows_(t0,t): return t0
