# Round two of the transport bar: D every key lives where it works, E one key for the views, F the editors' text tabs; and
# the block that pushes the rest up. python3 draw7.py, node shoot.js.
exec(open('draw6.py').read().split("S=[('9_schlank'")[0])
def barD(y,on=0,redo=.3):
    o=bar0(y)
    for i,n in enumerate(('song','mixer','rack','samples')): o+=icn(n,40+i*66,y+38,1 if i==on else .45,.86)+(lamp_(40+i*66,y+68,28) if i==on else '')
    return o+f'<path d="M282 {y+22} v40" stroke="#fff" opacity=".1" stroke-width="2"/>'+icn('rewind',318,y+42,.75,.88)+play(356,y+9,164,BH-18)+icn('rec',564,y+42,1,.92)+tx(646,y+50,23,'120','#c9ccd2',w=700)+icn('undo',730,y+42,.9,.92)+icn('redo',806,y+42,redo,.92)
def barE(y,op=False):
    o=bar0(y)+rr(14,y+12,176,BH-24,10,'#17181b')+icn('song',50,y+42,1,.86)+tx(80,y+48,17,'SONG','#e2e5ea','start',700)+f'<path d="M158 {y+(46 if op else 38)} l8 {-8 if op else 8} l8 {8 if op else -8}" fill="none" stroke="#8f9297" stroke-width="3"/>'
    return o+icn('rewind',262,y+42,.75,.92)+play(318,y+9,212,BH-18)+icn('rec',586,y+42,1,.92)+tx(690,y+50,23,'120','#c9ccd2',w=700)+icn('undo',796,y+42,.9,.95)
def barF(y,on=0):
    o=rr(0,y,860,50,0,'#1d1f22')+f'<path d="M0 {y+.7} H860" stroke="#fff" opacity=".14"/>'
    for i,n in enumerate(('SONG','MIXER','RACK','SAMPLES')): o+=tx(107+i*215,y+31,16,n,'#e2e5ea' if i==on else D2,w=700)+(lamp_(107+i*215,y+43) if i==on else '')
    y+=50; return o+bar0(y,74)+icn('undo',60,y+37,.9,.95)+icn('redo',140,y+37,.3,.95)+icn('rewind',258,y+37,.75,.92)+play(318,y+8,224,58)+icn('rec',602,y+37,1,.92)+tx(714,y+45,23,'120','#c9ccd2',w=700)+icn('more',806,y+37,.75)
def head(): # AUTO and MAP stand with the timeline they work on
    return rr(640,0,220,64,0,'#141517')+icn('auto',676,34,.7,.72)+icn('map',742,34,.7,.78)+menu_ic(806,34)
def mark(x,y,r=34): return f'<circle cx="{x}" cy="{y}" r="{r}" fill="none" stroke="#f0c25a" stroke-width="3"/>'
def note_(x,y,t,a='start'): w=len(t)*9.6+22; x0=x if a=='start' else x-w; return rr(x0,y-22,w,34,8,'#f0c25a')+tx(x0+w/2,y+2,16,t,'#1c1608',w=700)
def keysb(y,h=294,k=True):
    o=img('app_playlist_playing',0,1586,860,h,0,y,860,h,860,1880)
    return o+(icn('keys',833,y+28,.75,.66)+icn('hide',833,y+72,.75,.66) if k else '')
def up(bar,kind,y=880):
    o=img('app_playlist_playing',0,0,860,y+90,0,0,860,y+90,860,1880)
    return o+(head() if kind=='D' else rr(770,0,90,64,0,'#141517')+menu_ic(806,34))+bar
def D1(): return up(barD(880),'D')+keysb(964)+mark(676,34)+mark(742,34)+note_(860-20,104,'AUTO und MAP: bei der Timeline','end')+mark(833,992,27)+mark(833,1036,27)+note_(790,1064,'KEYS und HIDE: an der Klaviatur','end')+mark(238,918,32)+note_(20,856,'SAMPLES: vierte Ansicht')+mark(806,922,32)+note_(840,856,'REDO: neben UNDO','end')
def D2_():
    global SY,barA; keep=(SY,barA); SY=231; barA=lambda y: barD(y); o=slim('edit').replace(rr(770,0,90,64,0,'#141517')+menu_ic(806,34),head()); e=SY+BH; SY,barA=keep
    return f'<svg width="860" height="1258" viewBox="0 0 860 1258">{o}</svg>'
def soloroll():
    global SY,barA; keep=(SY,barA); SY=437; barA=lambda y: barD(y); o=slim('zu').replace(rr(770,0,90,64,0,'#141517')+menu_ic(806,34),head()); e=SY+BH; SY,barA=keep
    o=o.replace('Wavetable Osc</text>','</text>'); by=1880-58
    return f'<svg width="860" height="1258" viewBox="0 622 860 1258">{o}{icn("solo",812,by+30,.85,.8)}{tx(780,by+36,16.5,"Wavetable Osc",TC,"end",700)}{mark(812,by+30,27)}{note_(840,by-28,"SOLO: beim offenen Clip","end")}{mark(368-20+13,by+30,0)}{note_(300,by-28,"GENERATE: schon hier","start")}</svg>'
def E2():
    y=880; o=up('', 'E')+rr(0,0,860,y,0,'#000','opacity=".4"')+rr(14,y-352,404,340,18,'url(#blk)','stroke="#6b6e74" stroke-width="1.2"')
    for i,(a,b) in enumerate((('song','SONG'),('mixer','MIXER'),('rack','RACK'),('samples','SAMPLES'),('keys','KEYS'),('auto','AUTO'),('control','CONTROL'),('map','MAP'))):
        x=26+i%2*194; yy=y-340+i//2*79; o+=(rr(x,yy,186,72,10,'url(#up)','stroke="#73767b"') if i==0 else rr(x,yy,186,72,10,'#1b1c1f'))+icn(a,x+38,yy+36,1,.85)+tx(x+72,yy+42,16,b,'#e2e5ea' if i==0 else '#a9adb3','start',700)
    return o+barE(y,True)+keysb(964,k=False)
def F1(): return up(barF(840),'F')+keysb(964,k=False)
def push(m,sy):
    global SY,barA; keep=(SY,barA); SY=sy; barA=lambda y: barD(y); o=slim(m).replace(rr(770,0,90,64,0,'#141517')+menu_ic(806,34),head()); SY,barA=keep; return o
S=[('12_transport',)+sheet('12_transport',[('D  Alles wohnt, wo es wirkt: Playlist',D1()),('D  mit offenem Clip',soloroll()),('E  Eine Ansichts-Taste (offen)',E2()),('F  Text-Reiter wie im Editor',F1())],860,1258),
 ('13_hochschieben',)+sheet('13_hochschieben',[('Block zu',push('zu',437)),('EDIT auf: alles rückt hoch, Raster bleibt gleich hoch',push('edit',231))],860,1880)]
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
