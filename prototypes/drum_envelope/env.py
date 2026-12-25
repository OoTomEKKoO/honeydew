import math,random
src=open('/home/user/honeydew/prototypes/snake/draw.py').read()
exec(src.split("K=[(1,")[0]); exec('DEF='+src.split("\nDEF=")[1].split("\npage('snake_1'")[0])
Y='#f2c744'; W=867
random.seed(4)
N=780; wav=[]
for i in range(N):
    t=i/N; wav.append((.55+.45*abs(math.sin(i*.9)*math.cos(i*.23)))*math.exp(-3.2*t)*min(1,i/4))
wav=[sum(wav[max(0,i-4):i+5])/len(wav[max(0,i-4):i+5]) for i in range(N)]
def curve(t,k): return t if abs(k)<1e-3 else (1-math.exp(-k*t))/(1-math.exp(-k))
def env(x,y,w,h,a,d,s,rel_at,r,kA,kD,kR,sel=None,val=None,hold=False):
    o=glass(x,y,w,h); L,T,R,B=x+30,y+34,x+w-30,y+h-34; m=(T+B)/2; hh=(B-T)/2
    X=lambda f:L+f*(R-L); Y_=lambda v:B-v*(B-T)
    def lev(f):
        if f<=a: return curve(f/a,kA) if a>0 else 1
        if f<=a+d: return 1-(1-s)*curve((f-a)/d,kD)
        if f<=rel_at: return s
        if f<=rel_at+r: return s*(1-curve((f-rel_at)/r,kR))
        return 0
    for k in range(1,8): o+=f'<line x1="{X(k/8):.0f}" x2="{X(k/8):.0f}" y1="{T-12}" y2="{B+12}" stroke="#fff" opacity=".05"/>'
    def shape(g,f):
        up=' '.join(f'{L+i*(R-L)/N:.1f},{m-hh*wav[i]*g(i/N):.1f}' for i in range(N)); dn=' '.join(f'{L+i*(R-L)/N:.1f},{m+hh*wav[i]*g(i/N):.1f}' for i in reversed(range(N)))
        return f'<polygon points="{up} {dn}" {f}/>'
    o+=shape(lambda f:1,f'fill="{Y}" opacity=".16"')+shape(lev,f'fill="{Y}" opacity=".85"')
    pts=[(X(i/400),Y_(lev(i/400))) for i in range(int(400*min(1,rel_at+r))+1)]
    q='M%f %f L'%(X(0),B)+' '.join(f'{p[0]:.1f} {p[1]:.1f}' for p in pts)
    o+=f'<path d="{q} L{X(min(1,rel_at+r)):.1f} {B} Z" fill="#fff" opacity=".07"/><path d="{q}" fill="none" stroke="#fff" stroke-width="3.5" stroke-linejoin="round"/>'
    P=dict(ATK=(X(a),Y_(1)),DEC=(X(a+d),Y_(s)),HOLD=(X(rel_at),Y_(s)),REL=(X(rel_at+r),B))
    # release handle always keeps its own place
    if r<.07: P['REL']=(X(rel_at)+62,B)
    if r<.07: o+=f'<path d="M{X(rel_at):.0f} {B} H{P["REL"][0]:.0f}" stroke="#fff" opacity=".45" stroke-width="2.5" stroke-dasharray="4 5"/>'
    for n,(px,py) in P.items():
        on=n==sel
        if on: o+=f'<circle cx="{px}" cy="{py}" r="24" fill="{Y}" opacity=".28"/>'
        o+=f'<circle cx="{px}" cy="{py}" r="{13 if on else 11}" fill="{Y if on else "#1b1c21"}" stroke="{"#fff" if on else Y}" stroke-width="3"/>'
    if val: o+=tx(x+w-22,y+28,17,val,Y,'end',700)
    o+=f'<path d="M{L-13} {B+8} h26 v14 l-13 10 l-13 -10 z" transform="rotate(180 {L} {B+20})" fill="{Y}"/>'
    return o
def deck(e,skew=None):
    o=rr(0,0,W,440,18,'#2b2d35')+e
    ks=[(1,'LEVEL','0.0 dB'),(.5,'PAN','center'),(.5,'PITCH','0'),(.5,'STRETCH','1.00'),(.5,'SHIFT','0'),(0,'HOLD','0')]
    for i,(v,l,t) in enumerate(ks):
        cx=14+(W-28)/12*(2*i+1)
        if skew and i==5: o+=rr(cx-64,262,128,164,14,'#1b1c21',f'stroke="{Y}" stroke-width="2"')+knob(cx,342,36,.72,'CURVE',skew,Y)
        else: o+=knob(cx,342,36,v,l,t,Y)
    return o
H=440
E1=deck(env(14,14,W-28,220,.14,.2,.45,.62,.24,1.6,2.6,2.4))
E2=deck(env(14,14,W-28,220,.14,.2,.45,.62,.24,1.6,4.5,2.4,'DEC','DECAY  120 ms'),'+44')
E3=deck(env(14,14,W-28,220,0,.3,.6,.62,0,1,2.6,1,'REL','RELEASE  0 ms'),'0')
page('huelle_1',[('Ruhe: Kurve klar über der Welle, keine Namen im Weg',E1,H),('Punkt angefasst: Wert oben rechts, ein Regler wird kurz zu CURVE',E2,H),('Release auf 0: Der Punkt bleibt greifbar daneben stehen',E3,H)])
