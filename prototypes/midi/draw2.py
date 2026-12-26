# Looks of the piano roll's notes. python3 draw2.py, node shoot.js.
exec(open('draw.py').read().split("DEFS=DEFS.replace('</defs>','<linearGradient id=\"sheet\"")[0])
def mix(a,b,t):
    p=lambda q:[int(q[i:i+2],16) for i in (1,3,5)]; return '#'+''.join('%02x'%round(u+(v-u)*t) for u,v in zip(p(a),p(b)))
N_=[(48,0,.95,.9),(51,.5,.5,.5),(55,1,.75,.8),(60,1.5,1,1),(58,2.5,.48,.4),(55,3,1,.7),(48,2,.9,.85),(53,3.5,.45,.35),(62,2.75,.25,.6),(51,1.25,.25,.3),(50,2.5,.5,.55)]
F='#17181c'; T='#3fae86'
def note(st,a,b,w,h,v,on,sel,name):
    o=''
    if st==1: # matt: one flat tone, the velocity is its depth
        c=mix('#22332e','#4fae8a',.25+.7*v); c=mix(c,'#c9f2e0',.55) if on else c
        o=rr(a,b,w,h,2,c)+rr(a,b,w,1.5,0,'#fff','opacity=".16"')+rr(a,b+h-2,w,2,0,'#000','opacity=".3"'); ink='#0d1613' if v>.45 or on else '#b5cfc5'
    if st==2: # dark plate, a hard edge of light at its start; the velocity fills it from below
        o=rr(a,b,w,h,2,mix(F,T,.2))+rr(a,b+h*(1-v),w,h*v,1,mix(F,T,.75 if on else .42))+rr(a,b,5,h,1,mix(T,'#ffffff',.75 if on else .1))+rr(a,b,w,h,2,'none',f'stroke="{T}" stroke-opacity="{1 if on else .45}" stroke-width="1.2"'); ink='#eafff6' if on else '#c4dbd2'
    if st==3: # the app's own key: metal, a strip of light in the track's colour
        o=rr(a,b+2,w,h,4,'#000','opacity=".45"')+rr(a,b,w,h,4,'url(#up)','stroke="#767b86" stroke-opacity=".55" stroke-width="1.2"')+rr(a,b,w,h,4,T,f'opacity="{.34 if on else .1}"')
        o+=(rr(a+5,b+h-7,w-10,4,2,T,'filter="url(#gw)"') if on else '')+rr(a+5,b+h-7,(w-10),4,2,'#111216')+rr(a+5,b+h-7,(w-10)*v,4,2,mix(T,'#ffffff',.6) if on else T); ink='#fff' if on else '#d0d4db'
    if st==4: # tinted glass: thin, clear outline
        o=rr(a,b,w,h,3,F)+rr(a,b,w,h,3,T,f'opacity="{.75 if on else .12+.4*v}"')+rr(a+.7,b+.7,w-1.4,h-1.4,3,'none',f'stroke="{mix(T,"#ffffff",.5 if on else .12)}" stroke-width="1.5" stroke-opacity="{.5+.5*v}"'); ink='#fff' if on else '#d3e6de'
    if sel: o+=rr(a-1,b-1,w+2,h+2,3,'none','stroke="#fff" stroke-width="2.2"')
    if w>58: o+=tx(a+12,b+h/2+(3 if st==3 else 6),15,name,ink,'start',700)
    return o
def small(st,h=700):
    global NOTES; rh=46; top=64; px=(860-HD)/4; now=1.75
    keep=NOTES; NOTES=[]; o=rule(0,0,px,4,now)+roll(64,h-64,top,px,now,rh=rh); 
    # the sounding key at the left
    NOTES=keep; y=64+(top-60)*rh; o+=rr(4,y+1,HD-10,rh-4,5,T)+tx(HD-20,y+rh/2+6,16,'C4','#0d2a1e','end',700)
    for i,(k,s,l,v) in enumerate(N_): o+=note(st,HD+s*px+2,64+(top-k)*rh+2,l*px-4,rh-6,v,s<=now<s+l,i==5,NN[k%12]+str(k//12-1))
    nx=HD+now*px
    return o+f'<path d="M{nx} 64 V{h}" stroke="#e6e8ed" stroke-width="4"/>'
def four():
    names=['1  Matt: glatte Fläche, Tiefe = Anschlag','2  Platte: dunkel, Lichtkante, Füllhöhe = Anschlag','3  Metall: wie die Tasten der App, Lichtstreifen','4  Glas: getönt mit feiner Kontur']; o=''
    for i,n in enumerate(names):
        x=(i%2)*900; y=(i//2)*790; o+=tx(x,y+34,27,n,'#c9cdd6','start',700)+f'<svg x="{x}" y="{y+56}" width="860" height="700">{small(i+1)}</svg>'
    return o
S=[('4_noten',)+sheet('4_noten',[('',four())],1770,1560)]
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
