# After the housing build: one metal with a real light edge, matte colours, clip grips, fades, warp, folders, settings. python3 draw16.py, node shoot.js.
exec(open('draw14.py').read().split("S=[zoom_(),")[0])
def mx(a,b,t): A,B=[[int(c[i:i+2],16) for i in (1,3,5)] for c in (a,b)]; return '#%02x%02x%02x'%tuple(round(x+(y-x)*t) for x,y in zip(A,B))
PAL=['#b85c60','#bd7358','#bf8a4e','#bba14e','#9da24e','#6fa05a','#4f9f78','#4a9d99','#4f93b5','#5a7fbd','#7272bd','#9069b5','#ad64a0','#b96384','#a89a84','#8a929c']
RED_,ORA,YEL,GRN,TEA,SKY,VIO,STL=PAL[0],PAL[2],PAL[3],PAL[6],PAL[7],PAL[8],PAL[11],PAL[15]
DEFS=DEFS.replace('</defs>','''<filter id="grain" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency=".9" numOctaves="2" seed="3"/><feColorMatrix values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  .9 0 0 0 -.36"/><feComposite in2="SourceGraphic" operator="in"/></filter>
<linearGradient id="hl"><stop offset="0" stop-color="#fff" stop-opacity=".12"/><stop offset=".32" stop-color="#fff" stop-opacity=".62"/><stop offset=".6" stop-color="#fff" stop-opacity=".3"/><stop offset="1" stop-color="#fff" stop-opacity=".1"/></linearGradient>
<linearGradient id="hs"><stop offset="0" stop-color="#fff" stop-opacity=".04"/><stop offset=".32" stop-color="#fff" stop-opacity=".2"/><stop offset="1" stop-color="#fff" stop-opacity=".04"/></linearGradient>
<linearGradient id="face" x2="0" y2="1"><stop offset="0" stop-color="#484b50"/><stop offset=".5" stop-color="#3e4145"/><stop offset="1" stop-color="#35383c"/></linearGradient>
<linearGradient id="grip" x2="0" y2="1"><stop offset="0" stop-color="#8d9197"/><stop offset=".5" stop-color="#6b6f75"/><stop offset="1" stop-color="#4f5358"/></linearGradient>
<linearGradient id="dip" x2="0" y2="1"><stop offset="0" stop-color="#1a1b1e"/><stop offset="1" stop-color="#26282c"/></linearGradient></defs>''')
def grain(d,o=.055): return f'<path d="{d}" fill="#fff" filter="url(#grain)" opacity="{o}"/>'
def box(x,y,w,h): return f'M{x} {y} h{w} v{h} h{-w} z'
def joint(y,x=0,w=860): return f'<path d="M{x} {y} h{w}" stroke="#0b0c0e" stroke-width="2.6"/><path d="M{x} {y+2} h{w}" stroke="url(#hs)" stroke-width="1.6"/>'.replace('url(#hs)','#6d7177')
def sheet_(y,h,a='#484b50',b='#35383c',x=0,w=860): # a flat piece of metal without edges
    i=f's{int(x)}_{int(y)}_{int(h)}'; return f'<linearGradient id="{i}" x2="0" y2="1"><stop offset="0" stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient>'+rr(x,y,w,h,0,f'url(#{i})')+grain(box(x,y,w,h))
def front(x,y,w,h,r=8): # a metal front with its light from above
    d=f'M{x+r} {y} h{w-2*r} q{r} 0 {r} {r} v{h-2*r} q0 {r} {-r} {r} h{-(w-2*r)} q{-r} 0 {-r} {-r} v{-(h-2*r)} q0 {-r} {r} {-r} z'
    return rr(x-1.5,y-1,w+3,h+4,r+1.5,'#0b0c0e')+f'<path d="{d}" fill="url(#face)"/>'+grain(d)+f'<path d="M{x+r*.6} {y+1} h{w-1.2*r}" stroke="#a4a8ae" stroke-width="1.6" opacity=".55"/><path d="M{x+r*.6} {y+h-1} h{w-1.2*r}" stroke="#000" stroke-width="1.6" opacity=".35"/>'
BP=88
def headn(): # snap, add | tempo and name | auto, map, keys, menu
    y,h=5,HH-11; o=sheet_(0,HH)+f'<path d="M0 .8 H860" stroke="#a4a8ae" stroke-width="1.6" opacity=".5"/>'+joint(HH-2)
    o+=cellw(10,y,214,h,11)+key(10,y,100,h,on=True,ico=ic('snap',35,y+25,'#e2e5ea',.62)+tx(73,y+30,16,'1/4','#e2e5ea',w=700))+key(110,y,114,h,'+ TRACK')
    o+=cellw(233,y,244,h,11)+tx(273,y+31,22,'120','#e2e5ea',w=700)+tx(273,y+46,11,'BPM',D2,w=700)+f'<path d="M314 {y+12} v{h-24}" stroke="#fff" opacity=".1" stroke-width="1.5"/>'+tx(396,y+33,16,'My Song','#a9adb3',w=700)
    o+=cellw(486,y,364,h,11)
    for i,t in enumerate(('AUTO','MAP','KEYS')): o+=key(486+i*94,y,94,h,t)
    return o+lines(809,y+h/2)
def edic(x,y,c): return f'<rect x="{x-16}" y="{y-13}" width="32" height="26" rx="5" fill="none" stroke="{c}" stroke-width="3"/><rect x="{x-11}" y="{y+1}" width="22" height="7.5" rx="1.5" fill="{c}"/>'
def barn(y,on=0,ed=False,foot=True,seam='B'): # the transport: views | run | editor, undo, redo
    h=BG-12; yy=y+6; H=1880-y if foot else BG
    o=sheet_(y,H,'#3b3e42','#2d3034')
    o+=joint(y-1) if seam=='B' else ''
    def k(x,w,n,t,a=False,op=.72): return (lit(x,yy,w,h) if a else '')+icn(n,x+w/2,yy+29,1 if a else op,.9)+tx(x+w/2,yy+62,11.5,t,'#e2e5ea' if a else D2,w=700)
    o+=cellw(8,yy,300,h,11)+cellw(316,yy,306,h,11)+cellw(630,yy,222,h,11)
    for i,(n,t) in enumerate((('song','SONG'),('mixer','MIXER'),('rack','RACK'),('samples','SAMPLES'))): o+=k(8+i*75,75,n,t,i==on)
    o+=k(316,76,'rewind','REWIND')+rr(395,yy+3,150,h-7,9,'url(#up)','stroke="#73767b"')+f'<path d="M459 {yy+22} l30 18 l-30 18 z" fill="{TC}" stroke="{TC}" stroke-width="3" stroke-linejoin="round"/>'+k(546,76,'rec','REC',op=1)+rr(568,yy+14,32,31,0,'#1a1b1e')+f'<circle cx="584" cy="{yy+29}" r="11" fill="#cf5450"/>'
    return o+(lit(630,yy,78,h) if ed else '')+edic(669,yy+28,'#e2e5ea' if ed else '#a9adb3')+tx(669,yy+62,11.5,'EDITOR','#e2e5ea' if ed else D2,w=700)+k(708,72,'undo','UNDO')+k(780,72,'redo','REDO',op=.35)
X0,PX=87.5,206.5; ROW=86
def part(x,w,t,c): return rr(x,HH+4,w,SH-6,4,'#33363b')+rr(x,HH+4,5,SH-6,2,c)+tx(x+14,HH+18.5,13.5,t,'#c9ccd2','start',700)
def glyph(k,x,y,c):
    if k=='pads': return ''.join(rr(x-16+i*11.5,y-10+j*12,9,9,2,c) for i in range(3) for j in range(2))
    if k=='keys': return f'<rect x="{x-16}" y="{y-12}" width="32" height="24" rx="4" fill="none" stroke="{c}" stroke-width="2.6"/><path d="M{x-6} {y-11} v13 M{x+5} {y-11} v13" stroke="{c}" stroke-width="5"/>'
    if k=='wave': return ''.join(f'<path d="M{x-15+i*6} {y-a} v{2*a}" stroke="{c}" stroke-width="3.2" stroke-linecap="round"/>' for i,a in enumerate((3,8,13,7,11,4)))
    return ''.join(f'<path d="M{x-12+i*8} {y+11} v{-a}" stroke="{c}" stroke-width="4.4" stroke-linecap="round"/>' for i,a in enumerate((8,20,13,17)))
def clip(x,y,w,name,c,kind,seed=1,sel=False,r=6,h=84):
    bd,hd,nt=mx(c,'#1c1e22',.66),mx(c,'#1c1e22',.08),mx(c,'#ffffff',.18); i=f'c{int(x)}_{int(y)}'
    o=rr(x,y,w,h,r,'#121316')+rr(x+1,y+1,w-2,h-2,r,bd)+f'<path d="M{x+1} {y+25} V{y+1+r} q0 {-r} {r} {-r} H{x+w-1-r} q{r} 0 {r} {r} V{y+25} z" fill="{hd}"/><path d="M{x+r} {y+1.8} H{x+w-r}" stroke="#fff" opacity=".22" stroke-width="1.3"/>'+tx(x+10,y+18.5,14.5,name,'#15161a','start',700)
    rnd=random.Random(seed); o+=f'<clipPath id="{i}">{rr(x+2,y+26,w-4,h-28,3,"#000")}</clipPath><g clip-path="url(#{i})">'
    if kind=='wave':
        n=int((w-8)/6)
        for j in range(n): a=max(1.6,(h-32)/2*amp((j+.5)/33%1)); o+=f'<path d="M{x+7+j*6} {y+(h+25)/2-a:.1f} v{2*a:.1f}" stroke="{nt}" stroke-width="3.6" stroke-linecap="round"/>'
    else:
        st=w/206*16; q=0
        while q<16*w/206:
            L=rnd.choice((1,2,3)) if kind=='keys' else .9; v=rnd.randint(0,5)
            o+=rr(x+5+q*206/16,y+33+v*8,L*206/16-3,4.4,2,nt); q+=L+rnd.choice((0,1)) if kind=='keys' else rnd.choice((1,2,2))
    return o+'</g>'+(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="none" stroke="#d9dce1" stroke-width="2.4"/>' if sel else '')
def mgrip(x,y,w,h,g=2,c=None): # a metal grip with grooves
    o=rr(x-1.5,y-1,w+3,h+3.5,5.5,'#0b0c0e')+rr(x,y,w,h,4.5,'url(#grip)')+f'<path d="M{x+4} {y+1.2} h{w-8}" stroke="#fff" opacity=".55" stroke-width="1.4"/>'
    for i in range(g): xx=x+w/2+(i-(g-1)/2)*6; o+=f'<path d="M{xx-.8} {y+h*.3} v{h*.4}" stroke="#1d1f22" stroke-width="2.2" stroke-linecap="round"/><path d="M{xx+1} {y+h*.3} v{h*.4}" stroke="#fff" opacity=".3" stroke-width="1"/>'
    return o+(rr(x+4,y+h-6,w-8,3,1.5,c) if c else '')
TR=[('Master',STL,'mix',[]),('Drums',RED_,'pads',[(0,1),(1,1),(2,1),(3,1)]),('Bass',ORA,'keys',[(0,2),(2,2)]),('Wavetable',GRN,'keys',[(0,1),(1,1),(3,1)]),('Pad',SKY,'keys',[(1,3)]),('Break 120',VIO,'wave',[(0,2),(2,1)]),('SuperSaw',YEL,'keys',[(2,2)]),('Vocal',PAL[13],'wave',[(1,1),(3,1)]),('Perc',PAL[4],'pads',[(0,1),(2,1)]),('Lead',PAL[10],'keys',[(2,2)]),('FX',PAL[7],'wave',[(3,1)]),('Choir',PAL[14],'keys',[(0,2)]),('Stab',PAL[1],'keys',[(1,1)]),('Sub',PAL[9],'keys',[(0,4)]),('Arp',PAL[5],'keys',[(2,1)]),('Noise',PAL[12],'wave',[(1,2)]),('Bells',PAL[8],'keys',[(3,1)]),('Tape',PAL[2],'wave',[(0,1)])]
def song(b,now=.63,cur=3,sel=None,grips=False):
    o=f'<clipPath id="sg{int(b)}"><rect y="{TOPH}" width="860" height="{b-TOPH}"/></clipPath>'+rr(0,0,860,b,0,'#191a1e')+f'<g clip-path="url(#sg{int(b)})">'
    for i,(n,c,k,cl) in enumerate(TR):
        y=TOPH+i*ROW
        if y>b: break
        o+=rr(X0,y,860-X0,ROW-1,0,'#26282c' if i==cur else '#1f2125')
        for j in range(16): xx=X0+j*PX/4; o+=f'<path d="M{xx:.1f} {y} v{ROW}" stroke="#0e0f12" stroke-width="{2.4 if j%4==0 else 1}" opacity="{.9 if j%4==0 else .5}"/>'
        o+=sheet_(y,ROW-2,'#4b4e53' if i==cur else '#3a3d41','#3f4246' if i==cur else '#303337',0,X0-3)+rr(0,y,7,ROW-2,0,c)+glyph(k,46,y+33,mx(c,'#ffffff',.08))+rr(18,y+66,58,7,3.5,'#141518')+rr(18,y+66,58*(.7 if i==cur else .5),7,3.5,mx(c,'#1c1e22',.35))+rr(0,y+ROW-2,860,2,0,'#101114')
        for q,(a,w) in enumerate(cl): o+=clip(X0+a*PX+1,y+1,w*PX-2,n,c,k,i*7+q,sel==(i,q))
        if sel and sel[0]==i and grips:
            a,w=cl[sel[1]]; x=X0+a*PX+1; o+=mgrip(x-1,y+26,17,58,1)+mgrip(x+w*PX-17,y+26,17,28,1)+mgrip(x+w*PX-17,y+57,17,27,1)
    nx=X0+now*PX; o+=f'<rect x="{max(X0,nx-90)}" y="{TOPH}" width="{nx-max(X0,nx-90)}" height="{b-TOPH}" fill="url(#ph)" opacity=".4"/><path d="M{nx} {TOPH} V{b}" stroke="#d9dce1" stroke-width="4"/></g>'
    o+=headn()+rr(0,HH,X0-3,TOPH-HH,0,'#2b2d31')+strip(HH,SH,X0)+tx(X0-14,HH+18,12.5,'PARTS',D2,'end',700)+tx(X0-14,HH+SH+20,12.5,'LOOP',YL,'end',800)
    for a,w,t,c in ((0,1,'INTRO',RED_),(1,2,'VERSE',GRN),(3,1,'HOOK',SKY)): o+=part(X0+a*PX+1,w*PX-4,t,c)
    return o+looprow(HH+SH,X0,PX,(0,4))+rulerow(HH+SH+LH,X0,PX,now)
def ends(y,label,c,cover=False): # S: this clip alone
    return tx(700,y+42,16,label,c,'end',700)+cellw(716,y+7,134,56,11)+tx(750,y+43,21,'S','#a9adb3',w=800)+dn(816,y+36,'#c9ccd2')
def frame(t,by,b,grid,blk,c,seam='B'): # rim, window and block: one piece, lit from above
    R=12; wt=t+FT; w0,w1=FR,860-FR; wb=by-5
    body=f'M0 {b} V{t+18} Q0 {t} 18 {t} H842 Q860 {t} 860 {t+18} V{b} z'
    w_=f'M{w0+R} {wt} H{w1-R} Q{w1} {wt} {w1} {wt+R} V{wb-R} Q{w1} {wb} {w1-R} {wb} H{w0+R} Q{w0} {wb} {w0} {wb-R} V{wt+R} Q{w0} {wt} {w0+R} {wt} z'
    e='#3b3e42' if seam!='heute' else '#33363a'
    o=rr(0,t-12,860,30,0,'#000','opacity=".4"')+f'<linearGradient id="b{c}" gradientUnits="userSpaceOnUse" x1="0" y1="{t}" x2="0" y2="{b}"><stop offset="0" stop-color="#5a5d62"/><stop offset="{10/(b-t):.4f}" stop-color="#45484d"/><stop offset="{(by-t)/(b-t):.4f}" stop-color="#43464b"/><stop offset="1" stop-color="{e}"/></linearGradient><path d="{body}" fill="url(#b{c})"/>'+grain(body)
    o+=f'<path d="M3 {t+15} Q5 {t+1.2} 19 {t+1.2} H841 Q855 {t+1.2} 857 {t+15}" fill="none" stroke="url(#hl)" stroke-width="2"/>'+rr(400,t+3.6,60,2.6,1.3,'#1c1d20')
    o+=f'<clipPath id="w{c}"><path d="{w_}"/></clipPath><g clip-path="url(#w{c})"><g transform="translate({FR} {wt}) scale({(860-2*FR)/860} 1)">{grid(wb-wt)}</g><path d="M0 {wt} H860" stroke="#000" stroke-width="9" opacity=".35"/></g><path d="{w_}" fill="none" stroke="#0b0c0e" stroke-width="2.6"/><path d="M{w0+R} {wb+2.2} H{w1-R}" stroke="url(#hl)" stroke-width="1.6" opacity=".7"/>'
    return o+blk
def nob(s): # a block's own plate is the frame's metal
    return re.sub(r'<rect x="0" y="[\d.]+" width="860" height="[\d.]+" rx="13" fill="url\(#blk\)"[^>]*/>(<path [^>]*/>)?','',s,count=1)
import re
def phone_(kind,seam='B'):
    b=1880-BG-FOOT; t=568; c=f'{kind}{seam}'
    if kind=='song': return song(b,sel=(5,0),grips=True)+barn(b)
    BL={'drums':447}.get(kind,300); by=b-BL
    if kind=='drums': bl=img('app_drums',7,1042,846,432,7,by+7,846,432,860,1880)+rr(560,by+5,290,64,0,'url(#cov)')+ends(by,'Synth Kick',AR)
    else: bl=nob(bnote(by))+ends(by,'3 notes',TC)
    g=lambda h: grid_('drums' if kind=='drums' else 'roll',h)
    return song(t+16)+frame(t,by,b,g,bl,c,seam)+barn(b,ed=True,seam=seam)
def label(x,y,h,ls,s=25):
    o=tx(x,y,31,h,Y_,'start',800)
    for i,l in enumerate(ls): o+=tx(x,y+40+i*34,s,l,'#d5d8de','start',500)
    return o
def material():
    W=1500; H=1500; o=f'<rect width="{W}" height="{H}" fill="#101114"/>'+tx(40,66,40,'Das Metall: Übergang Editor und Transport','#fff','start',800)
    old=scr('roll'); y=100
    for s,h,ls in ((old,'Heute',['Oben eine helle Linie, unten ein anderes Grau: wirkt wie zwei Materialien.']),(phone_('roll','B'),'A  Zwei Platten, eine echte Fuge',['Dasselbe Metall, dazwischen ein feiner dunkler Spalt mit Licht auf der unteren Kante.']),(phone_('roll','A'),'B  Ein einziges Stück',['Gar keine Fuge. Der Editor geht ohne Kante in den Transport über.'])):
        o+=f'<svg x="40" y="{y}" width="1420" height="330" viewBox="0 1680 860 200">{s}</svg>'+label(40,y+372,h,ls); y+=465
    return one_('52_metall',o,W,H)
def palette():
    W=1500; H=1130; o=f'<rect width="{W}" height="{H}" fill="#101114"/>'+tx(40,66,40,'16 matte Farben für Spuren und Clips','#fff','start',800)
    NM=['Rot','Koralle','Orange','Ocker','Oliv','Grün','Smaragd','Petrol','Himmel','Blau','Indigo','Violett','Magenta','Rosé','Sand','Stahl']
    for i,c in enumerate(PAL):
        x=40+i%4*360; y=110+i//4*245
        o+=f'<g transform="translate({x} {y}) scale(1.62)">'+clip(0,0,206,NM[i],c,('keys','wave','pads')[i%3],i)+'</g>'+tx(x+10,y+178,22,'',D2)
    return one_('53_farben',o,W,H)
def handles():
    W=1500; H=960; s=song(1700,sel=(5,0),grips=True); o=f'<rect width="{W}" height="{H}" fill="#101114"/>'+tx(40,66,40,'Griffe am Clip','#fff','start',800)
    old=f'<g>{song(1700,sel=(5,0))}'
    y5=TOPH+5*ROW; old+=''.join(rr(x,y5+h0,11,h,5.5,'#d9dce1')+rr(x+4.5,y5+h0+h*.3,2,h*.4,1,'#55585e') for x,h0,h in ((X0+6,24,37),(X0+2*PX+4,0,28),(X0+2*PX+4,57,28)))+'</g>'
    for y,q,h,l in ((100,old,'Heute',['Helle Pillen, die neben dem Clip schweben.']),(520,s,'Neu',['Metallgriffe mit Rille, in den Clip eingelassen. Links Anfang, rechts oben wiederholen, rechts unten Ende.','Man greift weiterhin breiter, als man sieht.'])):
        o+=f'<svg x="40" y="{y}" width="1420" height="300" viewBox="60 {TOPH+4.86*ROW:.0f} 520 110">{q}</svg>'+label(40,y+345,h,l)
    return one_('54_griffe',o,W,H)
if __name__=='__main__' and not globals().get('LIB'):
    S=[material(),explained('55_song',phone_('song'),'Song in matten Farben',[(33,'BPM oben','Tempo und Songname teilen sich eine Anzeige. Antippen öffnet das Tempo-Menü.'),(HH+14,'Parts','Kleine Schilder mit Farbkante. Sie färben das Raster nicht mehr.'),(TOPH+3*ROW+40,'Matte Farben','Wie die Schläge im Drum-Editor. Nichts leuchtet neonfarben.'),(TOPH+5*ROW+40,'Griffe aus Metall','Am gewählten Clip, mit Rille wie beim Loop.'),(1820,'Transport','Play nur grün, ohne Glow. Neu ist EDITOR: öffnet und schließt den aktuellen Editor.')]),
     explained('56_drums',phone_('drums'),'Drum-Editor',[(574,'Lichtkante','Licht von oben: in der Mitte heller, zu den Seiten weicher.'),(1327+36,'S statt Play','S spielt nur diesen Clip.'),(1772,'Feine Fuge','Editor und Transport sind dasselbe Metall (Vorschlag A).')]),
     palette(),handles()]
    json.dump(S,open('sizes.json','w'))
    for q in S:
        f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
