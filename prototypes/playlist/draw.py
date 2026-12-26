# Drafts of the playlist and the transport in the look of the gear: python3 draw.py writes playlist.html.
import math,random
W,H=860,1880
R,G,B,Y,V='#ef5a55','#3fcf8e','#4a9df2','#f2c744','#9a7be0'
INK='#e2e5ea'; DIM='#8b9099'
def rr(x,y,w,h,r,f,e=''): return f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" rx="{r}" fill="{f}" {e}/>'
def tx(x,y,s,t,c=DIM,a='middle',w=600): return f'<text x="{x:.1f}" y="{y:.1f}" font-size="{s}" fill="{c}" text-anchor="{a}" font-weight="{w}">{t}</text>'
def glass(x,y,w,h,r=14): return rr(x,y,w,h,r,'url(#gl)','stroke="#3a3d46"')
def plate(x,y,w,h,r=0): return rr(x,y,w,h,r,'url(#pl)')+f'<line x1="{x+r}" x2="{x+w-r}" y1="{y+.5}" y2="{y+.5}" stroke="#fff" opacity=".14"/>'
def key(x,y,w,h,light=None):
    o=rr(x,y+2,w,h,10,'#000','opacity=".3"')+rr(x,y,w,h,10,'url(#up)','stroke="#6b707a" stroke-opacity=".7"')
    if light: o+=rr(x+w/2-15,y+h-9,30,4,2,light,'filter="url(#gw)"')+rr(x+w/2-15,y+h-9,30,4,2,light)
    return o
def ic(n,cx,cy,c=INK,s=1):
    p={'play':f'<path d="M-9 -13 L14 0 L-9 13 Z" fill="{c}"/>','rec':f'<circle r="11" fill="{c}"/>',
    'rew':f'<path d="M-12 -12 V12" stroke="{c}" stroke-width="4"/><path d="M12 -12 L-7 0 L12 12 Z" fill="{c}"/>',
    'prev':f'<path d="M6 -12 L-6 0 L6 12" fill="none" stroke="{c}" stroke-width="3.5" stroke-linecap="round"/>','next':f'<path d="M-6 -12 L6 0 L-6 12" fill="none" stroke="{c}" stroke-width="3.5" stroke-linecap="round"/>',
    'undo':f'<path d="M-12 -2 C-4 -12 12 -10 13 8 M-12 -2 l2 -10 M-12 -2 l10 1" fill="none" stroke="{c}" stroke-width="3" stroke-linecap="round"/>',
    'redo':f'<path d="M12 -2 C4 -12 -12 -10 -13 8 M12 -2 l-2 -10 M12 -2 l-10 1" fill="none" stroke="{c}" stroke-width="3" stroke-linecap="round"/>',
    'mix':''.join(f'<path d="M{x} -14 V14" stroke="{c}" stroke-width="3" opacity=".55"/><rect x="{x-5}" y="{y}" width="10" height="7" rx="2" fill="{c}"/>' for x,y in ((-11,-2),(0,-10),(11,3))),
    'keys':''.join(f'<rect x="{x}" y="-13" width="8" height="26" rx="2" fill="none" stroke="{c}" stroke-width="2.5"/>' for x in (-14,-4,6)),
    'song':f'<path d="M-14 -9 H4 M-6 0 H14 M-14 9 H2" stroke="{c}" stroke-width="5" stroke-linecap="round"/>',
    'auto':f'<path d="M-14 9 L-4 -8 L5 3 L14 -9" fill="none" stroke="{c}" stroke-width="3.5" stroke-linejoin="round" stroke-linecap="round"/>',
    'wave':''.join(f'<path d="M{x} {-h} V{h}" stroke="{c}" stroke-width="3" stroke-linecap="round"/>' for x,h in ((-13,4),(-7,10),(-1,14),(5,8),(11,4))),
    'rack':f'<rect x="-14" y="-12" width="28" height="10" rx="3" fill="{c}"/><rect x="-14" y="2" width="28" height="10" rx="3" fill="{c}"/>',
    'hide':f'<path d="M-9 -9 L8 8 M8 -5 V8 H-5" fill="none" stroke="{c}" stroke-width="3" stroke-linecap="round"/>',
    'snap':f'<path d="M-9 -12 V1 A9 9 0 0 0 9 1 V-12" fill="none" stroke="{c}" stroke-width="6"/><path d="M-12 -10 H-6 M6 -10 H12" stroke="#1b1c21" stroke-width="3"/>',
    'pads':''.join(f'<rect x="{x}" y="{y}" width="8" height="8" rx="2" fill="{c}"/>' for x in (-14,-4,6) for y in (-10,1)),
    'ctl':f'<circle r="11" fill="none" stroke="{c}" stroke-width="3"/><path d="M0 0 L-5 -8" stroke="{c}" stroke-width="3" stroke-linecap="round"/>'}[n]
    return f'<g transform="translate({cx:.1f} {cy:.1f}) scale({s})">{p}</g>'
random.seed(3)
TR=[('Drums',R,'pads',.82),('Wavetable',G,'keys',.6),('SuperSaw',Y,'keys',.45),('Vocals',B,'wave',.7),('Sting',V,'keys',.3)]
HD=196; RT=70; TH=96; BAR=214
def clip(x,y,w,h,name,c,kind,sel=False):
    o=rr(x,y,w,h,9,'#25272e')+rr(x,y,w,h,9,c,'opacity=".26"')+rr(x,y,w,20,9,c,f'opacity="{.95 if sel else .75}"')+rr(x,y+11,w,9,0,c,f'opacity="{.95 if sel else .75}"')
    o+=tx(x+9,y+15.5,13.5,name,'#15161a','start',700)
    if sel: o+=rr(x-1,y-1,w+2,h+2,10,'none','stroke="#fff" stroke-width="2.5"')
    a,b=y+27,y+h-8
    if kind=='pads':
        for k in range(16):
            for r,on in enumerate((k%4==0,k%8==4,k%2==0)):
                if on: o+=rr(x+8+k*(w-16)/16,a+r*(b-a)/3+2,(w-16)/16-4,(b-a)/3-5,2,c)
    elif kind=='wave':
        n=int(w-14); up=[(.2+.8*abs(math.sin(i*.043)))*random.uniform(.55,1)*(b-a)/2 for i in range(n)]; m=(a+b)/2
        up=[sum(up[max(0,i-2):i+3])/len(up[max(0,i-2):i+3]) for i in range(n)]
        o+='<polygon fill="%s" points="%s %s"/>'%(c,' '.join(f'{x+7+i},{m-u:.1f}' for i,u in enumerate(up)),' '.join(f'{x+7+i},{m+up[i]:.1f}' for i in range(n-1,-1,-1)))
    else:
        for k in range(8):
            r=random.randrange(6); o+=rr(x+8+k*(w-16)/8,a+r*(b-a)/6,(w-16)/8*random.choice((.6,.9)),4.5,2,c)
    return o
def head(y,i,sel,low):
    n,c,k,l=TR[i]; o=''
    o+=plate(0,y,HD,TH-3) if not sel else rr(0,y,HD,TH-3,0,'url(#up)')
    o+=rr(0,y,7,TH-3,0,c,'filter="url(#gw)" opacity=".8"' if sel else '')+rr(0,y,7,TH-3,0,c)
    o+=ic(k,38,y+29,c,.92)+tx(64,y+35,17,n,INK if sel else '#b4b8c0','start',700)
    for j,(t,col) in enumerate((('M',Y),('S',B))):
        on=(i==3 and t=='M'); x=16+j*46
        o+=glass(x,y+51,40,32,8)+tx(x+20,y+73,15,t,col if on else DIM,w=700)
    # level: a meter in the rail with its mark
    x,w=112,68; o+=rr(x,y+63,w,8,4,'#15161a')+rr(x,y+63,w*l*.8,8,4,G)+rr(x+w*l-4,y+56,8,22,3,'url(#kn)','stroke="#9aa0aa"')
    return o
def ruler(px):
    o=plate(0,0,W,RT); o+=glass(8,8,HD-16,RT-16,12)+key(12,12,54,RT-24,G)+ic('snap',39,31,INK,.75)+tx(120,43,18,'1/16',INK,w=700)
    for b in range(4):
        x=HD+b*px; o+=f'<line x1="{x}" x2="{x}" y1="20" y2="{RT}" stroke="#fff" opacity=".35"/>'+tx(x+9,33,17,b+1,'#b4b8c0','start')
        for q in range(1,4): o+=f'<line x1="{x+q*px/4}" x2="{x+q*px/4}" y1="50" y2="{RT}" stroke="#fff" opacity=".18"/>'
    return o
def grid(px,top,bot):
    o=rr(HD,top,W-HD,bot-top,0,'#1a1b20')
    for b in range(4):
        if b%2==0: o+=rr(HD+b*px,top,px,bot-top,0,'#fff','opacity=".018"')
        for q in range(4): o+=f'<line x1="{HD+(b+q/4)*px}" x2="{HD+(b+q/4)*px}" y1="{top}" y2="{bot}" stroke="{"#000" if q==0 else "#fff"}" opacity="{.6 if q==0 else .035}" stroke-width="{2 if q==0 else 1}"/>'
    return o
def playlist(bot):
    px=(W-HD)/3.4; o=grid(px,RT,bot)
    for i in range(5):
        y=RT+i*TH
        if i==1: o+=rr(HD,y,W-HD,TH-3,0,'#fff','opacity=".045"')
        o+=f'<line x1="{HD}" x2="{W}" y1="{y+TH-1.5}" y2="{y+TH-1.5}" stroke="#000" opacity=".55" stroke-width="3"/>'
    cl=[(0,0,1),(0,1,1),(0,2,1),(1,0,2),(1,2,2),(2,1,1),(3,.5,2),(4,2,1.4)]
    for t,s,l in cl:
        n,c,k,_=TR[t]; o+=clip(HD+s*px+2,RT+t*TH+3,l*px-4,TH-9,n,c,k,(t,s)==(1,0))
    o+=''.join(head(RT+i*TH,i,i==1,0) for i in range(5))
    y=RT+5*TH+14; o+=glass(10,y,HD-20,58)+tx(HD/2,y+37,18,'+ TRACK',INK,w=700)
    x=HD+px*1.3; o+=f'<path d="M{x} {RT-6} V{bot}" stroke="#fff" stroke-width="2.5"/><path d="M{x-13} {RT-30} h26 v14 l-13 13 l-13 -13 z" fill="#fff"/>'
    o+=ruler(px).replace('PLAYHEAD','')
    o+=f'<path d="M{x-13} {RT-28} h26 v14 l-13 13 l-13 -13 z" fill="{INK}"/>'
    # menu
    o+=key(W-66,10,54,50)+''.join(rr(W-52,24+k*9,26,3.5,2,INK) for k in range(3))
    return o
def piano(y):
    h=H-y; o=rr(0,y,W,h,0,'#15161a'); n=10; w=W/n
    for i in range(n): o+=rr(i*w+1.5,y+4,w-3,h-8,7,'url(#wk)')
    for i in (0,1,3,4,5,7,8): o+=rr((i+1)*w-27,y,54,h*.58,6,'url(#bk)','stroke="#0f1013"')
    return o+tx(w/2,H-20,17,'C4','#3a3d45',w=700)+tx(7.5*w,H-20,17,'C5','#3a3d45',w=700)
def cell(x,y,w,h,icon,label,c=INK,light=None,up=False,s=.95):
    o=key(x+3,y,w-6,h,light) if up else ''
    return o+ic(icon,x+w/2,y+h/2-(9 if label else 0),c,s)+(tx(x+w/2,y+h-13,11.5,label,DIM) if label else '')
def bar_a(y):
    o=plate(0,y,W,BAR); a=y+12; h=92
    o+=glass(10,a,W-20,h); w=(W-20)/9
    it=[('wave','AUDIO'),('prev',''),('rec','REC'),('rew','REWIND'),('play',''),('BPM',''),('ctl','CONTROL'),('next',''),('rack','RACK')]
    for i,(n,l) in enumerate(it):
        x=10+i*w
        if n=='BPM': o+=tx(x+w/2,a+49,25,'120',INK,w=700)+tx(x+w/2,a+h-13,11.5,'BPM')
        elif n=='play': o+=key(x-6,a+5,w+12,h-10,G)+ic('play',x+w/2,a+h/2-3,INK,1.5)
        else: o+=cell(x,a,w,h,n,l,R if n=='rec' else INK)
    b=a+h+10; h2=84
    o+=glass(10,b,430,h2); w2=430/4
    for i,(n,l) in enumerate([('song','SONG'),('mix','MIXER'),('keys','KEYS'),('auto','AUTO')]): o+=cell(10+i*w2,b+4,w2,h2-8,n,l,up=i==0,light=G if i==0 else None)
    o+=glass(450,b,W-460,h2); w3=(W-460)/4
    o+=cell(450,b,w3,h2,'undo','UNDO')+cell(450+w3,b,w3,h2,'redo','REDO','#5a5f69')
    o+=tx(450+2.5*w3,b+37,17,'12 %',INK,w=700)+tx(450+2.5*w3,b+61,13,'118 MB')+cell(450+3*w3,b,w3,h2,'hide','HIDE')
    return o
def bar_b(y):
    BH=124; o=plate(0,y,W,BH); a=y+12; h=100
    o+=glass(10,a,286,h); w=286/3
    for i,(n,l) in enumerate([('song','SONG'),('mix','MIXER'),('rack','RACK')]): o+=cell(10+i*w,a+5,w,h-10,n,l,up=i==0,light=G if i==0 else None)
    x=306; o+=glass(x,a,342,h); w=342/4
    o+=cell(x,a,w,h,'rec','REC',R)+cell(x+w,a,w,h,'rew','REWIND')+key(x+2*w,a+5,w*2-5,h-10,G)+ic('play',x+3*w-2,a+h/2-3,INK,1.7)
    x=658; o+=glass(x,a,W-668,h); w=(W-668)/2
    o+=tx(x+w/2,a+49,25,'120',INK,w=700)+tx(x+w/2,a+h-13,11.5,'BPM')+cell(x+w,a,w,h,'undo','UNDO')
    return o,BH
def pull(y):
    o=glass(10,y,W-20,86); it=[('redo','REDO'),('auto','AUTO'),('keys','KEYS'),('wave','AUDIO'),('prev','BACK'),('next','NEXT'),('ctl','CONTROL'),('hide','HIDE')]; w=(W-20)/8
    for i,(n,l) in enumerate(it): o+=cell(10+i*w,y,w,86,n,l)
    return o
KY=H-250
A=rr(0,0,W,H,0,'#17181d')+playlist(KY-BAR)+bar_a(KY-BAR)+piano(KY)
bb,BH=bar_b(KY-124)
BB=rr(0,0,W,H,0,'#17181d')+playlist(KY-124)+bb+piano(KY)
C=rr(0,0,W,H,0,'#17181d')+playlist(KY-124-104)+plate(0,KY-228,W,104)+pull(KY-219)+f'<rect x="{W/2-30}" y="{KY-226}" width="60" height="4" rx="2" fill="#6b707a"/>'+bb+piano(KY)
DEF='''<defs><linearGradient id="gl" x2="0" y2="1"><stop offset="0" stop-color="#17181d"/><stop offset="1" stop-color="#1f2127"/></linearGradient><linearGradient id="pl" x2="0" y2="1"><stop offset="0" stop-color="#33363e"/><stop offset="1" stop-color="#282a31"/></linearGradient><linearGradient id="up" x2="0" y2="1"><stop offset="0" stop-color="#565a63"/><stop offset="1" stop-color="#383b43"/></linearGradient><linearGradient id="kn" x2="0" y2="1"><stop offset="0" stop-color="#9aa0aa"/><stop offset="1" stop-color="#4a4e57"/></linearGradient><linearGradient id="wk" x2="0" y2="1"><stop offset="0" stop-color="#a9adb5"/><stop offset="1" stop-color="#d6d9de"/></linearGradient><linearGradient id="bk" x2="0" y2="1"><stop offset="0" stop-color="#2a2c33"/><stop offset="1" stop-color="#3c3f47"/></linearGradient><filter id="gw" x="-80%" y="-80%" width="260%" height="260%"><feGaussianBlur stdDeviation="5"/></filter></defs>'''
b='';x=24
for cap,s in (('A  Alles wie heute, neu gefasst',A),('B  Eine Zeile',BB),('B  hochgezogen: der Rest',C)):
    b+=tx(x,44,30,cap,'#c9cdd6','start',700)+f'<svg x="{x}" y="70" width="{W}" height="{H}">{s}</svg>'; x+=W+36
open('playlist.html','w').write(f'<body style="margin:0;background:#0f1013"><svg xmlns="http://www.w3.org/2000/svg" width="{x}" height="{H+100}" font-family="Open Sans,Noto Sans,DejaVu Sans,sans-serif">{DEF}{b}</svg></body>')
