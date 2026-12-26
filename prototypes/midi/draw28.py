# The chosen kinds, finished: last pictures before the build. python3 draw28.py, node shoot.js.
LIB8=1
exec(open('draw27.py').read().split("wrap([three('77_")[0])
def wv(x,X,Y,w,h,c,n,lw=.6): # plain bars, one colour, one brightness
    m=abs(x).max() or 1; s=w/n; f=lambda a: max(.9,a**.85*h/2)
    return ''.join(f'<path d="M{X+(i+.5)*s:.1f} {Y-f(max(q.max(),0)):.1f} V{Y+f(max(-q.min(),0)):.1f}" stroke="{c}" stroke-width="{s*lw:.2f}"/>' for i,q in enumerate(np.array_split(x/m,n)))
def partsrow(): # the tape, over the picture's parts row
    s=rr(X0-3,HH+1,863-X0,SH-1,0,'#17181b')
    for n,a,b,c in (('INTRO',0,1.5,PAL[7]),('VERSE',1.5,3.2,PAL[8]),('HOOK',3.2,5,PAL[2])): x,w=X0+a*PX,min((b-a)*PX,872-X0-a*PX)-2; s+=rr(x,HH+3,w,SH-5,4,mx(c,'#1c1e22',.2))+f'<path d="M{x+4} {HH+4} h{w-8}" stroke="#fff" opacity=".28" stroke-width="1.3"/>'+tx(x+10,HH+17.5,13,n,'#15161a','start',800)
    return s
def mag(x,y,w,h,t,c,sc=.62): return rr(x-2,y-2,w+4,h+4,9,'#1b1c1f')+lit(x,y,w,h,c)+ic('snap',x+w*.33,y+h/2-2,icol(c),sc)+ink(x+w*.7,y+h/2+5,16,t,c)
def dress(s,c): return s+partsrow()+mag(8,5,104,HH-12,'1/4',c)
def dock(b): # the player: a plate of its own with the housing's round edge, the list goes under it
    t=b-214; d=f'M0 {b} V{t+18} Q0 {t} 18 {t} H842 Q860 {t} 860 {t+18} V{b} z'
    return rr(0,t-10,860,30,0,'#000','opacity=".35"')+f'<path d="{d}" fill="#45484d"/>'+grain(d)+f'<path d="M3 {t+15} Q5 {t+1.2} 19 {t+1.2} H841 Q855 {t+1.2} 857 {t+15}" fill="none" stroke="url(#hl)" stroke-width="2"/>'+rr(12,t+16,700,112,9,'#1b1c1f')+wv(SN['Snare tight'],24,t+80,676,76,PAL[2],150)+tx(26,t+38,14,'Snare tight','#c9ccd2','start',700)+tx(700,t+38,14,'0.08 / 0.25 s',D2,'end',600)+flat_front(726,t+18,120,108,10)+f'<path d="M771 {t+53} l34 20 l-34 20 z" fill="{TC}" stroke="{TC}" stroke-width="3" stroke-linejoin="round"/>'
def folder2():
    b=B; t=230; y0=t+292; H_=(B-214-t-292)/12; o=dress(under(t),RED_)+bframe(t,b,'LOAD SAMPLE','for Kick')+srch(t+88)+chips(t+160)+path_(t+228,'MY SAMPLES','Garage Drums')
    L=KS_[3:]+KS_[:8]; q=''
    for i,(n,c,s) in enumerate(L):
        yy=y0+i*H_; on=i==0
        if i>11: break
        q+=(flat_front(12,yy+3,836,H_-6,8) if on else '')+rr(24,yy+13,236,H_-26,6,'#1b1c1f')+wv(SN[n],30,yy+H_/2,224,H_-38,c,64)+tx(282,yy+H_/2+7,20,n,mx(c,'#ffffff',.38) if on else '#e2e5ea','start',700)+tx(768 if on else 830,yy+H_/2+6,15.5,s,'#c9ccd2' if on else '#a9adb3','end',600)+(f'<path d="M796 {yy+H_/2-13} l22 13 l-22 13 z" fill="{TC}"/>' if on else '')+(f'<path d="M282 {yy+H_} H848" stroke="#17181b" stroke-width="1.6" opacity=".55"/>' if i else '')
    return o+q+dock(b)+end_(b,('SELECT','SORT: NAME','NEW FOLDER','MORE'))
def blk2(y,names,on,label,ks,keys,c,mode=None,extra=None,h0=0):
    global TC; keep=TC; TC=c; o=cellw(14,y+10,430,56,11)
    for i,n in enumerate(names): o+=key(14+i*143.3,y+10,143.3,56,n,n==on,c=c,s=16)
    o+=cellw(454,y+10,244,56,11)+tx(576,y+32,11.5,'MODE',D2,w=700)+tx(576,y+55,17,mode,'#e2e5ea',w=700)+cellw(716,y+10,134,56,11)+tx(750,y+46,21,'S','#a9adb3',w=800)+dn(816,y+39,'#c9ccd2') if mode else ends(y+3,label,c)
    o+=(extra(y+76) if extra else '')
    y+=h0; o+=''.join(kn((81+i*139.6) if len(ks)==6 else 107.5+i*215,y+150,v,n,t,b) for i,(n,v,t,b) in enumerate(ks)); w=(832-42)/7
    for i,k in enumerate(keys): n=k.strip('*'); o+=cellw(14+i*(w+7),y+230,w,60)+key(14+i*(w+7),y+230,w,60,n,k[0]=='*',c=c)
    TC=keep; return o
def pbar(b,on,c): return bar_(b,on,c)+rr(0,b+BG,860,200,0,'#2d3034')
def drum2():
    s,t=drums(8,True); y=t+76+688+66; b=B
    body=rr(0,y,860,b-y,0,'#3f4246')+grain(box(0,y,860,b-y))+f'<path d="M0 {y+1} H860" stroke="#0b0c0e" stroke-width="2.4"/>'
    wave=lambda yy: rr(14,yy,832,128,9,'#1b1c1f')+wv(SN['Kick punchy'],24,yy+66,812,104,RED_,150)
    return dress(s,RED_)+rr(8,t+10,112,62,6,'#1b1c1f')+mag(12,t+16,102,50,'1/16',RED_,.6)+body+blk2(y,('SAMPLE','GROOVE','VALUES'),'SAMPLE','Synth Kick',KD,['LOAD','M','S','*POLY','REV','CUT','AUX'],RED_,extra=wave,h0=134)+pbar(b,('song','editor'),RED_)
def audio2():
    c=RED_; b=B; t=B-1050+0; by=b-300
    def g(h): 
        X=74; W=860-X; o=rr(0,0,860,3000,0,'#1b1c1f')+f'<g>'+rr(0,0,860,26,0,'#17181b')+tx(92,18,12,'LOOP',D2,'start',700)+rr(0,26,860,34,0,'#1d1e21')
        for i in range(17): xx=X+i*W/16; o+=f'<path d="M{xx:.1f} {60 if i%4 else 34} V{h}" stroke="{"#0c0d10" if i%4==0 else "#141518"}" stroke-width="{2.2 if i%4==0 else 1.4}"/>'+(tx(xx+7,50,14,f'1.{i//4+1}' if i else '1','#a9adb3','start',600) if i%4==0 and i<16 else '')
        o+=wv(SN['Loop shuffle'],X,(h+98)/2,W-4,h-150,c,150)
        o+=rr(X,60,W,38,0,'#17181b')+f'<path d="M{X} 97 Q{X+20} 68 {X+110} 66 V97 z" fill="{mx(c,"#1c1e22",.35)}"/><path d="M{860-150} 66 Q{860-60} 68 858 97 H{860-150} z" fill="{mx(c,"#1c1e22",.35)}"/>'+mgrip(X+100,62,20,33)+mgrip(860-160,62,20,33)+rr(0,60,X-3,38,0,'#26282c')+tx(X-14,84,12,'FADE',D2,'end',700)
        o+=rr(0,98,X-3,h,0,'#1f2125')+''.join(tx(X-12,(h+98)/2+k*(h-150)/4+5,12,q,D2,'end',600) for k,q in ((-2,'0'),(-1,'-6'),(0,'-inf'),(1,'-6'),(2,'0')))+rr(0,0,X-3,60,0,'#26282c')
        return o+f'<path d="M{X} 26 V{h}" stroke="#d9dce2" stroke-width="3"/></g>'
    fr=frame(t,by,b,g,blk2(by,('CLIP','WARP','SLICE'),'CLIP','',[('LEVEL',.75,'0.0 dB',False),('PAN',.5,'center',True),('SPEED',.5,'1.0x',True),('PITCH',.5,'0 st',True)],['LOAD','M','LOOP','NORM','REV','COPY','MORE'],c,mode='BEATS'),'au')
    return dress(under(t),c)+fr+rr(10,t+FT+3,66,54,6,'#1b1c1f')+lit(12,t+FT+4,62,52,c)+ic('snap',43,t+FT+22,icol(c),.5)+ink(43,t+FT+48,12.5,'1/16',c)+pbar(b,('song','editor'),c)
def dr(s,c): return s+partsrow()+mag(8,5,104,HH-12,'1/4',c)
wrap([three('79_fertig_browser_tempo','Fertig gezeichnet: Browser und Tempo',[(dr(startA(),GRN),'Browser, Startseite',['Drei Schubladen, darunter deine','Lieblingsordner als Zeilen.']),(folder2(),'Browser, Ordner',['Player und Play stehen immer fest unten,','eigene Platte mit runder Kante.','Die Liste hält immer auf ganzen Zeilen.']),(dr(tA(),GRN),'Tempo-Menü',['Auf der Anzeige ziehen,','die Skala läuft mit.'])]),
 three('80_fertig_editoren','Fertig gezeichnet: Tasten, Wellen, Parts, Höhen',[(drum2(),'Drums, Block offen',['Genau so hoch wie nötig, alle','Reihen sichtbar. Neue Tasten.']),(audio2(),'Audio-Editor',['Niedriger, feinere Balken in einer','Helligkeit. Keine Punkte und Kurven','mehr über der Welle.']),(dr(mixer_(False),GRN),'Mixer',['Wie freigegeben, mit den','neuen Tasten und Parts.'])])])
