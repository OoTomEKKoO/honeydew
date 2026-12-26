# After the phone test (26.12.): the slim editor, three transport bars and the calmer audio editor.
# python3 draw6.py, node shoot.js. Icons are cut from the real app's picture.
exec(open('draw5.py').read().split("S=[('7_block'")[0])
N='app_playlist_drawer'; BH=84
AT_={'redo':(48,1432),'auto':(124,1432),'keys':(201,1432),'samples':(277,1432),'editor':(353,1432),'map':(429,1432),'back':(506,1432),'next':(582,1432),'control':(658,1432),'hide':(735,1432),'mixer':(150,1525),'rack':(244,1525),'rec':(349,1525),'rewind':(445,1525),'undo':(803,1525)}
def icn(n,cx,cy,o=1,z=1):
    if n=='song': return f'<g transform="translate({cx} {cy}) scale({z})" opacity="{o}"><rect x="-18" y="-12" width="36" height="25" rx="4" fill="none" stroke="#dfe2e7" stroke-width="3"/><path d="M-10 -3 h9 M-3 2 h9 M4 7 h7" stroke="#dfe2e7" stroke-width="3.4"/></g>'
    if n=='solo': return f'<path transform="translate({cx} {cy}) scale({z})" opacity="{o}" d="M-14 -6 v-8 h8 M6 -14 h8 v8 M14 6 v8 h-8 M-6 14 h-8 v-8" fill="none" stroke="#dfe2e7" stroke-width="3"/>'
    if n=='more': return ''.join(f'<circle cx="{cx+d}" cy="{cy}" r="3.6" fill="#dfe2e7" opacity="{o}"/>' for d in (-12,0,12))
    if n=='dice': return f'<g opacity="{o}"><rect x="{cx-15}" y="{cy-15}" width="30" height="30" rx="5" fill="none" stroke="#dfe2e7" stroke-width="3"/>'+''.join(f'<circle cx="{cx+a}" cy="{cy+a}" r="3" fill="#dfe2e7"/>' for a in (-7,0,7))+'</g>'
    x,y=AT_[n]; w,h=56,40
    return f'<g style="mix-blend-mode:lighten" opacity="{o}">'+img(N,x-w/2,y-h/2,w,h,cx-w*z/2,cy-h*z/2,w*z,h*z,860,1880)+'</g>'
def play(x,y,w,h): return rr(x,y,w,h,11,'url(#up)','stroke="#7b7f86" stroke-width="1.2"')+f'<path d="M{x+w/2-11} {y+h/2-15} l26 15 l-26 15 z" fill="#eef0f3"/>'
def lamp_(cx,y,w=30): return rr(cx-w/2,y,w,3.2,1.6,TC,'filter="url(#gw)"')+rr(cx-w/2,y,w,3.2,1.6,TC)
def bar0(y,h=BH): return rr(0,y,860,h,0,'#232528')+f'<path d="M0 {y+.7} H860" stroke="#fff" opacity=".16"/><path d="M0 {y+h-.7} H860" stroke="#000" opacity=".6"/>'
def left(y,on=0):
    o=''
    for i,n in enumerate(('song','mixer','rack')): o+=icn(n,46+i*76,y+38,1 if i==on else .45,.92)+(lamp_(46+i*76,y+68) if i==on else '')
    return o
def mid(y): return icn('rewind',292,y+42,.75,.92)+play(344,y+9,172,BH-18)+icn('rec',568,y+42,1,.92)
def barA(y,more=False,pin='undo'):
    return bar0(y)+left(y)+mid(y)+tx(660,y+50,23,'120','#c9ccd2',w=700)+icn('undo',738,y+42,.85,.92)+(rr(782,y+14,64,56,10,'#141517') if more else '')+icn('more',814,y+42,1 if more else .75)
def barB(y,page=0):
    o=bar0(y)
    if page==0: o+=left(y)+tx(660,y+50,23,'120','#c9ccd2',w=700)+icn('undo',738,y+42,.85,.92)+icn('redo',814,y+42,.8,.92)
    else:
        for i,n in enumerate(('auto','keys','samples')): o+=icn(n,46+i*82,y+34,.85,.85)+tx(46+i*82,y+66,12.5,n.upper(),D2,w=700)
        for i,n in enumerate(('editor','control','map','hide')): o+=icn(n,618+i*68,y+34,.85,.8)+tx(618+i*68,y+66,12,n.upper(),D2,w=700)
    o+=icn('rewind',292,y+42,.75,.92) if page==0 else ''
    o+=play(344,y+9,172,BH-18)+(icn('rec',568,y+42,1,.92) if page==0 else '')
    return o+''.join(f'<circle cx="{424+i*13}" cy="{y+BH-4}" r="2.6" fill="{TC if i==page else "#5b5e64"}"/>' for i in (0,1))
def barC(y,ctx):
    s={'song':('samples','auto'),'roll':('keys','auto'),'rack':('back','next')}[ctx]
    o=bar0(y)+left(y,2 if ctx=='rack' else 0)+mid(y)
    for i,n in enumerate(s): o+=icn(n,640+i*62,y+42,.75,.85)
    return o+icn('undo',760,y+42,.85,.9)+icn('more',824,y+42,.75)
GR=[('RECORD',[('auto','AUTO'),('keys','KEYS'),('control','CONTROL'),('map','MAP')]),('OPEN',[('samples','SAMPLES'),('editor','EDITOR'),('dice','GENERATE')]),('VIEW',[('solo','FOCUS'),('hide','HIDE BAR'),('back','BACK'),('next','NEXT'),('redo','REDO')])]
def moresheet(bot,h=520):
    y=bot-h; o=rr(0,y,860,h+30,26,'url(#blk)')+f'<path d="M26 {y+.7} H834" stroke="#fff" opacity=".2"/>'+rr(402,y+12,56,5,2.5,'#8b8e93')
    yy=y+40
    for t,its in GR:
        o+=tx(26,yy+18,14.5,t,'#7c7f85','start',700)
        w=(808-7*4)/5
        for i,(ic_,n) in enumerate(its):
            x=26+i*(w+7); o+=cellw(x,yy+30,w,96)+icn(ic_,x+w/2,yy+68,1,.95)+tx(x+w/2,yy+111,14,n,'#b9bdc5',w=700)
        yy+=148
    return o+tx(26,yy+16,14.5,'CPU 5 %   214 MB','#7c7f85','start',700)+tx(834,yy+16,14.5,'Hold a key to pin it to the bar','#7c7f85','end',600)
# ---------- timeline over the editor, without the box around the menu key
def menu_ic(x,y): return f'<path d="M{x-13} {y-9} h26 M{x-13} {y} h26 M{x-13} {y+9} h26" stroke="#c9ccd2" stroke-width="3.2" stroke-linecap="round"/>'
def songview(h,n='app_playlist_playing'):
    o=img(n,0,0,860,h,0,0,860,h,860,1880)+rr(770,0,90,64,0,'#141517')+menu_ic(806,34); return o
RL=46
def slimrule(y,px,n,now,loop,x0=KW):
    # The loop lies in the ruler itself: one strip in place of two.
    o=rr(0,y,860,RL,0,'#2a2c30')+f'<path d="M0 {y+.7} H860" stroke="#fff" opacity=".12"/>'
    if loop:
        a,b=x0+loop[0]*px,x0+loop[1]*px; r=b<=860; bb=min(b,860); o+=f'<path d="M{a+7} {y+3} H{bb-(7 if r else 0)} {f"q7 0 7 7 v{RL-20} q0 7 -7 7" if r else f"v{RL-6}"} H{a+7} q-7 0 -7 -7 v-{RL-20} q0 -7 7 -7 z" fill="{TC}" opacity=".26"/>'+rr(a,y+3,14,RL-6,5,TC)+(rr(bb-14,y+3,14,RL-6,5,TC) if r else '')
    for i in range(int((860-x0)/px*4)+1):
        xx=x0+i*px/4; big=i%4==0; o+=f'<path d="M{xx:.1f} {y+(24 if big else 35)} V{y+RL}" stroke="#fff" opacity="{.45 if big else .18}"/>'
        if big and xx<810: o+=tx(xx+(22 if i==0 and loop else 8),y+20,14.5,'1' if i==0 else f'1.{i//4+1}' if i<16 else '2','#c9ccd2' if i%16==0 else '#8f9297','start',700)
    o+=rr(0,y,x0,RL,0,'#2a2c30')+ic('snap',26,y+23,'#c9ccd2',.62)+ic('play',62,y+23,'#c9ccd2',.62)
    if now>=0: nx=x0+now*px; o+=f'<path d="M{nx-11} {y+2} h22 v28 l-11 14 l-11 -14 z" fill="#d9dce2" stroke="#15161a" stroke-width="2"/>'
    return o
def tabs1(y,on,label,h=58,names=NAMES,c=TC):
    o=rr(0,y,860,h,0,'#26282b')+f'<path d="M0 {y+.7} H860" stroke="#fff" opacity=".15"/>'
    for i,n in enumerate(names): o+=tx(78+i*142,y+36,16.5,n,'#e2e5ea' if n==on else D2,w=700)+(rr(78+i*142-17,y+h-9,34,3.2,1.6,c,'filter="url(#gw)"')+rr(78+i*142-17,y+h-9,34,3.2,1.6,c) if n==on else '')
    return o+tx(838,y+36,16.5,label,c,'end',700)
def flat(y,names,h=52,on=()):
    w=(832-6*(len(names)-1))/len(names); return ''.join(rr(14+i*(w+6),y,w,h,9,'#1d1f22')+(lit(14+i*(w+6),y,w,h) if n in on else '')+tx(14+i*(w+6)+w/2,y+h/2+6,15,n,'#e2e5ea' if n in on else '#a5a8ae' if n!='DELETE' else '#d8857e',w=700) for i,n in enumerate(names))
KS=[('VELOCITY',.62,'+12 %',True),('PAN',.5,'center',True),('PITCH',.5,'0',True),('LENGTH',.6,'+1/16',True),('TIMING',.45,'-4 ms',True),('HUMAN',.2,'8 %',False)]
SY=437
def slim(mode):
    global NOTES; keep=NOTES
    y=SY; o=songview(y)+barA(y); e=y+BH; px=(860-KW)/4.05
    bh={'zu':58,'edit':58+142+64,'gen':58+186+142+72+66}[mode]; by=1880-bh; top={'zu':69,'edit':68,'gen':66}[mode]
    if mode=='gen': NOTES=shaped()
    sel=(3,2,5) if mode=='edit' else ()
    o+=slimrule(e,px,4,1.8,(0,8))+roll(e+RL,by-e-RL,top,px,1.8,sel=sel); NOTES=keep
    o+=tabs1(by,{'zu':None,'edit':'EDIT','gen':'GENERATE'}[mode],{'zu':'Wavetable Osc','edit':'3 notes','gen':'Idea 128'}[mode])
    if mode=='edit': o+=rr(0,by+58,860,bh,0,'url(#blk)')+kns(by+58+72,KS)+flat(by+58+148,['QUANT','SCALE','SLIDE','COPY','DELETE','MORE'])
    if mode=='gen':
        y=by+58; o+=rr(0,y,860,bh,0,'url(#blk)')+win(y+8,178); hi,lo=y+27,y+167
        for i in range(4): xx=32+i*199; o+=(f'<path d="M{xx} {hi} V{lo}" stroke="#fff" opacity=".13"/>' if i else '')+tx(xx+99,lo-7,14,CH[i][1],'#8f9297',w=700)
        o+=mini(32,hi+2,796,lo-hi-28,shaped(),1.8); P=[(44,hi+80),(250,hi+26),(560,hi+62),(816,hi+92)]
        o+=f'<path d="M{P[0][0]} {P[0][1]} C130 {hi+44} 180 {hi+26} {P[1][0]} {P[1][1]} S480 {hi+46} {P[2][0]} {P[2][1]} S750 {hi+88} {P[3][0]} {P[3][1]}" fill="none" stroke="#dfe2e7" stroke-width="2.4" opacity=".85"/>'+''.join(ring(*p) for p in P)
        o+=kns(y+186+78,[('DENSITY',.6,'60 %',False),('RANGE',.45,'1.5 oct',False),('LEAPS',.3,'30 %',False),('REPEAT',.55,'2 bars',False),('SWING',.2,'12 %',False),('SURPRISE',.25,'25 %',False)])
        o+=krow(y+186+152,[dict(t='STYLE',v='Lo-fi'),dict(t='KEY',v='C Minor'),dict(t='BARS',v='4'),dict(t='PARTS',v='Chords + 1'),dict(t='RULES',v='7 on'),dict(t='LOCK',v='Off')],60)
        o+=krow(y+186+152+66,[dict(t='EVOLVE'),dict(t='KEEP'),dict(t='8 IDEAS'),dict(t='NEW IDEA',n=3,on=True,s=18)],58)
    return o
def now_():
    im='heute'; return f'<image href="img/{im}.jpg" width="860" height="1863"/>'
def tl(ctx,bar,extra='',lab=None): # a short phone: the end of the timeline, the bar and the keyboard's head
    return img('app_playlist',0,0,860,860,0,0,860,860,860,1880)+rr(770,0,90,64,0,'#141517')+menu_ic(806,34)+bar+extra
def tphone(kind,step):
    y=880; o=img('app_playlist_playing',0,0,860,y,0,0,860,y,860,1880)+rr(770,0,90,64,0,'#141517')+menu_ic(806,34)
    keys=img('app_playlist_playing',0,1586,860,294,0,y+BH,860,294,860,1880)
    if kind=='A': o+=(rr(0,0,860,y,0,'#000','opacity=".45"')+moresheet(y) if step else '')+barA(y,bool(step))
    if kind=='B': o+=barB(y,step)
    if kind=='C': o+=barC(y,'rack' if step else 'song')
    return o+keys
def wavebg(y,h): 
    o=rr(0,y,860,h,0,'#202226')
    for i in range(17): xx=20+i*50; o+=(rr(xx,y,50,h,0,'#24262a') if i%8<4 and i<16 else '')
    for i in range(17): xx=20+i*50; o+=f'<path d="M{xx} {y} V{y+h}" stroke="#0e0f12" stroke-width="{2.4 if i%4==0 else 1}" opacity="{.85 if i%4==0 else .45}"/>'
    return o
def clipbars(): return '<g transform="translate(67 0)">'+clipbars_()+'</g>'
def clipbars_():
    o=rr(229,209,204,84,6,'#4d1f22')+rr(229,209,204,26,6,RED)+tx(236,228,14.5,'Break 120','#1a0c0d','start',700)
    for i in range(33): a=max(1.6,26*amp((i+.5)/33)); o+=f'<path d="M{234+i*6} {264-a:.1f} V{264+a:.1f}" stroke="#e07a7d" stroke-width="3.6" stroke-linecap="round"/>'
    return o
def audio(mode):
    y=SY; o=img('app_playlist_playing',0,0,860,y,0,0,860,y,860,1880)+rr(770,0,90,64,0,'#141517')+menu_ic(806,34)+clipbars()+barA(y); e=y+BH; px=200; now=.53
    bh=58+64+142+(64 if mode!='CLIP' else 0); by=1880-bh; h=by-e-RL; yy=e+RL
    o+=slimrule(e,px,4,-1,(0,4),20).replace(rr(0,e,20,RL,0,'#2a2c30')+ic('snap',26,e+23,'#c9ccd2',.62)+ic('play',62,e+23,'#c9ccd2',.62),'')+wavebg(yy,h)
    wx,ww=20,800
    if mode=='CLIP':
        P=[(0,0),(.09,.86),(.42,.86),(.6,.5),(.8,.86),(.92,.86),(1,0)]
        def env(t):
            for (a,b),(c_,d) in zip(P,P[1:]):
                if a<=t<=c_: return b+(d-b)*(t-a)/max(1e-6,c_-a)
            return 0
        Y=lambda v:yy+h-24-(h-60)*v
        o+=wave(wx,yy+20,ww,h-40,now,env=env)+f'<path d="M{wx} {Y(0)} Q{wx+ww*.03} {Y(.8)} {wx+ww*.09} {Y(.86)} L{wx+ww*.42} {Y(.86)} L{wx+ww*.6} {Y(.5)} L{wx+ww*.8} {Y(.86)} L{wx+ww*.92} {Y(.86)} Q{wx+ww*.985} {Y(.8)} {wx+ww} {Y(0)}" fill="none" stroke="#e6e8ec" stroke-width="3"/>'
        for i,(a,b) in enumerate(P[1:-1]): o+=adot(wx+ww*a,Y(b),on=i==2)
        for a in (.045,.955): o+=f'<circle cx="{wx+ww*a}" cy="{Y(.66)}" r="6.5" fill="#d9dce2"/>'
    else:
        S_=HITS_+[1]
        for i,(a,b) in enumerate(zip(S_,S_[1:])):
            xa,xb=wx+ww*a,wx+ww*b; on=i==5
            o+=rr(xa+2,yy+8,xb-xa-4,h-16,9,'#fff',f'fill-opacity="{.05 if i%2 else .02}" stroke="{"#fff" if on else "#4a4d53"}" stroke-width="{2.4 if on else 1}"')+(rr(xa+2,yy+8,xb-xa-4,h-16,9,AR,'opacity=".2"') if on else '')+tx(xa+14,yy+32,15,str(i+1),'#fff' if on else '#8f9297','start',700)
        o+=wave(wx,yy+44,ww,h-64,.57)
    o+=tabs1(by,mode,'Break 120' if mode=='CLIP' else 'Slice 6 of 10',names=AT,c=AR)+rr(0,by+58,860,bh,0,'url(#blk)')
    K={'CLIP':[('LEVEL',.75,'0.0 dB',False),('PAN',.5,'center',True),('SPEED',.5,'1.0x',True),('PITCH',.5,'0 st',True)],'SLICE':[('GAIN',.6,'+2 dB',True),('PITCH',.5,'0 st',True),('REPEAT',.0,'x1',False),('DECAY',1,'100 %',False),('HITS',.4,'10',False)]}[mode]
    k=''.join(kn(860/len(K)*(i+.5),by+58+72,v,n,t,b) for i,(n,v,t,b) in enumerate(K)); o+=k.replace(TC,AR)
    yk=by+58+146
    return o+(flat(yk,['LOAD','REVERSE','NORMALIZE','LOOP','CURVE']) if mode=='CLIP' else flat(yk,['CUT: HITS','SPLIT','JOIN','MUTE'])+flat(yk+58,['REVERSE','SHUFFLE','TO CLIPS','TO PADS']))
S=[('9_schlank',)+sheet('9_schlank',[('Heute (dein Screenshot)',now_()),('Doppeltipp: nur Noten, alles zu',slim('zu')),('EDIT: ohne Diagramm, halb so hoch',slim('edit')),('GENERATE: enger gepackt',slim('gen'))],860,1880),
 ('10_transport',)+sheet('10_transport',[('A  Eine Zeile, Rest hinter den Punkten',tphone('A',0)),('A  Punkte getippt: nach Aufgabe sortiert',tphone('A',1)),('B  Zur Seite wischen: Seite 2',tphone('B',1)),('C  Passt sich an: hier im Rack',tphone('C',1))],860,1258),
 ('11_audio',)+sheet('11_audio',[('CLIP: Fades als Kurvenpunkte, Licht',audio('CLIP')),('SLICE: angetippter Slice leuchtet',audio('SLICE'))],860,1880)]
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
