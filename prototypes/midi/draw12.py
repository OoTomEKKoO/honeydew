# Everything from the drum editor's own parts (DESIGN.md): plate, trough, key, display. python3 draw12.py, node shoot.js.
exec(open('draw11.py').read().split("S=[one_('26_")[0])
WELL='#17181b'; HH=66; SH=25; LH=25; RU=36; TOPH=HH+SH+LH+RU; BG=92; EH=LH+RU
def plate(y,h,w=860): return rr(0,y,w,h,0,'url(#blk)')+f'<path d="M0 {y+.8} H{w}" stroke="#fff" opacity=".2" stroke-width="1.6"/><path d="M0 {y+h-1} H{w}" stroke="#000" opacity=".55" stroke-width="2"/>'
def magnet(x,y,on=True): return f'<g transform="translate({x} {y}) scale(.62)">'+ic('snap',0,0,TC if on else '#a9adb3',1)+'</g>'
def key(x,y,w,h,t='',on=False,ico=None,c=None,s=15):
    o=lit(x,y,w,h,c or TC) if on else ''; ink='#e2e5ea' if on else '#a9adb3'
    return o+(ico if ico else tx(x+w/2,y+h/2+(1 if on else 5),s,t,ink,w=700))
def lines(x,y): return f'<path d="M{x-12} {y-8} h24 M{x-12} {y} h24 M{x-12} {y+8} h24" stroke="#c9ccd2" stroke-width="3" stroke-linecap="round"/>'
def headp(keys_on):
    y,h=5,HH-11; o=plate(0,HH)+cellw(10,y,226,h,11)+cellw(486,y,364,h,11)
    o+=key(10,y,106,h,on=True,ico=ic('snap',38,y+25,'#e2e5ea',.62)+tx(78,y+30,16,'1/4','#e2e5ea',w=700))+key(116,y,120,h,'+ TRACK')
    for i,t in enumerate(('AUTO','MAP','KEYS')): o+=key(486+i*94,y,94,h,t,on=t=='KEYS' and keys_on)
    return o+lines(809,y+h/2)+tx(361,y+34,16,'My Song',D2,w=700)
def strip(y,h,x0): return rr(x0,y,860-x0,h,0,WELL)
def looprow(y,x0,px,loop):
    a,b=x0+loop[0]*px,x0+loop[1]*px; o=strip(y,LH,x0)+rr(a,y+4,min(b,880)-a,LH-8,5,TC,'opacity=".34"')+rr(a,y+4,8,LH-8,4,TC)
    return o+(rr(b-8,y+4,8,LH-8,4,TC) if b<=860 else '')
def rulerow(y,x0,px,now,bars=True,div=4):
    o=strip(y,RU,x0)+f'<path d="M{x0} {y+.5} H860" stroke="#fff" opacity=".07"/>'
    for i in range(int((860-x0)/px*div)+1):
        xx=x0+i*px/div; b=i%div==0
        o+=f'<path d="M{xx:.1f} {y+RU-(16 if b else 9)} V{y+RU-5}" stroke="#fff" stroke-width="1.6" opacity="{.45 if b else .18}"/>'
        if b and abs(xx-(x0+now*px))>24: o+=tx(xx+8,y+20,15,str(i//div+1) if bars else ('1' if i==0 else f'1.{i//div+1}' if i<16 else '2'),'#c9ccd2','start',700)
    nx=x0+now*px; return o+rr(x0,y+RU-3,860-x0,3,0,'#0c0d10')+f'<path d="M{nx-11} {y+3} h22 v{RU-19} l-11 13 l-11 -13 z" fill="#d9dce1" stroke="#0c0d10" stroke-width="1.5"/>'
def songtop(h,wide,keys_on,now=0,loop=(1,5)):
    n,x0,px=('app_playlist',229,206.5) if wide else ('app_playlist_playing',87.5,206.5)
    o=rr(0,0,860,h,0,'#17181c')+img(n,0,123,860,min(h-TOPH,1350),0,TOPH,860,min(h-TOPH,1350),860,1880)
    o+=headp(keys_on)+rr(0,HH,x0-3,TOPH-HH,0,'#2b2d31')+f'<path d="M0 {TOPH-1} H{x0-3}" stroke="#000" opacity=".6" stroke-width="2"/>'
    for t,y in (('PARTS',HH+18),('LOOP',HH+SH+18)): o+=tx(x0-14,y,12.5,t,D2,'end',700)
    o+=strip(HH,SH,x0)
    for a,b,t,c in ((0,1,'INTRO','#7c3f43'),(1,2,'VERSE','#2f6b57')): o+=rr(x0+a*px+1,HH+4,(b-a)*px-4,SH-7,5,c)+tx(x0+a*px+12,HH+18,13.5,t,'#e2e5ea','start',700)
    o+=looprow(HH+SH,x0,px,loop)+rulerow(HH+SH+LH,x0,px,now)
    if wide:
        cy=TOPH+209-123
        for j in range(2):
            x=x0+206+j*206; o+=rr(x+1,cy,203,84,6,'#4d1f22')+rr(x+1,cy,203,24,6,AR)+tx(x+9,cy+18,14.5,'Break 120','#1a0c0d','start',700)
            for i in range(33): a=max(1.6,26*amp((i+.5)/33)); o+=f'<path d="M{x+6+i*6} {cy+54-a:.1f} V{cy+54+a:.1f}" stroke="#e07a7d" stroke-width="3.6" stroke-linecap="round"/>'
    return o
def barG(y,on=0):
    h=BG-12; yy=y+6; o=plate(y,BG)
    def k(x,w,n,t,a=False,op=.72): return (lit(x,yy,w,h) if a else '')+icn(n,x+w/2,yy+29,1 if a else op,.9)+tx(x+w/2,yy+62,11.5,t,'#e2e5ea' if a else D2,w=700)
    o+=cellw(8,yy,300,h,11)+cellw(316,yy,322,h,11)+cellw(646,yy,206,h,11)
    for i,(n,t) in enumerate((('song','SONG'),('mixer','MIXER'),('rack','RACK'),('samples','SAMPLES'))): o+=k(8+i*75,75,n,t,i==on)
    o+=k(316,80,'rewind','REWIND')+rr(399,yy+3,156,h-7,9,'url(#up)','stroke="#73767b"')+f'<path d="M467 {yy+24} l27 16 l-27 16 z" fill="#e2e5ea"/>'+k(558,80,'rec','REC',op=1)
    return o+tx(681,yy+39,21,'120','#c9ccd2',w=700)+tx(681,yy+62,11.5,'BPM',D2,w=700)+k(715,68,'undo','UNDO')+k(783,68,'redo','REDO',op=.35)
def edtop(y,x0,px,now,loop,snap):
    o=rr(0,y,x0-3,EH,0,'#2b2d31')+f'<path d="M0 {y+EH-1} H{x0-3}" stroke="#000" opacity=".6" stroke-width="2"/>'+cellw(4,y+4,x0-11,EH-9,9)
    return o+ic('snap',(x0-3)/2,y+20,TC,.5)+tx((x0-3)/2,y+47,13.5,snap,'#c9ccd2',w=700)+looprow(y,x0,px,loop)+rulerow(y+LH,x0,px,now,False)
def ends(y,label,c,cover=False): # the name moves left; the clip alone and the way out share a trough
    o=(rr(560,y+5,290,64,0,'url(#cov)') if cover else rr(600,y+3,250,62,0,'url(#cov)'))
    return o+tx(700,y+42,16,label,c,'end',700)+cellw(716,y+7,134,56,11)+f'<path d="M741 {y+25} l19 11 l-19 11 z" fill="#a9adb3"/>'+dn(816,y+36,'#c9ccd2')
DEFS=DEFS.replace('</defs>','<linearGradient id="cov" x2="0" y2="1"><stop offset="0" stop-color="#383b3f"/><stop offset="1" stop-color="#34373b"/></linearGradient></defs>')
SY_=400
def phone(kind):
    SY_=592 if kind=='drums' else 400; e=SY_+BG; o=songtop(SY_,False,False,now=.63)
    if kind=='roll':
        by=1580; px=(860-KW)/4.05; o+=barG(SY_)+edtop(e,KW,px,1.8,(0,8),'1/16')+roll(e+EH,by-e-EH,67,px,1.8,sel=(3,2,5),ghost=False)+bnote(by)+ends(by,'3 notes',TC)
    elif kind=='audio':
        by=1580; yy=e+EH; h=by-yy; x0=KW; ww=772; px=ww/4
        env=lambda t: min(1,t/.07,(1-t)/.1)*.86
        Y=lambda v:by-20-(h-60)*v
        o+=barG(SY_)+wavebg(yy,h)+edtop(e,x0,px,2.12,(0,4),'1/16')+rr(0,yy,x0-3,h,0,'#202226')+wave(x0,yy+20,ww,h-40,.53,env=env)+f'<path d="M{x0} {Y(0)} Q{x0+ww*.02} {Y(.8)} {x0+ww*.07} {Y(.86)} L{x0+ww*.9} {Y(.86)} Q{x0+ww*.98} {Y(.8)} {x0+ww} {Y(0)}" fill="none" stroke="#e6e8ec" stroke-width="3"/>'+adot(x0+ww*.07,Y(.86))+adot(x0+ww*.9,Y(.86))
        for i,t in enumerate(('0 dB','-6','-12','-6','0 dB')): o+=tx(x0-12,yy+h/2+(i-2)*h*.2+5,13,t,D2,'end',700)
        o+=baud(by)+ends(by,'Break 120',AR)
    else:
        by=1880-447; g=e+EH; o+=barG(SY_)+img('app_drums',0,343,860,by-g,0,g,860,by-g,860,1880)+edtop(e,132,(860-132)/4,2.52,(0,4),'1/16')+rr(129,g,6,by-g,0,'#17181c')+f'<path d="M{132+2.52*182} {g} V{by}" stroke="#e2e5ea" stroke-width="4"/>'
        o+=img('app_drums',0,1035,860,447,0,by,860,447,860,1880)+ends(by,'Synth Kick',AR,True)
    return o
def playl():
    y=1494; return songtop(y,True,True)+barG(y)+img('app_playlist',0,1586,860,294,0,y+BG,860,294,860,1880)
S=[one_('30_playlist',playl()),one_('31_drums',phone('drums')),one_('32_piano_roll',phone('roll')),one_('33_audio',phone('audio'))]
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
