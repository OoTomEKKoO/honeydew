# Finer waves to compare, the browser with three drawers, the tempo sheet and the mixer in the housing. python3 draw25.py
LIB5=1
exec(open('draw24.py').read())
V='A'
def wv(x,X,Y,w,h,c,n,lw=.6): # body and tips, one colour
    m=abs(x).max() or 1; s=w/n; o=''
    for i,q in enumerate(np.array_split(x/m,n)):
        u,d=max(q.max(),0),max(-q.min(),0); r=np.sqrt((q**2).mean())*1.15; xx=X+(i+.5)*s; f=lambda a: max(.8,a**.8*h/2)
        o+=f'<path d="M{xx:.1f} {Y-f(u):.1f} V{Y+f(d):.1f}" stroke="{mx(c,"#1c1e22",.55)}" stroke-width="{s*lw:.2f}"/><path d="M{xx:.1f} {Y-min(f(u),f(r)):.1f} V{Y+min(f(d),f(r)):.1f}" stroke="{c}" stroke-width="{s*lw:.2f}"/>'
    return o
SN={n:snd(n) for n,_,_ in KS_}
def finer():
    W=900; H=1720; o=f'<rect width="{W}" height="{H}" fill="#101114"/>'+tx(20,56,36,'Wellenformen: wie fein?','#fff','start',800)
    cols=((46,'1  Letztes Bild'),(64,'2  Feiner'),(89,'3  Sehr fein')); sheet_y=sheet_(118,10*88+8,'#404347','#393c40',10,880)
    o+=sheet_y+''.join(tx(158+i*292,104,23,h,Y_,w=800) for i,(_,h) in enumerate(cols))
    for i,(n,c,_) in enumerate(KS_):
        y=126+i*88
        for j,(k,_) in enumerate(cols): x=24+j*288; o+=rr(x,y+2,276,58,7,'#1b1c1f')+wv(SN[n],x+5,y+31,266,50,c,k*266//178 if 0 else k)+tx(x+4,y+78,14,n if j==0 else '','#a9adb3','start',600)
    o+=tx(20,1060,28,'Audio-Editor, ganzer Clip und herangezoomt',Y_,'start',800); x=SN['Loop shuffle'] 
    for i,(k,l) in enumerate(((116,'1  Letztes Bild'),(172,'2  Feiner'),(240,'3  Sehr fein'))):
        y=1084+i*200; o+=tx(20,y+20,19,l,'#d5d8de','start',600)+rr(20,y+30,425,150,8,'#1b1c1f')+wv(x,24,y+105,417,138,PAL[0],k//2)+rr(455,y+30,425,150,8,'#1b1c1f')+wv(x[int(.46*SR):int(.71*SR)],459,y+105,417,138,PAL[0],k//2)
    return one_('73_wellen_fein',o,W,H)
# --- browser
def bframe(t,b,title,sub=''):
    body=f'M0 {b} V{t+18} Q0 {t} 18 {t} H842 Q860 {t} 860 {t+18} V{b} z'; i=f'br{int(t)}'
    o=rr(0,t-12,860,30,0,'#000','opacity=".4"')+f'<linearGradient id="{i}" gradientUnits="userSpaceOnUse" x1="0" y1="{t}" x2="0" y2="{b}"><stop offset="0" stop-color="#5a5d62"/><stop offset=".01" stop-color="#45484d"/><stop offset="1" stop-color="#3b3e42"/></linearGradient><path d="{body}" fill="url(#{i})"/>'+grain(body)+f'<path d="M3 {t+15} Q5 {t+1.2} 19 {t+1.2} H841 Q855 {t+1.2} 857 {t+15}" fill="none" stroke="url(#hl)" stroke-width="2"/>'+rr(400,t+3.6,60,2.6,1.3,'#1c1d20')
    return o+tx(22,t+53,22,title,'#e2e5ea','start',700)+tx(182,t+53,17,sub,PAL[0],'start',700)+cellw(778,t+18,72,56,11)+dn(814,t+47,'#c9ccd2')
def srch(y): return slot(12,y,836,58)+f'<circle cx="42" cy="{y+27}" r="9" fill="none" stroke="{D2}" stroke-width="3"/><path d="M49 {y+34} l8 8" stroke="{D2}" stroke-width="3" stroke-linecap="round"/>'+tx(70,y+36,18,'Search all sounds','#74777d','start',600)
def chips(y): w=836/9; return slot(12,y,836,54)+''.join(tx(12+w*(i+.5),y+30,15,n,'#c9ccd2',w=700)+rr(12+w*(i+.5)-17,y+42,34,3.6,1.8,c) for i,(n,c) in enumerate(CH))
def star(x,y,on=True): p=' '.join(f'{x+(11 if k%2==0 else 4.8)*math.sin(k*math.pi/5):.1f},{y-(11 if k%2==0 else 4.8)*math.cos(k*math.pi/5):.1f}' for k in range(10)); return f'<polygon points="{p}" fill="{Y_ if on else "none"}" stroke="{Y_ if on else "#7c7f85"}" stroke-width="2" stroke-linejoin="round"/>'
def bigdrawer(y,h,n,s,q): # a wide drawer with its label in a holder and a long pull
    o=front(12,y,836,h,9)+rr(30,y+16,430,h-32,5,'#1b1c1f')+f'<rect x="30" y="{y+16}" width="430" height="{h-32}" rx="5" fill="none" stroke="url(#chr)" stroke-width="2"/>'
    return o+tx(50,y+h/2-1,24,n,'#e6e8ec','start',800)+tx(50,y+h/2+24,15.5,s,D2,'start',600)+tx(500,y+h/2+6,16,q,'#a9adb3','start',600)+pull(690,y+h/2-9,128,18)
def fav(x,y,w,h,n,s): return front(x,y,w,h,8)+rr(x+12,y+12,w-24,h-40,5,'#1b1c1f')+tx(x+26,y+36,18,n,'#e2e5ea','start',700)+tx(x+26,y+57,13.5,s,D2,'start',600)+star(x+w-34,y+(h-28)/2+6)+pull(x+w/2-34,y+h-20,68,11)
def bfoot(b,ks): w=836/len(ks); return cellw(12,b-74,836,60,11)+''.join(tx(12+w*(i+.5),b-38,15.5,n,'#a9adb3',w=700) for i,n in enumerate(ks))
def bstart():
    b=B; t=568; o=under(t)+bframe(t,b,'LOAD SAMPLE','for Kick')+srch(t+88)+chips(t+160); y=t+252
    o+=tx(16,y,14,'FAVORITES',D2,'start',700)
    for i,(n,s) in enumerate((('Garage Drums','10 sounds'),('Vocals','63 sounds'),('Bass one shots','42 sounds'),('Breaks','25 sounds'))): o+=fav(12+i%2*424,y+14+i//2*108,412,100,n,s)
    y+=14+216+30; o+=tx(16,y,14,'ALL SOUNDS',D2,'start',700)
    for i,l in enumerate((('FACTORY','Drums, bass, loops and more','48 folders'),('MY SAMPLES','Your own folders and files','12 folders'),('RECORDINGS','What you recorded','7 sounds'))): o+=bigdrawer(y+14+i*118,110,*l)
    y+=14+3*118+34; o+=bfoot(b,['ON THE PHONE','DELETED FILES','NEW FOLDER'])
    return o+bar_(b,('samples',))+rr(0,b+BG,860,200,0,'#2d3034')
def path_(y,*p): return cellw(12,y,60,52,11)+f'<path d="M46 {y+16} l-10 10 l10 10" fill="none" stroke="#c9ccd2" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>'+tx(90,y+33,18,'  /  '.join(p[:-1])+'  /' if len(p)>1 else '',D2,'start',600)+tx(90+(len('  /  '.join(p[:-1]))*9.2+22 if len(p)>1 else 0),y+33,18,p[-1],'#e2e5ea','start',700)
def bfactory():
    b=B; t=230; o=under(t)+bframe(t,b,'LOAD SAMPLE','for Kick')+srch(t+88)+chips(t+160)+path_(t+228,'FACTORY'); y=t+316
    G=(('DRUMS',(('Acoustic kits','212'),('Drum machines','486'),('Percussion','164'),('One shots','390'))),('MELODIC',(('Bass','128'),('Keys and synths','205'),('Guitar and strings','96'))),('LOOPS AND VOICES',(('Drum loops','140'),('Vocals','88'),('Effects','173'))))
    for g,ls in G:
        o+=tx(16,y,14,g,D2,'start',700); H_=80
        o+=rows(12,y+14,836,H_,ls,lambda x,yy,w,h,l: tx(x+26,yy+h/2+7,20,l[0],'#e2e5ea','start',700)+tx(x+w-210,yy+h/2+6,15.5,l[1]+' sounds',D2,'end',600)+star(x+w-178,yy+h/2,l[0]=='Drum machines')+pull(x+w-140,yy+h/2-8,86)+chev(x+w-32,yy+h/2)); y+=14+H_*len(ls)+34
    o+=bfoot(b,['SELECT','SORT: NAME','NEW FOLDER']) if 0 else tx(430,b-40,15.5,'Ordner lange drücken = Stern für die Favoriten',D2,w=600)
    return o+bar_(b,('samples',))+rr(0,b+BG,860,200,0,'#2d3034')
def bsounds():
    b=B; t=230; o=under(t)+bframe(t,b,'LOAD SAMPLE','for Kick')+srch(t+88)+chips(t+160)+path_(t+228,'MY SAMPLES','Garage Drums'); y=t+294; H_=88
    L=KS_; o+=slot(12,y,836,H_*len(L)+8)
    for i,(n,c,s) in enumerate(L):
        yy=y+4+i*H_; on=i==3
        o+=(face(18,yy+2,824,H_-6,'cap')+top(18,yy+2,824) if on else '')+rr(28,yy+13,236,H_-28,6,'#17181b')+wv(SN[n],33,yy+H_/2-1,226,H_-40,c,75)+tx(284,yy+H_/2+6,20,n,mx(c,'#ffffff',.38) if on else '#e2e5ea','start',700)+tx(758 if on else 826,yy+H_/2+5,15.5,s,'#c9ccd2' if on else D2,'end',600)+(f'<path d="M790 {yy+H_/2-14} l22 13 l-22 13 z" fill="{TC}"/>' if on else '')+(f'<path d="M30 {yy+H_-1} H830" stroke="#fff" opacity=".05"/>' if not on and i!=2 else '')
    y+=H_*len(L)+18; o+=slot(12,y,700,112)+wv(SN['Snare tight'],24,y+62,676,80,PAL[2],190)+tx(26,y+20,14,'Snare tight','#c9ccd2','start',700)+tx(700,y+20,14,'0.08 / 0.25 s',D2,'end',600)
    o+=rr(724,y,124,112,10,'#0b0c0e')+face(726,y+2,120,107,'cap')+top(726,y+2,120)+f'<path d="M771 {y+36} l34 20 l-34 20 z" fill="{TC}" stroke="{TC}" stroke-width="3" stroke-linejoin="round"/>'
    return o+bfoot(b,['SELECT','SORT: NAME','NEW FOLDER','MORE'])+bar_(b,('samples',))+rr(0,b+BG,860,200,0,'#2d3034')
def three(n,title,fl,w=520):
    W=40+len(fl)*(w+30)+10; k=w/860; H=int(110+1880*k+190); o=f'<rect width="{W}" height="{H}" fill="#101114"/>'+tx(40,66,40,title,'#fff','start',800)
    for i,(s,h,ls) in enumerate(fl):
        x=40+i*(w+30); y=100; o+=f'<svg x="{x}" y="{y}" width="{w}" height="{1880*k:.0f}" viewBox="0 0 860 1880">{s}</svg><rect x="{x}" y="{y}" width="{w}" height="{1880*k:.0f}" fill="none" stroke="#4a4d52" stroke-width="2"/>'+tx(x,y+1880*k+42,27,h,Y_,'start',800)+''.join(tx(x,y+1880*k+78+j*32,21.5,l,'#d5d8de','start',500) for j,l in enumerate(ls))
    return one_(n,o,W,H)
BR=[(bstart(),'Startseite',['Oben deine Lieblingsordner, darunter','drei große Schubladen. Keine lange Liste.']),(bfactory(),'In FACTORY',['Erst hier die Ordner, nach Art sortiert,','ohne Ordner-Symbole und Zufallsfarben.']),(bsounds(),'In einem Ordner',['Sounds in einer Mulde, gewählter Sound','als Metallkappe, Wellen dunkel hinterlegt.'])]
if 'LIB6' not in globals(): wrap([finer(),three('74_browser','Browser mit drei Schubladen',BR)])
