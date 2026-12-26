# The lower editor thought through again: larger, fewer parts, nothing twice. python3 draw8.py, node shoot.js.
exec(open('draw7.py').read().split("S=[('12_transport'")[0])
def bk(cx,cy,r,v,name,val,bi=False,c=TC):
    o='';n=31;z=.5 if bi else 0
    for i in range(n):
        t=i/(n-1);a=math.radians(-240+300*t);on=(min(z,v)-.01<=t<=max(z,v)+.01) and abs(v-z)>.01;X,Y=math.cos(a),math.sin(a)
        o+=f'<path d="M{cx+X*(r+7):.1f} {cy+Y*(r+7):.1f} L{cx+X*(r+17):.1f} {cy+Y*(r+17):.1f}" stroke="{c if on else "#4b4e53"}" stroke-width="2.4"/>'
    a=math.radians(-240+300*v);X,Y=math.cos(a),math.sin(a)
    o+=f'<circle cx="{cx}" cy="{cy+5}" r="{r+1}" fill="#000" opacity=".4"/><circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#kb)" stroke="#62656b" stroke-width="1.3"/><circle cx="{cx}" cy="{cy}" r="{r-7}" fill="url(#up)" opacity=".5"/><path d="M{cx+X*r*.5:.1f} {cy+Y*r*.5:.1f} L{cx+X*r*.84:.1f} {cy+Y*r*.84:.1f}" stroke="#f0f2f5" stroke-width="3.4" stroke-linecap="round"/>'
    return o+tx(cx,cy-r-30,16.5,name,'#b4b8be',w=700)+tx(cx,cy+r+38,19,val,c,w=700)
def bks(cy,ks,r=40): return ''.join(bk(860/len(ks)*(i+.5),cy,r,v,n,t,b) for i,(n,v,t,b) in enumerate(ks))
def big(x,y,w,h,t,s=21): return rr(x,y+3,w,h,14,'#000','opacity=".35"')+rr(x,y,w,h,14,'url(#up)','stroke="#7b7f86" stroke-width="1.3"')+rr(x+w/2-26,y+h-13,52,3.6,1.8,TC,'filter="url(#gw)"')+rr(x+w/2-26,y+h-13,52,3.6,1.8,TC)+tx(x+w/2,y+h/2+4,s,t,'#f0f2f5',w=700)
def fk(x,y,w,h,t,sub=None,on=False): # a flat key, larger than before
    o=rr(x,y,w,h,12,'#1b1c1f','stroke="#0f1012" stroke-width="1"')+(rr(x+3,y+3,w-6,h-6,10,'url(#up)','stroke="#73767b"')+rr(x+w/2-17,y+h-11,34,3.2,1.6,TC) if on else '')
    return o+(tx(x+w/2,y+h*.38,13.5,sub,'#85888e',w=700)+tx(x+w/2,y+h*.74,19,t,'#e2e5ea',w=700) if sub else tx(x+w/2,y+h/2+6,17,t,'#e2e5ea' if on else '#a9adb3',w=700))
def frame(bh,on,label,notes=None,top=67,sel=(),over=None,tabs=True):
    global NOTES,barA; keep,kb=NOTES,barA; by=1880-bh; y=231 if bh<420 else 170; o=songview(y).replace(rr(770,0,90,64,0,'#141517')+menu_ic(806,34),head())+barD(y); e=y+BH; px=(860-KW)/4.05
    if notes: NOTES=notes
    o+=slimrule(e,px,4,1.8,(0,8))+roll(e+RL,by-e-RL,top,px,1.8,sel=sel)
    if over: o+=over(e+RL,by,px)
    NOTES=keep
    return o+rr(0,by,860,bh,0,'url(#blk)')+(tabs1(by,on,label,64) if tabs else f'<path d="M0 {by+.7} H860" stroke="#fff" opacity=".17"/>'),by+(64 if tabs else 0)
SH=shaped()
def curve(y0,by,px):
    x=lambda t:KW+t*px; o=rr(KW,y0,860-KW,by-y0,0,'#101114','opacity=".12"'); P=[(x(.12),y0+430),(x(1.1),y0+165),(x(2.6),y0+330),(x(3.85),y0+480)]
    o+=f'<path d="M{P[0][0]} {P[0][1]} C{x(.45)} {y0+260} {x(.75)} {y0+165} {P[1][0]} {P[1][1]} S{x(2.2)} {y0+260} {P[2][0]} {P[2][1]} S{x(3.5)} {y0+470} {P[3][0]} {P[3][1]}" fill="none" stroke="#f0f2f5" stroke-width="4" opacity=".9"/>'
    for i,p in enumerate(P): o+=(f'<circle cx="{p[0]}" cy="{p[1]}" r="34" fill="{TC}" opacity=".18"/>' if i==1 else '')+f'<circle cx="{p[0]}" cy="{p[1]}" r="17" fill="#1a1b1f" stroke="{TC}" stroke-width="4"/>'
    for i in range(4): o+=rr(x(i)+8,by-44,100,32,8,'#1b1c1f','opacity=".85"')+tx(x(i)+58,by-22,16,CH[i][1],'#d3d6dc',w=700)
    return o
def G1():
    o,y=frame(400,'GENERATE','Lo-fi, C Minor',SH,66,over=curve)
    o+=bks(y+114,[('DENSITY',.6,'60 %',False),('RANGE',.45,'1.5 oct',False),('LEAPS',.3,'30 %',False),('SURPRISE',.25,'25 %',False)])
    y+=226; return o+fk(14,y,150,92,'7 on','RULES')+fk(172,y,150,92,'Off','LOCK')+fk(330,y,110,92,'KEEP')+big(450,y,396,92,'NEW IDEA',24)
def G2():
    o,y=frame(520,'GENERATE','Idea 128',SH,65); x0,y0,w,h=14,y+14,520,428
    o+=rr(x0,y0,w,h,16,'#151619')
    for i in range(13):
        for j in range(11):
            X,Y=x0+30+i*38.4,y0+30+j*36.8; d=math.hypot(X-350,Y-(y0+150)); a=max(.10,1-d/170); o+=f'<circle cx="{X}" cy="{Y}" r="{2.2+4.5*max(0,1-d/150):.1f}" fill="{TC if d<150 else "#6d7076"}" opacity="{a:.2f}"/>'
    o+=f'<path d="M150 {y0+330} C200 {y0+260} 260 {y0+290} 350 {y0+150}" fill="none" stroke="{TC}" stroke-width="3" opacity=".45" stroke-dasharray="2 9" stroke-linecap="round"/><circle cx="350" cy="{y0+150}" r="52" fill="{TC}" opacity=".16"/><circle cx="350" cy="{y0+150}" r="30" fill="url(#up)" stroke="{TC}" stroke-width="4"/>'
    o+=tx(x0+w/2,y0+24,15,'WILD','#a9adb3',w=700)+tx(x0+w/2,y0+h-12,15,'SAFE','#a9adb3',w=700)+f'<g transform="rotate(-90 {x0+18} {y0+h/2})">{tx(x0+18,y0+h/2+5,15,"SPARSE","#a9adb3",w=700)}</g><g transform="rotate(90 {x0+w-18} {y0+h/2})">{tx(x0+w-18,y0+h/2+5,15,"DENSE","#a9adb3",w=700)}</g>'
    for i,(s,t) in enumerate((('STYLE','Lo-fi'),('KEY','C Minor'),('RULES','7 on'),('LOCK','Rhythm'))): o+=fk(546+i%2*154,y0+i//2*88,146,80,t,s)
    o+=fk(546,y0+176,146,80,'KEEP')+fk(700,y0+176,146,80,'EVOLVE')
    return o+big(546,y0+264,300,164,'NEW IDEA',26)
def card(x,y,w,h,ns,num,on,star=False,o_=1):
    o=rr(x,y+4,w,h,18,'#000','opacity=".35"')+rr(x,y,w,h,18,'url(#up)' if on else '#1b1c1f','stroke="#73767b" stroke-width="1.3"' if on else 'stroke="#33353a"')+rr(x+14,y+14,w-28,h-66,10,'#151619')
    for i in range(1,4): o+=f'<path d="M{x+14+(w-28)*i/4} {y+22} v{h-82}" stroke="#fff" opacity=".08"/>'
    o+=mini(x+26,y+26,w-52,h-92,ns,1.8 if on else None)+tx(x+22,y+h-20,19,f'Idea {num}','#e2e5ea','start',700)+tx(x+w-22,y+h-20,16,'Cm9  Abmaj7  Ebmaj7  Bb7' if on else '',D2,'end',600)
    return f'<g opacity="{o_}">{o}</g>'
def G3():
    o,y=frame(520,'GENERATE','Lo-fi, C Minor',SH,65)
    o+=card(-430,y+26,500,216,melody(26),127,0,o_=.55)+card(790,y+26,500,216,melody(33),129,0,o_=.55)+card(84,y+14,692,240,SH,128,1)
    o+=''.join(f'<circle cx="{430+(i-3.5)*18}" cy="{y+274}" r="{5 if i==2 else 3.6}" fill="{TC if i==2 else "#5b5e64"}"/>' for i in range(8))
    yy=y+294; o+=''.join(fk(14+i*167.6,yy,161,72,t,s) for i,(s,t) in enumerate((('STYLE','Lo-fi'),('DENSITY','60 %'),('RANGE','1.5 oct'),('SURPRISE','25 %'),('RULES','7 on'))))
    return o+fk(14,yy+80,161,74,'KEEP')+fk(182,yy+80,161,74,'EVOLVE')+big(350,yy+80,496,74,'8 NEW IDEAS',22)
def G4():
    o,y=frame(520,'GENERATE','Idea 128',SH,65); o+=rr(14,y+14,832,286,16,'#17181b')
    rows=[[('A','n'),('lo-fi','w'),('melody with chords','w')],[('in','n'),('C Minor','w'),('over','n'),('4 bars','w')],[('fairly dense','s'),('and a little wild,','s')],[('starts on the root,','w'),('repeats every 2 bars','w')]]
    for i,r in enumerate(rows):
        ws=[len(t)*13.6+(34 if k!='n' else 6) for t,k in r]; x=38; yy=y+34+i*64
        for (t,k),w in zip(r,ws):
            if k!='n': o+=rr(x,yy,w,52,11,'#2a2c30','stroke="#3c3f44"')+(rr(x+9,yy+44,(w-18),3.4,1.7,'#4b4e53')+rr(x+9,yy+44,(w-18)*(.6 if 'dense' in t else .25),3.4,1.7,TC) if k=='s' else '')
            o+=tx(x+w/2,yy+(32 if k=='s' else 34),23,t,'#eef0f3' if k!='n' else '#85888e',w=600 if k!='n' else 500); x+=w+10
    yy=y+314; o+=''.join(fk(14+i*140,yy,132,142,t,s) for i,(s,t) in enumerate((('LOCK','Off'),('KEEP','2'))))
    return o+big(294,yy,552,142,'NEW IDEA',28)
IC={'QUANT':'M-12 -10 v20 M0 -10 v20 M12 -10 v20','COPY':'M-10 -4 h14 v14 h-14 z M-4 -4 v-6 h14 v14 h-6','DELETE':'M-10 -8 h20 M-7 -8 l1.5 18 h11 l1.5 -18 M-4 -12 h8','SLICE':'M0 -13 v26 M-12 -6 h8 M4 -6 h8 M-12 6 h8 M4 6 h8','MORE':''}
def ik(x,y,w,h,n):
    c='#d8857e' if n=='DELETE' else '#c3c7cd'; g=''.join(f'<circle cx="{d}" r="3.4" fill="{c}"/>' for d in (-11,0,11)) if n=='MORE' else f'<path d="{IC[n]}" fill="none" stroke="{c}" stroke-width="2.8" stroke-linejoin="round" stroke-linecap="round"/>'
    return rr(x,y,w,h,12,'#1b1c1f')+f'<g transform="translate({x+w/2} {y+h/2-9})">{g}</g>'+tx(x+w/2,y+h-12,13.5,n,'#85888e',w=700)
def E1():
    o,y=frame(232,'EDIT','3 notes',sel=(3,2,5),top=68); o+=bks(y+0,[],1)
    F=[('VELOCITY','102',.62),('LENGTH','1/8',.5),('PITCH','C4',.5),('TIMING','-4 ms',.45)]
    for i,(n,v,p) in enumerate(F):
        x=14+i*210; o+=rr(x,y+12,202,78,12,'#17181b')+f'<clipPath id="q{i}"><rect x="{x}" y="{y+12}" width="202" height="78" rx="12"/></clipPath><g clip-path="url(#q{i})">'+rr(x,y+12,202*p,78,0,TC,'opacity=".22"')+rr(x+202*p-3,y+12,3,78,0,TC)+'</g>'+tx(x+14,y+37,14,n,'#a9adb3','start',700)+tx(x+14,y+72,25,v,'#f0f2f5','start',700)
    return o+''.join(ik(14+i*168,y+98,160,60,n) for i,n in enumerate(('QUANT','SLICE','COPY','DELETE','MORE')))
def E2():
    o,y=frame(350,'EDIT','3 notes',sel=(3,2,5),top=68); o+=bks(y+112,[('VELOCITY',.62,'+12 %',True),('LENGTH',.6,'+1/16',True),('PITCH',.5,'0',True),('TIMING',.45,'-4 ms',True)])
    return o+''.join(ik(14+i*168,y+212,160,62,n) for i,n in enumerate(('QUANT','SLICE','COPY','DELETE','MORE')))
def E3():
    def over(y0,by,px):
        o=f'<defs><linearGradient id="fd" x2="0" y2="1"><stop offset="0" stop-color="#15161a" stop-opacity="0"/><stop offset=".35" stop-color="#15161a" stop-opacity=".88"/><stop offset="1" stop-color="#15161a"/></linearGradient></defs>'+rr(KW,by-250,860-KW,250,0,'url(#fd)')
        for k,s,l,v in NOTES:
            x=KW+s*px+2; H=150*v; w=l*px-5
            if x<850: o+=rr(x,by-H,w,H,0,TC,'opacity=".16"')+rr(x,by-H-3,min(w,850-x),7,3.5,'#e2e5ea')
        return o
    o,y=frame(64,'VALUES','Velocity',top=68,over=over); return o
S=[('14_generate',)+sheet('14_generate',[('1  Kurve direkt in den Noten',G1()),('2  Klangfeld: ein Punkt statt Regler',G2()),('3  Ideen als Karten zum Wischen',G3()),('4  Regeln als Satz',G4())],860,1880),
 ('15_edit',)+sheet('15_edit',[('EDIT 1  Große Wertefelder, eine Reihe',E1()),('EDIT 2  Vier große Regler',E2()),('VALUES  Anschlag direkt im Raster',E3())],860,1880)]
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
