# Sheets 92 and 93: browser and theme editor, second round. python3 draw37.py, node shoot.js.
exec(open('draw35.py').read())
t=G_; G=PAL['green']; YC=[int(LOOP[1:3],16)]
TAG=[('KICK','red'),('SNARE','orange'),('CLAP','coral'),('HAT','ochre'),('CYMBAL','sand'),('TOM','rose'),('PERC','magenta'),('808','violet')]
SN=[('Kick Deep 01','red'),('Snare Tight','orange'),('Hat Closed 3','ochre'),('Kick Punch','red'),('Vocal Chop','sky'),('Perc Wood','magenta'),('Clap Room','coral'),('Hat Open Long','ochre'),('808 Long','violet'),('Snare Rim','orange'),('Bass Growl','grass'),('Kick Dust','red'),('Pad Warm','blue'),('Tom Low','rose'),('Cymbal Ride','sand'),('Kick Tape','red')]
ALLT={**{n.title():c for n,c in TAG},'Vocal':'sky','Bass':'grass','Pad':'blue'}
def star(x,y,on,c): return f'<path transform="translate({x} {y})" d="M0 -13 l4 8.500 9.300 1 -7 6.300 2 9.200 -8.300 -4.700 -8.300 4.700 2 -9.200 -7 -6.300 9.300 -1z" fill="{LOOP if on else "none"}" stroke="{LOOP if on else c}" stroke-width="2"/>'
def wav(x,y,w,h,c,seed,p=1,step=4):
    random.seed(seed); d=random.uniform(2,7); n=int(w/step); hits=seed%3==0
    return ''.join(ln(x+k*step,y-a,x+k*step,y+a,c if k/n<p else mx(c,t.w,.5),step*.62) for k in range(n) for a in [max(1,h/2*(math.exp(-((k*4/n)%1)*4) if hits else math.exp(-k/n*d))*(.4+.6*random.random()))])
def bhead(y,title,sub,back=True):
    o=''; x=24
    if back: o+=well(t,14,y+22,56,54,8)+f'<path d="M47 {y+37} L36 {y+49} L47 {y+61}" stroke="{t.g(.85)}" stroke-width="4" fill="none"/>'; x=84
    o+=tx(x,y+46,19,title,t.i(.95),'start',700)+tx(x,y+69,13.5,sub,t.i(.6),'start')+well(t,374,y+22,472,54,8)
    for k in range(6):
        x=374+k*78.6+39; c=t.g(.8); yy=y+49
        if k: o+=rr(x-39.5,y+33,1.5,32,0,'#fff','opacity=".08"')
        o+=[f'<circle cx="{x-2}" cy="{yy-2}" r="9" fill="none" stroke="{c}" stroke-width="2.800"/>'+ln(x+5,yy+5,x+12,yy+12,c,3),f'<rect x="{x-12}" y="{yy-12}" width="24" height="24" rx="5" fill="none" stroke="{c}" stroke-width="2.6"/><path d="M{x-6} {yy} l5 5 l8 -10" stroke="{c}" stroke-width="2.6" fill="none"/>',ln(x-6,yy-12,x-6,yy+12,c,2.6)+f'<path d="M{x-11} {yy+7} l5 6 l5 -6 M{x+2} {yy-7} l5 -6 l5 6" stroke="{c}" stroke-width="2.6" fill="none"/>'+ln(x+7,yy-12,x+7,yy+12,c,2.6),f'<path d="M{x-14} {yy+10} v-20 h9 l3 4 h15 v16z" fill="none" stroke="{c}" stroke-width="2.6"/>'+ln(x-4,yy+3,x+5,yy+3,c,2.4)+ln(x+.5,yy-2,x+.5,yy+8,c,2.4),''.join(f'<circle cx="{x-9+j*9}" cy="{yy}" r="2.6" fill="{c}"/>' for j in range(3)),chev(x,yy,c)][k]
    return o
def tags(y,on=()):
    o=well(t,14,y,832,56,8); w=828/8
    for k,(n,c) in enumerate(TAG):
        x=16+k*w; C=mx(PAL[c],W_,.06)
        if n in on: o+=cap(t,x,y+2,w-3,52)
        o+=tx(x+w/2-1,y+31,14.5,n,capink(t,PAL[c]) if n in on else t.g(.82),w=700)+rr(x+w/2-16,y+41,31,3.5,1.7,C if n in on else mx(C,t.w,.25))
    return o
def rows(a,b,sel,off=0,only=None):
    L=[(i,n,c) for i,(n,c) in enumerate(SN) if not only or n.split()[0].upper() in only]; i=u()
    o=well(t,14,a,832,b-a,10)+f'<clipPath id="{i}"><rect x="14" y="{a}" width="832" height="{b-a}" rx="10"/></clipPath><g clip-path="url(#{i})">'
    for k,(j,n,c) in enumerate(L):
        y=a+4+k*80-off; C=mx(PAL[c],W_,.06); s=k==sel
        if y>b or y<a-84: continue
        if s: o+=cap(t,18,y+2,824,76,8)+well(t,26,y+9,252,62,6)
        elif k+1!=sel and k<len(L)-1: o+=rr(28,y+78.5,804,1.4,0,'#000','opacity=".5"')+rr(28,y+80,804,1.4,0,'#fff','opacity=".07"')
        o+=wav(36,y+40,234,48,C,j+3,.45 if s else 1)
        o+=tx(300,y+36,18,n,t.i(.97) if s else t.g(.92),'start',700)+tx(300,y+60,13,f'0.{31+j*7%60:02d} s    '+('C' if j%2 else '120 BPM'),t.i(.65) if s else t.g(.5),'start')
        o+=tx(740,y+46,14,n.split()[0],capink(t,PAL[c]) if s else mx(PAL[c],W_,.12),'end',700)+star(800,y+40,j in(0,4,8),t.i(.55) if s else t.g(.4))
    return o+'</g>'
def player(y,b,n,c,seed):
    o=metal(t,0,y,860,b-y,.03,-.07)+joint(t,0,y,860)+well(t,14,y+14,680,96,8)+wav(26,y+72,656,58,mx(PAL[c],W_,.06),seed,.45,4.2)+ln(320,y+42,320,y+104,'#e6e8ec',2.5)
    return o+tx(26,y+34,14,n,t.g(.92),'start',700)+tx(682,y+34,13,'0:00.4',t.g(.6),'end')+well(t,706,y+14,140,96,8)+cap(t,709,y+17,134,90)+play(777,y+62,19)
PH=124
def folder(y,sel=3,off=0,on=(),b=BOT):
    L=[(n,c,i) for i,(n,c) in enumerate(SN) if not on or n.split()[0].upper() in on][sel]
    return house(t,y,b)+bhead(y,'GARAGE DRUMS','My Samples')+tags(y+88,on)+rows(y+156,b-PH-12,sel,off,on)+player(b-PH,b,L[0],L[1],L[2]+3)
def drawer(x,y,w,h,n,s,c):
    return front(t,x,y,w,h,8,.13,-.03)+tx(x+w/2,y+38,19,n,t.i(.96),w=700)+tx(x+w/2,y+61,13.5,s,t.i(.6))+rr(x+w/2-15,y+70,30,3.5,1.7,PAL[c])+well(t,x+w/2-62,y+h-34,124,20,10)+gr(x+w/2-57,y+h-27,114,10,5,t.sh(.34),t.sh(-.05))
FV=[('Garage Drums','10 sounds'),('Vocals','18 sounds'),('Bass One Shots','31 sounds'),('Loops 120','25 sounds'),('Foley','44 sounds')]
def startp(y):
    o=house(t,y)+bhead(y,'SAMPLES','for Kick',False)+tags(y+88); z=y+158
    o+=well(t,14,z,832,152,10)
    for k,(n,s,c) in enumerate((('FACTORY','28 folders','green'),('MY SAMPLES','4 folders','sky'),('RECORDINGS','12 takes','red'))): o+=drawer(22+k*273.5,z+8,269,136,n,s,c)
    z+=166; o+=tx(24,z+18,13.5,'FAVOURITES',t.i(.6),'start',700); a=z+30; b=BOT-14; i=u(); o+=well(t,14,a,832,b-a,10)+f'<clipPath id="{i}"><rect x="14" y="{a}" width="832" height="{b-a}" rx="10"/></clipPath><g clip-path="url(#{i})">'
    for k,(n,s) in enumerate(FV+[('Phone','Files on this phone')]*(b-a>500)):
        q=a+8+k*76
        if q<b: o+=front(t,22,q,816,68,6,.11,-.02)+tx(44,q+42,18,n,t.i(.95),'start',700)+tx(740,q+41,13.5,s,t.i(.6),'end')+(star(776,q+34,True,LOOP) if n!='Phone' else '')+f'<path d="M808 {q+25} l9 9 l-9 9" stroke="{t.i(.7)}" stroke-width="3" fill="none"/>'
    return o+'</g>'
HD=song(t)+head(t); Bb=bar(t,('SAMPLES',)); w=600; H=int(1880*w/860)
o=tx(40,62,38,'Browser: drei Schubladen, Farbfilter, Welle links','#fff','start',800)
for k,(s,h,l) in enumerate(((startp(BOT-H1),'Startseite',['Wieder drei Schubladen nebeneinander, etwas','kleiner. Darunter deine Lieblingsordner.']),(folder(BOT-H1,1),'Ordner, Standardhöhe',['Welle links in ihrer Farbe, rechts Name, Art','und Stern. Player ganz unten auf der Leiste.']),(folder(68,2,0,('KICK','HAT')),'Ganz hoch, gefiltert',['Kick, Snare, Hat usw. im Gehäuse, seitlich','wischen für mehr. Mehrere gehen zusammen.']))): x=40+k*(w+34); o+=phone(HD+s+Bb,x,96,w)+cap_(x,96+H+44,h,l)
sheet('92_browser',40+3*(w+34)+6,96+H+135,o)

# ---- the theme editor: four pages under one preview
def lab(t,y,n,v=''): return tx(26,y,15,n,t.i(.7),'start',700)+tx(834,y,15,v,t.i(.95),'end')
def ring(x,y,w,h): return f'<rect x="{x-2}" y="{y-2}" width="{w+4}" height="{h+4}" rx="10" fill="none" stroke="#eceef1" stroke-width="4"/>'
def chip(t,q,x,y,w,h,sel): return well(t,x,y,w,h,8)+metal(q,x+4,y+4,w-8,h-8,.08,-.08,5)+sheen(x+9,y+4,w-18,.4)+(ring(x,y,w,h) if sel else '')
def seg(t,y,ns,on,h=60,x0=20,W=820):
    w=(W-6)/len(ns); o=well(t,x0,y,W,h,9)
    for k,n in enumerate(ns): o+=(cap(t,x0+3+k*w,y+3,w,h-6) if k==on else '')+tx(x0+3+k*w+w/2,y+h/2+5,14.5,n,capink(t,G) if k==on else t.g(.75),w=700)
    return o
def sld(t,y,n,v,txt): return tx(26,y+5,14.5,n,t.i(.75),'start')+well(t,250,y-7,490,14,7)+rr(253,y-4,484*v,8,4,mx(G,t.w,.15))+rr(250+490*v-15,y-22,30,46,5,'#000','opacity=".4"')+gr(250+490*v-14,y-25,28,46,4,t.sh(.42),t.sh(.05))+ln(250+490*v,y-19,250+490*v,y+15,mx(G,W_,.2),3)+tx(834,y+5,14.5,txt,t.i(.9),'end')
MET=['#212326','#2f333a','#3a3d42','#6c7076','#a3a6aa','#cfd0cf','#c9c1ae','#ab9d86','#463c35','#4c3135','#3c4640','#3b4553']
def frame(t,nm,pg):
    o=metal(t,0,0,860,1880,.03,-.09)+metal(t.b,0,0,860,92,.05,-.05)+joint(t,0,92,860)+well(t.b,14,18,62,54,9)+f'<path d="M50 32 L38 45 L50 58" stroke="{t.g(.85)}" stroke-width="4" fill="none"/>'+tx(96,54,24,nm,t.b.i(.97),'start',700)
    o+=well(t.b,540,18,306,54,9)+cap(t.b,716,21,127,48)+tx(628,51,15,'SURPRISE ME',t.g(.8),w=700)+tx(780,51,15,'SAVE',capink(t.b,G),w=700)
    o+=well(t,14,108,832,560,10)+f'<svg x="18" y="112" width="824" height="552" viewBox="0 {1880-576-650} 860 576">{song(t)}{head(t)}</svg>'
    o+=f'<svg x="18" y="112" width="824" height="552" viewBox="0 1064 860 576" preserveAspectRatio="xMidYMin slice">{song(t)}{mixer(t,BOT-H1,1776)}</svg>'
    return o+seg(t,686,['HOUSING','CONTROLS','DISPLAYS','COLOURS'],pg,66)
def opts(t,y,cells,sel,h=74): # small samples of the thing itself
    n=len(cells); w=(820-10*(n-1))/n; o=''
    for k,(lbl,f) in enumerate(cells):
        x=20+k*(w+10); o+=well(t,x,y,w,h,8)+f(x+w/2,y+h/2)+tx(x+w/2,y+h+24,13.5,lbl,t.i(.95 if k==sel else .65))+(ring(x,y,w,h) if k==sel else '')
    return o
def p_house(t,mi,bi,fi):
    y=790; o=lab(t,y,'METAL')
    for k,m in enumerate(MET): o+=chip(t,T2('',m,t.fin),20+k%6*138.4,y+14+k//6*80,128,70,k==mi)
    y=986; o+=lab(t,y,'HEAD AND TRANSPORT BAR')+seg(t,y+14,['SAME','DARKER','DARK','LIGHTER'],bi)
    y=1098; o+=lab(t,y,'FINISH')+seg(t,y+14,['MATT','SATIN','FINE BRUSHED'],fi)
    y=1210; o+=lab(t,y,'EDGES')+seg(t,y+14,['FINE','MASSIVE','ROUND'],1)
    return o+sld(t,1330,'BRIGHTNESS',.5,'0 %')+sld(t,1394,'WARMTH',.5,'0 %')+sld(t,1458,'CONTRAST',.6,'+10 %')+sld(t,1522,'LIGHT ON EDGES',.45,'45 %')+tx(430,1610,15,'Text and marks adjust themselves to stay readable.',t.i(.55),w=500)
KNB=[('Dark','#2a2c30'),('Metal','#8d9196'),('Ivory','#cfc4ae'),('Black','#15161a'),('Housing',None)]
def p_ctrl(t):
    y=790; o=lab(t,y,'KNOBS')
    def kn(c):
        def f(x,y): q=T2('',t.m,'matt'); q.kn=c or t.sh(.1); return knob(q,x,y+2,24,.7,G,False,False)
        return f
    o+=opts(t,y+14,[(n,kn(c)) for n,c in KNB],2)
    y=930; o+=lab(t,y,'POINTER')+seg(t,y+14,['LINE','DOT','NOTCH'],0)
    y=1042; o+=lab(t,y,'FADER CAPS')
    def fc(c):
        def f(x,y): d=T('',c or mx(t.m,W_,.25)); return rr(x-26,y-24,52,52,5,'#000','opacity=".4"')+gr(x-25,y-27,50,52,4,d.sh(.18),d.sh(-.3))+sheen(x-20,y-27,40,.5)+''.join(ln(x-17,y+k,x+17,y+k,'#000',1.5,'opacity=".4"') for k in(-17,-9,9,17))+rr(x-20,y-2,40,4,1,G)
        return f
    o+=opts(t,y+14,[(n,fc(c)) for n,c in KNB],2)
    y=1184; o+=lab(t,y,'KEYS THAT ARE ON')+seg(t,y+14,['RAISED','LIT TEXT','LIT EDGE'],0)
    y=1296; o+=lab(t,y,'KEYBOARD')
    def kb(a,b): return lambda x,y:''.join(rr(x-60+k*24.5,y-28,22.5,56,2,a) for k in range(5))+''.join(rr(x-60+k*24.5+15,y-28,14,34,2,b) for k in(0,1,3))
    o+=opts(t,y+14,[('Piano',kb('#d5d7da','#1b1c1f')),('Dark',kb('#55585e','#1b1c1f')),('Ivory',kb('#d8cdb6','#2b2420')),('Reversed',kb('#26282c','#c9ccd1'))],2)
    y=1438; o+=lab(t,y,'LEVEL METERS')+seg(t,y+14,['TRACK COLOUR','GREEN TO RED','ONE LIGHT'],0)
    return o+sld(t,1584,'KNOB SCALE',.6,'normal')
def p_disp(t):
    y=790; o=lab(t,y,'DISPLAY GLASS')
    W=[('Graphite','#17181b'),('Ink','#0d0e10'),('Warm','#181412'),('Night','#12161c'),('Moss','#131816')]
    def gl(a): return lambda x,y:rr(x-75,y-34,150,68,6,a)+''.join(ln(x-54+k*6,y-abs(math.sin(k*.7+.5))*20-1,x-54+k*6,y+abs(math.sin(k*.7+.5))*20+1,G,3) for k in range(19))
    o+=opts(t,y+14,[(n,gl(a)) for n,a in W],2)
    y=930; o+=lab(t,y,'LIGHT OF TEXT AND SYMBOLS')
    o+=opts(t,y+14,[(n,(lambda a:lambda x,y:tx(x,y+8,22,'120',a,w=700))(a)) for n,a in (('White','#e6e8ec'),('Cream','#f3e3cd'),('Amber','#e8bf7a'),('Ice','#cfe0f0'),('Mint','#c6e4d2'))],1)
    y=1072; o+=lab(t,y,'GRID LINES')+seg(t,y+14,['QUIET','NORMAL','CLEAR'],1)
    y=1184; o+=lab(t,y,'CLIPS')+seg(t,y+14,['TINTED','FULL COLOUR','OUTLINE'],0)
    y=1296; o+=lab(t,y,'WAVES')+seg(t,y+14,['BARS','SMOOTH'],0)
    return o+sld(t,1430,'BRIGHTNESS',.5,'0 %')+sld(t,1494,'GLOW',.25,'25 %')+sld(t,1558,'CLIP STRENGTH',.6,'60 %')
def p_col(t):
    y=790; o=lab(t,y,'ONE PALETTE FOR THE WHOLE APP')
    for k,(n,f) in enumerate((('MATT',lambda c:c),('WARM',lambda c:mx(c,'#c08a4a',.24)),('COOL',lambda c:mx(c,'#5a80b0',.24)),('SOFT',lambda c:mx(c,'#b9b6b0',.38)),('DEEP',lambda c:mx(c,K_,.22)))):
        q=y+14+k*86; o+=(cap(t,20,q,820,78,8) if k==0 else well(t,20,q,820,78,8))+tx(42,q+45,15,n,capink(t,G) if k==0 else t.g(.8),'start',700)+well(t,150,q+10,680,58,6)
        for j,c in enumerate(PAL.values()): o+=rr(155+j*42.1,q+15,38,48,4,f(c))
    o+=tx(430,1266,15,'Later: NEON, COMIC and more. Always one palette at a time, never mixed.',t.i(.55),w=500)
    y=1316; o+=lab(t,y,'ACCENT')
    for k,c in enumerate(PAL.values()): x=20+k%8*103.3; q=y+14+k//8*66; o+=rr(x-1,q-1,98,60,6,'#000','opacity=".5"')+gr(x+1,q+1,94,56,5,mx(c,W_,.07),mx(c,K_,.1))+(ring(x,q,96,58) if k==6 else '')
    y=1500; o+=lab(t,y,'PLAY KEY')+seg(t,y+14,['GREEN','ACCENT','WHITE'],0)
    return o+tx(430,1640,15,'Loop stays yellow, recording stays red.',t.i(.55),w=500)
es=TH2[2][1][2]; sg=TH2[1][1][0]; sv=TH2[1][1][1]
w=480; H=int(1880*w/860); o=tx(40,62,38,'Theme-Editor: vier Seiten, große echte Vorschau','#fff','start',800)
for k,(s,h,l) in enumerate(((frame(sv,'Silver Deck',0)+p_house(sv,4,2,2)+bar(sv,()),'Gehäuse',['Metall, Leisten eigener Ton, Finish,','Kanten, Helligkeit, Wärme.']),(frame(es,'Espresso',1)+p_ctrl(es)+bar(es,()),'Bedienteile',['Knöpfe, Zeiger, Faderkappen, Tasten,','Klavier, Pegel.']),(frame(es,'Espresso',2)+p_disp(es)+bar(es,()),'Anzeigen',['Glas, Lichtfarbe, Rasterlinien,','Clips und Wellen.']),(frame(sg,'Session Gray',3)+p_col(sg)+bar(sg,()),'Farben',['Eine Palette für die ganze App,','dazu Akzent und Play-Taste.']))): x=40+k*(w+34); o+=phone(s,x,96,w)+cap_(x,96+H+44,h,l)
sheet('93_theme_editor',40+4*(w+34)+6,96+H+135,o)
json.dump(S,open('sizes.json','w'))
