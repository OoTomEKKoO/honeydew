# Drafts of the browser, the settings, the pop-up menus and some details. python3 draw.py, node shoot.js writes the PNGs.
# The backgrounds in img/ are pictures of the real app (src/app/tests/pictures.rs, ui/snapshot.rs).
import json, math, random
exec(open('../drums2/draw.py').read().split("S=[('1_hochkant'")[0].replace("open('../playlist/draw2.py')", "open('../playlist/draw2.py')"))
SC='#dfe3ea'
CAL={'Kick':'#a35a57','Snare':'#a9774c','Clap':'#96694f','Closed Hat':'#a88f43','Hat':'#a88f43','Open Hat':'#98904a','Cymbal':'#8f8c62','Tom':'#8a7564','Perc':'#8e6687','Vox':'#5b7fae','Loop':'#5d9a80'}
def bg(n,a=.62): return f'<image href="img/{n}.png" width="860" height="1880"/>'+rr(0,0,860,1880,0,'#0c0d10',f'opacity="{a}"')
def sheetp(y,h=None): h=h or 1880-y; return rr(0,y,860,h+40,26,'url(#sheet)','stroke="#6b707a" stroke-opacity=".6" stroke-width="1.5"')+rr(400,y+12,60,5,2.5,'#8b9099')
def full(): return rr(0,0,860,1880,0,'#24262c')
def wv(x,y,w,h,seed,c,n=None,o=1,fn=None):
    r=random.Random(seed); n=n or int(w/5); d=''
    for i in range(n):
        t=i/n; e=math.exp(-t*(1.2+3.5*r.random()*0+seed%4)); a=max(1.2,h/2*e*(.45+.55*r.random())); xx=x+(i+.5)*w/n
        d+=f'<path d="M{xx:.1f} {y+h/2-a:.1f} V{y+h/2+a:.1f}" stroke="{fn(t) if fn else c}" stroke-width="{w/n*.62:.1f}" stroke-linecap="round"/>'
    return f'<g opacity="{o}">{d}</g>'
def lens(cx,cy,c=DIM): return f'<g transform="translate({cx} {cy})"><circle r="9" cx="-3" cy="-3" fill="none" stroke="{c}" stroke-width="3"/><path d="M4 4 L12 12" stroke="{c}" stroke-width="3.5" stroke-linecap="round"/></g>'
def xx_(cx,cy,c=INK): return f'<path d="M{cx-9} {cy-9} L{cx+9} {cy+9} M{cx+9} {cy-9} L{cx-9} {cy+9}" stroke="{c}" stroke-width="3" stroke-linecap="round"/>'
def chev(cx,cy,c=DIM): return f'<path d="M{cx-5} {cy-9} l9 9 l-9 9" fill="none" stroke="{c}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>'
def dn(cx,cy,c=DIM): return f'<path d="M{cx-8} {cy-4} l8 8 l8 -8" fill="none" stroke="{c}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>'
def folder(cx,cy,c): return f'<path d="M{cx-14} {cy-9} h10 l4 4 h14 v15 h-28 z" fill="{c}" opacity=".85"/>'
def lamp(cx,cy,on,c=G): return f'<circle cx="{cx}" cy="{cy}" r="6" fill="{c if on else "#3a3d46"}"/>'+(f'<circle cx="{cx}" cy="{cy}" r="7" fill="{c}" filter="url(#gw)" opacity=".7"/>' if on else '')
def l(x,y,s,t,c=INK,w=600): return tx(x,y,s,t,c,'start',w)
def r_(x,y,s,t,c=DIM,w=600): return tx(x,y,s,t,c,'end',w)
def seat(x,y,w,h,t,on=False,c=None): # a small key: raised, or flat in its rail
    return (key(x,y,w,h,c if on else None) if on else '')+tx(x+w/2,y+h/2+6,17,t,INK if on else DIM,w=700)
# ---------- 1 browser
TAGS=['Kick','Snare','Clap','Hat','Cymbal','Tom','Perc','Vox','Loop']
FILES=[('Kick','Deep Round Kick','0.42 s'),('Kick','Dust Kick 04','0.31 s'),('Kick','Sub Long','0.88 s'),('Kick','Tape Knock','0.27 s'),('Kick','Warehouse Kick','0.55 s'),('Kick','Club Punch','0.36 s'),('Kick','Soft Felt Kick','0.40 s'),('Kick','Clicky 909ish','0.24 s'),('Kick','Low Room','0.61 s'),('Kick','Driven Kick','0.47 s'),('Kick','Short Thud','0.19 s'),('Kick','Vinyl Kick','0.33 s'),('Kick','Analog Boom','0.92 s')]
def search(x,y,w,t='Search all sounds'): return glass(x,y,w,64,14)+lens(x+34,y+33)+l(x+62,y+40,20,t,DIM,400)
def tagrow(y,on='Kick'):
    x=20; o=''
    for t in TAGS:
        w=30+len(t)*11.5; c=CAL[t]
        o+=(key(x,y,w,54,c) if t==on else glass(x,y,w,54,12)+rr(x+10,y+45,w-20,3,1.5,c,'opacity=".8"'))+tx(x+w/2,y+33,17.5,t,'#fff' if t==on else '#b9bdc5',w=700); x+=w+9
    return o
def crumbs(y,p):
    x=24; o=''
    for i,t in enumerate(p):
        last=i==len(p)-1; o+=l(x,y,19,t,INK if last else DIM,700); x+=len(t)*11+12
        if not last: o+=chev(x,y-7); x+=22
    return o
def frow(y,i,sel=False,h=84):
    k,n,s=FILES[i%len(FILES)]; c=CAL[k]; o=''
    if sel: o+=rr(10,y+3,840,h-6,12,'url(#up)','stroke="#6b707a" stroke-opacity=".7"')+rr(14,y+20,4,h-40,2,c)
    o+=wv(34,y+18,120,h-36,i*7+3,c if sel else '#6d727c',24)+l(180,y+h/2+7,21,n,'#fff' if sel else '#cfd3da')
    o+=r_(770 if sel else 826,y+h/2+6,17,s)
    if sel: o+=f'<g transform="translate(812 {y+h/2})"><circle r="19" fill="none" stroke="{INK}" stroke-width="2"/><path d="M-5 -8 L9 0 L-5 8 Z" fill="{INK}"/></g>'
    return o+(f'<path d="M180 {y+h} H840" stroke="#fff" opacity=".05"/>')
def player(y,h=170):
    c=CAL['Kick']; o=plate(0,y,860,h)+glass(20,y+18,640,h-36,12)
    o+=wv(40,y+34,600,h-68,3,c,110,1,lambda t:'#fff' if abs(t-.34)<.012 else c if t<.34 else '#6b4a49')
    o+=key(678,y+18,162,h-36,c)+ic('play',759,y+h/2-6,INK,1.15)
    return o
def toolbar(y):
    o=glass(20,y,820,70,14); n=['IMPORT','SELECT','SORT: NAME','NEW FOLDER']; w=205
    for i,t in enumerate(n): o+=tx(20+w*(i+.5),y+42,16.5,t,'#c4c8cf',w=700)+(f'<path d="M{20+w*i} {y+16} v38" stroke="#fff" opacity=".08"/>' if i else '')
    return o
def browser_half():
    o=f'<image href="img/app_drums.png" y="-746" width="860" height="1880"/>'+rr(0,0,860,760,0,'#0c0d10','opacity=".28"'); y=590
    o+=sheetp(y)+l(24,y+58,25,'Load sample',INK,700)+l(176,y+58,19,'for Kick',CAL['Kick'],700)+key(782,y+26,58,50)+dn(811,y+51,INK)
    o+=search(20,y+92,820)+tagrow(y+172)+crumbs(y+266,['My Files','My Samples','Kicks'])
    for i in range(8): o+=frow(y+286+i*84,i,i==2)
    return o+player(1880-196,110)+toolbar(1880-82)+''
def browser_full():
    o=full()+plate(0,0,860,92)+l(24,56,27,'Samples',INK,700)+key(782,20,58,50)+xx_(811,45)
    o+=search(20,108,820)+tagrow(188)+crumbs(284,['My Files','My Samples','Kicks'])
    for i in range(15): o+=frow(306+i*84,i,i==2)
    return o+player(1880-262,170)+toolbar(1880-82)
def browser_start():
    o=full()+plate(0,0,860,92)+l(24,56,27,'Samples',INK,700)+key(782,20,58,50)+xx_(811,45)+search(20,108,820)+tagrow(188,None)
    o+=l(24,296,16,'RECENT',DIM,700)
    for i in range(4):
        x=20+i*206; c=CAL[['Kick','Snare','Hat','Vox'][i]]; o+=key(x,312,196,120)+wv(x+18,326,160,56,i*5+2,c,28)+tx(x+98,416,16.5,['Sub Long','Rim Dust','Tight Hat','Ahh Chop'][i],'#cfd3da',w=600)
    o+=l(24,486,16,'PLACES',DIM,700)
    P=[('My Samples','212 sounds',G),('My Recordings','18 sounds',R),('Library: Drums','1 940 sounds',Y),('Library: Loops','310 sounds',Y),('Phone: Download','from Library folders',B),('Phone: Splice','from Library folders',B)]
    for i,(n,s,c) in enumerate(P):
        x=20+(i%2)*414; y=502+(i//2)*122; o+=key(x,y,404,110)+folder(x+44,y+55,c)+l(x+82,y+49,20,n,INK,700)+l(x+82,y+77,15.5,s,DIM)+chev(x+378,y+55)
    o+=l(24,914,16,'MY FOLDERS',DIM,700)
    for i,n in enumerate(['Kicks','Snares','Hats and Tops','Field Recordings','Vocals','Old Projects']):
        y=930+i*82; o+=folder(50,y+41,'#7d828c')+l(86,y+48,21,n,'#cfd3da')+r_(800,y+47,16.5,str([48,37,61,22,30,14][i]))+chev(828,y+41)+f'<path d="M86 {y+82} H840" stroke="#fff" opacity=".05"/>'
    return o+player(1880-262,170)+toolbar(1880-82)
# ---------- 2 settings
CATS=[('Audio','Buffer, sound mode, memory','wave',G),('Recording','Input, gain, latency, metronome','rec',R),('MIDI','Devices, driver, Bluetooth','keys',G),('Look','Theme, scaling, animation, knobs','ctl',V),('Touch and editors','Haptics, ghost notes, scrolling','pads',V),('Keyboard','Key names, piano colours, middle C','keys',Y),('Sound library','Folders, plugins, content','rack',Y),('Song files','Backup, version size, sharing','song',B),('Advanced','Meters, MCP, logs, reset','mix',B)]
def head_s(t,back=False): return plate(0,0,860,92)+((key(20,20,58,50)+f'<path d="M54 36 l-9 9 l9 9" fill="none" stroke="{INK}" stroke-width="3.5" stroke-linecap="round"/>') if back else '')+l(98 if back else 24,56,27,t,INK,700)+key(782,20,58,50)+xx_(811,45)
def set_start():
    o=full()+head_s('Settings')+search(20,108,820,'Search settings')
    o+=l(24,222,16,'QUICK',DIM,700)
    for i,(n,v,on) in enumerate([('Theme','Graphite',0),('Scaling','100 %',0),('Haptics','Medium',0),('Metronome','On',1)]):
        x=20+i*206; o+=key(x,238,196,104,G if on else None)+tx(x+98,284,18.5,v,INK,w=700)+tx(x+98,314,15.5,n,DIM)
    for i,(n,s,k,c) in enumerate(CATS):
        y=372+i*122; o+=key(20,y,820,110)+ic(k,68,y+55,c,1.1)+l(116,y+50,22,n,INK,700)+l(116,y+79,16.5,s,DIM)+chev(808,y+55)
    o+=tx(430,1550,16.5,'Sound credits     Share logs     What’s new     Version 0.5.5',DIM); return o
def sw(x,y,on): return glass(x,y,84,46,23)+rr(x+(42 if on else 4),y+4,38,38,19,'url(#up)','stroke="#8b9099" stroke-opacity=".7"')+lamp(x+(20 if on else 63),y+23,on)
def sl(x,y,w,v,c=G): return glass(x,y+9,w,14,7)+rr(x+2,y+11,w*v,10,5,c,'opacity=".75"')+rr(x+w*v-13,y-6,26,44,7,'url(#up)','stroke="#8b9099" stroke-opacity=".8"')+f'<path d="M{x+w*v} {y+2} v28" stroke="#fff" opacity=".7" stroke-width="2"/>'
def grp(y,h,t): return l(24,y-12,16,t,DIM,700)+rr(20,y,820,h,16,'url(#pd)','stroke="#4a4d56" stroke-width="1"')
def ln(y): return f'<path d="M44 {y} H816" stroke="#fff" opacity=".06"/>'
def seg(x,y,w,names,on,c=G):
    o=glass(x,y,w,56,12); k=w/len(names)
    for i,n in enumerate(names): o+=seat(x+4+i*k,y+4,k-8,46,n,i==on,c)
    return o
def pick(x,y,w,t): return glass(x,y,w,54,12)+l(x+20,y+34,18.5,t,INK)+dn(x+w-28,y+27)
def set_page():
    o=full()+head_s('Audio and recording',True)
    o+=grp(140,356,'AUDIO')+l(44,190,20,'Sound mode')+seg(330,157,490,['STANDARD','MULTITRACK','NATIVE'],0)+ln(228)
    o+=l(44,276,20,'Audio buffer')+r_(816,276,18,'Native',INK)+sl(44,300,772,.04)+ln(352)
    o+=l(44,398,20,'Multi core processing')+l(44,424,15.5,'More tracks at once, uses more battery',DIM,400)+sw(732,376,True)+ln(440)
    o+=l(44,476,20,'Sample memory')+r_(816,476,18,'Auto  ›',INK)
    o+=grp(556,556,'RECORDING')+l(44,606,20,'Audio input')+pick(420,574,396,'Default')+ln(646)
    o+=l(44,692,20,'Input gain')+r_(816,692,18,'0.0 dB',INK)+sl(44,716,772,.33,R)+ln(770)
    o+=l(44,820,20,'Latency compensation')+key(560,790,150,52)+tx(635,823,17,'CALIBRATE',INK,w=700)+sw(732,794,True)+ln(858)
    o+=l(44,906,20,'Multitrack recording')+sw(732,876,False)+ln(938)
    o+=l(44,984,20,'Count-in before recording')+sw(732,956,True)+ln(1018)
    o+=l(44,1064,20,'Metronome while recording')+sw(732,1036,True)+l(44,1092,15.5,'Tap for its level',DIM,400)
    o+=l(24,1180,15.5,'Alle Zeilen von heute bleiben, nur nach Thema sortiert.',DIM,400)
    return o
def set_today(): return '<image href="img/menu_settings.png" width="860" height="1880"/>'
# ---------- 3 pop-up menus
def acts(y,rows,h=112,cols=4):
    o=''; w=(820-(cols-1)*10)/cols
    for i,(n,k,c,dim) in enumerate(rows):
        x=20+(i%cols)*(w+10); yy=y+(i//cols)*(h+10); g=f'<g opacity="{.35 if dim else 1}">'
        o+=g+key(x,yy,w,h)+ic(k,x+w/2,yy+38,c,.95)
        q=n.split('|'); o+=''.join(tx(x+w/2,yy+(84 if len(q)==1 else 76+j*20),16.5,t,'#e8776f' if c==R else INK,w=600) for j,t in enumerate(q))+'</g>'
    return o
def menu_sheet():
    y=1240; o=bg('app_playlist')+sheetp(y)+rr(24,y+38,5,44,2.5,G)+l(44,y+56,24,'Wavetable Osc',INK,700)+l(44,y+82,16.5,'Track 2',DIM)+key(782,y+30,58,50)+dn(811,y+55,INK)
    o+=l(24,y+124,16,'TRACK',DIM,700)+acts(y+138,[('Settings','ctl',G,0),('Clone','rack',G,0),('Insert above','song',G,0),('Group','pads',G,0),('Collapse','hide',G,0),('Collapse all','hide',G,0),('Hide','hide',G,0),('Delete','rec',R,0)],96)
    o+=l(24,y+382,16,'NOTES AND LANES',DIM,700)+acts(y+396,[('Add track','song',B,0),('Add MIDI CC','auto',B,0),('Add pitch bend','auto',B,0),('Burn notes','keys',B,0),('Import MIDI','song',B,0),('Save as MIDI','song',B,0),('Show hidden|tracks','hide',B,1),('Delete lane','rec',R,1)],96)
    return o+''
def pop(x,y,w,rows,title=None):
    h=sum(8 if r is None else 58 for r in rows)+(50 if title else 14); o=rr(x,y+8,w,h,18,'#000','opacity=".45"')+rr(x,y,w,h,18,'url(#sheet)','stroke="#6b707a" stroke-opacity=".7" stroke-width="1.5"'); yy=y+7
    if title: o+=l(x+22,y+33,16,title,DIM,700); yy=y+44
    for r in rows:
        if r is None: o+=f'<path d="M{x+18} {yy+4} H{x+w-18}" stroke="#fff" opacity=".09"/>'; yy+=8; continue
        n,c,st=r
        if st=='on': o+=key(x+8,yy+3,w-16,52,G)
        o+=l(x+26,yy+36,20,n,c,700 if st=='on' else 600)+(chev(x+w-30,yy+29) if st=='>' else ''); yy+=58
    return o,h
def menu_pop():
    o=bg('app_playlist',.5); T=[('Settings…',INK,0),('Clone',INK,0),('Insert above…',INK,0),('Group from track',INK,0),None,('Lanes',INK,'>'),('MIDI',INK,'>'),('View',INK,'>'),None,('Delete',"#e8776f",0)]
    p,h=pop(150,330,380,T,'WAVETABLE OSC'); o+=p; p2,_=pop(546,330+44+4*58,290,[('Add track',INK,0),('Add MIDI CC…',INK,0),('Add pitch bend',INK,0),('Burn notes',INK,0),('Delete lane','#8b5a57',0)],'LANES'); return o+p2
def menu_lists():
    o=rr(0,0,860,1880,0,'#17181d')+note(0,40,'KLEINE LISTEN AM REGLER',['Kurze Listen klappen direkt am Knopf auf, der gewählte','Eintrag liegt als erhabene Taste mit Licht da.'])
    p,h=pop(20,150,250,[('forwards',INK,'on'),('backwards',INK,0),('ping-pong',INK,0),('random',INK,0)],'DIR'); o+=p
    p,h=pop(300,150,250,[('1/4',INK,0),('1/8',INK,0),('1/16',INK,'on'),('1/32',INK,0)],'SPEED'); o+=p
    p,h=pop(580,150,250,[('No cut',INK,'on'),('Group 1',INK,0),('Group 2',INK,0),('Group 3',INK,0)],'CUT'); o+=p
    o+=note(0,520,'LANGE LISTEN',['Skalen, Ziele, Presets: als Blatt von unten, in Spalten,','mit Suche. Nichts scrollt mehr quer aus dem Bild.'])
    y=640; o+=rr(0,y,860,620,26,'url(#sheet)','stroke="#6b707a" stroke-opacity=".6" stroke-width="1.5"')+rr(400,y+12,60,5,2.5,'#8b9099')+l(24,y+58,24,'Scale',INK,700)+search(200,y+26,640,'Search')
    N=['Major','Minor','Dorian','Phrygian','Lydian','Mixolydian','Locrian','Harm. minor','Mel. minor','Pentatonic','Blues','Whole tone','Hirajoshi','Insen','Diminished','Chromatic','Arabic','Hungarian']
    for i,n in enumerate(N):
        x=20+(i%3)*275; yy=y+112+(i//3)*80; o+=(key(x,yy,266,70,G) if i==0 else glass(x,yy,266,70,12))+tx(x+133,yy+42,19,n,INK if i==0 else '#b9bdc5',w=700)
    o+=note(0,1330,'MELDUNGEN UND FRAGEN',['Gleiches Blatt, die sichere Antwort liegt am Daumen.'])
    y=1420; o+=rr(0,y,860,270,26,'url(#sheet)','stroke="#6b707a" stroke-opacity=".6" stroke-width="1.5"')+l(28,y+60,24,'Delete “Wavetable Osc”?',INK,700)+l(28,y+96,18,'The track and its 3 clips go. Undo brings them back.',DIM,400)
    return o+key(20,y+150,400,92)+tx(220,y+205,20,'DELETE','#e8776f',w=700)+key(440,y+150,400,92,G)+tx(640,y+205,20,'KEEP',INK,w=700)
# ---------- 4 details
def crop(n,x,y,w,h,sx,sy,sw_,sh,iw,ih): return img(n,sx,sy,sw_,sh,x,y,w,h,iw,ih)
def plus(cx,cy,s,c=INK): return f'<path d="M{cx-s} {cy} h{2*s} M{cx} {cy-s} v{2*s}" stroke="{c}" stroke-width="{s*.32}" stroke-linecap="round"/>'
def det_plus():
    o=rr(0,0,860,1880,0,'#17181d')+note(0,40,'PLUS IN DER TIMELINE',['Links heute, rechts neu: Magnet und Plus sitzen in einer','gemeinsamen Schiene, gleich breit und exakt übereinander.'])
    o+=f'<svg x="0" y="140" width="400" height="280" viewBox="0 0 180 126"><image href="img/app_playlist.png" x="-1000"/><image href="img/app_drums.png" width="860" height="1880"/></svg>'
    o+=f'<svg x="450" y="140" width="400" height="280" viewBox="0 0 180 126"><image href="img/app_drums.png" width="860" height="1880"/>{rr(0,0,88,121,0,"url(#pl)")}{glass(8,7,70,108,12)}{key(11,10,64,49,G)}{ic("snap",43,32,INK,.8)}{key(11,63,64,49)}{plus(43,87,10)}</svg>'
    o+=note(0,500,'PLUS IM DRUM-EDITOR',['Statt des losen Zeichens unter den Lanes eine flache, leere','Lane mit Namen. Sie gehört zum Raster und stört nicht.'])
    px=(860-132-8)/16
    y=590; 
    for r_i,(n,k) in enumerate([('Perc','Perc'),('Crash','Cymbal')]):
        yy=y+r_i*66; c=CAL[k]; o+=rr(5,yy+14,3.5,36,1.7,c)+l(18,yy+39,17.5,n,c)
        for i in range(16): o+=rr(132+i*px+1.5,yy+1.5,px-3,61,4,'#34373d' if (i//4)%2 else '#26282d')
    yy=y+132; o+=rr(2,yy+4,856,58,10,'none','stroke="#4a4d56" stroke-width="1.5" stroke-dasharray="7 7"')+key(8,yy+9,116,47)+plus(32,yy+33,9)+l(50,yy+39,16.5,'SOUND',INK,700)+l(150,yy+39,16.5,'Add a sound to this kit',DIM,400)
    o+=note(0,860,'DRUM-EDITOR ÖFFNET PASSEND HOCH',['Die Lanes sind alle da, der SAMPLE-Block ist ganz offen.','Wenige Lanes: niedriger. Viele Lanes: Vollbild.'])
    for i,(n,cap) in enumerate(((3,'3 Lanes'),(8,'8 Lanes'),(12,'12 Lanes'))):
        x=20+i*285; w=250; H_=546; k=w/860; blk_=443*w/877; foot=338*k; row=64*k+4; ed=min(H_-foot, 30+n*row+blk_+20)
        top=H_-foot-ed; vis=int((ed-blk_-50+1)/row); o+=rr(x,970,w,H_,14,'#101115','stroke="#4a4d56"')
        o+=f'<svg x="{x}" y="970" width="{w}" height="{H_}"><image href="img/app_playlist.png" width="{w}" height="{H_}"/>{rr(0,top,w,ed,0,"#17181c")}{rr(0,top,w,2,0,R)}{rr(0,top+2,w,24,0,"url(#pl)")}'
        for j in range(min(n,vis+1)):
            c=list(CAL.values())[j%11]; yy2=top+28+j*row
            o+=rr(3,yy2+5,2,row-10,1,c)+''.join(rr(38+q*13.1,yy2+1,12,row-2,2,c if (q*7+j*3)%11==0 else '#34373d' if (q//4)%2 else '#26282d') for q in range(16))
        o+=crop('drums_sample',0,H_-foot-blk_-20,w,blk_+20,0,716,877,533,877,1249)+'</svg>'+tx(x+w/2,970+H_+34,20,cap,'#c4c8cf',w=700)
    return o
def glowwave():
    o=rr(0,0,860,1880,0,'#17181d')+note(0,40,'WELLENFORM LEUCHTET BEIM TRIGGERN',['Kein weißer Balken. Der Klang selbst glüht dort, wo er gerade','spielt, und zieht einen weichen Schweif nach. Drei Momente:'])
    c='#c9716c'
    for i,(p,cap) in enumerate(((.10,'gerade angeschlagen'),(.34,'mittendrin'),(.72,'klingt aus'))):
        y=140+i*250; o+=glass(0,y,860,210,16)
        n=170; r=random.Random(4); base='';hot='';glow=''
        for k in range(n):
            t=k/n; a=max(1.5,92*math.exp(-t*3.2)*(.5+.5*r.random())); x=22+816*t; d=p-t
            h=0 if d<0 else math.exp(-d/.10)
            f=.32+.0*t
            base+=f'<path d="M{x:.1f} {y+105-a:.1f} V{y+105+a:.1f}" stroke="{c}" stroke-width="3.2" opacity="{f if d<0 else .5:.2f}"/>'
            if h>.03:
                col='#fff3ee' if h>.86 else '#ffb9ae' if h>.6 else '#ee8b83'
                hot+=f'<path d="M{x:.1f} {y+105-a:.1f} V{y+105+a:.1f}" stroke="{col}" stroke-width="3.4" opacity="{h:.2f}"/>'
        o+=base+f'<g filter="url(#gw)" opacity=".9">{hot}</g>'+hot+l(24,y+196,16,cap,DIM)
    o+=note(0,960,'SNAKE',['Links heute, rechts neu.'])
    o+=f'<svg x="0" y="1020" width="425" height="338" viewBox="0 0 915 728"><image href="img/snake_mod.png" width="915" height="728"/></svg>'
    o+=f'<svg x="0" y="1390" width="860" height="684" viewBox="0 0 915 728">{snake_new()}</svg>'
    o+=note(450,1080,'',['1. Lampe an jedem Reiter:','    antippen = Lane an oder aus,','    die Werte bleiben erhalten.','2. Schlange dünner und ruhiger.','3. Untere Auswahlfelder tiefer,','    Abstand oben und unten gleich.'])
    return o
def snake_new():
    o=rr(24,24,867,680,18,'#262830')+rr(24,24,867,76,18,'#c4552e')+tx(457,70,22,'Snake','#111',w=700)
    T=[('NOTE',1),('GATE',1),('VEL',1),('CHANCE',1),('RATCHET',0),('MOD',1)]; o+=glass(36,112,843,72,12)
    for i,(n,on) in enumerate(T):
        w=843/6; x=36+i*w
        if n=='RATCHET': o+=key(x+5,117,w-10,60)
        o+=lamp(x+24,147,on,V)+tx(x+w/2+12,154,18,n,INK if n=='RATCHET' else DIM if on else '#5a5e67',w=700)
    o+=glass(36,194,435,392,14); C=[1,1,2,1, 1,1,3,1, 1,2,1,1, 4,1,1,2]
    for i,v in enumerate(C):
        x=46+(i%4)*106; y=204+(i//4)*94; o+=rr(x,y,97,86,6,'#1b1c21','stroke="#3a3d46"')
        for j in range(v): o+=rr(x+8+j*(81/v),y+30,81/v-4,26,3,'#5a5e67','opacity=".55"')
        o+=l(x+9,y+78,14,f'×{v}','#6b707a')
    o+=f'<path d="M94 247 H306 V341" fill="none" stroke="{V}" stroke-width="5" stroke-linecap="round" stroke-linejoin="round" opacity=".55"/><circle cx="306" cy="341" r="9" fill="{V}"/><circle cx="306" cy="341" r="13" fill="none" stroke="{V}" stroke-width="2" opacity=".6"/>'
    o+=glass(482,194,397,392,14)+tx(680,330,21,'RATCHET IS OFF',INK,w=700)+tx(680,362,16.5,'Every step plays once. The values stay.',DIM,w=400)+key(580,400,200,66)+tx(680,440,18,'TURN ON',INK,w=700)
    for i,(a,b) in enumerate([('DIR','forwards'),('SPEED','1/16'),('SHAPE','Drawn'),('KEY','C'),('SCALE','Major')]):
        w=843/5; x=36+i*w; o+=glass(x+3,606,w-6,78,12)+tx(x+w/2-8,634,13.5,a,DIM,w=700)+tx(x+w/2-8,664,19,b,INK,w=600)+dn(x+w-24,656)
    return o
DEFS=DEFS.replace('</defs>','<linearGradient id="sheet" x2="0" y2="1"><stop offset="0" stop-color="#33363d"/><stop offset=".12" stop-color="#2a2c33"/><stop offset="1" stop-color="#22242a"/></linearGradient></defs>')
S=[('1_browser',)+sheet('1_browser',[('A  Halbe Höhe: du siehst und hörst den Beat weiter',browser_half()),('B  Volle Höhe: mehr Platz für die Liste',browser_full()),('Startseite des Browsers (für A und B)',browser_start())],860,1880),
 ('2_einstellungen',)+sheet('2_einstellungen',[('Heute (echtes Bild)',set_today()),('Neu: Startseite mit Themen',set_start()),('Neu: eine Seite, hier Audio',set_page())],860,1880),
 ('3_menues',)+sheet('3_menues',[('A  Spur halten: Blatt von unten mit Tasten',menu_sheet()),('B  Spur halten: kurzes Menü am Finger',menu_pop()),('Listen und Fragen (für A und B)',menu_lists())],860,1880),
 ('4_details',)+sheet('4_details',[('Plus und Öffnungshöhe',det_plus()),('Wellenform und Snake',glowwave())],860,2090)]
json.dump(S,open('sizes.json','w'))
import re
for q in S: # the app's own font (the shared sheet() writes its rule with doubled braces)
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
