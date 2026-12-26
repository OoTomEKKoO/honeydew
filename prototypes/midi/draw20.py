# The transport with EDITOR among the views, from the whole to the detail. python3 draw20.py, node shoot.js.
LIB2=1
exec(open('draw17.py').read())
def barv(y,order,on):
    h=BG-12; yy=y+6; o=sheet_(y,1880-y,'#3b3e42','#2d3034')+joint(y-1)
    def k(x,w,n,t,a=False,op=.72): return (lit(x,yy,w,h) if a else '')+(edic(x+w/2,yy+28,'#e2e5ea' if a else '#a9adb3') if n=='editor' else icn(n,x+w/2,yy+29,1 if a else op,.9))+tx(x+w/2,yy+62,11.5,t,'#e2e5ea' if a else D2,w=700)
    o+=cellw(8,yy,380,h,11)+cellw(396,yy,306,h,11)+cellw(710,yy,142,h,11)
    for i,n in enumerate(order): o+=k(8+i*76,76,n,n.upper(),n in on)
    return o+k(396,76,'rewind','REWIND')+rr(475,yy+3,150,h-7,9,'url(#up)','stroke="#73767b"')+f'<path d="M539 {yy+22} l30 18 l-30 18 z" fill="{TC}" stroke="{TC}" stroke-width="3" stroke-linejoin="round"/>'+f'<circle cx="664" cy="{yy+29}" r="11" fill="#cf5450"/>'+tx(664,yy+62,11.5,'REC',D2,w=700)+k(710,71,'undo','UNDO')+k(781,71,'redo','REDO',op=.35)
W=1500; H=960; o=f'<rect width="{W}" height="{H}" fill="#101114"/>'+tx(40,66,40,'Transport: EDITOR bei den Ansichten','#fff','start',800)
y0=1880-BG-FOOT
for i,(q,h,l) in enumerate(((('song','editor','rack','mixer','samples'),'A  Vom Ganzen zum Detail',['Song, dann der Clip darin (Editor), dann der Klang der Spur (Rack), dann der Mix. Samples als Vorrat am Ende.']),(('song','mixer','rack','editor','samples'),'B  Heutige Reihenfolge, EDITOR dazwischen',['Song, Mixer und Rack bleiben, wo sie sind. EDITOR kommt vor SAMPLES.']))):
    o+=f'<svg x="40" y="{110+i*400}" width="1420" height="190" viewBox="0 {y0-8} 860 115">{sheet_(y0-60,60)}{barv(y0,q,("song","editor"))}</svg>'+label(40,350+i*400,h,l)
S=[one_('66_transport',o,W,H)]
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
