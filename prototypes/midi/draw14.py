# The loop is yellow with grips, frame and block are one piece of metal, every point of the owner's list. python3 draw14.py, node shoot.js.
exec(open('draw13.py').read().split("T1=568;")[0])
KA=KA[:4]
def baud(y): return block(y,TA,'CLIP','Break 120',KA,['LOAD','M','LOOP','NORM','REV','COPY','MORE'],AR)+fieldk(81+4*139.6-60,y+98,260,90,'MODE','Beats') # fades are points on the wave, not knobs
YL='#dcae4c'; LH=30; TOPH=HH+SH+LH+RU; EH=LH+RU
def looprow(y,x0,px,loop,word='LOOP'):
    a,b=x0+loop[0]*px,x0+loop[1]*px; e=min(b,880); GW=24
    o=strip(y,LH,x0)+rr(a,y+3,e-a,LH-6,7,YL,'opacity=".26"')+tx(a+GW+12,y+20.5,13.5,word,YL,'start',800)
    def grip(x): return rr(x,y+3,GW,LH-6,6,YL)+f'<path d="M{x+9} {y+10} v{LH-20} M{x+15} {y+10} v{LH-20}" stroke="#4a370f" stroke-width="2.2" stroke-linecap="round"/><path d="M{x+4} {y+4} h{GW-8}" stroke="#fff" opacity=".45"/>'
    return o+grip(a)+(grip(b-GW) if b<=862 else '')
_top=songtop
def songtop(h,wide,keys_on,now=0,loop=(1,5)):
    x0=229 if wide else 87.5; o=_top(h,wide,keys_on,now,loop); old=tx(x0-14,HH+SH+18,12.5,'LOOP',D2,'end',700); assert old in o
    return o.replace(old,tx(x0-14,HH+SH+20,12.5,'LOOP',YL,'end',800))
def grid_(kind,H): # what lies in the window, H high
    o=''
    if kind in ('roll','zu'):
        px=(860-KW)/4.05; o=edtop(0,KW,px,1.8,(0,8),'1/16')+roll(EH,H-EH,67,px,1.8,sel=(3,2,5) if kind=='roll' else (),ghost=False)
    elif kind=='audio':
        yy=EH; h=H-yy; x0=KW; ww=772; env=lambda t: min(1,t/.07,(1-t)/.1)*.86; Y=lambda v:H-20-(h-60)*v
        o=wavebg(yy,h)+edtop(0,x0,ww/4,2.12,(0,4),'1/16')+rr(0,yy,x0-3,h,0,'#202226')+wave(x0,yy+20,ww,h-40,.53,env=env)+f'<path d="M{x0} {Y(0)} Q{x0+ww*.02} {Y(.8)} {x0+ww*.07} {Y(.86)} L{x0+ww*.9} {Y(.86)} Q{x0+ww*.98} {Y(.8)} {x0+ww} {Y(0)}" fill="none" stroke="#e6e8ec" stroke-width="3"/>'+adot(x0+ww*.07,Y(.86))+adot(x0+ww*.9,Y(.86))
        for i,q in enumerate(('0 dB','-6','-12','-6','0 dB')): o+=tx(x0-12,yy+h/2+(i-2)*h*.2+5,13,q,D2,'end',700)
    else:
        o=rr(0,EH,860,H-EH,0,'#17181c')+img('app_drums',0,343,860,H-EH,0,EH,860,H-EH,860,1880)+edtop(0,132,182,2.52,(0,4),'1/16')+rr(129,EH,6,H-EH,0,'#17181c')+f'<path d="M{132+2.52*182} {EH} V{H}" stroke="#e2e5ea" stroke-width="4"/>'
    return o
def bare(s,y): # a block without a plate of its own: the frame is its plate
    old=rr(0,y,860,1880-y,13,'url(#blk)')+f'<path d="M12 {y+.7} H848" stroke="#fff" opacity=".17"/>'; assert old in s; return s.replace(old,'')
def editor(kind,t,b):
    BL={'roll':300,'audio':300,'zu':76}.get(kind,447); by=b-BL; c=f'{kind}{int(t)}'; wb=by-5
    if kind=='roll': bl=bare(bnote(by),by)+ends(by,'3 notes',TC)
    elif kind=='audio': bl=bare(baud(by),by)+ends(by,'Break 120',AR)
    elif kind=='zu': NAMES[:]=TN; bl=bare(base(by,'',''),by)+ends(by,'11 notes',TC)
    else: bl=img('app_drums',7,1042,846,432,7,by+7,846,432,860,1880)+ends(by,'Synth Kick',AR,True)
    q=(by-t)/(b-t); g=f'<linearGradient id="m{c}" gradientUnits="userSpaceOnUse" x1="0" y1="{t}" x2="0" y2="{by+447}"><stop offset="0" stop-color="#5d6166"/><stop offset=".012" stop-color="#3b3e42"/><stop offset="{(by-t)/(by+447-t):.4f}" stop-color="#383b3f"/><stop offset="1" stop-color="#282a2f"/></linearGradient>'
    R=12; w0,w1,wt=FR,860-FR,t+FT; win_=f'M{w0+R} {wt} H{w1-R} Q{w1} {wt} {w1} {wt+R} V{wb-R} Q{w1} {wb} {w1-R} {wb} H{w0+R} Q{w0} {wb} {w0} {wb-R} V{wt+R} Q{w0} {wt} {w0+R} {wt} z'
    o=rr(0,t-10,860,26,0,'#000','opacity=".35"')+g+f'<path d="M0 {b} V{t+18} Q0 {t} 18 {t} H842 Q860 {t} 860 {t+18} V{b} z" fill="url(#m{c})"/>'
    o+=f'<path d="M1 {b} V{t+20} Q1 {t+1} 19 {t+1} H841 Q859 {t+1} 859 {t+20} V{b}" fill="none" stroke="#a7abb2" stroke-width="1.6" opacity=".6"/>'+rr(400,t+3.4,60,2.4,1.2,'#1c1d20')
    o+=f'<clipPath id="w{c}"><path d="{win_}"/></clipPath><g clip-path="url(#w{c})"><g transform="translate({FR} {wt}) scale({(860-2*FR)/860} 1)">{grid_(kind,wb-wt)}</g></g><path d="{win_}" fill="none" stroke="#0c0d10" stroke-width="2.4"/><path d="M{w0+R} {wb+2} H{w1-R}" stroke="#fff" opacity=".16" stroke-width="1.4"/>'
    return o+bl
def zoom_(): # the loop and the seam, large
    W=1500; o=f'<rect width="{W}" height="1180" fill="#101114"/>'+tx(40,62,38,'Loop und Rahmen aus der Nähe','#fff','start',800)
    s=scr('zu'); o+=f'<svg x="40" y="100" width="1420" height="380" viewBox="0 560 860 230">{s}</svg><svg x="40" y="620" width="1420" height="410" viewBox="0 1628 860 248">{s}</svg>'
    o+=tag(1,330,100+42)+tag(2,1420,100+250)+tag(3,900,770)
    for i,(x,y,t) in enumerate(((40,540,'1  Gelber Loop mit Griff und Rillen zum Anfassen'),(800,540,'2  Ein Rahmen, das Raster liegt darin wie im Fenster'),(40,1090,'3  Zugeklappte Leiste und Rahmen sind ein Stück Metall, ohne Naht'))): o+=tx(x,y,27,t,'#e2e5ea','start',600)
    return one_('42_loop_und_metall',o,W,1180)
LIST=[('Gezeichnet, in den Bildern zu sehen',TC,['Lineal im Editor niedriger','Lineal im Audio-Editor niedriger','Neuer Playhead im Editor','Diagramm im Piano Roll weg','Loop sauber bis zum Rand','Editor-Panel kleiner, mehr Platz für Noten','Transportleiste schmaler','Zweite Zeile weg, keine Funktion verloren','Transport klar sortiert, nur Aktives leuchtet','Piano Roll gleich aufgebaut wie die Drums','Timeline: Wellenform mit Balken','Menü-Symbol gehört zur Kopfleiste','Fades als Punkte am Rand statt Knöpfe','Audio-Editor: leichtes Raster statt Schwarz']),
 ('Fehler, werden im Build behoben',Y_,['Hochziehen: perfekte Breite und Höhe','Doppeltipp: perfekte Höhe, Block zu','Riesige Noten beim Ziehen','Clip löschen geht wieder','Browser: Wellenform statt Strich','Audio-Editor: Licht läuft durch die Welle','Licht auch beim Slice-Antippen','Altes Slice-Panel unten weg','Ecken schneiden keine Tasten ab']),
 ('Später',D2,['GENERATE: ganz am Ende, bis dahin raus','Audio-Ablauf klarer, wenn du länger getestet hast'])]
def list_():
    W=1500; H=150+sum(80+52*len(l) for _,_,l in LIST); o=f'<rect width="{W}" height="{H}" fill="#101114"/>'+tx(40,72,42,'Deine Liste, Punkt für Punkt','#fff','start',800); y=150; n=0
    for h,c,l in LIST:
        o+=tx(40,y,32,h,c,'start',800); y+=52
        for t in l:
            n+=1; o+=rr(40,y-28,42,38,9,'#1d1f23',f'stroke="{c}" stroke-width="2"')+tx(61,y-1,22,str(n),c,w=800)+tx(104,y,29,t,'#e2e5ea','start',500); y+=52
        y+=28
    return one_('43_deine_liste',o,W,H)
_ex=explained; _tag=tag
def tag(n,x,y): return '' if x==842 else _tag(n,x,y) # only a line leads to the phone
def explained(*a): # the numbers stand beside the phone, not on it
    n,*r=_ex(*a); f=n+'.html'; t=open(f).read(); t=t.replace('M842 ','M862 '); open(f,'w').write(t); return (n,*r)
T1=568; T2=T1-PADH+FOOT
S=[zoom_(),
 explained('44_piano_roll',scr('roll'),'Piano Roll',[(T1+26,'Loop immer gelb','Mit Griffen an beiden Enden. Läuft er weiter, geht er bis zum Rand.'),(T1+300,'Raster im Metallfenster','Der Rahmen läuft ringsum und geht unten in den Block über.'),(1474+36,'Block','Kein eigenes Panel mehr, sondern der untere Teil des Gehäuses.')]),
 explained('45_zugeklappt',scr('zu'),'Block zugeklappt',[(T1+26,'Loop immer gelb','Gleiche Farbe im Song und in jedem Editor.'),(1736,'Ein Stück Metall','Rahmen und Leiste gehören zusammen, ohne Naht.')]),
 explained('46_drums',scr('drums'),'Drum-Editor',[(105,'Loop auch im Song gelb','Mit demselben Griff.'),(T1+26,'Im Editor genauso','Hier sieht man beide Griffe, links und rechts.'),(1327+36,'Block','Aus demselben Metall wie der Rahmen.')]),
 explained('47_audio',scr('audio'),'Audio-Editor',[(T1+26,'Loop immer gelb','Gleiche Griffe wie überall.'),(T1+185,'Fades als Punkte','Am Rand der Welle, dort anfassen und ziehen.'),(1474+36,'Block','Keine Fade-Knobs mehr, die Punkte auf der Welle reichen. Dort steht jetzt MODE, wie im Reiter WARP.')]),
 list_()]
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
