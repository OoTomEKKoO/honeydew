# The remaining pages of the approved pattern, the playlist with the new bar, and the phone on its side. python3 draw10.py, node shoot.js.
exec(open('draw9.py').read().split("S=[one('16_")[0])
def fieldk(x,y,w,h,name,val): return cellw(x,y,w,h,12)+tx(x+18,y+32,14,name,'#85888e','start',700)+tx(x+18,y+64,21,val,'#e2e5ea','start',700)+dn(x+w-28,y+h/2,'#8f9297')
def pageb(y,names,on,label,ks,keys,c=TC,field=None):
    global TC
    ks=ks+[None]*(6-len(ks)); real=[k or ('',0,'',False) for k in ks]
    o=block(y,names,on,label,[k for k in ks if k],keys,c)
    return o+(fieldk(81+4*139.6-60,y+98,260,90,*field) if field else '')
def values_(y,c=TC):
    o=base(y,'VALUES','Velocity'); 
    o+=cellw(11,y+78,KW-6,210,11)+rr(14,y+81,KW-12,100,9,'url(#up)','stroke="#73767b"')+tx(50,y+136,15,'VEL','#e2e5ea',w=700)+rr(35,y+162,30,3.2,1.6,TC)+tx(50,y+240,15,'PAN',D2,w=700)
    x0=KW+10; px=(860-KW)/4.05; o+=rr(x0-4,y+78,860-x0-7,210,11,'#151619')
    for i in range(5): o+=f'<path d="M{KW+i*px} {y+84} v198" stroke="#fff" opacity=".09"/>'
    for i,(k,s,l,v) in enumerate(NOTES):
        x=KW+s*px+6; H=180*v; 
        if x<820: o+=rr(x,y+280-H,24,H,3,mix('#22332e','#4fae8a',.4+.6*v) if i not in (2,3,5) else TC)+rr(x-2,y+277-H,28,6,3,'#e2e5ea')
    return o
def rollp(b,sel=(3,2,5)):
    y=300; by=1580; e=y+BH; px=(860-KW)/4.05
    return songview(y).replace(rr(770,0,90,64,0,'#141517')+menu_ic(806,34),head())+barD(y)+slimrule(e,px,4,1.8,(0,8))+roll(e+RL,by-e-RL,67,px,1.8,sel=sel,ghost=False)+b(by)
def audp(mode,b):
    y=300; by=1580; e=y+BH; yy=e+RL; h=by-yy; wx,ww=20,800
    o=songview(y).replace(rr(770,0,90,64,0,'#141517')+menu_ic(806,34),head()+clipbars())+barD(y)+slimrule(e,200,4,-1,(0,4),20).replace(rr(0,e,20,RL,0,'#2a2c30')+ic('snap',26,e+23,'#c9ccd2',.62)+ic('play',62,e+23,'#c9ccd2',.62),'')+wavebg(yy,h)
    if mode=='WARP':
        o+=wave(wx,yy+70,ww,h-90,.53)
        for i,t in enumerate(HITS_):
            xx=wx+ww*t
            if i in (2,5,7): o+=f'<path d="M{xx:.1f} {yy+40} V{by}" stroke="#fff" stroke-width="2.2" opacity=".7"/><path d="M{xx-17} {yy+10} h34 v24 l-17 17 l-17 -17 z" fill="{AR}" stroke="#fff" stroke-width="2.2"/>'
            else: o+=f'<circle cx="{xx}" cy="{yy+28}" r="7" fill="#8b9099"/>'
    else:
        S_=HITS_+[1]
        for i,(a,b_) in enumerate(zip(S_,S_[1:])):
            xa,xb=wx+ww*a,wx+ww*b_; on=i==5
            o+=rr(xa+2,yy+8,xb-xa-4,h-16,9,'#fff',f'fill-opacity="{.05 if i%2 else .02}" stroke="{"#fff" if on else "#4a4d53"}" stroke-width="{2.4 if on else 1}"')+(rr(xa+2,yy+8,xb-xa-4,h-16,9,AR,'opacity=".2"') if on else '')+tx(xa+14,yy+34,16,str(i+1),'#fff' if on else '#8f9297','start',700)
        o+=wave(wx,yy+50,ww,h-70,.57)
    return o+b(by)
GK=[('QUANT',.8,'80 %',False),('SWING',.2,'12 %',False),('STRUM',.0,'0 ms',False),('LEGATO',.5,'50 %',False)]
WK=[('TIGHTEN',.6,'60 %',False),('SWING',.2,'12 %',False),('HITS',.4,'10',False),('CLIP BPM',.5,'120',False)]
SK=[('LEVEL',.6,'+2 dB',True),('PAN',.5,'center',True),('PITCH',.5,'0 st',True),('REPEAT',.0,'x1',False),('DECAY',1,'100 %',False),('HITS',.4,'10',False)]
def playlist():
    y=1478; o=img('app_playlist',0,0,860,y,0,0,860,y,860,1880)+rr(226,0,634,64,0,'#141517')
    o+=rr(228,3,204,24,6,'#6d3438')+tx(246,21,14.5,'INTRO','#e2e5ea','start',700)+rr(436,3,224,24,6,'#2c6b55')+tx(454,21,14.5,'VERSE','#e2e5ea','start',700)
    # the loop runs out of the picture and ends at the edge, not before it
    o+=rr(433,35,440,27,0,TC,'opacity=".3"')+rr(433,35,15,27,6,TC)+tx(560,54,14.5,'LOOP 4 bars','#c9efe0',w=700)
    o+=rr(676,0,190,32,0,'#141517')+icn('auto',704,17,.8,.58)+icn('map',756,17,.8,.62)+f'<path d="M795 9 h24 M795 17 h24 M795 25 h24" stroke="#c9ccd2" stroke-width="3" stroke-linecap="round"/>'
    o+=rr(433,64,427,58,0,TC,'opacity=".12"')
    cy=209; w=206
    for j in range(2):
        x=433+j*w; o+=rr(x+1,cy,w-3,84,6,'#4d1f22')+rr(x+1,cy,w-3,24,6,AR)+tx(x+9,cy+18,14.5,'Break 120','#1a0c0d','start',700)
        for i in range(33): a=max(1.6,26*amp((i+.5)/33)); o+=f'<path d="M{x+6+i*6} {cy+54-a:.1f} V{cy+54+a:.1f}" stroke="#e07a7d" stroke-width="3.6" stroke-linecap="round"/>'
    o+=barD(y); k=img('app_playlist',0,1586,860,294,0,y+BH,860,318,860,1880)
    return o+k+icn('keys',833,y+BH+28,.75,.66)+icn('hide',833,y+BH+72,.75,.66)
def side(kind):
    global TC
    GW=1240; H=860; T=76; by=H-T; X=GW+8; o=rr(0,0,1880,H,0,'#17181c')
    if kind=='roll':
        px=(GW-KW)/4.05; o+=f'<svg width="{GW}" height="{by}" viewBox="0 0 {GW} {by}">'+slimrule(0,px,4,1.8,(0,8)).replace('H860','H1240')+rr(860,0,380,RL,0,'#2a2c30')+rr(860,3,380,RL-6,0,TC,'opacity=".26"')
        for i in range(17):
            xx=KW+i*px/4
            if xx>850: o+=f'<path d="M{xx} {24 if i%4==0 else 35} V{RL}" stroke="#fff" opacity=".35"/>'+(tx(xx+8,20,14.5,f'1.{i//4+1}' if i<16 else '2','#c9ccd2','start',700) if i%4==0 else '')
        o+=roll(RL,by-RL,65,px,1.8,w=GW,sel=(3,2,5),ghost=False)+'</svg>'; names,on,lab,ks,keys,c=TN,'NOTE','3 notes',KN,['QUANT','SLIDE','SLICE','MORE','COPY','PASTE','DELETE'],TC
    else:
        o+=rr(0,0,GW,RL,0,'#2a2c30')+rr(20,3,GW-60,RL-6,6,TC,'opacity=".26"')+rr(20,3,14,RL-6,5,TC)+rr(GW-54,3,14,RL-6,5,TC); ww=GW-60
        o+=rr(0,RL,GW,by-RL,0,'#202226')
        for i in range(17): xx=20+i*ww/16; o+=(rr(xx,RL,ww/16,by-RL,0,'#24262a') if i%8<4 and i<16 else '')+f'<path d="M{xx} {RL} V{by}" stroke="#0e0f12" stroke-width="{2.4 if i%4==0 else 1}" opacity=".7"/>'+(tx(xx+(22 if i==0 else 8),20,14.5,'1' if i==0 else f'1.{i//4+1}','#c9ccd2','start',700) if i%4==0 and i<16 else '')
        env=lambda t: min(1,t/.07,(1-t)/.1)*.86
        Y=lambda v:by-20-(by-RL-60)*v; o+=wave(20,RL+20,ww,by-RL-40,.53,env=env)+f'<path d="M20 {Y(0)} Q{20+ww*.02} {Y(.8)} {20+ww*.07} {Y(.86)} L{20+ww*.9} {Y(.86)} Q{20+ww*.98} {Y(.8)} {20+ww} {Y(0)}" fill="none" stroke="#e6e8ec" stroke-width="3"/>'+adot(20+ww*.07,Y(.86))+adot(20+ww*.9,Y(.86))
        names,on,lab,ks,keys,c=TA,'CLIP','Break 120',KA,['LOAD','M','LOOP','MORE','NORM','REV','COPY'],AR
    k_=TC; TC=c; P=1880-X
    o+=rr(X,0,P,by,0,'url(#blk)')+cellw(X+10,8,440,62,11)
    for i,n in enumerate(names):
        x=X+12+i*146; o+=(rr(x,10,142,58,9,'url(#up)','stroke="#73767b"')+rr(x+53,60,35,3.2,1.6,c) if n==on else '')+tx(x+71,45,16.5,n,'#e2e5ea' if n==on else D2,w=700)
    o+=dn(X+500,39,'#c9ccd2')+f'<path d="M{X+566} 30 h26 M{X+566} 39 h26 M{X+566} 48 h26" stroke="#c9ccd2" stroke-width="3.2" stroke-linecap="round"/>'
    for i,(n,v,t,b) in enumerate(ks): o+=f'<g transform="translate({X+P*(i%3+.5)/3} {216+i//3*200}) scale(1.25)">{kn(0,0,v,n,t,b)}</g>'
    w=(P-24-21)/4
    for i,n in enumerate(keys): x=X+12+i%4*(w+7); yy=590+i//4*78; o+=cellw(x,yy,w,70)+tx(x+w/2,yy+41,15.5,n,'#d8857e' if n=='DELETE' else '#a9adb3',w=700)
    o+=tx(X+12+3.5*(w+7)-3,590+78+42,16,lab,c,w=700); TC=k_
    o+=rr(0,by,1880,T,0,'#232528')+f'<path d="M0 {by+.7} H1880" stroke="#fff" opacity=".16"/>'
    for i,n in enumerate(('song','mixer','rack','samples')): o+=icn(n,60+i*90,by+34,1 if i==0 else .45,.9)+(lamp_(60,by+62,28) if i==0 else '')
    return o+icn('rewind',780,by+38,.75,.92)+play(840,by+8,200,60)+icn('rec',1100,by+38,1,.92)+tx(1200,by+46,23,'120','#c9ccd2',w=700)+icn('undo',1720,by+38,.9,.95)+icn('redo',1810,by+38,.3,.95)
def one_(n,o,w=860,h=1880): return (n,)+sheet(n,[('',o)],w,h)
S=[one_('19_groove',rollp(lambda y:pageb(y,TN,'GROOVE','3 notes',GK,['APPLY','LEGATO','DOUBLE','HALF','REVERSE','RESET','MORE'],field=('GRID','1/16')))),
 one_('20_values',rollp(values_)),
 one_('21_warp',audp('WARP',lambda y:pageb(y,TA,'WARP','3 markers',WK,['SYNC','FIT','PIN ALL','UNPIN','TO BEAT','CLEAR','MORE'],AR,('MODE','Beats')))),
 one_('22_slice',audp('SLICE',lambda y:pageb(y,TA,'SLICE','Slice 6 of 10',SK,['CUT AT','M','SPLIT','JOIN','REV','TO PADS','MORE'],AR))),
 one_('23_playlist',playlist()),one_('24_quer_roll',side('roll'),1880,860),one_('25_quer_audio',side('audio'),1880,860)]
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
