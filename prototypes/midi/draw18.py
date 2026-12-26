# Fades and warp: one narrow row under the ruler, the loupe built into the block. python3 draw18.py, node shoot.js.
LIB2=1
exec(open('draw17.py').read())
AC=mx(RED_,'#ffffff',.06); FRH=34; CUTS=[0,.25,.375,.5,.75,.875,1]; WX,WW=KW,770
SH_={'lin':lambda u:u,'soft':lambda u:(1-math.cos(math.pi*u))/2,'fast':lambda u:u**.45,'slow':lambda u:u**2.2}
def row(y,name): return rr(0,y,WX-3,FRH,0,'#2b2d31')+tx(WX-14,y+22,12.5,name,D2,'end',700)+rr(WX-3,y,3,FRH,0,'#0c0d10')+strip(y,FRH,WX)+f'<path d="M{WX} {y+.5} H860" stroke="#fff" opacity=".07"/>'+rr(0,y+FRH-3,860,3,0,'#0c0d10')
def ramp(x,y,w,shape,rev=False,o=.55,h=FRH-9): # the fade as a filled ramp in its row
    f=SH_[shape]; pt=[(i/20,f(i/20)) for i in range(21)]; X=lambda u:x+w-u*w if rev else x+u*w
    return f'<path d="M{X(0):.1f} {y+h+3} '+' '.join(f'L{X(u):.1f} {y+3+h*(1-v):.1f}' for u,v in pt)+f' L{X(1):.1f} {y+h+3} z" fill="{AC}" opacity="{o}"/>'
def gridlines(y,h): return rr(0,y,860,h,0,'#202226')+''.join(f'<path d="M{WX+WW*i/16:.1f} {y} v{h}" stroke="#0e0f12" stroke-width="{2.4 if i%4==0 else 1}" opacity="{.85 if i%4==0 else .45}"/>' for i in range(17))+rr(0,y,WX-3,h,0,'#202226')
def dbs(yy,h): return ''.join(tx(WX-12,yy+h/2+(i-2)*h*.2+5,13,q,D2,'end',700) for i,q in enumerate(('0 dB','-6','-12','-6','0 dB')))
def top(sn='1/16',now=2.12): return edtop(0,WX,WW/4,now,(0,4),sn)
def g_clip(H):
    y=EH; yy=y+FRH; h=H-yy; a,b=.14,.76
    env=lambda t: SH_['soft'](t/a) if t<a else SH_['soft']((1-t)/(1-b)) if t>b else 1
    o=gridlines(yy,h)+top()+row(y,'FADE')+ramp(WX,y,WW*a,'soft')+ramp(WX+WW*b,y,WW*(1-b),'soft',True)+wave(WX,yy+20,WW,h-40,.53,c=AC,env=env)+dbs(yy,h)
    for t in (a,b): o+=f'<path d="M{WX+WW*t:.1f} {y+FRH} V{H}" stroke="{AC}" stroke-width="1.6" opacity=".55"/>'
    return o+mgrip(WX+WW*a-30,y+3,30,FRH-9)+mgrip(WX+WW*b,y+3,30,FRH-9)
def g_slice(H,sel=2,f=.09):
    y=EH; yy=y+FRH; h=H-yy
    def env(t):
        i=max(j for j,c in enumerate(CUTS[:-1]) if c<=t); a,b=CUTS[i],CUTS[i+1]; w=(b-a); u=(t-a)/w; q=.3 if i==sel else .05; p=.42 if i==sel else .1
        return SH_['soft'](min(1,u/q))*SH_['soft'](min(1,(1-u)/p))
    o=gridlines(yy,h)+top()+row(y,'FADE'); s0,s1=WX+WW*CUTS[sel],WX+WW*CUTS[sel+1]
    o+=rr(s0+2,yy,s1-s0-4,h,0,'#fff','opacity=".055"')+wave(WX,yy+20,WW,h-40,-9,c=AC,env=env)+dbs(yy,h)
    for i in range(6):
        a,b=WX+WW*CUTS[i],WX+WW*CUTS[i+1]; w=b-a; on=i==sel
        o+=ramp(a+1,y,w*(.3 if on else .06),'soft',o=.75 if on else .4)+ramp(b-1-w*(.42 if on else .12),y,w*(.42 if on else .12),'soft',True,.75 if on else .4)
        o+=(f'<path d="M{a:.1f} {y} V{H}" stroke="#0c0d10" stroke-width="5"/><path d="M{a:.1f} {yy} V{H}" stroke="#8a8e94" stroke-width="1.8"/>' if i else '')+(rr(a+10,yy+12,34,30,7,'url(#up)','stroke="#73767b"')+tx(a+27,yy+33,16,str(i+1),'#e2e5ea',w=700) if on else tx(a+27,yy+33,16,str(i+1),'#8f9297',w=700))
    w=s1-s0; return o+mgrip(s0+w*.3-22,y+3,22,FRH-9,1)+mgrip(s1-w*.42,y+3,22,FRH-9,1)
HT=[(0,0,1),(.25,.012,1),(.375,-.006,0),(.5,.016,1),(.625,.008,0),(.75,.022,2),(.875,-.01,0)]
def pin(x,y,kind): # a hit: a small metal peg; pinned ones are filled, the chosen one is lit
    if kind==0: return rr(x-4,y+9,8,13,4,'#6b6f75')
    c=AC if kind==2 else None; o=rr(x-11,y+3,22,FRH-9,5,'#0b0c0e')+rr(x-10,y+3.5,20,FRH-11,4.5,'url(#grip)')+f'<path d="M{x-6} {y+4.8} h12" stroke="#fff" opacity=".55" stroke-width="1.4"/>'
    return o+rr(x-2.5,y+9,5,11,2.5,c or '#1d1f22')
def g_warp(H):
    y=EH; yy=y+FRH; h=H-yy; o=gridlines(yy,h)+top()+row(y,'HITS')+wave(WX,yy+20,WW,h-40,.53,c=AC)+dbs(yy,h)
    for t,d,k in HT:
        x=WX+WW*(t+d); 
        if k==2: o+=f'<path d="M{WX+WW*t:.1f} {yy} V{H}" stroke="#d9dce1" stroke-width="2" stroke-dasharray="9 8" opacity=".7"/>'
        o+=(f'<path d="M{x:.1f} {yy} V{H}" stroke="{AC if k==2 else "#8a8e94"}" stroke-width="{3 if k==2 else 1.6}" opacity="{1 if k==2 else .6}"/>' if k else '')+(pin(x,y,k) if t else pin(x+11,y,k))
    return o
def fcell(x,y,w,name,val,on=False): return cellw(x,y,w,62)+(lit(x,y,w,62,AC) if on else '')+tx(x+w/2,y+25,11.5,name,D2,w=700)+tx(x+w/2,y+47,17,val,'#e2e5ea',w=700)
def ablk(y,on,label,ks,keys,xs=None,extra='',S=False):
    global TC; keep=TC; TC=AC; NAMES[:]=TA; o=nob(base(y,on,''))
    o+=''.join(kn(x,y+148,v,n,t,b) for x,(n,v,t,b) in zip(xs or [81+i*139.6 for i in range(6)],ks)); w=(832-7*6)/7
    for i,k in enumerate(keys):
        x=14+i*(w+7); n,l=(k[1:],True) if k[0]=='*' else (k,False)
        if '|' in n: o+=fcell(x,y+226,w,*n.split('|'))
        else: o+=cellw(x,y+226,w,62)+(lit(x,y+226,w,62,AC) if l else '')+tx(x+w/2,y+263,15,n,'#e2e5ea' if l else '#a9adb3',w=700)
    TC=keep; return o+extra+ends(y,label,AC)
def loupe(x,y,w,h): # the chosen hit, large, always in the same window of the block
    i='lp'; m=x+w/2-52; o=slot(x,y,w,h,11)+f'<clipPath id="{i}">{rr(x+3,y+3,w-6,h-6,9,"#000")}</clipPath><g clip-path="url(#{i})">'
    for q in range(9): o+=f'<path d="M{x+q*w/8:.1f} {y} v{h}" stroke="#000" opacity=".35"/>'
    pts=[]; hx=x+w/2+22
    for k in range(int(w)):
        t=(x+k-hx)/w; a=1.5*math.sin(k*.9) if t<0 else 44*math.exp(-t*4.5)*math.sin(t*95)*min(1,t*40); pts.append(f'{x+k:.0f} {y+h/2+8-a:.1f}')
    o+='<path d="M'+' L'.join(pts)+f'" fill="none" stroke="{mx(AC,"#ffffff",.2)}" stroke-width="2.6" stroke-linejoin="round"/><path d="M{m+30} {y+28} V{y+h}" stroke="#d9dce1" stroke-width="2.2" stroke-dasharray="7 6"/><path d="M{hx} {y+28} V{y+h}" stroke="{AC}" stroke-width="3.4"/></g>'
    return o+tx(x+16,y+23,13,'BEAT 1.4',D2,'start',700)+tx(x+w-16,y+23,14,'22 ms LATE',AC,'end',700)
def b_clip(y,label='FADE IN  180 ms'): return ablk(y,'CLIP',label,[('LEVEL',.75,'0.0 dB',False),('PAN',.5,'center',True),('PITCH',.5,'0 st',True),('SPEED',.5,'1.0x',True)],['LOAD','M','LOOP','NORM','REV','COPY','MORE'],extra=fieldk(81+4*139.6-60,y+98,260,90,'MODE','Beats'))
def b_slice(y): return ablk(y,'SLICE','Slice 3',[('GAIN',.6,'+2 dB',True),('PITCH',.5,'0 st',True),('REPEAT',0,'x1',False),('DECAY',1,'100 %',False),('FADE',.25,'12 ms',False),('HITS',.35,'6',False)],['CUT AT|HITS','M','SPLIT','JOIN','REV','TO PADS','MORE'])
def b_warp(y): return ablk(y,'WARP','7 hits',[('TIGHTEN',.6,'60 %',False),('SWING',0,'0 %',False),('HITS',.35,'7',False)],['*SYNC','CLIP BPM|120.0','MODE|BEATS','TO BEAT','UNPIN','FIT','MORE'],xs=[500,640,780],extra=loupe(14,y+82,406,134))
def aud(g,bl,c):
    b=1880-BG-FOOT; by=b-300; return song(584,cur=5)+frame(568,by,b,g,bl(by),c)+barn(b,ed=True)
def shapes():
    W=1500; H=690; o=f'<rect width="{W}" height="{H}" fill="#101114"/>'+tx(40,66,40,'Form der Blende: Griff hoch oder runter ziehen','#fff','start',800)
    for i,(k,n,l) in enumerate((('fast','Schnell','Griff nach oben gezogen'),('soft','Weich','so startet jede Blende'),('slow','Langsam','Griff nach unten gezogen'))):
        x=40+i*490; f=SH_[k]; o+=f'<svg x="{x}" y="110" width="440" height="430" viewBox="0 0 440 430">'+rr(0,0,440,430,10,'#202226')+rr(0,0,440,46,0,WELL)
        o+=f'<g transform="translate(-0 0)">'+ramp(4,4,300,k,h=38)+'</g>'+rr(0,46,440,3,0,'#0c0d10')
        for j in range(48): u=(j+.5)*9.1/300; a=150*abs(.55+.45*math.sin(j*1.7))*1; e=f(min(1,u)); o+=f'<path d="M{j*9.1+5:.1f} {238-a} v{2*a}" stroke="{AC}" stroke-width="5.4" stroke-linecap="round" opacity=".2"/><path d="M{j*9.1+5:.1f} {238-max(1.5,a*e):.1f} v{2*max(1.5,a*e):.1f}" stroke="{AC}" stroke-width="5.4" stroke-linecap="round"/>'
        o+=f'<path d="M304 46 V430" stroke="{AC}" stroke-width="1.6" opacity=".55"/>'+mgrip(266,5,38,37)+'</svg>'+tx(x,588,31,n,Y_,'start',800)+tx(x,628,25,l,'#d5d8de','start',500)
    return one_('62_blenden_form',o,W,H)
S=[explained('60_fades',aud(g_clip,b_clip,'cl'),'Fades im Clip',[(568+FT+EH+17,'Neue Zeile FADE','Schmal wie der Loop, immer an derselben Stelle. Die Blende ist eine Rampe, der Griff ist derselbe wie beim Loop.'),(1000,'Kein Fremdkörper','Keine weißen Linien und Punkte mehr. Die Balken der Welle werden selbst kleiner, das Original bleibt blass dahinter.'),(1474+36,'Genauer Wert','Beim Ziehen steht hier die Länge. Tippen auf den Wert = genau eingeben.')]),
 explained('61_slices',aud(g_slice,b_slice,'sl'),'Fades bei Slices',[(568+FT+EH+17,'Jede Slice hat ihre Blenden','Kleine Rampen an jedem Schnitt. Die gewählte Slice hat zwei Griffe.'),(1000,'Nicht mehr zu viele Slices','Es werden nur noch deutliche Schläge geschnitten. HITS regelt, wie viele.'),(1474+148,'Neuer Knob FADE','Ohne Auswahl für alle Slices, sonst für die gewählte. Startet mit 2 ms, damit nichts klickt.')]),
 shapes(),
 explained('63_warp',aud(g_warp,b_warp,'wa'),'WARP, einfacher',[(568+FT+EH+17,'Zeile HITS','Gleiche Stelle wie FADE. Antippen wählt einen Schlag, ziehen verschiebt ihn. Metallstifte sind fest.'),(1000,'Strich und Punkte','Farbig = der Schlag, gestrichelt = der Takt, auf den er gehört.'),(1230,'Lupe fest im Block','Sie springt nicht mehr auf. Hier siehst du den gewählten Schlag groß und ziehst ihn millisekundengenau.'),(1440,'Drei Knobs','TIGHTEN zieht alles in den Takt, SWING gibt Groove, HITS bestimmt, wie viele Schläge erkannt werden.'),(1660,'SYNC zuerst','Ein Tipp und der Clip läuft im Songtempo. Alle bisherigen Funktionen bleiben, seltene unter MORE.')])]
t=open('63_warp.html').read()
for a,b in ((1230,1560),(1440,1622),(1660,1732)): assert f'M862 {a} H' in t; t=t.replace(f'M862 {a} H',f'M862 {b} H')
for n,(a,b) in enumerate(((1230,871),(1440,879),(1660,887))): t=t.replace(f'H885 V{a-2}',f'H{b} V{a-2}')
open('63_warp.html','w').write(t)
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
