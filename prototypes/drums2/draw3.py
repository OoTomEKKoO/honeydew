# Round 3: three looks near today's steps, beside today's. python3 draw3.py, node shoot.js.
exec(open('draw2.py').read().split("a,h=sheet('4_raster'")[0])
import json
DEFS=DEFS.replace('</defs>','<linearGradient id="dk" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".10"/><stop offset=".45" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity=".30"/></linearGradient><radialGradient id="gls" cx=".5" cy=".62" r=".75"><stop offset="0" stop-color="#fff" stop-opacity=".9"/><stop offset=".55" stop-color="#fff" stop-opacity=".42"/><stop offset="1" stop-color="#fff" stop-opacity=".12"/></radialGradient><mask id="gm" maskContentUnits="objectBoundingBox"><rect width="1" height="1" fill="url(#gls)"/></mask></defs>')
def col(r): return mute(KIT[r][1],.74,.9)
def cellbg(x,y,w,h,light,now): return rr(x,y,w,h,4,'#34373d' if light else '#26282d')+f'<path d="M{x+3} {y+.5} H{x+w-3}" stroke="#000" opacity=".35"/><path d="M{x+3} {y+h-.5} H{x+w-3}" stroke="#fff" opacity=".07"/>'+(rr(x,y,w,h,4,'#fff','opacity=".07"') if now else '')
def st(kind,x,y,w,h,c,v,light,now):
    x+=1.5;y+=1.5;w-=3;h-=3; o=cellbg(x,y,w,h,light,now)
    if not v: return o
    if kind=='D': # today's field, the colour calmer, a fine lit edge; the harder the hit the fuller the colour
        o+=rr(x,y,w,h,4,'#1b1c20')+rr(x,y,w,h,4,c,f'opacity="{.38+.62*v}"')+rr(x,y,w,h,4,'url(#dk)')+f'<path d="M{x+4} {y+1} H{x+w-4}" stroke="#fff" opacity=".35" stroke-width="1.2"/>'
        o+=rr(x+w*.28,y+7,w*.44,3,1.5,'#101114','opacity=".75"')
    elif kind=='E': # a lamp behind smoked glass
        o+=rr(x,y,w,h,4,'#141519')+f'<g opacity="{.4+.6*v}">'+rr(x,y,w,h,4,c,'mask="url(#gm)"')+'</g>'+rr(x+.5,y+.5,w-1,h-1,4,'none',f'stroke="{c}" stroke-opacity="{.45+.5*v}"')+f'<path d="M{x+4} {y+1.5} H{x+w-4}" stroke="#fff" opacity=".28"/>'
    else: # like a clip in the playlist: a head in the colour over a tinted body, the body fuller the harder the hit
        hh=12; a=(h-hh-4)*v; o+=rr(x,y,w,h,4,'#1b1c20')+rr(x,y,w,h,4,c,'opacity=".22"')+rr(x,y+h-a,w,a,4,c,'opacity=".34"')+rr(x,y,w,hh,4,c)+rr(x,y+5,w,hh-5,0,c)+f'<path d="M{x+4} {y+1} H{x+w-4}" stroke="#fff" opacity=".35"/>'
    if now: o+=rr(x,y,w,h,4,c,'filter="url(#gw)" opacity=".55"')+rr(x+.75,y+.75,w-1.5,h-1.5,4,'none','stroke="#fff" stroke-opacity=".9" stroke-width="1.5"')
    return o
def blk(kind):
    hd=132; o=rr(0,0,860,1030,0,'#17181c')+rul(0,0,860,64,hd); px=(860-hd-8)/16; rh=70
    for r in range(8):
        y=64+r*rh; s=r==3; c=col(r)
        if s: o+=rr(2,y+1,hd-8,rh-4,8,'url(#up)','stroke="#6b707a" stroke-opacity=".6"')
        o+=rr(5,y+14,3.5,rh-30,1.7,c,'' if s else 'opacity=".7"')+tx(18,y+rh/2+5,17.5,KIT[r][0],c,'start')
        for i in range(16): o+=st(kind,hd+i*px,y,px-(3 if i%4==3 else 0),rh-2,c,HITS[r].get(i,0),(i//4)%2==1,i==8)
    o+=f'<path d="M{hd+8*px} 64 V{64+8*rh}" stroke="#fff" stroke-width="2" opacity=".85"/>'+headk(hd+8*px,64)
    c=col(3); o+=key(780,6,66,50)+f'<path d="M802 26 l11 10 l11 -10" fill="none" stroke="{INK}" stroke-width="4" stroke-linecap="round"/>'
    o+=tabs(0,624,860,74,TABS,'SAMPLE',c,'Closed Hat')+rr(0,698,860,332,0,'#17181d'); w=(860-50)/4
    for i in range(8):
        x=10+(i%4)*(w+10); y=712+(i//4)*156; c=col(i); hit=i==0; s=i==3
        o+=rr(x,y+3,w,146,10,'#000','opacity=".35"')+rr(x,y,w,146,10,'url(#pd)','stroke="%s" stroke-width="%s"'%((c,2) if s else ('#5b5f69',1)))+f'<path d="M{x+12} {y+1.5} H{x+w-12}" stroke="#fff" opacity=".16"/>'
        if kind=='D': o+=rr(x+w/2-24,y+126,48,4,2,c,'opacity="%s"'%(1 if hit or s else .7))+(rr(x+1,y+1,w-2,144,10,c,'opacity=".30"') if hit else '')
        elif kind=='E': o+=rr(x+10,y+10,w-20,126,7,'#141519')+f'<g opacity="{1 if hit else .34 if s else .16}">'+rr(x+10,y+10,w-20,126,7,c,'mask="url(#gm)"')+'</g>'
        else: o+=(rr(x+1,y+1,w-2,144,10,c,'opacity=".26"') if hit else '')+rr(x+1,y+1,w-2,14,9,c,'opacity="%s"'%(1 if hit or s else .75))+rr(x+1,y+9,w-2,6,0,'#33363e' if not hit else '#5c3a3e')
        o+=tx(x+w/2,y+80,19,KIT[i][0],INK if hit or s else '#c0c4cb')
    return o
def today():
    return rr(0,0,860,1030,0,'#17181c')+f'<svg x="0" y="0" width="860" height="1030" viewBox="0 0 877 1050"><image href="img/drums_sample.png" width="877" height="1249"/></svg>'
a,h=sheet('5_raster',[('Heute (echtes Bild)',today()),('D  Heute, verfeinert',blk('D')),('E  Lampe hinter Rauchglas',blk('E')),('F  Wie deine Clips im Song',blk('F'))],860,1030)
json.dump([('5_raster',a,h)],open('sizes.json','w'))
