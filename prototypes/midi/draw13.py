import os
# The bar stays at the bottom, editors stand on it in a thin frame, playing surfaces go under it. With explanations. python3 draw13.py, node shoot.js.
exec(open('draw12.py').read().split("S=[one_('30_")[0])
FR,FT=5,9; PADH=294; FOOT=14; Y_='#f0c25a'
DEFS=DEFS.replace('</defs>','<linearGradient id="fr" x2="0" y2="1"><stop offset="0" stop-color="#6a6e74"/><stop offset=".02" stop-color="#4a4d53"/><stop offset="1" stop-color="#34373c"/></linearGradient></defs>')
def editor(kind,t,b): # one body from t to b: rim, display, block
    h=b-t-FT; W=860; o=''
    if kind=='roll':
        by=h-300; px=(860-KW)/4.05; o+=edtop(0,KW,px,1.8,(0,8),'1/16')+roll(EH,by-EH,67,px,1.8,sel=(3,2,5),ghost=False)+bnote(by)+ends(by,'3 notes',TC)
    elif kind=='zu':
        NAMES[:]=TN; by=h-76; px=(860-KW)/4.05; o+=edtop(0,KW,px,1.8,(0,8),'1/16')+roll(EH,by-EH,67,px,1.8,ghost=False)+base(by,'','')+ends(by,'11 notes',TC)
    elif kind=='audio':
        by=h-300; yy=EH; H=by-yy; x0=KW; ww=772; env=lambda t: min(1,t/.07,(1-t)/.1)*.86; Y=lambda v:by-20-(H-60)*v
        o+=f'<svg width="860" height="{by}">'+wavebg(yy,H)+'</svg>'+edtop(0,x0,ww/4,2.12,(0,4),'1/16')+rr(0,yy,x0-3,H,0,'#202226')+wave(x0,yy+20,ww,H-40,.53,env=env)+f'<path d="M{x0} {Y(0)} Q{x0+ww*.02} {Y(.8)} {x0+ww*.07} {Y(.86)} L{x0+ww*.9} {Y(.86)} Q{x0+ww*.98} {Y(.8)} {x0+ww} {Y(0)}" fill="none" stroke="#e6e8ec" stroke-width="3"/>'+adot(x0+ww*.07,Y(.86))+adot(x0+ww*.9,Y(.86))
        for i,q in enumerate(('0 dB','-6','-12','-6','0 dB')): o+=tx(x0-12,yy+H/2+(i-2)*H*.2+5,13,q,D2,'end',700)
        o+=baud(by)+ends(by,'Break 120',AR)
    else:
        by=h-447; o+=rr(0,EH,860,by-EH,0,'#17181c')+img('app_drums',0,343,860,by-EH,0,EH,860,by-EH,860,1880)+edtop(0,132,182,2.52,(0,4),'1/16')+rr(129,EH,6,by-EH,0,'#17181c')+f'<path d="M{132+2.52*182} {EH} V{by}" stroke="#e2e5ea" stroke-width="4"/>'
        o+=img('app_drums',0,1035,860,447,0,by,860,447,860,1880)+ends(by,'Synth Kick',AR,True)
    c=f'e{kind}{t}'
    return rr(0,t-10,860,26,0,'#000','opacity=".35"')+f'<path d="M0 {b} V{t+18} Q0 {t} 18 {t} H842 Q860 {t} 860 {t+18} V{b} z" fill="url(#fr)"/><path d="M1 {t+20} Q1 {t+1} 19 {t+1} H841 Q859 {t+1} 859 {t+20}" fill="none" stroke="#a7abb2" stroke-width="1.6" opacity=".75"/>'+rr(400,t+3.4,60,2.4,1.2,'#1c1d20')+f'<clipPath id="{c}"><path d="M{FR} {b} V{t+FT+11} Q{FR} {t+FT} {FR+11} {t+FT} H{860-FR-11} Q{860-FR} {t+FT} {860-FR} {t+FT+11} V{b} z"/></clipPath><g clip-path="url(#{c})"><g transform="translate({FR} {t+FT}) scale({(860-2*FR)/860} 1)">{o}</g></g><path d="M{FR} {b} V{t+FT+11} Q{FR} {t+FT} {FR+11} {t+FT} H{860-FR-11} Q{860-FR} {t+FT} {860-FR} {t+FT+11} V{b}" fill="none" stroke="#0c0d10" stroke-width="2"/>'
def scr(kind=None,under=None):
    b=1880-BG-(PADH if under else FOOT); o=''
    if kind: t=b-(1788-FOOT-568); o=songtop(t+16,False,under=='keys',now=.63)+editor(kind,t,b)
    else: o=songtop(b,True,under=='keys')
    o+=barG(b)
    if under=='keys': o+=img('app_playlist',0,1586,860,PADH,0,b+BG,860,PADH,860,1880)
    elif under=='pads': o+=img('app_drums',0,1586,860,PADH,0,b+BG,860,PADH,860,1880)
    else: o+=rr(0,b+BG,860,FOOT,0,'#232528')
    return o
def tag(n,x,y): return f'<circle cx="{x}" cy="{y}" r="25" fill="{Y_}" stroke="#1c1608" stroke-width="3"/>'+tx(x,y+9,27,str(n),'#1c1608',w=800)
def wrap(t,n):
    L=['']
    for w in t.split():
        if len(L[-1])+len(w)>n: L.append('')
        L[-1]+=(' ' if L[-1] else '')+w
    return L
def explained(name,o,title,notes): # notes: y on the phone, heading, words
    W=1500; s=f'<rect width="{W}" height="1880" fill="#101114"/><svg width="860" height="1880" viewBox="0 0 860 1880">{o}</svg>'+tx(925,62,38,title,'#fff','start',800); last=90
    for i,(y,hd,wd) in enumerate(notes):
        L=wrap(wd,37); H=54+34*len(L); yy=max(last+34,min(y-20,1860-H)); last=yy+H
        s+=f'<path d="M842 {y} H885 V{yy+18} H905" fill="none" stroke="{Y_}" stroke-width="3"/>'+tag(i+1,842,y)+tag(i+1,930,yy+18)+tx(970,yy+28,29,hd,Y_,'start',800)
        for j,l in enumerate(L): s+=tx(970,yy+68+j*34,25,l,'#d5d8de','start',500)
    return one_(name,s,W,1880)
def rule_(): # the four states as plain blocks
    W=1500; o=f'<rect width="{W}" height="1300" fill="#101114"/>'+tx(40,62,38,'Die Transportleiste bleibt unten','#fff','start',800)
    for i,(t,ed,un,w) in enumerate((('Song','','','Leiste ganz unten. Der Song hat allen Platz.'),('Song + Klaviatur','','KLAVIATUR','Nur Spielflächen kommen unter die Leiste und schieben sie hoch.'),('Editor offen','EDITOR','','Der Editor steht auf der Leiste. Sie bewegt sich nicht.'),('Editor + Pads','EDITOR','PADS','Beides: Editor darüber, Pads darunter. Nur der Song wird kleiner.'))):
        x=40+i*365; w_=325; y0=110; H=710; ub=130 if un else 0; by=y0+H-ub-46
        o+=rr(x,y0,w_,H,22,'#1d1f23','stroke="#4a4d53" stroke-width="3"')+tx(x+w_/2,y0+44,24,'KOPFLEISTE','#8f9297',w=700)+f'<path d="M{x} {y0+66} h{w_}" stroke="#4a4d53" stroke-width="2"/>'
        e=by-(400 if ed else 0); o+=tx(x+w_/2,(y0+66+e)/2+9,26,'SONG','#c9ccd2',w=700)
        if ed: o+=rr(x+3,e,w_-6,400,14,'#33363b','stroke="#a7abb2" stroke-width="3"')+tx(x+w_/2,e+208,28,'EDITOR','#e2e5ea',w=800)
        o+=rr(x+3,by,w_-6,46,0,Y_)+tx(x+w_/2,by+32,23,'TRANSPORT','#1c1608',w=800)
        if un: o+=tx(x+w_/2,by+46+ub/2+9,26,un,TC,w=800)
        o+=tx(x+w_/2,874,29,t,Y_,w=800)
        for j,l in enumerate(wrap(w,22)): o+=tx(x+w_/2,920+j*35,25,l,'#d5d8de',w=500)
    return one_('34_regel',o.replace('height="1300"','height="1090"'),W,1090)
T1=568; T2=T1-PADH+FOOT
S=[rule_(),
 explained('35_drums',scr('drums'),'Drum-Editor',[(33,'Kopfleiste','In jedem Bildschirm gleich: Magnet, + TRACK, AUTO, MAP, KEYS, Menü.'),(330,'Der Song bleibt sichtbar','Er bekommt, was übrig ist. Das Raster unten wird nicht gestaucht.'),(T1+6,'Dünner Metallrahmen','Ein Gehäuse um den ganzen Editor, oben sauber mit runden Ecken. Hier anfassen und ziehen.'),(T1+50,'Loop, dann Lineal','Zwei schmale Zeilen, gleiche Reihenfolge wie im Song.'),(1327+36,'Reiter, Anhören, Schließen','Abspieltaste = nur dieser Clip. Pfeil = Editor zu. Tipp auf den offenen Reiter klappt den Block ein.'),(1820,'Transport, fest unten','Rutscht beim Öffnen nicht mehr nach oben.')]),
 explained('36_drums_pads',scr('drums','pads'),'Drum-Editor mit Pads',[(T2+6,'Editor rückt als Ganzes hoch','Rahmen, Raster und Block behalten ihre Höhe. Nur der Song wird kleiner.'),(1535,'Transport','Sitzt immer zwischen Bearbeiten (oben) und Spielen (unten).'),(1740,'Spielfläche','Pads oder Klaviatur. KEYS oben zeigt oder versteckt sie, oder du ziehst an der Leiste.')]),
 explained('37_piano_roll',scr('roll'),'Piano Roll',[(T1+6,'Gleicher Rahmen','Gleiche Höhe wie bei den Drums, damit beim Wechseln nichts springt.'),(T1+40,'Magnet des Clips','Links neben Loop und Lineal, in jedem Editor an derselben Stelle.'),(1474+36,'Reiter','NOTE = Klang, GROOVE = Timing, VALUES = Einzelheiten.'),(1474+148,'Sechs Knobs','Laut, Pan, Pitch, Länge, Shift, Human. Reihenfolge wie bei den Drums.'),(1820,'Transport, fest unten','Genau dieselbe Stelle wie im Song.')]),
 explained('38_audio',scr('audio'),'Audio-Editor',[(T1+6,'Gleicher Rahmen','Kein schwarzer Hintergrund mehr, dafür ein leichtes Raster.'),(T1+200,'Fades als Punkte','Sie warten am Rand der Welle. Beim Spielen läuft Licht durch die Balken.'),(1474+36,'Reiter','CLIP = Klang, WARP = Timing, SLICE = Einzelheiten.'),(1820,'Transport, fest unten','Genau dieselbe Stelle wie im Song.')]),
 explained('39_playlist',scr(None,'keys'),'Song mit Klaviatur',[(33,'Kopfleiste','KEYS leuchtet, weil die Klaviatur offen ist. Halten öffnet ihre Einstellungen.'),(105,'Parts, Loop, Lineal','Drei schmale Zeilen. Der Loop läuft bis zum Rand.'),(1535,'Transport hochgeschoben','Nur weil darunter gespielt wird. Klaviatur weg = Leiste ganz unten.')])]
def before_after():
    W=2360; o=f'<rect width="{W}" height="1980" fill="#101114"/>'+tx(434,52,38,'Heute (dein Screenshot)','#fff',w=800)+tx(1926,52,38,'Neu','#fff',w=800)
    o+=f'<svg x="0" y="90" width="868" height="1880" viewBox="0 0 868 1880">{img("heute_handy",0,0,868,1880,0,0,868,1880,868,1880)}</svg><svg x="1496" y="90" width="860" height="1880" viewBox="0 0 860 1880">{scr("roll")}</svg>'
    P=[(60,33,'Kopf','Ein Kasten links, Menü als Fremdkörper rechts. Neu: eine Leiste, alles in Mulden.'),(530,1840,'Transport','Zwei Zeilen, 13 % der Höhe, mitten im Bild. Neu: eine Zeile, 5 %, fest unten.'),(715,T1+40,'Loop und Lineal','7 % der Höhe, mit altem Playhead. Neu: 3 %, neuer Playhead.'),(1465,T1+300,'Noten','Bekommen heute 30 %. Neu: 45 %, und der Song zeigt vier Spuren statt zwei.'),(1500,1510,'Block','28 % der Höhe, mit Diagramm. Neu: 16 %, ohne Diagramm.')]
    P[3]=(1100,)+P[3][1:]; P=[P[0],P[2],P[3],P[4],P[1]]
    for i,(a,b,hd,wd) in enumerate(P):
        yy=150+i*365; L=wrap(wd,30)
        for y,x in ((a,868),(b,1492)): o+=tag(i+1,x,y+90)
        o+=rr(905,yy-30,555,60+36*len(L)+36,14,'#1d1f23','stroke="#4a4d53" stroke-width="2"')+tx(930,yy+14,31,f'{i+1}  {hd}',Y_,'start',800)
        for j,l in enumerate(L): o+=tx(930,yy+56+j*36,26,l,'#d5d8de','start',500)
    return one_('40_vorher_nachher',o,W,1980)
S=([before_after()] if os.path.exists('img/heute_handy.png') else [])+[explained('41_doppeltipp',scr('zu'),'Nach dem Doppeltipp',[(T1+6,'Immer dieselbe Höhe','Der Editor rastet hier ein, beim Doppeltipp und beim Hochziehen. Kein Springen.'),(T1+330,'Noten passend gezoomt','Der ganze Clip passt in der Breite, alle Noten in der Höhe. Keine Riesen-Noten.'),(1788-FOOT-62,'Block ist zu','Ein Tipp auf einen Reiter klappt ihn auf.'),])]+S
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
