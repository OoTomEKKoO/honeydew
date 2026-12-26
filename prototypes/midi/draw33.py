# Sheets 85 to 87: the browser, how things push each other, the sixteen colours. python3 draw33.py, node shoot.js.
exec(open('draw29.py').read())
t=GRAPH; G=PAL['green']; BOT=1776
def wav(x,y,w,h,c,seed,p=1,step=3.6):
    random.seed(seed); d=random.uniform(2,9); n=int(w/step)
    return ''.join(ln(x+k*step,y-a,x+k*step,y+a,c if k/n<p else mx(c,t.w,.55),step*.62) for k in range(n) for a in [max(1,h/2*math.exp(-k/n*d)*(.35+.65*random.random()) if seed%3 else h/2*(.25+.75*random.random())*(1 if (k*8//n)%2==0 else .5)*(1-k/n*.4))])
def bhead(y,title,sub,sel=False): # title row with the keys, search and tags: one plate
    o=well(t,14,y+24,56,54,8)+f'<path d="M47 {y+39} L36 {y+51} L47 {y+63}" stroke="{t.g(.85)}" stroke-width="4" fill="none"/>'+tx(86,y+48,20,title,t.i(.95),'start',700)+tx(86,y+71,13.5,sub,t.i(.6),'start')
    o+=well(t,452,y+24,394,54,8)
    for k in range(5): 
        x=452+k*78.8+39; c=t.g(.8)
        if k: o+=rr(x-39.5,y+34,1.5,34,0,'#fff','opacity=".08"')
        yy=y+51
        o+=[f'<rect x="{x-12}" y="{yy-12}" width="24" height="24" rx="5" fill="none" stroke="{c}" stroke-width="2.6"/><path d="M{x-6} {yy} l5 5 l8 -10" stroke="{c}" stroke-width="2.6" fill="none"/>',ln(x-6,yy-12,x-6,yy+12,c,2.6)+f'<path d="M{x-11} {yy+7} l5 6 l5 -6 M{x+2} {yy-7} l5 -6 l5 6" stroke="{c}" stroke-width="2.6" fill="none"/>'+ln(x+7,yy-12,x+7,yy+12,c,2.6),f'<path d="M{x-14} {yy+10} v-20 h9 l3 4 h15 v16z" fill="none" stroke="{c}" stroke-width="2.600"/>'+ln(x-4,yy+3,x+5,yy+3,c,2.4)+ln(x+.5,yy-2,x+.5,yy+8,c,2.4),''.join(f'<circle cx="{x-9+j*9}" cy="{yy}" r="2.600" fill="{c}"/>' for j in range(3)),chev(x,yy,c)][k]
    return o
def filt(y,tags,on=0):
    o=well(t,14,y,330,54,8)+f'<circle cx="38" cy="{y+25}" r="8" fill="none" stroke="{t.g(.6)}" stroke-width="2.6"/>'+ln(44,y+31,50,y+37,t.g(.6),2.6)+tx(64,y+33,16,'Search',t.g(.5),'start')+well(t,354,y,492,54,8); w=492/len(tags)
    for k,n in enumerate(tags):
        if k==on: o+=cap(t,356+k*w,y+2,w-4,50)
        o+=tx(354+k*w+w/2,y+33,14,n,capink(t,G) if k==on else t.g(.72))
    return o
SN=['Kick Deep 01','Kick Deep 02','Kick Punch','Kick Round','Kick Dust','Kick Tape','Kick Sub','Kick Click','Kick Room','Kick Soft','Kick Lo-Fi','Kick Hard','Kick Long','Kick Short','Kick Vinyl','Kick Wood']
PH=196
def rows(a,b,sel,off=0): # the trough of sounds from a to b: rows slide under both edges of the housing
    i=u(); o=well(t,14,a,832,b-a,10)+f'<clipPath id="{i}"><rect x="14" y="{a}" width="832" height="{b-a}" rx="10"/></clipPath><g clip-path="url(#{i})">'
    for k,n in enumerate(SN):
        y=a+4+k*86-off
        if y>b or y<a-90: continue
        s=k==sel; c=G if s else mx(t.w,t.li,.42)
        if s: o+=cap(t,18,y+2,824,82,8)
        elif k+1!=sel and k<len(SN)-1: o+=rr(28,y+85,804,1.4,0,'#fff','opacity=".07"')+rr(28,y+83.600,804,1.4,0,'#000','opacity=".5"')
        o+=well(t,26,y+12,62,62,8) if s else ''
        o+=play(59,y+43,12,PLAY if s else t.g(.5))
        o+=tx(108,y+38,17,n,t.i(.97) if s else t.g(.9),'start',700)+tx(108,y+62,13,f'0:0{1+k%3}   C   WAV',t.i(.65) if s else t.g(.5),'start')
        o+=well(t,336,y+12,424,62,6) if s else ''
        o+=wav(346,y+43,404,46,mx(G,W_,.1) if s else mx(t.w,t.li,.38),k+3,.4 if s else 1)
        o+=f'<path d="M800 {y+31} l4 8 9 1 -6.500 6 1.700 9 -8.200 -4.500 -8.200 4.500 1.700 -9 -6.500 -6 9 -1z" fill="{LOOP if k in(0,3) else "none"}" stroke="{LOOP if k in(0,3) else t.i(.55) if s else t.g(.4)}" stroke-width="2"/>'
    return o+'</g>'
def player(y,b,name='Kick Punch'): # stands on the transport, one plate with the housing: no shadow at the sides, only a joint
    o=metal(t,0,y,860,b-y,.05,-.1)+joint(t,0,y,860)
    o+=well(t,14,y+18,612,92,8)+wav(24,y+64,592,74,mx(G,W_,.1),5,.4,4)+ln(262,y+24,262,y+104,'#e6e8ec',2.5)
    o+=well(t,640,y+18,206,92,8)+cap(t,643,y+21,200,86)+play(743,y+64,19)
    o+=tx(20,y+150,18,name,t.i(.95),'start',700)+tx(20,y+174,13,'0:03   C   44.1 kHz',t.i(.6),'start')
    o+=well(t,300,y+126,546,52,8); w=546/4
    for k,n in enumerate(('AUTO PLAY','LOOP','TO TRACK','LOAD')):
        if k==0: o+=cap(t,302,y+128,w-4,48)
        o+=tx(300+k*w+w/2,y+158,14,n,capink(t,G) if k==0 else t.g(.75))
    return o
def shelf(x,y,w,h,name,sub,c): # a drawer
    o=front(t,x,y,w,h,8,.13,-.04)+rr(x+14,y+h/2-20,6,40,3,mx(c,K_,.08))+tx(x+36,y+h/2-3,20,name,t.i(.95),'start',700)+tx(x+36,y+h/2+21,13.5,sub,t.i(.6),'start')
    return o+well(t,x+w-196,y+h/2-17,164,34,17)+gr(x+w-190,y+h/2-6,152,18,9,t.sh(.36),t.sh(-.1))+sheen(x+w-182,y+h/2-6,136,.5)
def start(y):
    o=house(t,y)+bhead(y,'SOUNDS','4 sources')+filt(y+90,['ALL','DRUMS','BASS','KEYS','VOCAL'])
    z=y+164; o+=well(t,14,z,832,BOT-z-14,10)+tx(34,z+34,13,'FAVOURITE FOLDERS',t.g(.55),'start',700)
    for k,(n,s) in enumerate((('Kicks','42 sounds'),('My Vocals','18 sounds'),('808','31 sounds'),('Loops 120','25 sounds'))):
        x=26+k%2*408; q=z+50+k//2*88; o+=front(t,x,q,398,76,6,.1,-.04)+tx(x+20,q+33,17,n,t.i(.95),'start',700)+tx(x+20,q+56,13,s,t.i(.6),'start')+f'<path d="M{x+358} {q+30} l4 8 9 1 -6.500 6 1.700 9 -8.200 -4.500 -8.200 4.500 1.700 -9 -6.500 -6 9 -1z" fill="{LOOP}"/>'
    q=z+246; o+=tx(34,q,13,'LIBRARY',t.g(.55),'start',700)
    for k,(n,s,c) in enumerate((('FACTORY','28 folders, 3 100 sounds',PAL['green']),('MY SOUNDS','6 folders, 143 sounds',PAL['sky']),('RECORDINGS','12 takes',PAL['red']),('PHONE','Files on this phone',PAL['steel']))): o+=shelf(26,q+16+k*108,808,98,n,s,c)
    return o
def folder(y,off=0,sel=2,b=BOT): 
    a=y+164; p=max(b-PH,a+14)
    return house(t,y,b)+bhead(y,'KICKS','Factory   42 sounds')+filt(y+90,['ALL','DEEP','PUNCH','LO-FI','808'],0)+rows(a,p-12,sel,off)+player(p,b)
if __name__=='__main__':
    w=600; H=int(1880*w/860); HD=song(t)+head(t); Bb=bar(t,('SAMPLES',))
    o=tx(40,62,38,'Browser: Tasten im Kopf, Player ganz unten','#fff','start',800)
    for k,(s,h,l) in enumerate(((HD+start(560)+Bb,'Startseite',['Schubladen kleiner, dafür passt alles ohne','Scrollen ins Bild. Die unteren Tasten sind weg.']),(HD+folder(560,0)+Bb,'In einem Ordner',['Auswahl, Sortieren, Neuer Ordner und Menü sitzen','im Kopf. Der Player steht direkt auf der Leiste.']),(metal(t,0,0,860,1880)+head(t)+folder(70,130,4).replace('Kick Punch</text><text x="20.0"','Kick Dust</text><text x="20.0"')+Bb,'Beim Scrollen',['Sounds fahren oben und unten sauber unter die Kante.','Kein Schatten am Rand, Trennrillen gleichmäßig.']))): x=40+k*(w+34); o+=phone(s,x,96,w)+cap_(x,96+H+44,h,l)
    sheet('85_browser',40+3*(w+34)+6,96+H+135,o)
    # moving
    w=440; H=int(1880*w/860); o=tx(40,62,38,'So bewegt es sich beim Kleinerziehen und Schließen','#fff','start',800)
    def closing(y): # the whole housing sinks behind the transport as one block
        i=u(); return f'<clipPath id="{i}"><rect width="860" height="{BOT}"/></clipPath><g clip-path="url(#{i})"><g transform="translate(0 {y-1180})">{folder(1180)}</g></g>'
    for k,(s,h,l) in enumerate(((folder(560),'1  Offen',['Wellen sind schon vorher geladen,','nichts springt mehr nach.']),(folder(900),'2  Kleiner gezogen',['Nur die Mulde wird kürzer.','Player bleibt unten stehen.']),(folder(1180),'3  Kleinste Höhe',['Ab hier wird nichts mehr','zusammengeschoben.']),(closing(1500),'4  Schließen',['Alles sinkt als ein Stück hinter','die Leiste. Nichts überlappt.']))): x=40+k*(w+34); o+=phone(HD+s+Bb,x,96,w)+cap_(x,96+H+44,h,l)
    sheet('86_bewegung',40+4*(w+34)+6,96+H+135,o)
    # colours
    N=['RED','CORAL','ORANGE','OCHRE','OLIVE','GRASS','GREEN','TEAL','SKY','BLUE','INDIGO','VIOLET','MAGENTA','ROSE','SAND','STEEL']
    o=tx(40,62,38,'Eine Farbauswahl für die ganze App: 16 matte Farben','#fff','start',800)
    def pick(y):
        o=house(t,y)+tx(24,y+60,20,'COLOUR',t.i(.95),'start',700)+tx(130,y+60,15,'Wavetable',mx(G,t.im,.15),'start')+well(t,752,y+28,94,46,7)+chev(799,y+51,t.g(.85))+well(t,14,y+92,832,388,10)
        for k,c in enumerate(PAL.values()):
            x=22+k%4*206; q=y+100+k//4*94; o+=rr(x,q,198,86,6,'#000','opacity=".5"')+gr(x+2,q+2,194,82,5,mx(c,W_,.07),mx(c,K_,.1))+surf(t,x+2,q+2,194,82,5)+tx(x+99,q+49,15,N[k],'#121316',w=700)
            if k==6: o+=f'<rect x="{x-1}" y="{q-1}" width="200" height="88" rx="8" fill="none" stroke="#eceef1" stroke-width="4"/>'
        q=y+500; o+=tx(24,q+22,14,'TONE',t.i(.65),'start',700)+well(t,120,q-8,726,50,8)
        for k in range(7): o+=rr(125+k*102.7,q-3,99,40,5,mx(G,W_ if k>3 else K_,abs(k-3)*.11))+(f'<rect x="{125+k*102.7}" y="{q-3}" width="99" height="40" rx="5" fill="none" stroke="#eceef1" stroke-width="3.500"/>' if k==3 else '')
        return o
    w=600; H=int(1880*w/860); o+=phone(HD+pick(1205)+bar(t,('SONG',)),40,96,w)
    x=690; o+=cap_(x,130,'Überall dieselbe Palette',['Spuren, Clips, Parts, Mixer, Drums und Module.','Die alten Neonfarben verschwinden aus jeder Auswahl.','Bestehende Songs bekommen die nächste matte Farbe.'])
    for k,(n,c) in enumerate(zip(N,PAL.values())):
        y=300+k*66; o+=rr(x,y,150,52,6,c)+tx(x+170,y+33,20,n.title(),'#d5d8de','start')
        for j in range(5): o+=rr(x+300+j*62,y,56,52,5,mx(c,W_ if j>2 else K_,(j-2)*.14 if j>2 else (2-j)*.16))
    o+=tx(x+300,285,17,'Abstufungen, z. B. für Drum-Sounds','#a9adb3','start',500)
    sheet('87_farben',1330,96+H+30,o)
    json.dump(S,open('sizes.json','w'))
