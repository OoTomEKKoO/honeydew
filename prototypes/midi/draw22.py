# Keys that are on, four ways, all cut from the housing's metal. python3 draw22.py, node shoot.js.
exec(open('draw18.py').read().split("def shapes():")[0])
exec(open('draw20.py').read().split("W=1500; H=960;")[0].split("exec(open('draw17.py').read())")[1])
ORD=('mixer','samples','song','editor','rack')
DEFS=DEFS.replace('</defs>','''<linearGradient id="cap" x2="0" y2="1"><stop offset="0" stop-color="#62666c"/><stop offset=".5" stop-color="#54585d"/><stop offset="1" stop-color="#46494e"/></linearGradient>
<linearGradient id="low" x2="0" y2="1"><stop offset="0" stop-color="#2c2e32"/><stop offset=".25" stop-color="#383b3f"/><stop offset="1" stop-color="#43464b"/></linearGradient>
<linearGradient id="chr" x2="0" y2="1"><stop offset="0" stop-color="#a9adb3"/><stop offset="1" stop-color="#4c5055"/></linearGradient>
<filter id="soft" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="5"/></filter><filter id="soft2" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="2.2"/></filter></defs>''')
V='A'; INK='#eceef1'
def face(x,y,w,h,f,r=8): d=f'M{x+r} {y} h{w-2*r} q{r} 0 {r} {r} v{h-2*r} q0 {r} {-r} {r} h{-(w-2*r)} q{-r} 0 {-r} {-r} v{-(h-2*r)} q0 {-r} {r} {-r} z'; return f'<path d="{d}" fill="url(#{f})"/>'+grain(d,.07)
def top(x,y,w,r=8): return f'<path d="M{x+r*.7} {y+1} h{w-1.4*r}" stroke="#d3d6db" stroke-width="1.5" opacity=".6"/>'
def lit(x,y,w,h,c=TC):
    x,y,w,h=x+3,y+3,w-6,h-6
    if V=='A': # a raised cap; the ink itself is lit from behind
        return rr(x-1,y+2,w+2,h+2,9,'#0b0c0e','opacity=".8"')+face(x,y,w,h,'cap')+top(x,y,w)+f'<path d="M{x+6} {y+h-1} h{w-12}" stroke="#000" opacity=".35" stroke-width="1.6"/>'
    if V=='B': # held down: it stands lower, the trough's edge throws its shadow on it
        return rr(x-3,y-3,w+6,h+6,10,'#0f1012')+face(x,y+2,w,h-2,'low')+f'<path d="M{x+5} {y+3} h{w-10}" stroke="#000" opacity=".55" stroke-width="4" filter="url(#soft2)"/><path d="M{x+6} {y+h-1} h{w-12}" stroke="#d3d6db" opacity=".4" stroke-width="1.5"/>'
    if V=='C': # a raised cap with a small jewel in a metal bezel
        L=(x+w-15,y+14)
        return rr(x-1,y+2,w+2,h+2,9,'#0b0c0e','opacity=".8"')+face(x,y,w,h,'cap')+top(x,y,w)+f'<circle cx="{L[0]}" cy="{L[1]}" r="9" fill="{c}" opacity=".25" filter="url(#soft2)"/><circle cx="{L[0]}" cy="{L[1]}" r="6.6" fill="#17181b"/><circle cx="{L[0]}" cy="{L[1]}" r="6.6" fill="none" stroke="url(#chr)" stroke-width="1.4"/><circle cx="{L[0]}" cy="{L[1]}" r="4.6" fill="{c}"/><circle cx="{L[0]-1}" cy="{L[1]-1.2}" r="1.2" fill="#fff" opacity=".75"/>'
    # D: the light comes out of the seam round the cap
    return rr(x-2,y-2,w+4,h+4,10,c,'opacity=".5" filter="url(#soft2)"')+rr(x-1.6,y-1.6,w+3.2,h+3.2,9.4,mx(c,'#ffffff',.08))+face(x,y,w,h,'cap')+top(x,y,w)
def ink(x,y,s,t,c): # the ink of a key that is on
    if V=='A': q=mx(c,'#ffffff',.38); return tx(x,y,s,t,c,w=800).replace('<text','<text opacity=".55" filter="url(#soft2)"',1)+tx(x,y,s,t,q,w=800)
    if V=='B': q=mx(c,'#ffffff',.25); return tx(x,y+1,s,t,q,w=800)
    return tx(x,y,s,t,INK,w=700)
def icol(c): return mx(c,'#ffffff',.38) if V=='A' else mx(c,'#ffffff',.25) if V=='B' else INK
def key(x,y,w,h,t='',on=False,ico=None,c=None,s=15): return (lit(x,y,w,h,c or TC) if on else '')+(ico if ico else ink(x+w/2,y+h/2+5,s,t,c or TC) if on else tx(x+w/2,y+h/2+5,s,t,'#a9adb3',w=700))
def songic(x,y,c): return f'<g transform="translate({x} {y}) scale(.9)"><rect x="-18" y="-12" width="36" height="25" rx="4" fill="none" stroke="{c}" stroke-width="3"/><path d="M-10 -3 h9 M-3 2 h9 M4 7 h7" stroke="{c}" stroke-width="3.4"/></g>'
def bar_(y,on,c=TC):
    h=BG-12; yy=y+6; o=sheet_(y,BG,'#3b3e42','#2d3034')+joint(y-1)+cellw(8,yy,380,h,11)+cellw(396,yy,306,h,11)+cellw(710,yy,142,h,11)
    def k(x,w,n,a=False,op=.72):
        q=icol(c) if a else '#a9adb3'; d=1.5 if a and V=='B' else 0
        i=edic(x+w/2,yy+28+d,q) if n=='editor' else songic(x+w/2,yy+28+d,q) if n=='song' else icn(n,x+w/2,yy+29,op,.9)
        return (lit(x,yy,w,h,c) if a else '')+i+(ink(x+w/2,yy+62,11.5,n.upper(),c) if a else tx(x+w/2,yy+62,11.5,n.upper(),D2,w=700))
    for i,n in enumerate(ORD): o+=k(8+i*76,76,n,n in on)
    keep=V; o+=k(396,76,'rewind')+rr(475,yy+4,150,h-5,9,'#0b0c0e','opacity=".8"')+face(475,yy+3,150,h-7,'cap')+top(475,yy+3,150)+f'<path d="M539 {yy+22} l30 18 l-30 18 z" fill="{TC}" stroke="{TC}" stroke-width="3" stroke-linejoin="round"/><circle cx="664" cy="{yy+29}" r="11" fill="#cf5450"/>'+tx(664,yy+62,11.5,'REC',D2,w=700)+k(710,71,'undo')+k(781,71,'redo',op=.35)
    return o
def rows3(y,c): # tabs, a row of keys, the bar
    o=sheet_(y,300,'#43464b','#3a3d41')+f'<path d="M0 {y+1} H860" stroke="url(#hl)" stroke-width="1.6"/>'+cellw(14,y+14,430,56,11)
    for i,n in enumerate(('SAMPLE','GROOVE','VALUES')): o+=key(14+i*143.3,y+14,143.3,56,n,n=='SAMPLE',c=c,s=16)
    o+=ends(y+7,'Synth Kick',c); w=(832-42)/7
    for i,(n,a) in enumerate((('LOAD',0),('M',0),('S',0),('POLY',1),('REV',1),('CUT',0),('AUX',0))): o+=cellw(14+i*(w+7),y+92,w,62)+key(14+i*(w+7),y+92,w,62,n,a,c=c)
    return o+bar_(y+176,('song','editor'),c)
def ksheet():
    W=900; H=1720; o=f'<rect width="{W}" height="{H}" fill="#101114"/>'+tx(20,56,36,'Eingeschaltete Tasten: vier Arten','#fff','start',800); global V
    for i,(v,h,l) in enumerate((('A','A  Hinterleuchtet','Erhabene Metallkappe, Schrift und Symbol leuchten von hinten. Kein Strich.'),('B','B  Eingedrückt','Die Taste rastet tiefer ein, der Muldenrand wirft Schatten. Schrift in Farbe.'),('C','C  Kleine Lampe','Erhabene Kappe mit gefasstem Lämpchen in der Ecke. Schrift bleibt weiß.'),('D','D  Licht aus der Fuge','Matte Farbe scheint rund um die Kappe aus dem Spalt. Schrift bleibt weiß.'))):
        V=v; y=100+i*400; o+=tx(20,y+24,30,h,Y_,'start',800)+tx(20,y+60,21.5,l,'#c9ccd2','start',500)+f'<svg x="20" y="{y+80}" width="860" height="268" viewBox="0 0 860 268">{rows3(0,AR)}</svg>'
    return one_('69_tasten',o,W,H)
if 'LIB3' not in globals():
    S=[ksheet()]; json.dump(S,open('sizes.json','w'))
    for q in S:
        f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
