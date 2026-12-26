# Round 2: loop brace, song parts, finer grid, PAN in the header, keys in the scale. python3 draw2.py writes playlist2.html.
src=open('draw.py').read(); exec(src.split("KY=H-250")[0]); DEFS=src.split("DEF='''")[1].split("'''")[0]
DEFS=DEFS.replace('</defs>','<linearGradient id="gr" x2="0" y2="1"><stop offset="0" stop-color="#202228"/><stop offset="1" stop-color="#191a1f"/></linearGradient><linearGradient id="ph" x1="1" x2="0"><stop offset="0" stop-color="#fff" stop-opacity=".16"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient><linearGradient id="wd" x2="0" y2="1"><stop offset="0" stop-color="#5a5e67"/><stop offset="1" stop-color="#747983"/></linearGradient></defs>')
RT=112; TH=96
def pan(cx,cy,r,v,c):
    p=lambda a,q:(cx+q*math.cos(math.radians(a)),cy+q*math.sin(math.radians(a))); o=''
    for i in range(11):
        a=140+26*i; f=i/10; on=min(.5,v)-1e-6<=f<=max(.5,v)+1e-6 and abs(v-.5)>.02
        (x1,y1),(x2,y2)=p(a,r+4),p(a,r+8); o+=f'<line x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2:.1f}" y2="{y2:.1f}" stroke="{c if on else "#565b66"}" stroke-width="2.2"/>'
    o+=f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#up)" stroke="#8a8f99"/>'; (x1,y1),(x2,y2)=p(140+260*v,r*.35),p(140+260*v,r*.85)
    return o+f'<line x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2:.1f}" y2="{y2:.1f}" stroke="#fff" stroke-width="3" stroke-linecap="round"/>'
PAN=[.5,.3,.72,.5,.5]
def slider(x,y,w,l,c):
    o=rr(x,y,w,8,4,'#121317')+rr(x,y,w*l*.86,8,4,G)+rr(x+w*l*.86,y,5,8,2,'#d8f5e6')
    return o+rr(x+w*l-5,y-8,11,24,3,'url(#kn)','stroke="#0f1013"')+f'<path d="M{x+w*l+.5} {y-4} v16" stroke="#1b1c21" stroke-width="2"/>'
def head(y,i,sel,w=HD):
    n,c,k,l=TR[i]; o=rr(0,y,w,TH-3,0,'url(#up)' if sel else 'url(#pl)')+f'<line x1="0" x2="{w}" y1="{y+.5}" y2="{y+.5}" stroke="#fff" opacity=".13"/>'
    if sel: o+=rr(0,y,7,TH-3,0,c,'filter="url(#gw)"')
    o+=rr(0,y,7,TH-3,0,c)
    if w<120:
        o+=ic(k,w/2+4,y+36,c,1.05)+rr(16,y+72,w-26,6,3,'#121317')+rr(16,y+72,(w-26)*l*.86,6,3,G)
        return o
    o+=ic(k,32,y+28,c,.8)+tx(54,y+34,16.5 if len(n)<9 else 15,n,INK if sel else '#b9bdc5','start',700)
    for j,(t,col) in enumerate((('M',Y),('S',B))):
        on=(i==3 and t=='M'); x=14+j*38
        o+=(key(x,y+50,34,34) if on else glass(x,y+50,34,34,8))+tx(x+17,y+(72 if not on else 71),14.5,t,col if on else DIM,w=700)
    return o+slider(96,y+63,84,l,c)+pan(w-24,y+27,11,PAN[i],c)
PARTS=[('INTRO',0,1,B),('VERSE',1,1.5,V),('HOOK',2.5,2,O if 'O' in globals() else '#f05a28')]
def ruler(px,x0,ps,loop=(1,2)):
    o=plate(0,0,W,RT); w=W-x0
    # song parts
    for n,s,l,c in PARTS:
        x=x0+s*px; o+=rr(x+1.5,6,l*px-3,26,6,c,'opacity=".24"')+rr(x+1.5,6,4,26,2,c)+tx(x+14,24.5,13.5,n,'#d5d8de','start',700)
    # loop band
    y=38; o+=rr(x0,y,w,28,0,'#15161a'); a,b=x0+loop[0]*px,x0+(loop[0]+loop[1])*px
    o+=rr(a,y+3,b-a,22,7,G,'filter="url(#gw)" opacity=".35"')+rr(a,y+3,b-a,22,7,G,'opacity=".32"')+rr(a,y+3,b-a,22,7,'none',f'stroke="{G}" stroke-width="1.5"')
    for q in (a,b-16): o+=rr(q,y+3,16,22,6,G)+f'<path d="M{q+6} {y+9} v10 M{q+10} {y+9} v10" stroke="#123524" stroke-width="2"/>'
    o+=tx((a+b)/2,y+19,12.5,'LOOP  2 bars','#c9f0dc',w=700)
    # bars and beats
    for bb in range(6):
        x=x0+bb*px; o+=f'<line x1="{x}" x2="{x}" y1="74" y2="{RT}" stroke="#fff" opacity=".45" stroke-width="1.5"/>'+tx(x+7,90,17,bb+1,INK if loop[0]<=bb<sum(loop) else '#9ba0a9','start',700)
        for q in range(1,16):
            if q%4==0: o+=f'<line x1="{x+q*px/16}" x2="{x+q*px/16}" y1="92" y2="{RT}" stroke="#fff" opacity=".28"/>'+tx(x+q*px/16+5,104,10.5,f'{bb+1}.{q//4+1}','#6d727d','start')
            else: o+=f'<line x1="{x+q*px/16}" x2="{x+q*px/16}" y1="104" y2="{RT}" stroke="#fff" opacity=".16"/>'
    o+=rr(0,0,x0,RT,0,'url(#pl)')
    if x0>120: o+=glass(8,8,x0-16,44,10)+key(11,11,50,38,G)+ic('snap',36,28,INK,.7)+tx(118,36,17,'1/16',INK,w=700)+glass(8,60,x0-16,44,10)+tx(x0/2,88,16,'+ TRACK',INK,w=700)
    else: o+=key(10,10,x0-20,42,G)+ic('snap',x0/2,29,INK,.75)+glass(10,60,x0-20,44,10)+tx(x0/2,91,24,'+',INK)
    o+=rr(W-70,0,70,RT,0,'url(#pl)','opacity=".94"')+key(W-60,10,50,46)+''.join(rr(W-48,22+k*8,26,3.2,2,INK) for k in range(3))
    return o
def grid(px,x0,top,bot,loop=(1,2)):
    o=rr(x0,top,W-x0,bot-top,0,'url(#gr)')
    for b in range(6):
        x=x0+b*px
        if b%2: o+=rr(x,top,px,bot-top,0,'#fff','opacity=".022"')
        for q in range(16):
            c,op,w=('#000',.75,2.5) if q==0 else ('#fff',.07,1) if q%4==0 else ('#fff',.022,1)
            o+=f'<line x1="{x+q*px/16}" x2="{x+q*px/16}" y1="{top}" y2="{bot}" stroke="{c}" opacity="{op}" stroke-width="{w}"/>'
        o+=f'<line x1="{x+2}" x2="{x+2}" y1="{top}" y2="{bot}" stroke="#fff" opacity=".07"/>'
    a,b=x0+loop[0]*px,x0+sum(loop)*px
    o+=rr(a,top,b-a,bot-top,0,G,'opacity=".035"')
    for q in (a,b): o+=f'<line x1="{q}" x2="{q}" y1="{top}" y2="{bot}" stroke="{G}" opacity=".45" stroke-width="1.5" stroke-dasharray="3 5"/>'
    return o
def playlist(bot,x0,now=1.62,vis=3.4):
    px=(W-x0)/vis; o=grid(px,x0,RT,bot)
    for i in range(5):
        y=RT+i*TH
        if i==1: o+=rr(x0,y,W-x0,TH-3,0,G,'opacity=".05"')
        o+=f'<line x1="{x0}" x2="{W}" y1="{y+TH-1.5}" y2="{y+TH-1.5}" stroke="#0c0d10" opacity=".75" stroke-width="3"/><line x1="{x0}" x2="{W}" y1="{y+TH+.5}" y2="{y+TH+.5}" stroke="#fff" opacity=".04"/>'
    random.seed(5)
    for t,s,l in [(0,0,1),(0,1,1),(0,2,1),(0,3,1),(1,0,2),(1,2,2),(2,1,1),(2,3,1),(3,.5,2),(4,2,2)]:
        n,c,k,_=TR[t]; play=s<=now<s+l and t!=3; x=x0+s*px+2
        if play: o+=rr(x,RT+t*TH+3,l*px-4,TH-9,9,c,'filter="url(#gw)" opacity=".45"')
        g=clip(x,RT+t*TH+3,l*px-4,TH-9,n,c,k,(t,s)==(1,0))
        o+=f'<g opacity="{.45 if t==3 else 1}">{g}</g>'
        if play: # what has played is bright
            o+=rr(x,RT+t*TH+23,(now-s)*px-2,TH-29,0,'#fff','opacity=".10"')
    o+=rr(0,RT,x0,bot-RT,0,'#17181d')+''.join(head(RT+i*TH,i,i==1,x0) for i in range(5))+f'<path d="M{x0} {RT} V{bot}" stroke="#0c0d10" stroke-width="2"/>'
    x=x0+now*px; o+=rr(x-60,RT,60,bot-RT,0,'url(#ph)')
    o+=ruler(px,x0,px)+f'<path d="M{x} 74 V{bot}" stroke="#fff" stroke-width="2.5"/><path d="M{x-13} 72 h26 v16 l-13 13 l-13 -13 z" fill="#fff" stroke="#15161a" stroke-width="2"/>'
    return o
def piano(y):
    # D minor: the notes of the key are bright, the others dim; the key note has a light
    h=H-y; o=rr(0,y,W,h,0,'#0f1013'); n=10; w=W/n; W_=['C','D','E','F','G','A','B']; ins={'C','D','E','F','G','A'}
    for i in range(n):
        nn=W_[i%7]; o+=rr(i*w+1.5,y+4,w-3,h-8,8,'url(#wk)' if nn in ins else 'url(#wd)')
        o+=tx(i*w+w/2,H-28,16,nn+str(4+i//7),'#33363e',w=700)
        if nn=='D': o+=rr(i*w+w/2-16,H-18,32,4,2,G)
    for i in (0,1,3,4,5,7,8):
        nn=W_[i%7]; o+=rr((i+1)*w-27,y,54,h*.58,7,'url(#bk)' if nn=='A' else '#191a1f','stroke="#0f1013" stroke-width="2"')
        if nn=='A': o+=f'<circle cx="{(i+1)*w}" cy="{y+h*.58-18}" r="5" fill="{G}"/>'
    return o
def pull(y):
    o=glass(10,y,W-20,86); it=[('redo','REDO'),('auto','AUTO'),('keys','KEYS'),('wave','SAMPLES'),('prev','BACK'),('next','NEXT'),('ctl','CONTROL'),('hide','HIDE')]; w=(W-20)/9
    for i,(n,l) in enumerate(it): o+=cell(10+i*w,y,w,86,n,l)
    return o+tx(10+8.5*w,y+38,17,'12 %',INK,w=700)+tx(10+8.5*w,y+62,12.5,'118 MB')
KY=H-250; bb,BH=bar_b(KY-124); BASE=rr(0,0,W,H,0,'#17181d')
S1=BASE+playlist(KY-124,HD)+bb+piano(KY)
S2=BASE+playlist(KY-228,86,vis=4.2)+plate(0,KY-228,W,104)+pull(KY-219)+f'<rect x="{W/2-30}" y="{KY-226}" width="60" height="4" rx="2" fill="#6b707a"/>'+bb+piano(KY)
def note(x,y,t,s): return tx(x,y,27,t,'#e2e5ea','start',700)+''.join(tx(x,y+34+i*30,21,l,'#9aa0aa','start',400) for i,l in enumerate(s))
Z=f'<g transform="translate(0 20) scale(3.2)">{head(0,1,True)}</g>'
S3=Z+note(660,60,'PAN',['Kleiner Knopf','oben rechts.','Hoch/runter','ziehen, Doppel-','tipp = Mitte.'])+note(660,250,'LAUTSTÄRKE',['Schieber, Pegel','läuft darin.'])
S3+=note(0,420,'LINEAL',['Oben die Song-Teile, darunter der LOOP: an den Griffen ziehen ändert','die Länge, in der Mitte ziehen verschiebt ihn. Unten Takte und Schläge.'])
S3+=f'<svg x="0" y="540" width="{W}" height="{int(RT*1.7)}" viewBox="{HD} 0 {W/1.7:.0f} {RT}">{ruler((W-HD)/3.4,HD,0)}</svg>'
S3+=note(0,800,'RASTER',['Jeder zweite Takt etwas heller, Schläge fein, Schritte ganz zart.','Der Loop ist leicht getönt, der spielende Clip leuchtet.'])
S3+=f'<svg x="0" y="910" width="{W}" height="380" viewBox="{HD+130} {RT} {W/1.55:.0f} 245">{playlist(KY-124,HD)}</svg>'
S3+=note(0,1350,'TASTEN',['Weiß ist weiß, Töne der Tonart sind hell, andere gedimmt,','der Grundton hat ein Licht. In den Einstellungen umschaltbar','auf die heutigen dunklen Tasten.'])+f'<svg x="0" y="1510" width="{W}" height="250" viewBox="0 {KY} {W} 250">{piano(KY)}</svg>'
b='';x=24
for cap,s in (('Normal',S1),('Klein skaliert + Leiste hochgezogen',S2),('So funktioniert es',S3)):
    b+=tx(x,44,30,cap,'#c9cdd6','start',700)+f'<svg x="{x}" y="70" width="{W}" height="{H}">{s}</svg>'; x+=W+36
open('playlist2.html','w').write(f'<body style="margin:0;background:#0f1013"><svg xmlns="http://www.w3.org/2000/svg" width="{x}" height="{H+100}" font-family="Open Sans,Noto Sans,DejaVu Sans,sans-serif">{DEFS}{b}</svg></body>')
