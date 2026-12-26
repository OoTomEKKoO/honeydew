# Drafts of the drum editor, the pads, the new-track menu, the song's parts and landscape. python3 draw.py writes *.html;
# the backgrounds are pictures of the real app (img/, from the tests in src/app/tests/pictures.rs and ui/snapshot.rs).
import math,random
src=open('../playlist/draw2.py').read().split("KY=H-250; bb")[0].replace("open('draw.py')","open('../playlist/draw.py')")
exec(src)
DEFS=DEFS.replace('</defs>','<linearGradient id="pd" x2="0" y2="1"><stop offset="0" stop-color="#3a3d46"/><stop offset="1" stop-color="#26282f"/></linearGradient><linearGradient id="wl" x2="0" y2="1"><stop offset="0" stop-color="#101115"/><stop offset="1" stop-color="#1a1c21"/></linearGradient><linearGradient id="wl2" x2="0" y2="1"><stop offset="0" stop-color="#1b1d23"/><stop offset="1" stop-color="#282b32"/></linearGradient><linearGradient id="sh" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".32"/><stop offset=".5" stop-color="#fff" stop-opacity=".04"/><stop offset="1" stop-color="#000" stop-opacity=".22"/></linearGradient></defs>')
KIT=[('Kick','#ef5a55'),('Snare','#e08a45'),('Clap','#c9744f'),('Closed Hat','#e8c23a'),('Open Hat','#c9b92e'),('Tom','#b98a6a'),('Perc','#c26bb0'),('Crash','#5fa8d8'),
 ('Ride','#5fc4d8'),('Rim','#7fb86a'),('Shaker','#4fc09a'),('Cowbell','#8f7be0'),('Vox','#4a9df2'),('FX','#d85f8f')]
HITS={0:{0:1,8:1,10:.5},1:{4:1,12:1,15:.35},2:{12:.7},3:{i:(.9 if i%4==2 else .45) for i in range(0,16,2)},4:{14:.8},5:{},6:{3:.6,11:.6},7:{0:.8}}
def img(n,sx,sy,sw,sh,x,y,w,h,iw,ih): return f'<svg x="{x}" y="{y}" width="{w}" height="{h}" viewBox="{sx} {sy} {sw} {sh}" preserveAspectRatio="none"><image href="img/{n}.png" width="{iw}" height="{ih}"/></svg>'
def pad(x,y,w,h,n,c,hit=0,sel=False):
    if n is None: return rr(x,y,w,h,14,'#1c1e23','stroke="#2b2e36" stroke-width="1.5"')+tx(x+w/2,y+h/2+10,30,'+','#4c505a',w=400)
    o=rr(x,y+3,w,h,14,'#000','opacity=".35"')
    if hit: o+=rr(x,y,w,h,14,c,f'filter="url(#gw)" opacity=".55"')
    o+=rr(x,y,w,h,14,'url(#pd)','stroke="%s" stroke-width="%s" stroke-opacity="%s"'%((c,2.5,1) if sel else ('#6b707a',1.2,.6)))
    if hit: o+=rr(x,y,w,h,14,c,'opacity=".42"')
    two=w<150 and ' ' in n; s=20 if w>150 else 17 if w>100 else 14.5
    o+=f'<line x1="{x+14}" x2="{x+w-14}" y1="{y+1.5}" y2="{y+1.5}" stroke="#fff" opacity=".18"/>'
    o+=rr(x+14,y+h-16,w-28,5,2.5,c)
    ink='#fff' if hit or sel else '#c4c8cf'; m=y+(h-10)/2+6
    return o+(''.join(tx(x+w/2,m+(j-.5)*s*1.15,s,q,ink,w=700) for j,q in enumerate(n.split())) if two else tx(x+w/2,m,s,n,ink,w=700))
def pads(x,y,w,h,n,cols,rows,hit=(),sel=0,page=None):
    g=10; W_=(w-g*(cols+1))/cols; hh=h-(18 if page else 0); H_=(hh-g*(rows+1))/rows; o=rr(x,y,w,h,0,'#17181d')
    for i in range(cols*rows):
        k=KIT[i] if i<n else (None,None); o+=pad(x+g+(i%cols)*(W_+g),y+g+(i//cols)*(H_+g),W_,H_,k[0],k[1],i in hit,i==sel)
    if page:
        for j in range(page[1]): o+=f'<circle cx="{x+w/2-10*(page[1]-1)+20*j}" cy="{y+h-12}" r="5" fill="{INK if j==page[0] else "#454952"}"/>'
    return o
def step(x,y,w,h,c,v,light,now=False,dim=1):
    o=rr(x+2,y+3,w-4,h-6,6,'url(#wl2)' if light else 'url(#wl)','stroke="#fff" stroke-opacity=".05"')
    if now and not v: o+=rr(x+2,y+3,w-4,h-6,6,'#fff','opacity=".13"')
    if v:
        o+=rr(x+2,y+3,w-4,h-6,6,c,f'filter="url(#gw)" opacity="{.95 if now else .16}"')+rr(x+2,y+3,w-4,h-6,6,c,f'opacity="{.24*dim}"')
        a=(h-6)*(.18+.82*v); o+=rr(x+2,y+h-3-a,w-4,a,6,c)+rr(x+2,y+h-3-a,w-4,a,6,'url(#sh)')+rr(x+8,y+h-a+3,w-16,3.5,1.7,'#fff','opacity=".75"')
        if now: o+=rr(x+2,y+3,w-4,h-6,6,'#fff','opacity=".1"')
    return o
def steps(x,y,w,rows,rh,hd,now=8,sel=0,first=0,fs=17):
    o=rr(x,y,w,rows*rh,0,'#14151a'); px=(w-hd-8)/16
    for r in range(rows):
        n,c=KIT[first+r]; yy=y+r*rh; s=r==sel
        o+=rr(x,yy,hd-4,rh-3,0,'url(#up)' if s else 'url(#pl)')+rr(x,yy,6,rh-3,0,c,'filter="url(#gw)"' if s else '')+rr(x,yy,6,rh-3,0,c)
        o+=tx(x+18,yy+rh/2+5,fs,n,'#fff' if s else '#b9bdc5','start',700)
        for i in range(16): o+=step(x+hd+i*px+(i//4)*0,yy,px-(3 if i%4==3 else 0),rh-3,c,HITS.get(first+r,{}).get(i,0),(i//4)%2==1,i==now)
    return o+f'<path d="M{x+hd+now*px} {y} V{y+rows*rh}" stroke="#fff" stroke-width="2.5" opacity=".9"/>'
def rul(x,y,w,h,hd,now=8,close=True):
    px=(w-hd-8)/16; o=plate(x,y,w,h)+glass(x+8,y+7,hd-18,h-14,10)+ic('play',x+hd/2-1,y+h/2,INK,.95)
    for i in range(16):
        xx=x+hd+i*px; o+=f'<line x1="{xx}" x2="{xx}" y1="{y+(h*.55 if i%4==0 else h*.76)}" y2="{y+h}" stroke="#fff" opacity="{.5 if i%4==0 else .2}"/>'
        if i%4==0: o+=tx(xx+7,y+h*.48,16,('1' if i==0 else f'1.{i//4+1}'),INK if i==0 else '#8b9099','start',700)
    return o
def headk(x,y): return f'<path d="M{x-13} {y-30} h26 v16 l-13 13 l-13 -13 z" fill="#fff" stroke="#15161a" stroke-width="2"/>'
def parts(x,y,px,h,ps,held=None):
    o=rr(x,y,W*2,h,0,'#141519')
    for i,(n,s,l,c) in enumerate(ps):
        a=x+s*px+2; w=l*px-4; up=i==held; yy=y-(5 if up else 0)
        if up: o+=rr(a,yy+3,w,h-6,8,c,'filter="url(#gw)" opacity=".7"')
        o+=rr(a,yy+3,w,h-6,8,'url(#pl)')+rr(a,yy+3,w,h-6,8,c,f'opacity="{.42 if up else .2}"')+rr(a,yy+3,w,h-6,8,'none',f'stroke="{c}" stroke-opacity="{1 if up else .55}" stroke-width="{2 if up else 1.2}"')
        o+=f'<line x1="{a+9}" x2="{a+w-9}" y1="{yy+4.5}" y2="{yy+4.5}" stroke="#fff" opacity=".22"/><circle cx="{a+17}" cy="{yy+h/2}" r="5" fill="{c}" filter="url(#gw)"/><circle cx="{a+17}" cy="{yy+h/2}" r="5" fill="{c}"/>'
        o+=tx(a+30,yy+h/2+5.5,15,n,'#fff','start',700)+tx(a+w-12,yy+h/2+5,12.5,f'{l:g}','#a3a8b2','end',600)
    return o
PS=[('INTRO',0,1,B),('VERSE',1,1,V),('HOOK',2,1.6,'#f05a28')]
def top(o): # the app's own top, with the new parts, clear of the round corners
    x=90; px=206
    return o+parts(x,0,px,32,PS)+rr(764,0,96,64,0,'url(#pl)')+key(774,8,70,50)+''.join(rr(796,22+k*9,26,3.2,2,INK) for k in range(3))+rr(0,0,86,60,0,'url(#pl)')+key(16,10,58,44)+ic('snap',45,31,INK,.75)
TABS=['SAMPLE','GROOVE','VALUES']
def tabs(x,y,w,h,names,on,c,label=''):
    o=plate(x,y,w,h); tw=min(150,(w-20)/len(names)); o+=glass(x+8,y+7,tw*len(names),h-14,11)
    for i,n in enumerate(names):
        if n==on: o+=key(x+10+i*tw,y+9,tw-4,h-18,c)
        o+=tx(x+8+(i+.5)*tw,y+h/2+5,15.5,n,INK if n==on else DIM,w=700)
    return o+(tx(x+w-16,y+h/2+6,16,label,c,'end',700) if label else '')
def upright(kind):
    o=img('n_drums',0,0,860,1880,0,0,860,1880,860,1880); o=top(o)
    if kind=='grid':
        o+=rul(0,748,860,64,132)+steps(0,812,860,8,74,132)+headk(132+8*(860-140)/16,812)
        o+=key(780,754,66,50)+f'<path d="M802 774 l11 10 l11 -10" fill="none" stroke="{INK}" stroke-width="4" stroke-linecap="round"/>'
        o+=tabs(0,1406,860,74,TABS,'',KIT[0][1],'Synth Kick')
    else:
        o+=rul(0,630,860,64,132)+steps(0,694,860,3,74,132,sel=1,first=2)+headk(132+8*(860-140)/16,694)+key(780,636,66,50)+f'<path d="M802 656 l11 10 l11 -10" fill="none" stroke="{INK}" stroke-width="4" stroke-linecap="round"/>'
        o+=img('drums_sample',0,716,877,533,0,916,860,564,877,1249)
    n=8 if kind=='grid' else 14
    return o+pads(0,1586,860,294,n,4 if n==8 else 7,2,(0,),0 if n==8 else 3)
def tile(x,y,w,h,icon,n,sub,c):
    return key(x,y,w,h)+ic(icon,x+36,y+h/2,c,1.05)+tx(x+66,y+h/2-(2 if sub else -6),18,n,'#fff','start',700)+(tx(x+66,y+h/2+19,13,sub,'#9aa0aa','start',500) if sub else '')
def addmenu():
    o=img('n_drums',0,0,860,1880,0,0,860,1880,860,1880)+rr(0,0,860,1880,0,'#000','opacity=".55"')
    y=1000; o+=rr(0,y,860,900,26,'url(#pl)')+f'<rect x="395" y="{y+12}" width="70" height="6" rx="3" fill="#6b707a"/>'+tx(24,y+56,24,'NEW TRACK',INK,'start',700)
    y+=84; w=(860-24*2-16*2)/3
    def group(t,its,c,h=84):
        nonlocal y,o
        o+=tx(26,y+16,14,t,DIM,'start',700); y+=28
        for i,(k,n,s) in enumerate(its): o+=tile(24+(i%3)*(w+16),y+(i//3)*(h+14),w,h,k,n,s,c)
        y+=((len(its)+2)//3)*(h+14)+12
    group('BEAT',[('pads','Drums','Pads + Steps'),('wave','Slicer','Chop a loop'),('song','Rack','Empty')],R)
    group('SYNTH',[('auto','Wavetable Osc',''),('keys','Sting','Bass + Sequencer'),('keys','SuperSaw',''),('keys','Transistor Bass',''),('keys','MiniSynth',''),('keys','GMSynth',''),('keys','3x Osc','')],G,66)
    group('SAMPLES',[('wave','DW Sampler',''),('wave','SoundFont',''),('wave','Instrument','Sounds')],Y,66)
    group('AUDIO',[('rec','Record','Microphone'),('wave','Audio Clip','From a file'),('mix','Effect Track','AUX')],B)
    o+=glass(24,y+4,812,58,12)+tx(48,y+40,17,'PLUGINS','#c4c8cf','start',700)+tx(812,y+40,15,'5 installed  ›',DIM,'end')
    return o
LW,LH=1880,860
def lying(on):
    o=rr(0,0,LW,LH,0,'#14151a'); gw=1190; hd=150; by=LH-90
    o+=rul(0,0,gw,64,hd)+steps(0,64,gw,8,(by-64)/8,hd,fs=19,sel=3)+headk(hd+8*(gw-hd-8)/16,64)
    x=gw+8; w=LW-x; o+=rr(gw,0,8,by,0,'#0f1013')+tabs(x,0,w-92,74,['PADS']+TABS,on,KIT[3][1])+plate(LW-92,0,92,74)
    o+=key(LW-84,10,68,52)+f'<path d="M{LW-61} 31 l11 10 l11 -10" fill="none" stroke="{INK}" stroke-width="4" stroke-linecap="round"/>'
    if on=='PADS': o+=pads(x,74,w,by-74,8,3,3,(0,),3)
    else: o+=rr(x,74,w,by-74,0,'#2c2e35')+img('drums_sample',0,806,877,174,x,74,w,by-74-150-209,877,1249)+img('drums_sample',0,980,877,269,x,by-150-209,w,209,877,1249)+rr(x,by-150,w,150,0,'#26282e')+pads(x,by-140,w,140,8,8,1,(0,),3)
    return o+img('n_lying0',0,390,1880,88,0,by,1880,90,1880,860)
def note(x,y,t,s): return tx(x,y,27,t,'#e2e5ea','start',700)+''.join(tx(x,y+36+i*31,21,l,'#9aa0aa','start',400) for i,l in enumerate(s))
def details():
    o=note(0,30,'SONG-TEILE',['Als eigene Felder statt Balken. Halten und ziehen verschiebt,','der Rest rückt mit. Am Rand ziehen ändert die Länge.'])
    o+=f'<svg x="0" y="120" width="860" height="120" viewBox="0 -6 560 78">{parts(0,0,150,34,PS)}</svg>'
    o+=f'<svg x="0" y="215" width="860" height="120" viewBox="0 -8 560 78">{parts(0,0,150,34,[("INTRO",0,1,B),("VERSE",1,1,V),("HOOK",1.8,1.6,"#f05a28")],2)}</svg>'
    y=390; o+=note(0,y,'ZIEHEN AM DRUM-BLOCK',['Knobs behalten immer ihre Größe. Von links nach rechts:'])
    ww=200
    for i,(h,cap) in enumerate(((533,'alles offen'),(389,'Bild blendet aus'),(389,'nur Knobs'),(74,'klappt ganz zu'))):
        x=i*220; s=ww/877; yy=y+70
        o+=img('drums_sample',0,716,877,90,x,yy,ww,90*s,877,1249); yy+=90*s
        if i==0: o+=img('drums_sample',0,806,877,443,x,yy,ww,443*s,877,1249)
        if i==1: o+=f'<g opacity=".28">{img("drums_sample",0,830,877,100,x,yy,ww,60*s,877,1249)}</g>'; yy+=60*s
        if i in (1,2): o+=img('drums_sample',0,980,877,269,x,yy,ww,269*s,877,1249)
        o+=tx(x+ww/2,y+230,18,cap,'#c4c8cf')
        if i<3: o+=f'<path d="M{x+ww+4} {y+130} l10 8 l-10 8" fill="none" stroke="#8b9099" stroke-width="3"/>'
    y=690; o+=note(0,y,'GRIFF DER SCHUBLADE',['Bleibt schlicht. Die ganze Oberkante greift (blau = Greiffläche,','heute nur der kleine Strich). Auch Wischen auf den Tasten geht.'])
    bar,_=bar_b(0); o+=f'<svg x="0" y="{y+90}" width="860" height="180" viewBox="0 -34 860 180">{bar}<rect x="395" y="4" width="70" height="5" rx="2.5" fill="#8b9099"/><rect x="0" y="-26" width="860" height="44" fill="{B}" opacity=".22"/><rect x="0" y="-26" width="860" height="44" fill="none" stroke="{B}" stroke-dasharray="6 6"/></svg>'
    y=1040; o+=note(0,y,'RUNDE BILDSCHIRMECKEN',['Tasten in den Ecken rücken so weit ein, wie dein Handy','die Ecken abrundet. Links heute, rechts neu.'])
    for i,off in enumerate((4,18)):
        x=i*440; o+=f'<svg x="{x}" y="{y+100}" width="420" height="260" viewBox="0 0 210 130"><clipPath id="c{i}"><path d="M0 130 V46 A46 46 0 0 1 46 0 H210 V130 Z"/></clipPath><rect width="210" height="130" fill="#000"/><g clip-path="url(#c{i})">{rr(0,0,210,130,0,"url(#pl)")}{key(off,off if i==0 else 14,58,46)}{ic("snap",off+29,(off if i==0 else 14)+22,INK,.8)}{glass(off+66,off if i==0 else 14,120,46,10)}{tx(off+126,(off if i==0 else 14)+30,17,"1/4",INK)}</g></svg>'
    y=1470; o+=note(0,y,'LOOP GANZ LINKS UND LICHTSCHWEIF',['Der Rand liegt jetzt vor dem Spurkopf, der Schweif ist halb','so hell und kürzer.'])
    o+=f'<svg x="0" y="{y+90}" width="860" height="250" viewBox="0 0 430 125">{rr(0,0,430,125,0,"#1b1c21")}{rr(150,42,140,80,9,R)}{rr(150,60,140,62,6,"#5a2527")}{rr(0,36,90,89,0,"url(#pl)")}{rr(90,6,200,26,8,G,"opacity=%s"%(chr(34)+".35"+chr(34)))}{rr(90,6,200,26,8,"none","stroke=%s stroke-width=%s"%(chr(34)+G+chr(34),chr(34)+"2"+chr(34)))}{rr(90,6,18,26,7,G)}{rr(272,6,18,26,7,G)}<path d="M96 13 v12 M101 13 v12 M278 13 v12 M283 13 v12" stroke="#123524" stroke-width="2"/>{tx(190,24,13,"LOOP","#c9f0dc")}<rect x="196" y="36" width="34" height="89" fill="url(#ph)" opacity=".6"/><path d="M230 34 V125" stroke="#fff" stroke-width="2"/></svg>'
    return o
def sheet(name,items,w,h):
    b='';x=24
    for cap,s in items: b+=tx(x,44,30,cap,'#c9cdd6','start',700)+f'<svg x="{x}" y="70" width="{w}" height="{h}">{s}</svg>'; x+=w+36
    open(name+'.html','w').write(f'<style>@font-face{{{{font-family:App;src:url(../../assets/fonts/OpenSans_SemiCondensed-SemiBold.ttf);font-weight:400 800}}}}</style><body style="margin:0;background:#0f1013"><svg xmlns="http://www.w3.org/2000/svg" width="{x}" height="{h+100}" font-family="App,sans-serif">{DEFS}{b}</svg></body>')
    return x,h+100
def stack(name,items,w,h):
    b='';y=0
    for cap,s in items: b+=tx(24,y+44,30,cap,'#c9cdd6','start',700)+f'<svg x="24" y="{y+66}" width="{w}" height="{h}">{s}</svg>'; y+=h+90
    open(name+'.html','w').write(f'<style>@font-face{{{{font-family:App;src:url(../../assets/fonts/OpenSans_SemiCondensed-SemiBold.ttf);font-weight:400 800}}}}</style><body style="margin:0;background:#0f1013"><svg xmlns="http://www.w3.org/2000/svg" width="{w+48}" height="{y}" font-family="App,sans-serif">{DEFS}{b}</svg></body>')
    return w+48,y
S=[('1_hochkant',)+sheet('1_hochkant',[('8 Sounds: alles auf einen Blick',upright('grid')),('14 Sounds, SAMPLE offen',upright('sample'))],860,1880),
 ('2_quer',)+stack('2_quer',[('Querformat: Raster links, rechts Reiter mit PADS',lying('PADS')),('Rechts SAMPLE: eine Pad-Reihe bleibt zum Spielen',lying('SAMPLE'))],1880,860),
 ('3_menue_details',)+sheet('3_menue_details',[('Neue Spur: Tasten statt Textliste',addmenu()),('Details',details())],860,1880)]
import json; json.dump(S,open('sizes.json','w'))
