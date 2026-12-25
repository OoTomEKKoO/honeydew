# The piano roll after the owner's answers: matt notes, a real, narrow keyboard, the scale only as lighter lanes.
exec(open('draw2.py').read().split("def small(")[0])
KW=84; COL=['classic']
def mnote(a,b,w,h,v,on,sel,name):
    c=mix('#22332e','#4fae8a',.25+.7*v); c=mix(c,'#c9f2e0',.5) if on else c
    o=rr(a,b,w,h,4.5,c,'stroke="#0f1512" stroke-width="1"')
    if sel: o+=rr(a-1,b-1,w+2,h+2,5.5,'none','stroke="#fff" stroke-width="2.2"')
    return o+(tx(a+12,b+h/2+6,15,name,'#0d1613' if v>.45 or on else '#b5cfc5','start',700) if w>58 else '')
def piano_col(x,y,h,top,rh,snd):
    # naturals reach half way under their sharps, so that they lie edge to edge
    app=COL[0]=='app'; nat,sha,line=('url(#nk)','#b4b8c0','#08090b') if app else ('#c9ccd2','#1b1c21','#7d818a'); o=rr(x,y,KW,h,0,nat if not app else '#26282e'); n=math.ceil(h/rh)+2
    def edge(k,up): # the y of a natural's upper or lower edge
        q=k+1 if up else k-1; yy=y+(top-k)*rh+(0 if up else rh); return yy+(-rh/2 if up else rh/2) if q%12 in BLK else yy
    for r in range(-1,n):
        k=top-r
        if k%12 in BLK: continue
        a,b=edge(k,True),edge(k,False); on=k in snd
        if on: o+=rr(x,a,KW,b-a,0,T)
        elif app: o+=rr(x,a,KW,b-a,0,'#26282e')
        o+=f'<path d="M{x} {b:.1f} h{KW}" stroke="{line}" stroke-width="1.4"/>'
        if k%12==0: o+=tx(x+KW-9,y+(top-k)*rh+rh/2+6,15,f'C{k//12-1}','#0d2a1e' if on else (C if app else '#3b3e46'),'end',700)
    for r in range(-1,n):
        k=top-r
        if k%12 not in BLK: continue
        yy=y+r*rh; on=k in snd; o+=rr(x,yy+1.5,KW*.6,rh-3,3,T if on else sha,'stroke="#08090b" stroke-width="1.2"')+(rr(x,yy+4,KW*.6-5,3,1.5,'#fff','opacity=".16"') if not on else '')
    return o+rr(x+KW,y,6,h,0,'#000','opacity=".35"')
def roll(y,h,top,px,now,x=0,w=860,sel=(),ghost=True,rh=RH,hd=KW):
    n=math.ceil(h/rh); cid=f'cm{int(x)}_{int(y)}_{int(h)}_{int(w)}_{COL[0]}'; o=f'<clipPath id="{cid}"><rect x="{x}" y="{y}" width="{w}" height="{h}"/></clipPath><g clip-path="url(#{cid})">'+rr(x,y,w,h,0,'#17181c')
    for r in range(n):
        k=top-r; yy=y+r*rh; d=k%12
        if d in SCL: o+=rr(x+hd,yy,w-hd,rh,0,'#2c3531' if d==0 else '#25272d')
        o+=f'<path d="M{x+hd} {yy} H{x+w}" stroke="#0d0e11" stroke-width="1.2" opacity=".8"/>'
    for i in range(int((w-hd)/px*4)+1):
        xx=x+hd+i*px/4; o+=f'<path d="M{xx:.1f} {y} V{y+h}" stroke="#0d0e11" stroke-width="{3 if i%16==0 else 2 if i%4==0 else 1}" opacity="{.95 if i%4==0 else .55}"/>'
    if ghost:
        for k,s,l in ((60,0,.7),(63,0,.7),(55,2,.7),(58,2,.7),(62,2,.7)): o+=rr(x+hd+s*px+2,y+(top-k)*rh+3,l*px-4,rh-6,4.5,'none','stroke="#a89a4a" stroke-opacity=".4" stroke-width="1.3"')
    nx=x+hd+now*px; snd={k for k,s,l,v in NOTES if s<=now<s+l}
    o+=light(nx,y,y+h,x+hd).split('<path')[0]
    for i,(k,s,l,v) in enumerate(NOTES): o+=mnote(x+hd+s*px+1.5,y+(top-k)*rh+2,l*px-3,rh-4,v,s<=now<s+l,i in sel,NN[k%12]+str(k//12-1))
    if sel:
        S_=[NOTES[i] for i in sel]; e=x+hd+max(q[1]+q[2] for q in S_)*px+6; t=y+(top-max(q[0] for q in S_))*rh; b=y+(top-min(q[0] for q in S_)+1)*rh
        o+=rr(e+6,(t+b)/2-30,18,60,9,'#d9dce2','stroke="#15161a" stroke-width="2"')+f'<path d="M{e+15} {(t+b)/2-14} v28" stroke="#5b5e67" stroke-width="3"/>'
    return o+f'<path d="M{nx} {y} V{y+h}" stroke="#e6e8ed" stroke-width="4"/>'+piano_col(x,y,h,top,rh,snd)+'</g>'
_rule=rule
def rule(*a,**k): k.setdefault('hd',KW); return _rule(*a,**k)
_values=values
def values(x,y,w,h,px,now,k='VEL'):
    o=glass(x+8,y,w-16,h,12)
    for i,n in enumerate(('VEL','PAN')):
        yy=y+10+i*(h-20)/2; hh=(h-20)/2-6; o+=(key(x+13,yy,KW-20,hh,C) if n==k else '')+tx(x+13+(KW-20)/2,yy+hh/2+6,15,n,'#fff' if n==k else DIM,w=700)
    for f in (.25,.5,.75): o+=f'<path d="M{x+KW} {y+12+(h-24)*f} H{x+w-14}" stroke="#fff" opacity=".07"/>'
    for kk,s,l,v in NOTES:
        a=x+KW+s*px+2; H=(h-34)*v; on=s<=now<s+l; b=y+h-14
        if a<x+w-30: c=mix('#22332e','#4fae8a',.25+.7*v); o+=rr(a,b-H,16,H,3,mix(c,'#c9f2e0',.5) if on else c)+rr(a-2,b-H-3,20,5,2.5,'#d9dce2')
    return o
def screen(tab,col):
    COL[0]=col; bh=74+(230 if tab=='VALUES' else 316); gy=ED+64; by=1880-bh; now=1.8; px=(860-KW)/4.6
    return back()+rule(ED,0,px,4,now)+roll(gy,by-6-gy,70 if tab=='VALUES' else 68,px,now,sel=(3,2,5) if tab=='EDIT' else ())+blockhead(by,RT_,tab,'3 Notes' if tab=='EDIT' else 'C Minor')+(values(0,by+82,860,212,px,now) if tab=='VALUES' else edit(0,by+74,860))
DEFS=DEFS.replace('</defs>','<linearGradient id="nk"><stop offset="0" stop-color="#26282e"/><stop offset="1" stop-color="#303239"/></linearGradient></defs>')
S=[('5_piano_roll',)+sheet('5_piano_roll',[('Tasten 1: Farben wie dein App-Keyboard',screen('EDIT','app')),('Tasten 2: klassisch weiß und schwarz',screen('EDIT','classic')),('VALUES mit den neuen Noten',screen('VALUES','app'))],860,1880)]
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
