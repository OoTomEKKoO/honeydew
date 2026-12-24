import math,subprocess
O='#f05a28'; V='#9a7be0'; G='#4fc79a'
W,H=867,681
def rr(x,y,w,h,r,f,extra=''): return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{f}" {extra}/>'
def tx(x,y,s,t,c='#9aa0aa',a='middle',w=600): return f'<text x="{x}" y="{y}" font-size="{s}" fill="{c}" text-anchor="{a}" font-weight="{w}">{t}</text>'
def glass(x,y,w,h): return rr(x,y,w,h,12,'url(#gl)','stroke="#3a3d46" stroke-width="1"')
def key(x,y,w,h,t,on=False,c=O,s=18):
    o=''
    if on:
        o+=rr(x,y,w,h,9,'url(#up)','stroke="#6b707a" stroke-width="1"')
        o+=rr(x+w/2-18,y+h-10,36,4,2,c,'filter="url(#gw)"')+rr(x+w/2-18,y+h-10,36,4,2,c)
    return o+tx(x+w/2,y+h/2+(3 if on else 6),s,t,'#e6e9ef' if on else '#8b9099')
def knob(cx,cy,r,v,label,val,c=O,mod=None):
    o=tx(cx,cy-r-(34 if mod else 24),16,label,'#a4a9b2')
    for i in range(25):
        a=math.radians(130+280*i/24); on=i/24<=v
        x1,y1=cx+(r+7)*math.cos(a),cy+(r+7)*math.sin(a); x2,y2=cx+(r+15)*math.cos(a),cy+(r+15)*math.sin(a)
        o+=f'<line x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2:.1f}" y2="{y2:.1f}" stroke="{c if on and v>0 else "#454954"}" stroke-width="3"/>'
    o+=f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#kn)" stroke="#7b808a" stroke-width="1.5"/>'
    a=math.radians(130+280*v)
    o+=f'<line x1="{cx+r*.55*math.cos(a):.1f}" y1="{cy+r*.55*math.sin(a):.1f}" x2="{cx+r*.88*math.cos(a):.1f}" y2="{cy+r*.88*math.sin(a):.1f}" stroke="#fff" stroke-width="4" stroke-linecap="round"/>'
    if mod:
        lo,hi,now=mod
        p=lambda f,R:(cx+R*math.cos(math.radians(130+280*f)),cy+R*math.sin(math.radians(130+280*f)))
        a0,a1=p(lo,r+22),p(hi,r+22)
        o+=f'<path d="M{a0[0]:.1f} {a0[1]:.1f} A{r+22} {r+22} 0 {1 if hi-lo>.64 else 0} 1 {a1[0]:.1f} {a1[1]:.1f}" stroke="{V}" stroke-width="5" fill="none" stroke-linecap="round"/>'
        n=p(now,r+22); o+=f'<circle cx="{n[0]:.1f}" cy="{n[1]:.1f}" r="7" fill="#fff"/>'
    return o+tx(cx,cy+r+34,17,val,c)
def field(x,y,w,l,v): return tx(x+w/2,y+22,14,l,'#858a94')+tx(x+w/2,y+48,19,v,'#e2e5ea')
NOTES='C2 D2 E2 F2 G2 A2 B2 C3 D3 E3 F3 G3 A3 B3 C4 C3'.split()
VAL=[.1,.45,.3,.6,.8,.25,.5,.9,.35,.7,.55,.2,.65,.4,1,.5]
SNAKE=[0,1,2,3,7,6,5,4,8,9,10,11,15,14,13,12]
def board(x,y,s,path,head,ln,vals,labels,c,off=(),food=None,twin=None):
    o=glass(x,y,s,s); g=s/4
    P=lambda i:(x+g*(i%4)+g/2,y+g*(i//4)+g/2)
    for i in range(16):
        cx,cy=x+g*(i%4)+5,y+g*(i//4)+5; w=g-10; v=vals[i]
        o+=rr(cx,cy,w,w,10,'#24262d','stroke="#363943"')
        if i in off: 
            o+=tx(cx+w/2,cy+w/2+6,18,'–','#555a65'); continue
        h=w*v; o+=f'<clipPath id="c{x}{i}">{rr(cx,cy,w,w,10,"#000")}</clipPath><g clip-path="url(#c{x}{i})">{rr(cx,cy+w-h,w,h,0,c,"opacity=\"0.30\"")}{rr(cx,cy+w-h,w,3,0,c)}</g>'
    pts=[P(i) for i in path]
    d='M'+' L'.join(f'{a:.0f} {b:.0f}' for a,b in pts)
    o+=f'<path d="{d}" stroke="#c9cdd6" opacity=".22" stroke-width="5" fill="none" stroke-linejoin="round" stroke-linecap="round" stroke-dasharray="2 11"/>'
    body=[pts[(head-k)%len(pts)] for k in range(ln) if head-k>=0]
    d='M'+' L'.join(f'{a:.0f} {b:.0f}' for a,b in body)
    o+=f'<path d="{d}" stroke="{c}" stroke-width="22" fill="none" stroke-linejoin="round" stroke-linecap="round" filter="url(#gw)" opacity=".6"/><path d="{d}" stroke="{c}" stroke-width="20" fill="none" stroke-linejoin="round" stroke-linecap="round"/>'
    a,b=body[0]; o+=f'<circle cx="{a}" cy="{b}" r="17" fill="#fff"/><circle cx="{a}" cy="{b}" r="11" fill="{c}"/>'
    if twin:
        th,tl=twin; tb=[pts[th-k] for k in range(tl)]
        d='M'+' L'.join(f'{a:.0f} {b:.0f}' for a,b in tb)
        o+=f'<path d="{d}" stroke="#d8dbe2" stroke-width="12" fill="none" stroke-linejoin="round" stroke-linecap="round" opacity=".85"/>'
    if food is not None:
        a,b=P(food); o+=f'<circle cx="{a+g*.27}" cy="{b-g*.27}" r="11" fill="{G}" filter="url(#gw)"/><circle cx="{a+g*.27}" cy="{b-g*.27}" r="10" fill="{G}"/>'
    for i in range(16):
        if i in off: continue
        cx,cy=x+g*(i%4)+13,y+g*(i//4)+g-14
        o+=f'<text x="{cx}" y="{cy}" font-size="17" fill="#eef0f4" font-weight="700" stroke="#1b1c21" stroke-width="4" paint-order="stroke">{labels[i]}</text>'
    return o
def card(title,inner,h=H):
    return rr(0,0,W,h,18,'#292b33')+f'<path d="M0 18 a18 18 0 0 1 18 -18 h{W-36} a18 18 0 0 1 18 18 v44 a14 14 0 0 1 -14 14 h-{W-28} a14 14 0 0 1 -14 -14 z" fill="{O}"/>'+tx(W/2,46,23,title,'#17181c',w=700)+inner
def tabs(on,y=88):
    n=['NOTE','GATE','VEL','CHANCE','RATCHET','MOD']; o=glass(14,y,W-28,58); w=(W-28)/6
    for i,t in enumerate(n): o+=key(14+i*w+5,y+5,w-10,48,t,i==on,V if i==5 else O)
    return o
def side(kn,x=472):
    o='';cw=(W-14-x)/3
    for i,k in enumerate(kn): o+=knob(x+cw*(i%3)+cw/2,248+150*(i//3),34,*k)
    return o
def fields(y=600):
    o=glass(14,y,W-28,66); f=[('DIR','Forward'),('SPEED','1/16'),('SHAPE','Snake'),('KEY','C'),('SCALE','Major')]; w=(W-28)/5
    for i,(l,v) in enumerate(f):
        o+=field(14+i*w,y,w,l,v)
        if i: o+=f'<line x1="{14+i*w}" x2="{14+i*w}" y1="{y+16}" y2="{y+50}" stroke="#4a4e58"/>'
    return o
def keys(x,y,w,ts,on=(),c=O):
    o=glass(x,y,w,54); k=w/len(ts)
    for i,t in enumerate(ts): o+=key(x+i*k+4,y+5,k-8,44,t,t in on,c,17)
    return o
K=[(1,'STEPS','16'),(.5,'SHIFT','0'),(.33,'OCTAVE','C2'),(.2,'RANGE','2 oct'),(.66,'GATE','100 %'),(0,'SWING','0 %')]
K=[(v,l,t) for v,l,t in K]
B=430
A=card('SNAKE',tabs(0)+board(14,158,B,SNAKE,6,4,VAL,NOTES,O,off=(11,),food=9)+side(K)+keys(472,530,W-14-472,['DICE','DRAW','FOOD','TWIN'],('FOOD',),G)+fields())
cu=[.5+.4*math.sin(i/16*2*math.pi) for i in range(16)]
cl=[f'{round(200*v-100):+d}' for v in cu]
def slot(y,n,t,d,on):
    x=472;w=W-14-x; o=rr(x,y,w,62,10,'url(#up)' if on else '#212329',f'stroke="{V if on else "#3a3d46"}" stroke-width="{2 if on else 1}"')
    if t: return o+tx(x+16,y+26,17,t[0],'#e6e9ef','start')+tx(x+16,y+48,14,t[1],'#9aa0aa','start')+tx(x+w-16,y+38,20,d,V,'end')
    return o+tx(x+w/2,y+37,17,'+ TARGET','#717682')
M=card('SNAKE',tabs(5)+board(14,158,B,SNAKE,6,4,cu,cl,V)+slot(158,1,('CUTOFF','Filter'),'+60 %',True)+slot(227,2,('WAVE','Sting'),'−25 %',False)+slot(296,3,None,'',False)
 +knob(530,444,32,.8,'DEPTH','+60 %',V)+knob(662,444,32,.3,'GLIDE','30 ms',V)+rr(738,392,115,92,12,V,'filter="url(#gw)" opacity=".5"')+rr(738,392,115,92,12,V)+tx(795,446,23,'MAP','#17181c',w=800)+keys(472,530,W-14-472,['DICE','WAVE','CLEAR'])+fields())
def filt():
    o=''
    ks=[(.42,'CUTOFF','42',(.18,.72,.6)),(.3,'RESO','30',None),(.5,'DRIVE','50',None),(.6,'ENV','60',None),(1,'MIX','100 %',None)]
    for i,(v,l,t,mo) in enumerate(ks): o+=knob(90+i*172,196,44,v,l,t,G if i<2 else O,mo)
    o+=rr(14,92,152,196,14,'none',f'stroke="{V}" stroke-width="3" stroke-dasharray="8 6"')
    return card('FILTER',o,300)
own=[0,5,10,15,14,13,9,8,12,4,1,2,3,7,6,11]
own=[0,4,5,1,2,6,10,9,13,14,15,11]
D=card('SNAKE',tabs(0)+board(14,158,B,own,7,5,VAL,NOTES,O,off=(3,7,8,12))+side(K)+keys(472,530,W-14-472,['DICE','DRAW','FOOD','TWIN'],('DRAW',))+fields())
T=card('SNAKE',tabs(0)+board(14,158,B,SNAKE,5,4,VAL,NOTES,O,twin=(13,3),food=2)+side(K)+keys(472,530,W-14-472,['DICE','DRAW','FOOD','TWIN'],('TWIN','FOOD'))+fields())
DEF=f'''<defs><linearGradient id="gl" x2="0" y2="1"><stop offset="0" stop-color="#17181d"/><stop offset="1" stop-color="#1e2026"/></linearGradient><linearGradient id="up" x2="0" y2="1"><stop offset="0" stop-color="#53575f"/><stop offset="1" stop-color="#363941"/></linearGradient><linearGradient id="kn" x2="0" y2="1"><stop offset="0" stop-color="#565a63"/><stop offset="1" stop-color="#2a2c33"/></linearGradient><filter id="gw" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="7"/></filter></defs>'''
def page(name,parts):
    y=24;b=''
    for cap,svg,h in parts:
        if cap: b+=tx(24,y+22,21,cap,'#c9cdd6','start'); y+=40
        b+=f'<g transform="translate(24 {y})">{svg}</g>'; y+=h+26
    html=f'<body style="margin:0;background:#121318"><svg xmlns="http://www.w3.org/2000/svg" width="{W+48}" height="{y}" font-family="Open Sans,Noto Sans,DejaVu Sans,sans-serif">{DEF}{b}</svg></body>'
    open(name+'.html','w').write(html)
page('snake_1',[('NOTE: Feld statt Knöpfe, die Schlange kriecht sichtbar',A,H)])
page('snake_2',[('MOD: MAP drücken, Regler antippen, fertig',M,H),('So sieht man es am Zielregler',filt(),300)])
page('snake_3',[('DRAW: eigenen Weg mit dem Finger malen',D,H),('TWIN + FOOD: zweite Schlange und Futter',T,H)])
