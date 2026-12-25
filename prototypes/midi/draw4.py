# The roll's keyboard in ivory and black, every key as high as its lane.
exec(open('draw3.py').read().split("DEFS=DEFS.replace(")[0])
def piano_col(x,y,h,top,rh,snd):
    st=COL[0]; n=math.ceil(h/rh)+1; o=rr(x,y,KW,h,0,'#0e0f12'); L=KW-3
    for r in range(n):
        k=top-r; yy=y+r*rh; on=k in snd; bl=k%12 in BLK; f=KW*.6
        if st=='row':
            o+=rr(x,yy,L,rh,0,'url(#bk)' if bl else 'url(#iv)')
        else:
            o+=rr(x,yy,L,rh,0,'url(#iv)')
            if bl: o+=f'<path d="M{x+f} {yy+rh/2} H{x+L}" stroke="#4d5058" stroke-width="1.4"/>'+rr(x,yy+1.5,f+2,rh,0,'#000','opacity=".28"')+rr(x,yy,f,rh,0,'url(#bk)')+f'<path d="M{x+f-.6} {yy} v{rh}" stroke="#5a5e68" stroke-width="1.2"/>'
        if on:
            w=f if bl and st!='row' else L; o+=rr(x,yy,w,rh,0,T,'opacity=".38"')+rr(x+w-5,yy+3,5,rh-6,0,T,'filter="url(#gw)" opacity=".8"')+rr(x+w-5,yy+3,5,rh-6,0,T)
        if not bl or st=='row': o+=f'<path d="M{x} {yy+rh-.7} h{L}" stroke="{"#3a3d45" if bl or (k-1)%12 in BLK else "#60646e"}" stroke-width="1.4" opacity="{0 if st!="row" and (k-1)%12 in BLK else 1}"/>'
        if k%12==0: o+=tx(x+L-11,yy+rh/2+5,14,f'C{k//12-1}','#22252b','end',700)
    return o+rr(x+KW,y,7,h,0,'url(#sd)')
DEFS=DEFS.replace('</defs>','<linearGradient id="iv"><stop offset="0" stop-color="#9da1a9"/><stop offset=".25" stop-color="#b3b7be"/><stop offset="1" stop-color="#bfc2c8"/></linearGradient><linearGradient id="bk"><stop offset="0" stop-color="#15161a"/><stop offset="1" stop-color="#24262c"/></linearGradient><linearGradient id="sd"><stop offset="0" stop-color="#000" stop-opacity=".5"/><stop offset="1" stop-color="#000" stop-opacity="0"/></linearGradient></defs>')
def close(st):
    return f'<svg x="0" y="0" width="860" height="1880" viewBox="0 640 430 940">{screen("EDIT",st)}</svg>'
S=[('6_tasten',)+sheet('6_tasten',[('A  Klavierform: schwarze Tasten kürzer',screen('EDIT','real')),('A  vergrößert',close('real')),('B  Volle Zeile: jede Taste ist ihre Lane',screen('EDIT','row')),('B  vergrößert',close('row'))],860,1880)]
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
