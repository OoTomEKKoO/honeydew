import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter
W,H=1640,440; K=2; w,h=W*K,H*K
INK=np.array([208,132,104.]); GOLD=np.array([232,196,150.]); DARK=np.array([19,20,22.])
font=lambda n:ImageFont.truetype('assets/fonts/BarlowSemiCondensed-SemiBold.ttf',n)
mix=lambda a,b,t:tuple(int(v) for v in np.asarray(a)*(1-t)+np.asarray(b)*t)
F=lambda x:20*1000**x                      # 0..1 -> Hz
X=lambda f:np.log(f/20)/np.log(1000)
def low(f,c,q): 
    x=f/c; return 1/np.sqrt((1-x*x)**2+(x/q)**2)/np.sqrt((1-x*x)**2+(x/.707)**2)
def vowel(f,_=0,q=9):
    r=0
    for a,g in((400,1.6),(1600,1.0),(2700,.7)):
        x=f/a; r=r+g*(1j*x/q)/(1-x*x+1j*x/q)
    return np.abs(r)
def sound(f,t=0.):   # a chord of saws with a little air, dB-ish level per band
    e=np.zeros_like(f)
    for n in(55,110,164.8,220):
        for k in range(1,int(18000/n)):
            e+=np.exp(-((np.log2(f/(n*k)))/.035)**2)*(1.0/k)**2*(1+.5*np.sin(k*2.1+n+t*3))
    return 10*np.log10(e+1e-5)+10*np.log10(f/55)+2
lev=lambda db,lo=-40,hi=22:np.clip((db-lo)/(hi-lo),0,1)
db=lambda v:20*np.log10(np.maximum(v,1e-6))
def base():
    i=Image.new('RGB',(w,h),(46,48,52)); d=ImageDraw.Draw(i)
    g=np.linspace(0,1,h)[:,None]*np.ones((1,w)); a=np.stack([13+g*8,14+g*8,16+g*9],-1).astype('uint8')
    m=Image.new('L',(w,h),0); ImageDraw.Draw(m).rounded_rectangle((8,8,w-9,h-9),34,fill=255)
    i.paste(Image.fromarray(a),(0,0),m); return i,m
L,R,T,B=44*K,(W-44)*K,58*K,(H-54)*K
def finish(i,m,name,cut,word,needle=True):
    d=ImageDraw.Draw(i)
    for f,t in((100,'100'),(1000,'1K'),(10000,'10K')):
        d.text((L+X(f)*(R-L),(H-26)*K),t,font=font(22*K),fill=(112,112,114),anchor='mm')
    if cut and needle:
        x=L+X(cut)*(R-L); d.line((x,T-8*K,x,B),fill=(150,152,156),width=2*K)
        d.rounded_rectangle((x-6*K,20*K,x+6*K,62*K),6*K,fill=(196,198,202)); d.rounded_rectangle((x-1.5*K,28*K,x+1.5*K,54*K),1,fill=(110,112,116))
    d.text(((W-40)*K,34*K),word,font=font(26*K),fill=(214,214,214),anchor='rm')
    # shadow of the upper edge
    sh=Image.new('L',(w,h),0); ImageDraw.Draw(sh).rectangle((0,0,w,14*K),fill=150); sh=sh.filter(ImageFilter.GaussianBlur(9*K))
    i.paste((0,0,0),(0,0),Image.fromarray((np.array(sh)*(np.array(m)/255)*.8).astype('uint8')))
    pass
def bars(H_,extra):     # 1: mirrored bars, as the waves of the app
    i,m=base(); d=ImageDraw.Draw(i); n=150; st=(R-L)/n; cy=(T+B)/2+4*K; half=(B-T)/2
    x=(np.arange(n)+.5)/n; f=F(x); g=lev(db(H_(f)),-42,20); s=lev(sound(f)+db(H_(f)),-40,16); a=lev(extra(f),-40,16)
    for k in range(n):
        cx=L+(k+.5)*st; bw=.3*st
        def bar(v,c):
            v=max(v*half,1.6*K); d.rounded_rectangle((cx-bw,cy-v,cx+bw,cy+v),bw*.6,fill=c)
        bar(g[k],mix(DARK,INK,.3)); 
        if a[k]>s[k]: bar(min(a[k],1)*.8,mix(INK,GOLD,1.))
        if s[k]*.8>.012: bar(min(s[k]*.8,g[k]),mix(INK,INK,1))
    return i,m
def lamps(H_,extra):    # 2: small lamps
    i,m=base(); d=ImageDraw.Draw(i); n=56; rows=13; st=(R-L)/n; rh=(B-T)/rows
    x=(np.arange(n)+.5)/n; f=F(x); g=lev(db(H_(f)),-42,20)*rows
    s=np.array([max((sound(F(np.linspace(k/n,(k+1)/n,12)))+db(H_(F(np.linspace(k/n,(k+1)/n,12)))))) for k in range(n)]); s=lev(s,-40,18)*rows
    a=lev(extra(f),-40,18)*rows; gl=Image.new('RGB',(w,h)); dg=ImageDraw.Draw(gl)
    for k in range(n):
        for r in range(rows):
            b=(L+k*st+.14*st,B-(r+1)*rh+.2*rh,L+(k+1)*st-.14*st,B-r*rh-.12*rh)
            c=(27,28,31)
            if r+.5<g[k]: c=mix(DARK,INK,.3)
            if r+.5<min(s[k],g[k]): c=mix(INK,GOLD,.55*max(0,(r-6)/7)); 
            elif r+.5<a[k]: c=mix(INK,GOLD,1)
            d.rounded_rectangle(b,3*K,fill=c)
    return i,m
def land(H_,extra,move=None): # 3: lines one behind another, the newest in front
    i,m=base(); d=ImageDraw.Draw(i); n=560; rows=17; x=np.linspace(0,1,n); f=F(x)
    for r in range(rows):
        t=r/(rows-1); depth=1-t
        hh=(move(depth) if move else H_)(f)
        loud=1-.35*depth
        y=lev(sound(f,depth*2)+db(hh),-34,20)*loud
        y=np.convolve(np.pad(y,4,'edge'),np.hanning(9)/np.hanning(9).sum(),'valid')
        inset=(1-t)*70*K; xs=L+inset+x*(R-L-2*inset); by=T+44*K+t*(B-T-48*K); ys=by-y*(118+70*t)*K
        d.polygon([(xs[0],by+3*K)]+list(zip(xs,ys))+[(xs[-1],by+3*K)],fill=mix((14,15,17),INK,.05+.05*t))
        d.line(list(zip(xs,ys)),fill=mix(DARK,INK if t<1 else GOLD,.18+.5*t**1.6 if t<1 else 1),width=int((1.6+(2.6 if t==1 else .6*t))*K),joint='curve')
    return i,m
def paper(H_,extra,cutof): # 4: time to the right, pitch upwards
    i,m=base(); n=(R-L)//(8*K); rows=(B-T)//(7*K); d=ImageDraw.Draw(i)
    for k in range(n):
        t=k/n; f=F(np.linspace(.08,.93,rows)); amp=-26*((t*4)%1); hh=cutof(t)(f)
        v=lev(sound(f)+db(hh)+amp*.7,-36,14)
        for r in range(rows):
            y=B-(r+1)*(B-T)/rows; c=mix(DARK,INK,.05+v[r]*1.0) if v[r]<.72 else mix(INK,GOLD,min(1,(v[r]-.72)*3))
            d.rectangle((L+k*(R-L)/n+K,y+K,L+(k+1)*(R-L)/n-K,y+(B-T)/rows-K),fill=c)
    return i,m
def pins(H_,extra): # 5: each partial a needle with a head
    i,m=base(); d=ImageDraw.Draw(i); n0=65.4; ks=np.arange(1,250)
    f=n0*ks; keep=[]; last=-99
    for a in f:
        p=X(a)*(R-L)
        if p-last>15*K and a<19000: keep.append(a); last=p
    f=np.array(keep); g=lev(db(H_(f)),-42,20); s=lev(-8*np.log2(f/n0)*.55+6+db(H_(f)),-42,16); e=lev(extra(f),-40,16)
    d.line((L,B,R,B),fill=(52,54,58),width=2*K)
    for a,gg,ss,ee in zip(f,g,s,e):
        x=L+X(a)*(R-L); y=B-gg*(B-T); r=6*K
        d.line((x,B,x,y),fill=mix(DARK,INK,.32),width=3*K)
        top=min(ss,gg); 
        if ee>top and ee>.02: d.line((x,B,x,B-min(ee,1)*(B-T)),fill=mix(GOLD,GOLD,1),width=5*K)
        if top>.01: d.line((x,B,x,B-top*(B-T)),fill=mix(INK,INK,1),width=5*K)
        d.ellipse((x-r,y-r,x+r,y+r),fill=mix(INK,GOLD,.5) if gg>.02 else (62,60,60))
    return i,m
S='/tmp/claude-0/s/290312722214/scratchpad'
none=lambda f:np.full_like(f,-99.)
LP=lambda f:low(f,900,3.2)
dr=lambda f:np.where((f>1000)&(f<9000),-6-11*np.log2(f/1300)+2*np.sin(f/190),-99.)
def sweep(d): return lambda f:low(f,900*2**(2.2*d),3.2)
def env(t): return lambda f:low(f,420*2**(3.4*np.exp(-3.2*((t*4)%1))),3)


RESO=np.array([206,168,82.]); DRV=np.array([178,96,160.]); ENVC=np.array([98,158,196.]); CUT=np.array([74,92,112.]); TIP=np.array([238,178,144.]); WHITE=np.array([246,236,222.]); OFF=np.array([24,25,28.])
N,ROWS=168,36
def raw(f): 
    e=np.zeros_like(f)
    for n in (55,110,164.8,220):
        k=np.arange(1,int(18000/n)); w=(1.0/k)**2*(1+.5*np.sin(k*2.1+n))
        e+=(np.exp(-((np.log2(f[...,None]/(n*k)))/.03)**2)*w).sum(-1)
    return 10*np.log10(e+1e-6)+10*np.log10(f/55)-1.5
def soft(c,q): return lambda f:low(f,c,q)
def view(H_,opts,span=(20.,20000.),drive=None,ghost=None,LO=-42,HI=20):
    lo,hi=span; Fz=lambda x:lo*(hi/lo)**x
    i,m=base(); d=ImageDraw.Draw(i); st=(R-L)/N; rh=(B-T)/ROWS
    low0=3 if 'strip' in opts else 0
    pos=lambda v:low0*(np.asarray(v)>LO)+np.clip((v-LO)/(HI-LO),0,1)*(ROWS-low0)
    xs=(np.arange(N)[:,None]+np.linspace(0,1,14)[None,:])/N; f=Fz(xs); hd=db(H_(f)); sd=raw(f)
    came=pos(sd.max(1)); out=pos((sd+hd).max(1)); dv=pos(drive(f).max(1)) if drive else np.zeros(N)
    def edge(h): p=(h-LO)/(HI-LO)*ROWS; return p.min(1),p.max(1)      # the curve within the column: steep parts stay joined
    e0,e1=edge(hd); g=edge(db(ghost(f))) if ghost else None
    gx,gy=.13*st,.13*rh; part=lambda v,r:float(np.clip(v-r,0,1))
    def cover(a,b,r):                                                  # how much of a lamp of thickness 1 round the curve lies in row r
        a,b=a-.5,b+.5; return float(np.clip(1.7*(min(b,r+1)-max(a,r)),0,1))
    for k in range(N):
        for r in range(ROWS):
            c=OFF.copy(); mid=.5*(e0[k]+e1[k])
            if 'open' in opts: c=OFF*.72+(np.array(mix(DARK,INK,.21))-OFF*.72)*part(mid,r)
            def lay(col,t):
                nonlocal c; c=c+(col-c)*t
            if 'cut' in opts: lay(np.array(mix(DARK,CUT,.62)),part(came[k],r))
            o=part(out[k],r); sound_ink=np.array(mix(INK,DARK,.12))
            if drive: lay(np.array(mix(INK,DARK,.12)),part(dv[k],r)*(1-0))
            lay(sound_ink,o)
            v=max(out[k],dv[k]); lit=part(v,r)
            if 'ochre' in opts and out[k]>came[k]+.3: lay(RESO,o*(1-part(came[k],r)))
            if 'tips' in opts: lay(TIP,lit*max(0,1-(v-r-1)/6)**1.5*.9)
            if 'heat' in opts: lay(TIP,lit*max(0,(r/ROWS-.35)/.45)**1.3 if r/ROWS>.35 else 0)
            CV={'light':TIP,'steel':np.array([150,166,182.]),'dim':np.array(mix(DARK,INK,.62)),'sand':np.array([196,172,132.])}
            if 'gain' in opts:
                gdb=hd[k].mean(); v=max(out[k],dv[k])
                c=OFF.copy(); lay(np.array(mix(DARK,CUT,.62)),part(came[k],r))
                warm=np.array(mix(INK,DARK,.12)); cold=np.array([92,120,146.])
                col=warm+(TIP-warm)*np.clip(gdb/9,0,1) if gdb>0 else warm+(cold-warm)*np.clip(-gdb/22,0,1)
                lay(col,part(v,r))
            if 'strip' in opts and r<3:
                gdb=hd[k].mean(); warm=np.array(INK); c=np.array([10,11,13.]) if r==2 else OFF+(warm-OFF)*np.clip((gdb+36)/36,0,1)**1.6 if gdb<=0 else warm+(TIP-warm)*np.clip(gdb/9,0,1)
                if r==2: c=np.array([14,15,17.])
            line=next((CV[q] for q in CV if q in opts),None)
            if g is not None: lay(ENVC,.8*cover(g[0][k],g[1][k],r)*(g[1][k]>-.5))
            if line is not None and e1[k]>-.5: lay(line,cover(e0[k],e1[k],r))
            d.rounded_rectangle((L+k*st+gx,B-(r+1)*rh+gy,L+(k+1)*st-gx,B-r*rh-gy),1.4*K,fill=tuple(int(v) for v in c))
    return i,m
def label(i,m,marks,cut,span,word,to):
    lo,hi=span; Xz=lambda f:np.log(f/lo)/np.log(hi/lo); d=ImageDraw.Draw(i)
    for f,t in marks: d.text((L+Xz(f)*(R-L),(H-26)*K),t,font=font(22*K),fill=(112,112,114),anchor='mm')
    if cut:
        x=L+Xz(cut)*(R-L)
        d.rounded_rectangle((x-6*K,14*K,x+6*K,52*K),6*K,fill=(196,198,202)); d.rounded_rectangle((x-1.5*K,22*K,x+1.5*K,44*K),1,fill=(110,112,116))
    d.text(((W-40)*K,34*K),word,font=font(26*K),fill=(214,214,214),anchor='rm')
    r=i.resize((W,H),Image.LANCZOS); return r
ALL=(20.,20000.); M=((100,'100'),(1000,'1K'),(10000,'10K'))
dr2=lambda f:np.where(f>700,-7-9*np.log2(f/1000)+3*np.sin(f/170)-3*np.cos(f/310),-99.)
def sheet(name,title,items):
    s=Image.new('RGB',(W+40,len(items)*(H+66)+100),(36,38,41)); q=ImageDraw.Draw(s); q.text((24,20),title,font=font(48),fill=(240,240,240)); y=92
    for cap,im in items: q.text((26,y),cap,font=font(32),fill=(214,190,120)); s.paste(im,(20,y+44)); y+=H+66
    s.save(f'{S}/{name}.png'); return s
import sys
V={'1':('A   Grenze: Klang trifft auf Weggenommenes',('cut','tips')),'2':('B   Öffnung: das Feld selbst hat die Filterform',('open','cut','tips')),
   '3':('C   Farbe je Spalte: hell = lauter, blau = leiser',('gain',)),'4':('D   Lichtleiste unten: hell = offen, dunkel = zu',('cut','tips','strip'))}
t,o=V[sys.argv[1]]
sheet('ohne_'+sys.argv[1],t,[('RESO 75',label(*view(soft(900,4.5),o),M,900,ALL,'900 HZ   +12 DB',0)),
 ('DRIVE 60',label(*view(soft(900,2.2),o,drive=dr2),M,900,ALL,'900 HZ   DRIVE 60',0)),
 ('ENVELOPE beim Anschlag',label(*view(soft(3000,3.2),o),M,420,ALL,'3.0 KHZ',0)),
 ('VOWEL E',label(*view(vowel,o),M,None,ALL,'E',0))])
