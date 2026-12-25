# The block under the roll in the drum editor's own look (colours and sizes measured in the real app's picture), the loop's
# row, and GENERATE. python3 draw5.py, node shoot.js.
exec(open('draw4.py').read().split("def close(")[0])
COL[0]='row'
for a,b in (('#17181d','#151619'),('#1f2127','#1b1d20'),('#33363e','#383b3f'),('#282a31','#26282d'),('#565a63','#4d5054'),('#383b43','#2f3237'),('#2a2c33','#2f3236'),('#22242a','#26282d')): DEFS=DEFS.replace(a,b)
DEFS=DEFS.replace('</defs>','<linearGradient id="blk" x2="0" y2="1"><stop offset="0" stop-color="#383b3f"/><stop offset="1" stop-color="#26282d"/></linearGradient><linearGradient id="kb" x2="0" y2="1"><stop offset="0" stop-color="#43464b"/><stop offset="1" stop-color="#24272a"/></linearGradient></defs>')
D2='#8f9297'; TC='#4fbf95'
def cellw(x,y,w,h,r=10): return rr(x,y,w,h,r,'url(#gl)')
def lit(x,y,w,h,c=TC): return rr(x+3,y+2,w-6,h-5,8,'url(#up)','stroke="#73767b" stroke-width="1"')+rr(x+w/2-17,y+h-12,34,3.2,1.6,c,'filter="url(#gw)"')+rr(x+w/2-17,y+h-12,34,3.2,1.6,c)
def kcell(x,y,w,h,t,on=False,sub=None,c=TC,s=15.5):
    o=cellw(x,y,w,h)+(lit(x,y,w,h,c) if on else ''); ink='#e2e5ea' if on else D2
    if sub: return o+tx(x+w/2,y+25,12.5,t,'#7c7f85',w=700)+tx(x+w/2,y+48,17,sub,'#d3d6dc',w=700)
    return o+tx(x+w/2,y+h/2+(4 if on else 6),s,t,ink,w=700)
def krow(y,cells,h=64,x=14,w=832,g=7):
    tot=sum(c.get('n',1) for c in cells); u=(w-g*(tot-1))/tot; o=''; xx=x
    for c in cells:
        n=c.get('n',1); ww=u*n+g*(n-1); o+=kcell(xx,y,ww,h,c['t'],c.get('on'),c.get('v'),s=c.get('s',15.5)); xx+=ww+g
    return o
def kn(cx,cy,v,name,val,bi=False):
    o=''; n=25; z=.5 if bi else 0
    for i in range(n):
        t=i/(n-1); a=math.radians(-240+300*t); on=(min(z,v)-.01<=t<=max(z,v)+.01) and abs(v-z)>.01; X,Y=math.cos(a),math.sin(a)
        o+=f'<path d="M{cx+X*31:.1f} {cy+Y*31:.1f} L{cx+X*39:.1f} {cy+Y*39:.1f}" stroke="{TC if on else "#4b4e53"}" stroke-width="1.8"/>'
    a=math.radians(-240+300*v); X,Y=math.cos(a),math.sin(a)
    o+=f'<circle cx="{cx}" cy="{cy+3}" r="27" fill="#000" opacity=".35"/><circle cx="{cx}" cy="{cy}" r="26" fill="url(#kb)" stroke="#5d6065" stroke-width="1"/><path d="M{cx+X*13:.1f} {cy+Y*13:.1f} L{cx+X*22:.1f} {cy+Y*22:.1f}" stroke="#e6e8ec" stroke-width="2.6"/>'
    return o+tx(cx,cy-51,15.5,name,'#a9adb3',w=700)+tx(cx,cy+63,15.5,val,TC,w=700)
def kns(cy,ks): return ''.join(kn(81+i*139.6,cy,v,n,t,b) for i,(n,v,t,b) in enumerate(ks))
NAMES=['EDIT','VALUES','GENERATE']
def base(y,on,label):
    o=rr(0,y,860,1880-y,13,'url(#blk)')+f'<path d="M12 {y+.7} H848" stroke="#fff" opacity=".17"/>'+cellw(9,y+5,489,63,11)
    for i,n in enumerate(NAMES):
        x=11+i*162; o+=(rr(x,y+7,157,58,9,'url(#up)','stroke="#73767b" stroke-width="1"')+rr(x+61,y+57,35,3.2,1.6,TC,'filter="url(#gw)"')+rr(x+61,y+57,35,3.2,1.6,TC) if n==on else '')+tx(x+78,y+43,17,n,'#e2e5ea' if n==on else D2,w=700)
    return o+tx(842,y+43,17.5,label,TC,'end',700)
def win(y,h): return rr(11,y,838,h,12,'#151619')+rr(32,y+19,796,h-38,0,'#232428')
def ring(x,y): return f'<circle cx="{x}" cy="{y}" r="12" fill="#1a1b1f" stroke="{TC}" stroke-width="2.4"/>'
def editblk(y,label='3 of 11 notes'):
    o=base(y,'EDIT',label)+win(y+79,136); X=lambda s:32+s/5*796; lo,hi=y+79+116,y+79+19
    for i in range(1,5): o+=f'<path d="M{X(i)} {hi} V{lo}" stroke="#fff" opacity=".13"/>'
    for i,(k,s,l,v) in enumerate(sorted(NOTES,key=lambda q:q[1])):
        sl=NOTES.index((k,s,l,v)) in (2,3,5); H=(lo-hi)*v*.92; w=min(22,l*796/5-8); o+=rr(X(s)+3,lo-H,w,H,3,TC if sl else mix('#22332e','#4fae8a',.35))
    P=[(X(1)+13,lo-(lo-hi)*.8*.92),(X(1.9),lo-(lo-hi)*.98),(X(3)+13,lo-(lo-hi)*.7*.92)]
    o+=f'<path d="M{P[0][0]} {P[0][1]} Q{P[1][0]} {P[1][1]-14} {P[2][0]} {P[2][1]}" fill="none" stroke="#dfe2e7" stroke-width="2.4"/>'+ring(*P[0])+ring(P[1][0],P[1][1]+4)+ring(*P[2])
    o+=kns(y+294,[('VELOCITY',.62,'+12 %',True),('PAN',.5,'center',True),('PITCH',.5,'0',True),('LENGTH',.6,'+1/16',True),('TIMING',.45,'-4 ms',True),('HUMAN',.2,'8 %',False)])
    return o+krow(y+374,[dict(t='QUANT'),dict(t='SCALE'),dict(t='SLICE'),dict(t='SLIDE',on=True),dict(t='COPY'),dict(t='PASTE'),dict(t='DELETE')])
def looprow(y,px,a,b,x=0,w=860):
    o=rr(x,y,w,38,0,'#141519')+tx(x+18,y+25,14,'LOOP','#7c7f85','start',700); xa,xb=x+KW+a*px,x+KW+b*px; xb=min(xb,x+w-4)
    o+=rr(xa,y+4,xb-xa,30,7,TC,'opacity=".24"')+rr(xa,y+4,xb-xa,30,7,'none',f'stroke="{TC}" stroke-width="1.6"')+rr(xa,y+4,20,30,6,TC)+rr(xb-20,y+4,20,30,6,TC)
    return o+''.join(f'<path d="M{q} {y+12} v14 M{q+5} {y+12} v14" stroke="#12382a" stroke-width="2"/>' for q in (xa+7.5,xb-12.5))+tx((xa+xb)/2,y+25,14,'1 bar','#bfe9d8',w=700)
def rollview(by,loop,sel=(3,2,5),top=69,notes=None):
    global NOTES; keep=NOTES
    if notes: NOTES=notes
    now=1.8; px=(860-KW)/4.6; e=ED; o=back()
    if loop: o+=looprow(ED,px,0,4); e+=38
    o+=rule(e,0,px,4,now)+roll(e+64,by-e-64-2,top,px,now,sel=sel); NOTES=keep; return o
def edit_screen(loop): return rollview(1433,loop)+editblk(1433)
# ---------- GENERATE
def melody(seed,n=16,span=11):
    r=random.Random(seed); sc=[48,50,51,53,55,56,58,60,62,63,65,67]; i=r.randrange(3,8); o=[]; t=0
    while t<n:
        l=r.choice((1,1,2,2,3)); l=min(l,n-t)
        if r.random()<.8: o.append((sc[i],t/4,l/4*.96,.45+.55*r.random()*(1 if t%4 else 1.1)))
        i=max(0,min(len(sc)-1,i+r.choice((-2,-1,-1,1,1,2,3,-3)))); t+=l
    return [(a,b,c,min(1,d)) for a,b,c,d in o]
def mini(x,y,w,h,ns,now=None,c=TC):
    o=''
    for k,s,l,v in ns:
        on=now is not None and s<=now<s+l; o+=rr(x+s/4*w+1,y+h-6-(k-47)/21*(h-8),max(4,l/4*w-2),max(4,h/24),2,mix(c,'#ffffff',.6) if on else mix('#22332e',c,.35+.6*v))
    return o
def shaped():
    # The idea that follows the curve in the window.
    sc=[48,50,51,53,55,56,58,60,62,63,65,67]; rr_=random.Random(3); o=[]; t=0
    for l in (2,1,1,2,1,2,1,2,1,1,2):
        u=t/16; f=.42+.45*math.sin(min(1,u/.27)*math.pi/2) if u<.27 else .87-.62*((u-.27)/.73)**.8
        i=max(0,min(11,round(f*11)+rr_.choice((-1,0,0,1)))); o.append((sc[i],t/4,l/4*.95,.5+.5*rr_.random())); t+=l
    return o
CH=[('i','Cm9'),('VI','Abmaj7'),('III','Ebmaj7'),('VII','Bb7')]
RULE=[dict(t='STYLE',v='Lo-fi'),dict(t='KEY',v='C Minor'),dict(t='BARS',v='4'),dict(t='SPEED',v='1/16'),dict(t='CHORDS',v='Rolled'),dict(t='RULES',v='7 on')]
def genblk(y,mode):
    o=base(y,'GENERATE','Idea 128' if mode=='one' else 'Ideas 128 - 135'); wy=y+79; wh=236
    if mode=='one':
        o+=win(wy,wh); hi,lo=wy+19,wy+wh-19
        for i in range(4):
            xx=32+i*199; o+=(f'<path d="M{xx} {hi} V{lo}" stroke="#fff" opacity=".13"/>' if i else '')+tx(xx+99,lo-9,14.5,CH[i][1],'#8f9297',w=700)
        o+=mini(32,hi+4,796,lo-hi-38,shaped(),1.8)
        P=[(44,hi+112),(250,hi+36),(560,hi+92),(816,hi+128)]; o+=f'<path d="M{P[0][0]} {P[0][1]} C130 {hi+60} 180 {hi+36} {P[1][0]} {P[1][1]} S480 {hi+70} {P[2][0]} {P[2][1]} S750 {hi+125} {P[3][0]} {P[3][1]}" fill="none" stroke="#dfe2e7" stroke-width="2.4" opacity=".85"/>'+''.join(ring(*p) for p in P)
    else:
        o+=rr(11,wy,838,wh,12,'#151619'); w=199; h=106
        for i in range(8):
            x=22+(i%4)*(w+6.5); yy=wy+9+(i//4)*(h+6); on=i==2
            o+=(rr(x,yy,w,h,8,'url(#up)','stroke="#73767b" stroke-width="1"') if on else rr(x,yy,w,h,8,'#232428'))+mini(x+12,yy+12,w-24,h-40,melody((20,23,26,29,33,35,38,41)[i]),1.8 if on else None)+tx(x+12,yy+h-11,13.5,str(128+i),'#e2e5ea' if on else '#7c7f85','start',700)
            if i in (0,5): o+=f'<path d="M{x+w-20} {yy+h-24} l3.4 7 7.6 1 -5.5 5.3 1.4 7.6 -6.9 -3.7 -6.9 3.7 1.4 -7.6 -5.5 -5.3 7.6 -1 z" fill="{TC}"/>'
    o+=krow(wy+wh+12,[dict(t='CHORDS',on=True),dict(t='MELODY',on=True),dict(t='BASS')]+[],58,14,268)
    o+=krow(wy+wh+12,RULE[:4],58,289,557)
    o+=kns(wy+wh+150,[('DENSITY',.6,'60 %',False),('RANGE',.45,'1.5 oct',False),('LEAPS',.3,'30 %',False),('REPEAT',.55,'2 bars',False),('SWING',.2,'12 %',False),('SURPRISE',.25,'25 %',False)])
    ky=wy+wh+230
    return o+krow(ky,[dict(t='RULES',v='7 on'),dict(t='LOCK',v='Rhythm'),dict(t='EVOLVE',on=mode!='one'),dict(t='KEEP'),dict(t='NEW IDEA' if mode=='one' else '8 NEW IDEAS',n=3,on=True,s=19)],70)
def gen_screen(mode):
    by=1880-622; return rollview(by,True,(),66 if mode=='one' else 65,shaped() if mode=='one' else melody(26))+genblk(by,mode)
def sheet_rules():
    o=gen_screen('one')+rr(0,0,860,1880,0,'#000','opacity=".5"'); y=900
    o+=rr(0,y,860,1300,26,'url(#blk)')+f'<path d="M26 {y+.7} H834" stroke="#fff" opacity=".2"/>'+rr(402,y+12,56,5,2.5,'#8b8e93')+tx(24,y+62,25,'Rules','#e2e5ea','start',700)+tx(104,y+62,18,'7 on',TC,'start',700)
    y+=92
    def sec(t): 
        nonlocal o,y; o+=tx(24,y+18,14.5,t,'#7c7f85','start',700); y+=30
    def grid(its,cols,h=62):
        nonlocal o,y; g=8; w=(812-g*(cols-1))/cols
        for i,(t,on) in enumerate(its): o+=kcell(24+(i%cols)*(w+g),y+(i//cols)*(h+g),w,h,t,on,s=16)
        y+=((len(its)+cols-1)//cols)*(h+g)+16
    sec('START FROM'); grid([('Lo-fi Keys',1),('Acid Line',0),('Bass Line',0),('Arp',0),('House Stabs',0),('Ambient',0),('Trap Lead',0),('My Rules',0)],4)
    sec('NOTES'); grid([('Start on root',1),('End on root',0),('Strong beat = chord',1),('No note twice',0),('Biggest leap: 5th',1),('Low notes stay long',0)],3)
    sec('RHYTHM'); grid([('Call and answer',1),('Repeat with change',1),('Rest before bar 1',0),('Triplets',0),('Follow the kick',0),('Leave room for bass',0)],3)
    sec('CHORDS')
    w=(812-24)/4
    for i,(a,b) in enumerate(CH): o+=kcell(24+i*(w+8),y,w,84,'',i==0)+tx(24+i*(w+8)+w/2,y+36,20,a,'#e2e5ea',w=700)+tx(24+i*(w+8)+w/2,y+60,15,b,D2,w=600)
    y+=100; grid([('7ths and 9ths',1),('Smooth voicings',1),('Spread wide',0)],3)
    grid([('Clear all',0),('Surprise me',0),('Save as my rules',0)],3)
    return o
S=[('7_block',)+sheet('7_block',[('Vorbild: dein Drum-Editor (echtes Bild)',img('app_drums_below',0,0,860,1880,0,0,860,1880,860,1880)),('EDIT neu, ohne Loop-Zeile',edit_screen(False)),('EDIT neu, mit Loop-Zeile',edit_screen(True))],860,1880),
 ('8_generate',)+sheet('8_generate',[('GENERATE: eine Idee formen',gen_screen('one')),('GENERATE: acht Ideen auf einmal',gen_screen('many')),('RULES: Regeln antippen',sheet_rules())],860,1880)]
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
