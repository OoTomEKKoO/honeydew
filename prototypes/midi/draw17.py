# Browser folders and settings as metal fronts. python3 draw17.py, node shoot.js.
LIB=1
exec(open('draw16.py').read())
def slot(x,y,w,h,r=9): # a recess in the metal
    return rr(x,y,w,h,r,'url(#dip)')+f'<path d="M{x+r} {y+h+.8} h{w-2*r}" stroke="#8b8f95" opacity=".35" stroke-width="1.5"/><path d="M{x+r} {y+1} h{w-2*r}" stroke="#000" opacity=".6" stroke-width="2"/>'
def pull(x,y,w,h=15): # a drawer's finger pull
    return rr(x,y,w,h,h/2,'#141518')+f'<path d="M{x+h/2} {y+h-.5} h{w-h}" stroke="#a4a8ae" opacity=".6" stroke-width="1.8"/><path d="M{x+h/2} {y+2} h{w-h}" stroke="#000" opacity=".7" stroke-width="3"/>'
def folder(x,y,c,z=1): return f'<g transform="translate({x} {y}) scale({z})"><path d="M-15 -9 q0 -3 3 -3 h8 l4 4 h12 q3 0 3 3 v13 q0 3 -3 3 h-24 q-3 0 -3 -3 z" fill="{c}"/></g>'
def drawer(x,y,w,h,name,sub,c): # a place: a drawer with a label holder
    o=front(x,y,w,h,9)+slot(x+18,y+18,w-36,70,8)+folder(x+50,y+54,mx(c,'#1c1e22',.1),1.15)+tx(x+82,y+48,20,name,'#e2e5ea','start',700)+tx(x+82,y+73,14.5,sub,D2,'start',600)
    return o+pull(x+w/2-46,y+h-31,92)+rr(x+w-42,y+h-26,20,4,2,c)
def chev(x,y): return f'<path d="M{x-5} {y-9} l9 9 l-9 9" fill="none" stroke="#a9adb3" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>'
def rows(x,y,w,h,ls,f): # one cabinet, its drawers under each other with a joint between
    H=h*len(ls); o=front(x,y,w,H,10)
    for i,l in enumerate(ls):
        if i: o+=f'<path d="M{x} {y+i*h} h{w}" stroke="#0b0c0e" stroke-width="2.6"/><path d="M{x+2} {y+i*h+2} h{w-4}" stroke="#a4a8ae" stroke-width="1.5" opacity=".42"/>'
        o+=f(x,y+i*h,w,h,l)
    return o
def frow(x,y,w,h,l): n,q,c=l; return slot(x+14,y+12,54,h-24,8)+folder(x+41,y+h/2+1,c,.95)+tx(x+88,y+h/2+7,20,n,'#e2e5ea','start',700)+tx(x+w-150,y+h/2+6,15,q,D2,'end',600)+pull(x+w-128,y+h/2-8,86)+rr(x+w-28,y+h/2-9,5,18,2.5,c)
CH=[('Kick',PAL[0]),('Snare',PAL[2]),('Clap',PAL[1]),('Hat',PAL[3]),('Cymbal',PAL[4]),('Tom',PAL[14]),('Perc',PAL[12]),('808',PAL[11]),('Bass',PAL[5])]
def browser():
    b=1880-BG-FOOT; t=568; body=f'M0 {b} V{t+18} Q0 {t} 18 {t} H842 Q860 {t} 860 {t+18} V{b} z'
    o=song(t+16)+rr(0,t-12,860,30,0,'#000','opacity=".4"')+f'<linearGradient id="br" gradientUnits="userSpaceOnUse" x1="0" y1="{t}" x2="0" y2="{b}"><stop offset="0" stop-color="#5a5d62"/><stop offset=".01" stop-color="#45484d"/><stop offset="1" stop-color="#3b3e42"/></linearGradient><path d="{body}" fill="url(#br)"/>'+grain(body)+f'<path d="M3 {t+15} Q5 {t+1.2} 19 {t+1.2} H841 Q855 {t+1.2} 857 {t+15}" fill="none" stroke="url(#hl)" stroke-width="2"/>'+rr(400,t+3.6,60,2.6,1.3,'#1c1d20')
    y=t+16; o+=tx(22,y+37,22,'LOAD SAMPLE','#e2e5ea','start',700)+tx(182,y+37,17,'for Kick',PAL[0],'start',700)+cellw(778,y+2,72,56,11)+dn(814,y+31,'#c9ccd2')
    y+=70; o+=slot(12,y,836,58)+f'<circle cx="42" cy="{y+27}" r="9" fill="none" stroke="{D2}" stroke-width="3"/><path d="M49 {y+34} l8 8" stroke="{D2}" stroke-width="3" stroke-linecap="round"/>'+tx(70,y+36,18,'Search all sounds','#74777d','start',600)
    y+=72; o+=slot(12,y,836,54); w=836/9
    for i,(n,c) in enumerate(CH): o+=tx(12+w*(i+.5),y+30,15,n,'#c9ccd2',w=700)+rr(12+w*(i+.5)-17,y+42,34,3.6,1.8,c)
    y+=84; o+=tx(16,y,14,'PLACES',D2,'start',700); y+=14
    for i,(n,s,c) in enumerate((('My Files','Samples, recordings',GRN),('Built in','Honeydew sounds',YEL),('On the phone','All your storage',SKY),('Deleted files','Restore or empty',RED_))): o+=drawer(12+i%2*424,y+i//2*142,412,132,n,s,c)
    y+=2*142+26; o+=tx(16,y,14,'MY FOLDERS',D2,'start',700); y+=14
    o+=rows(12,y,836,74,[('Bass one shots','42',ORA),('Field recordings','17',GRN),('Garage Drums','128',RED_),('Vocals','63',PAL[13]),('Breaks','25',VIO)],frow)
    y=b-74; o+=cellw(12,y,836,60,11)
    for i,n in enumerate(('SELECT','SORT: NAME','NEW FOLDER')): o+=tx(12+209*(i+.5),y+36,15.5,n,'#a9adb3',w=700)
    return o+lines(12+209*3.5,y+30)+barn(b,3)
IC=dict(audio=lambda x,y,c:glyph('wave',x,y,c),keys=lambda x,y,c:glyph('keys',x,y,c),pads=lambda x,y,c:glyph('pads',x,y,c),mix=lambda x,y,c:glyph('mix',x,y,c),rec=lambda x,y,c:f'<circle cx="{x}" cy="{y}" r="10" fill="{c}"/>',
 midi=lambda x,y,c:f'<circle cx="{x}" cy="{y}" r="4" fill="{c}"/><path d="M{x-9} {y-8} q-6 8 0 16 M{x+9} {y-8} q6 8 0 16" fill="none" stroke="{c}" stroke-width="3" stroke-linecap="round"/>',look=lambda x,y,c:f'<circle cx="{x}" cy="{y}" r="12" fill="none" stroke="{c}" stroke-width="3"/><path d="M{x} {y} v-8" stroke="{c}" stroke-width="3" stroke-linecap="round"/>',file=lambda x,y,c:folder(x,y,c,.95))
def srow(x,y,w,h,l): i,n,s,c=l; return slot(x+14,y+12,64,h-24,9)+IC[i](x+46,y+h/2,c)+tx(x+98,y+h/2-3,20,n,'#e2e5ea','start',700)+tx(x+98,y+h/2+21,14.5,s,D2,'start',600)+chev(x+w-34,y+h/2)
def shead():
    o=sheet_(0,1880,'#404347','#303337')+f'<path d="M0 1 H860" stroke="url(#hl)" stroke-width="2"/>'+tx(24,52,19,'Help','#a9adb3','start',700)+tx(430,54,30,'Honeydew','#e2e5ea',w=700)+cellw(778,14,72,56,11)+f'<path d="M804 32 l20 20 M824 32 l-20 20" stroke="#c9ccd2" stroke-width="3" stroke-linecap="round"/>'
    o+=cellw(10,84,840,60,11)
    for i,n in enumerate(('SONGS','PROJECT','SETTINGS','UPDATES')): o+=key(10+i*210,84,210,60,n,on=i==2,s=16)
    return o
def settings():
    o=shead()+slot(12,164,836,60)+f'<circle cx="42" cy="192" r="9" fill="none" stroke="{D2}" stroke-width="3"/><path d="M49 199 l8 8" stroke="{D2}" stroke-width="3" stroke-linecap="round"/>'+tx(70,201,18,'Search settings','#74777d','start',600)
    y=258; o+=tx(16,y,14,'QUICK',D2,'start',700); y+=14; o+=front(12,y,836,112,10)
    for i,(n,v) in enumerate((('THEME','Graphite'),('SCALING','160 %'),('HAPTICS','Medium'),('METRONOME','On'))): x=26+i*204; o+=slot(x,y+14,196,84)+tx(x+98,y+42,13,n,D2,w=700)+tx(x+98,y+73,21,v,TC if v=='On' else '#e2e5ea',w=700)
    y+=146
    for g,ls in (('SOUND',[('audio','Audio','Buffer, sound mode, memory',GRN),('rec','Recording','Input, gain, latency, metronome',RED_),('midi','MIDI','Devices, driver, Bluetooth',TEA)]),('APP',[('look','Look','Theme, scaling, animation, meters',VIO),('pads','Touch and editors','Haptics, half screen, ghost notes',PAL[10]),('keys','Keyboard','Key names, piano colours, middle C',YEL)]),('FILES',[('audio','Sound library','Your folders, content',ORA),('file','Song files','Versions, folder, sharing, backup',SKY),('mix','Advanced','Logs, reset, remote control',STL)])):
        o+=tx(16,y,14,g,D2,'start',700)+rows(12,y+14,836,94,ls,srow); y+=14+94*3+36
    for i,n in enumerate(('SOUND CREDITS',"WHAT'S NEW")): o+=cellw(12+i*422,y-8,414,64,11)+tx(12+i*422+207,y+31,15.5,n,'#a9adb3',w=700)
    return o
def switch(x,y,on): # a slide switch in its recess
    return slot(x,y,84,42,21)+(rr(x+5,y+4,74,34,17,mx(TC,'#1c1e22',.45)) if on else '')+rr(x+(43 if on else 3),y+3,38,37,18,'#0b0c0e')+rr(x+(44 if on else 4),y+3.5,36,34,17,'url(#grip)')+f'<path d="M{x+(54 if on else 14)} {y+5} h16" stroke="#fff" opacity=".6" stroke-width="1.6" stroke-linecap="round"/>'+f'<path d="M{x+(62 if on else 22)} {y+14} v13" stroke="#1d1f22" stroke-width="2.4" stroke-linecap="round"/>'
def fader(x,y,w,v): # a fader's cap in its groove
    o=slot(x,y-5,w,11,5.5)+rr(x+3,y-2,w*v,5,2.5,TC); o+=''.join(f'<path d="M{x+w*i/20:.1f} {y+14} v{9 if i%5==0 else 5}" stroke="#fff" opacity=".25" stroke-width="1.6"/>' for i in range(21))
    return o+mgrip(x+w*v-22,y-17,44,34,1)
def seg(x,y,w,h,ns,on): return slot(x,y,w,h,10)+''.join(key(x+i*w/len(ns),y,w/len(ns),h,n,on=i==on,s=15.5) for i,n in enumerate(ns))
def look():
    o=shead()+cellw(12,164,72,60,11)+f'<path d="M53 182 l-12 12 l12 12" fill="none" stroke="#c9ccd2" stroke-width="3.4" stroke-linecap="round" stroke-linejoin="round"/>'+IC['look'](116,194,VIO)+tx(146,202,24,'Look','#e2e5ea','start',700)
    def cab(y,t,h,n): return tx(16,y,14,t,D2,'start',700)+rows(12,y+14,836,h,[0]*n,lambda *a:'')
    L=lambda y,n,s='': tx(34,y+(0 if s else 7),20,n,'#e2e5ea','start',700)+(tx(34,y+24,14.5,s,D2,'start',600) if s else '')
    y=262; o+=cab(y,'THEME',88,2); y+=14; o+=L(y+44,'Theme')+slot(560,y+15,272,58)+tx(582,y+51,18,'Graphite','#e2e5ea','start',700)+dn(804,y+45,'#a9adb3')+L(y+132,'Make your own theme')+cellw(712,y+103,120,58,11)+tx(772,y+138,15.5,'EDIT','#a9adb3',w=700)
    y+=176+40; o+=cab(y,'SIZE',128,1); y+=14; o+=L(y+34,'Scaling')+tx(830,y+42,19,'160 %',TC,'end',700)+fader(42,y+82,776,.6)
    y+=128+40; o+=cab(y,'MOTION AND KNOBS',134,1); y+=14; o+=L(y+30,'Animation')+seg(26,y+58,808,62,('FULL','REDUCED','MINIMAL'),0)
    y+=134; o+=front(12,y+2,836,88,10)+L(y+46,'Legacy knobs')+switch(746,y+25,False)
    y+=88+44; o+=cab(y,'METERS',88,2); y+=14
    for i,(n,s,v) in enumerate((('CPU and RAM meters','Beside the song name',True),('Performance overlay','For testing',False))): o+=L(y+i*88+40,n,s)+switch(746,y+i*88+23,v)
    return o
def rec_(): pass
if not globals().get('LIB2'):
    S=[explained('57_browser',browser(),'Browser',[(574,'Derselbe Rahmen','Gleiche Höhe und gleiches Metall wie bei den Editoren.'),(900,'Orte als Schubladen','Metallfront mit eingelassenem Schild, Griffmulde und kleiner Farblampe.'),(1240,'Eigene Ordner','Ein Schrank mit flachen Schubladen. Farbe und Anzahl der Sounds auf einen Blick.'),(1735,'Tasten in einer Mulde','Wie in jedem anderen Bildschirm.')]),
     explained('58_settings',settings(),'Settings',[(114,'Reiter in einer Mulde','Wie im Editor.'),(330,'Schnellwerte','Vier dunkle Anzeigen in einer Metallfront.'),(560,'Gruppen statt Einzelkarten','Drei Schränke: SOUND, APP und FILES. Zusammengehöriges sitzt in einem Stück Metall.')]),
     explained('59_look',look(),'Settings, Seite Look',[(320,'Auswahl als Anzeige','Dunkles, eingelassenes Feld.'),(590,'Regler als Fader','Metallkappe in einer Rille, mit Skala.'),(800,'Auswahl-Tasten','Nur das Gewählte ist erhaben und leuchtet.'),(1060,'Schiebeschalter','Metallknopf in der Mulde. An = Grün.')])]
    json.dump(S,open('sizes.json','w'))
    for q in S:
        f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
