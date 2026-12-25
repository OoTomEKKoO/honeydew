# Round 2: three sober looks of the steps and pads, and the loop's edge at the track head. python3 draw2.py, node shoot.js.
import colorsys
exec(open('draw.py').read().split("S=[('1_hochkant'")[0])
def mute(c,s=.6,l=.88):
    r,g,b=[int(c[i:i+2],16)/255 for i in (1,3,5)]; h,L,S_=colorsys.rgb_to_hls(r,g,b); return '#%02x%02x%02x'%tuple(int(255*q) for q in colorsys.hls_to_rgb(h,L*l,S_*s))
TR_='#e0524c'; STEEL='#b9bec8'; HOT='#eef0f4'
def ink(kind,r,sel): # A: metal, only the chosen lane in the track's colour; B: the track's colour alone; C: muted lane colours
    return {'A':TR_ if sel else STEEL,'B':TR_,'C':mute(KIT[r][1])}[kind]
def step2(kind,x,y,w,h,c,v,light,now):
    g=1.5; X,Y_,W_,H_=x+g,y+g,w-2*g,h-2*g
    o=rr(X,Y_,W_,H_,3,'#24262c' if light else '#1b1c21')+f'<line x1="{X+2}" x2="{X+W_-2}" y1="{Y_+H_-.5}" y2="{Y_+H_-.5}" stroke="#fff" opacity=".05"/>'
    if now: o+=rr(X,Y_,W_,H_,3,'#fff','opacity=".07"')
    if not v: return o
    if kind=='A': # a metal key, its lamp shows the hit's strength
        o+=rr(X,Y_,W_,H_,3,'url(#up)','stroke="#7a7f89" stroke-opacity=".5"')
        L=max(6,(W_-14)*v); o+=rr(X+7,Y_+H_-13,W_-14,5,2,'#17181d')+rr(X+7,Y_+H_-13,L,5,2,c,'filter="url(#gw)"' if now else '')+rr(X+7,Y_+H_-13,L,5,2,HOT if now else c)
    elif kind=='B': # a flat field, brighter the harder the hit
        o+=rr(X,Y_,W_,H_,3,c,f'opacity="{.25+.6*v}"')+rr(X,Y_,W_,3,1.5,HOT if now else c)
        if now: o+=rr(X,Y_,W_,H_,3,'none',f'stroke="{HOT}" stroke-width="1.5"')
    else: # a fine bar as high as the hit is hard
        a=(H_-10)*v; o+=rr(X,Y_,W_,H_,3,c,'opacity=".20"')+rr(X+5,Y_+H_-5-a,W_-10,a,2,c,'opacity="%s"'%(1 if now else .82))
        if now: o+=rr(X,Y_,W_,H_,3,'none',f'stroke="{HOT}" stroke-width="1.5"')
    return o
def pad2(kind,x,y,w,h,i,hit,sel):
    n=KIT[i][0]; c=ink(kind,i,sel or hit); o=rr(x,y+3,w,h,10,'#000','opacity=".35"')+rr(x,y,w,h,10,'url(#pd)','stroke="%s" stroke-width="%s"'%((HOT,1.6) if sel else ('#5b5f69',1)))
    if hit: o+=rr(x+2,y+2,w-4,h-4,9,'#fff','opacity=".10"')
    o+=f'<line x1="{x+12}" x2="{x+w-12}" y1="{y+1.5}" y2="{y+1.5}" stroke="#fff" opacity=".16"/>'
    lit=hit or sel or kind=='C'; o+=(rr(x+w/2-17,y+h-15,34,4,2,c,'filter="url(#gw)"') if hit else '')+rr(x+w/2-17,y+h-15,34,4,2,c if lit else '#4a4e58')
    return o+tx(x+w/2,y+h/2+3,19,n,INK if hit or sel else '#b4b8c0')
def block(kind):
    hd=132; o=rr(0,0,860,1030,0,'#14151a')+rul(0,0,860,64,hd); px=(860-hd-8)/16; rh=70
    for r in range(8):
        y=64+r*rh; s=r==3; c=ink(kind,r,s)
        o+=rr(0,y,hd-4,rh-2,0,'url(#up)' if s else 'url(#pl)')+rr(0,y,4,rh-2,0,c if s or kind=='C' else '#4a4e58')+tx(18,y+rh/2+5,17,KIT[r][0],INK if s else '#a9adb6','start')
        for i in range(16): o+=step2(kind,hd+i*px,y,px-(4 if i%4==3 else 0),rh-2,c,HITS[r].get(i,0),(i//4)%2==1,i==8)
    o+=f'<path d="M{hd+8*px} 64 V{64+8*rh}" stroke="#fff" stroke-width="2" opacity=".85"/>'+headk(hd+8*px,64)
    c=ink(kind,3,True); o+=key(780,6,66,50)+f'<path d="M802 26 l11 10 l11 -10" fill="none" stroke="{INK}" stroke-width="4" stroke-linecap="round"/>'
    o+=tabs(0,624,860,74,TABS,'SAMPLE',c,'Closed Hat')+rr(0,698,860,332,0,'#17181d')
    w=(860-50)/4
    return o+''.join(pad2(kind,10+(i%4)*(w+10),712+(i//4)*156,w,146,i,i==0,i==3) for i in range(8))
def loop():
    o=''
    for k,(cap,x0) in enumerate((('Heute: Rand rutscht unter den Kopf',-3),('Neu: schließt genau am Kopf ab',0))):
        s=rr(0,0,430,120,0,'#1b1c21')+rr(90,36,340,84,0,'#202228')+rr(92,46,180,70,7,'#5a2527')+rr(92,46,180,19,7,'#e0524c')
        a=90+x0; s+=rr(a,5,184-x0,25,7,G,'opacity=".30"')+rr(a+1,6,182-x0,23,6,'none',f'stroke="{G}" stroke-width="2"')+rr(a,5,17,25,6,G)+rr(257,5,17,25,6,G)
        s+=f'<path d="M{a+6} 12 v11 M{a+11} 12 v11 M263 12 v11 M268 12 v11" stroke="#123524" stroke-width="2"/>'+tx(182,22.5,13,'LOOP','#c9f0dc')+rr(0,0,90,120,0,'url(#pl)')+tx(18,82,14,'Drums',INK,'start')+rr(0,58,4,62,0,TR_)
        o+=f'<svg x="{k*1340}" y="40" width="1292" height="360" viewBox="0 0 430 120">{s}</svg>'+tx(k*1340,20,26,cap,'#c9cdd6','start')
    return o
a,h=sheet('4_raster',[('A  Metall: Farbe nur für den gewählten Sound',block('A')),('B  Nur die Spurfarbe, heller = stärker',block('B')),('C  Gedämpfte Farben, feine Balken',block('C'))],860,1030)
t=open('4_raster.html').read().replace(f'height="{h}"',f'height="{h+440}"',1).replace('</svg></body>',f'<svg x="24" y="{h+10}" width="2650" height="420">{loop()}</svg></svg></body>')
open('4_raster.html','w').write(t); json.dump([('4_raster',a,h+440)],open('sizes.json','w')) if 'json' in globals() else open('sizes.json','w').write(f'[["4_raster",{a},{h+440}]]')
