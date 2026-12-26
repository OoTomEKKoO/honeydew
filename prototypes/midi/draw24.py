# Waveforms with more of the sound's own character, still bars; and the song's parts as coloured strips. python3 draw24.py
LIB4=1
exec(open('draw23.py').read())
import numpy as np
SR=24000; rg=np.random.default_rng(5)
def env(t,a,d): return np.minimum(t/a,1)*np.exp(-np.maximum(t-a,0)/d)
def lp(x,k): y=np.zeros_like(x); s=0.; 
def smooth(x,n): return np.convolve(x,np.ones(n)/n,'same')
def snd(k):
    T=lambda s: np.arange(int(SR*s))/SR; N=lambda t: rg.uniform(-1,1,len(t))
    if k=='Kick deep': t=T(.6); return np.sin(2*np.pi*(46*t+9*(1-np.exp(-t/.03))))*env(t,.001,.2)
    if k=='Kick punchy': t=T(.28); return np.tanh(3*np.sin(2*np.pi*(60*t+7*(1-np.exp(-t/.018))))*env(t,.001,.07))+.7*N(t)*np.exp(-t/.004)
    if k=='808 long': t=T(1.6); return np.tanh(1.6*np.sin(2*np.pi*(44*t+3*(1-np.exp(-t/.04)))))*env(t,.002,.9)*(1+.12*np.sin(2*np.pi*3*t))
    if k=='Snare tight': t=T(.25); return .6*np.sin(2*np.pi*190*t)*env(t,.001,.04)+.75*N(t)*(env(t,.001,.03)+.25*env(t,.03,.06))
    if k=='Clap room': t=T(.6); return N(t)*(sum(env(np.maximum(t-d,0),.0005,.007)*(t>=d) for d in (0,.012,.025))+.9*env(np.maximum(t-.037,0),.001,.05)*(t>=.037)+.12*np.exp(-t/.25))
    if k=='Hat closed': t=T(.09); return np.diff(N(t),prepend=0)*env(t,.0005,.016)
    if k=='Hat open': t=T(.6); return np.diff(N(t),prepend=0)*env(t,.001,.22)
    if k=='Bass stab': t=T(.9); return smooth(((55*t)%1*2-1),9)*env(t,.01,.3)*(1-.35*(np.sin(2*np.pi*6*t)>0))
    if k=='Vocal chop':
        t=T(1.1); f=smooth(((180*t)%1*2-1),7); e=.9*np.exp(-((t-.13)/.06)**2)+.45*np.exp(-((t-.36)/.09)**2)+1.0*np.exp(-((t-.66)/.12)**2)
        return f*e+N(t)*.5*np.exp(-((t-.25)/.018)**2)+N(t)*.35*np.exp(-((t-.95)/.05)**2)+.25*np.maximum(f,0)*e
    t=T(2.0); x=np.zeros_like(t)
    for d,s,v in ((0,'Kick punchy',1),(.25,'Hat closed',.45),(.5,'Snare tight',.85),(.72,'Hat closed',.35),(.83,'Kick punchy',.7),(1.0,'Kick punchy',1),(1.25,'Hat open',.4),(1.5,'Snare tight',.85),(1.88,'Hat closed',.5)):
        q=snd(s); q=q/abs(q).max(); i=int(d*SR); q=q[:len(x)-i]; x[i:i+len(q)]+=v*q
    return x
def now_w(x,X,Y,w,h,c,n=28): # as the app draws today: the loudest of a column, mirrored, lifted
    p=np.array([abs(q).max() for q in np.array_split(x,n)]); p=(p/p.max())**.7; s=w/n
    return ''.join(f'<path d="M{X+(i+.5)*s:.1f} {Y-max(1,a*h/2):.1f} v{2*max(1,a*h/2):.1f}" stroke="{c}" stroke-width="{s*.5:.1f}"/>' for i,a in enumerate(p))
def new_w(x,X,Y,w,h,c,n=46,lw=.62): # up and down each their own; the loud body strong, the tips dim; bright sounds lighter
    m=abs(x).max(); s=w/n; o=''; C=[q for q in np.array_split(x/m,n)]
    for i,q in enumerate(C):
        u,d=max(q.max(),0),max(-q.min(),0); r=np.sqrt((q**2).mean())*1.15; hf=min(1,np.sqrt((np.diff(q)**2).mean())/(np.sqrt((q**2).mean())+1e-6)/1.3)
        col=mx(mx(c,'#1c1e22',.38),mx(c,'#e8d9b8',.2),hf); xx=X+(i+.5)*s; f=lambda a: max(.8,a**.8*h/2)
        o+=f'<path d="M{xx:.1f} {Y-f(u):.1f} V{Y+f(d):.1f}" stroke="{mx(col,"#1c1e22",.5)}" stroke-width="{s*lw:.1f}"/><path d="M{xx:.1f} {Y-min(f(u),f(r)):.1f} V{Y+min(f(d),f(r)):.1f}" stroke="{col}" stroke-width="{s*lw:.1f}"/>'
    return o
KS_=[('Kick deep',PAL[0],'0.60 s'),('Kick punchy',PAL[0],'0.28 s'),('808 long',PAL[11],'1.60 s'),('Snare tight',PAL[2],'0.25 s'),('Clap room',PAL[1],'0.60 s'),('Hat closed',PAL[3],'0.09 s'),('Hat open',PAL[3],'0.60 s'),('Bass stab',PAL[6],'0.90 s'),('Vocal chop',PAL[8],'1.10 s'),('Loop shuffle',PAL[15],'2.00 s')]
def waves():
    W=900; H=2080; o=f'<rect width="{W}" height="{H}" fill="#101114"/>'+tx(20,56,36,'Wellenformen: Balken mit mehr Charakter','#fff','start',800)
    o+=tx(170,108,24,'Heute',Y_,w=800)+tx(610,108,24,'Neu',Y_,w=800)
    for i,(n,c,t) in enumerate(KS_):
        y=128+i*76; x=snd(n); o+=sheet_(y,72,'#404347','#3b3e42',20,300)+now_w(x,34,y+36,112,46,c)+tx(160,y+43,19,n,'#e2e5ea','start',700)
        o+=sheet_(y,72,'#404347','#3b3e42',336,544)+rr(346,y+7,190,58,7,'#1d1f22')+new_w(x,352,y+36,178,50,c)+tx(552,y+43,21,n,'#e2e5ea','start',700)+tx(866,y+42,16,t,D2,'end',600)
    y=930
    for j,l in enumerate(('Mehr und feinere Balken, nach oben und unten wie der echte Klang.','Kräftiger Kern = wie laut es wirklich ist, dunkle Spitzen = kurze Anschläge.','Dunkle Farbe = tief und dumpf, helle Farbe = hell und zischend.')): o+=tx(20,y+j*36,23,l,'#d5d8de','start',500)
    y=1064; o+=tx(20,y,28,'Audio-Editor: beim Heranzoomen kommen Details dazu',Y_,'start',800); x=snd('Loop'); S0=[('Ganzer Clip',0,len(x),74),('Gehalten: 8x näher, gleiche Balken, neue Details',int(.46*SR),int(.71*SR),74)]
    for i,(n,a,b,k) in enumerate(S0):
        yy=y+24+i*440; o+=tx(20,yy+32,22,n,'#d5d8de','start',600)+rr(20,yy+48,860,360,10,'#1b1c1f')+''.join(f'<path d="M{20+860*g/8:.0f} {yy+48} v360" stroke="#0c0d0f" stroke-width="2"/>' for g in range(1,8))+new_w(x[a:b],26,yy+228,848,330,PAL[0],116,.6)
    return one_('71_wellen',o,W,H)
def parts():
    W=900; H=1330; PS=[('INTRO',0,1.5,PAL[7]),('VERSE',1.5,4,PAL[8]),('HOOK',4,6.6,PAL[2]),('BREAK',6.6,9,PAL[11])]
    o=f'<rect width="{W}" height="{H}" fill="#101114"/>'+tx(20,56,36,'Parts: immer an der Farbe zu erkennen','#fff','start',800)
    def strip_(kind,off):
        y=HH+2; s=rr(0,HH,860,SH,0,'#17181b')
        for n,a,b,c in PS:
            xa,xb=X0+(a-off)*PX,X0+(b-off)*PX
            if xb<X0+8 or xa>860: continue
            xa_=max(xa,X0); w=min(xb,870)-xa_-2
            if kind=='A': s+=rr(xa_,y+1,w,SH-5,4,mx(c,'#26282c',.62))+f'<path d="M{xa_+4} {y+2} h{w-8}" stroke="#fff" opacity=".18" stroke-width="1.3"/>'+rr(xa_,y+SH-8,w,3.4,1.5,c)
            else: s+=rr(xa_,y+1,w,SH-5,4,mx(c,'#1c1e22',.2))+f'<path d="M{xa_+4} {y+2} h{w-8}" stroke="#fff" opacity=".28" stroke-width="1.3"/>'
            s+=tx(xa_+10,y+15.5,13,n,'#f0f1f3' if kind=='A' else '#15161a','start',800)
        return s
    i=0
    for kind,h,l in (('A','A  Metallstreifen mit Farbkante','Getöntes Metall über die ganze Länge, unten eine Farbkante.'),('B','B  Beschriftungsband','Wie farbiges Klebeband am Mischpult, matt und durchgehend.')):
        for off in (0,2.4):
            y=100+i*292+(i//2)*26
            if i%2==0: o+=tx(20,y+20,28,h,Y_,'start',800)+tx(20,y+54,21,l,'#c9ccd2','start',500)
            else: y-=0
            yy=y+74 if i%2==0 else y+44
            o+=tx(20,yy+20,20,'Am Anfang des Songs' if off==0 else 'Gescrollt: Anfang von VERSE ist nicht im Bild, Name und Farbe bleiben','#8f9297','start',600)
            z=cut('app_drums_open',HH+SH,300,HH+SH); 
            o+=f'<svg x="20" y="{yy+34}" width="860" height="180" viewBox="0 0 860 180">{cut("app_drums_open",0,180,0)}{strip_(kind,off)}{rr(0,HH,X0-3,SH,0,"#2b2d31")+tx(X0-14,HH+17,11,"PARTS",D2,"end",700)}</svg>'; i+=1
    return one_('72_parts',o,W,H)
if 'LIB5' not in globals(): wrap([ksheet(),heights(),waves(),parts()])
