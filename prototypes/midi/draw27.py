# The browser's start page three ways, its folder page on plain metal, and a calmer tempo sheet. python3 draw27.py
LIB7=1; LIB6=1
exec(open('draw26.py').read().split("wrap([finer()")[0])
def flat_front(x,y,w,h,r=8): return rr(x-1.4,y-1.4,w+2.8,h+2.8,r+1.2,'#17181b')+rr(x,y,w,h,r,'#43464b')+grain(box(x+3,y+3,w-6,h-6),.05)+f'<path d="M{x+r} {y+.9} h{w-2*r}" stroke="#7b7f85" stroke-width="1.3" opacity=".7"/>'
def dip(x,y,w,h=14): return rr(x,y,w,h,h/2,'#1b1c1f')+f'<path d="M{x+h/2} {y+h-.6} h{w-h}" stroke="#6b6f75" stroke-width="1.2" opacity=".8"/>'
def cab(y,h,ls,f): # a cabinet: flat fronts, a joint between
    o=flat_front(12,y,836,h*len(ls),9)
    for i,l in enumerate(ls): yy=y+i*h; o+=(f'<path d="M12 {yy} H848" stroke="#17181b" stroke-width="2.4"/><path d="M14 {yy+2} H846" stroke="#7b7f85" stroke-width="1.1" opacity=".45"/>' if i else '')+f(yy,h,l)
    return o
def frow_(yy,h,l): return tx(34,yy+h/2+7,20,l[0],'#e2e5ea','start',700)+tx(700,yy+h/2+6,15.5,l[1],'#a9adb3','end',600)+(star(730,yy+h/2) if l[2] else '')+chev(822,yy+h/2)
def hd(y,t): return tx(16,y,14,t,D2,'start',700)
FV=[('Garage Drums','10 sounds',1),('Vocals','63 sounds',1),('Bass one shots','42 sounds',1),('Breaks','25 sounds',1)]
def shell(): b=B; t=568; return b,t,under(t)+bframe(t,b,'LOAD SAMPLE','for Kick')+srch(t+88)+chips(t+160)
def end_(b,ks=('ON THE PHONE','DELETED FILES','NEW FOLDER')): return bfoot(b,ks)+bar_(b,('samples',))+rr(0,b+BG,860,200,0,'#2d3034')
D3=(('FACTORY','48 folders'),('MY SAMPLES','12 folders'),('RECORDINGS','7 sounds'))
def startA(): # three square drawers side by side, the favourites as rows like in every folder
    b,t,o=shell(); y=t+238
    for i,(n,s) in enumerate(D3): x=12+i*281.3; o+=flat_front(x,y,273,190,9)+tx(x+136,y+72,23,n,'#e6e8ec',w=800)+tx(x+136,y+102,16,s,'#a9adb3',w=600)+dip(x+76,y+146,120,16)
    y+=230; o+=hd(y,'FAVORITES')+cab(y+16,92,FV,frow_); return o+end_(b)
def startB(): # one cabinet, one kind of row
    b,t,o=shell(); y=t+252; o+=hd(y,'ALL SOUNDS')+cab(y+14,96,D3,lambda yy,h,l: tx(34,yy+h/2+8,23,l[0],'#e6e8ec','start',800)+tx(780,yy+h/2+6,16,l[1],'#a9adb3','end',600)+chev(822,yy+h/2))
    y+=14+288+36; return o+hd(y,'FAVORITES')+cab(y+14,84,FV,frow_)+end_(b)
def startC(): # the three stand as tabs, their folders right below
    b,t,o=shell(); y=t+238; o+=cellw(12,y,836,66,11)
    for i,n in enumerate(('FAVORITES','FACTORY','MY SAMPLES','RECORDINGS')): o+=key(12+i*209,y,209,66,n,i==0,c=GRN,s=16)
    return o+cab(y+86,92,FV,frow_)+tx(430,y+86+92*4+50,15.5,'Ordner lange drücken = Stern',D2,w=600)+end_(b)
def folderp(): # plain metal, dark only behind the wave
    b=B; t=230; o=under(t)+bframe(t,b,'LOAD SAMPLE','for Kick')+srch(t+88)+chips(t+160)+path_(t+228,'MY SAMPLES','Garage Drums'); y=t+296; H_=89
    for i,(n,c,s) in enumerate(KS_):
        yy=y+i*H_; on=i==3
        o+=(flat_front(12,yy+3,836,H_-6,8) if on else '')+rr(24,yy+13,236,H_-26,6,'#1b1c1f')+wv(SN[n],30,yy+H_/2,224,H_-38,c,64)+tx(282,yy+H_/2+7,20,n,mx(c,'#ffffff',.38) if on else '#e2e5ea','start',700)+tx(768 if on else 830,yy+H_/2+6,15.5,s,'#c9ccd2' if on else '#a9adb3','end',600)+(f'<path d="M796 {yy+H_/2-13} l22 13 l-22 13 z" fill="{TC}"/>' if on else '')+(f'<path d="M282 {yy+H_} H848" stroke="#17181b" stroke-width="1.6" opacity=".55"/>' if i not in (2,3,9) else '')
    y+=H_*10+10; o+=rr(12,y,700,112,9,'#1b1c1f')+wv(SN['Snare tight'],24,y+64,676,76,PAL[2],150)+tx(26,y+22,14,'Snare tight','#c9ccd2','start',700)+tx(700,y+22,14,'0.08 / 0.25 s',D2,'end',600)+flat_front(726,y+2,120,108,10)+f'<path d="M771 {y+37} l34 20 l-34 20 z" fill="{TC}" stroke="{TC}" stroke-width="3" stroke-linejoin="round"/>'
    return o+end_(b,('SELECT','SORT: NAME','NEW FOLDER','MORE'))
# --- tempo: matt, no show
def tshell(t): b=B; return b,under(t)+bframe(t,b,'TEMPO')
def disp(x,y,w,h): return rr(x,y,w,h,10,'#1b1c1f')
def four(y,ns,h=84,x=12,w=836): return cellw(x,y,w,h,11)+''.join(tx(x+w/len(ns)*(i+.5),y+h/2+9,25,n,'#c9ccd2',w=700) for i,n in enumerate(ns))
def two(y,h=90): return cellw(12,y,836,h,11)+key(12,y,418,h,'METRONOME',True,c=GRN,s=20)+key(430,y,418,h,'TAP',False,s=22)
def tail(b): return bar_(b,('song',))+rr(0,b+BG,860,200,0,'#2d3034')
def tA(): # the number is the control: a scale runs under it like a tuner's
    t=1240; b,o=tshell(t); y=t+88; o+=disp(12,y,836,210)+tx(430,y+98,84,'120.0','#e9ebee',w=700)+tx(40,y+38,14,'BPM',D2,'start',700)+tx(820,y+38,14,'4 / 4','#a9adb3','end',700)
    for i in range(-28,29): xx=430+i*14; q=i%10==0; m=i%5==0; o+=f'<path d="M{xx} {y+150-(18 if q else 12 if m else 7)} V{y+150}" stroke="#a9adb3" stroke-width="{2.4 if q else 1.5}" opacity="{1 if q else .6}"/>'+(tx(xx,y+182,16,str(120+i//1),'#a9adb3',w=600) if q else '')
    o+=f'<path d="M430 {y+122} V{y+160}" stroke="{Y_}" stroke-width="4" stroke-linecap="round"/>'; y+=226
    return o+four(y,('-10','-1','+1','+10'))+two(y+100)+tail(b)
def tB(): # the app's own knob, large
    t=1180; b,o=tshell(t); y=t+88; o+=disp(12,y,470,204)+tx(40,y+38,14,'BPM',D2,'start',700)+tx(247,y+136,92,'120.0','#e9ebee',w=700)+tx(247,y+180,17,'4 / 4','#a9adb3',w=700)
    cx,cy=668,y+102; R=72
    for i in range(41):
        q=i/40; a=math.radians(-225+270*q); on=q<=.42; o+=f'<path d="M{cx+(R+12)*math.cos(a):.1f} {cy+(R+12)*math.sin(a):.1f} L{cx+(R+24)*math.cos(a):.1f} {cy+(R+24)*math.sin(a):.1f}" stroke="{GRN if on else "#6b6f75"}" stroke-width="2.6"/>'
    a=math.radians(-225+270*.42); o+=f'<circle cx="{cx}" cy="{cy}" r="{R+2}" fill="#17181b"/><circle cx="{cx}" cy="{cy}" r="{R}" fill="url(#kb)" stroke="#6b6f75" stroke-width="1.6"/><path d="M{cx+R*.55*math.cos(a):.1f} {cy+R*.55*math.sin(a):.1f} L{cx+R*.86*math.cos(a):.1f} {cy+R*.86*math.sin(a):.1f}" stroke="#e6e8ec" stroke-width="5" stroke-linecap="round"/>'
    y+=222; return o+four(y,('-10','-1','+1','+10'))+two(y+100)+tail(b)
def tC(): # smallest: everything in two rows
    t=1370; b,o=tshell(t); y=t+88; o+=cellw(12,y,250,118,11)+cellw(598,y,250,118,11)+''.join(tx(x,y+69,26,n,'#c9ccd2',w=700) for x,n in ((74,'-10'),(200,'-1'),(660,'+1'),(786,'+10')))+disp(274,y,312,118)+tx(430,y+76,66,'120.0','#e9ebee',w=700)+tx(430,y+104,13,'BPM  4 / 4',D2,w=700)
    return o+two(y+134,86)+tail(b)
wrap([three('77_browser_neu','Browser: Startseite in drei Arten, neue Ordnerseite',[(startA(),'A  Drei nebeneinander',['Drei Schubladen auf einen Blick, darunter','die Favoriten als einfache Zeilen.']),(startB(),'B  Ein Schrank',['Alles untereinander im gleichen Stil wie','auf der FACTORY-Seite. Am ruhigsten.']),(startC(),'C  Als Reiter',['Ein Tipp weniger: Die Ordner stehen sofort','darunter, FAVORITES öffnet zuerst.']),(folderp(),'Ordnerseite',['Liste direkt auf dem Metall, dunkel ist','nur noch das Fenster der Wellenform.'])],480),
 three('78_tempo_neu','Tempo-Menü: ruhiger, ohne Lichteffekte',[(tA(),'A  Skala',['Auf der Anzeige ziehen, die Skala läuft','mit, wie bei einem Stimmgerät.']),(tB(),'B  Großer Knob',['Derselbe Knob wie überall in der App,','nur größer.']),(tC(),'C  Ganz klein',['Auf der Zahl ziehen. Braucht am','wenigsten Platz.'])],520)])
