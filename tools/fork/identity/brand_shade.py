import numpy as np,sys
from PIL import Image
from scipy.ndimage import gaussian_filter as G, distance_transform_edt as D, map_coordinates, zoom
rng=np.random.default_rng(4)
hx=lambda s:np.array([int(s[i:i+2],16) for i in(1,3,5)])/255.
def ramp(t,cs):
    t=np.clip(t,0,1)*(len(cs)-1);i=np.minimum(t.astype(int),len(cs)-2);f=(t-i)[...,None];c=np.array([hx(c) for c in cs]);return (c[i]*(1-f)+c[i+1]*f)
def noise(shape,s):
    n=G(rng.standard_normal(shape),s);return n/n.std()
def form(name,goo,R,soft,wob=0):
    m=np.asarray(Image.open(f'm_{name}.png').convert('L'))/255.
    if goo: m=np.clip((G(m,goo)-.5)*goo*1.6+.5,0,1)
    d=D(m>.5); h=R*np.sqrt(np.clip(1-(1-np.clip(d/R,0,1))**2,0,1)); h=G(h,soft)
    if wob: h=h+noise(h.shape,26)*wob*np.clip(d/R,0,1)
    gy,gx=np.gradient(h); n=np.stack([-gx,-gy,np.ones_like(h)],-1); n/=np.linalg.norm(n,axis=-1,keepdims=True)
    return m,n,d,h
def spec(n,l,p):
    l=np.array(l,float);l/=np.linalg.norm(l);v=l+[0,0,1];v/=np.linalg.norm(v);return np.clip(n@v,0,1)**p
def put(bg,col,m): return bg*(1-m[...,None])+np.clip(col,0,1.2)*m[...,None]
def metal(n,h,cs,k=5.2):   # reflected bands of a studio: what makes it read as liquid metal
    r=n[...,1]*-1; t=.5+.5*np.sin(k*(r+.35*n[...,0])+ .9*np.sin(3*n[...,0])+1.1)
    return ramp(t*.82+.18*n[...,2],cs)
def ichor(k):
    m,n,d,h=form('ichor_'+k,6 if k=='s' else 5,95 if k=='s' else 30,7 if k=='s' else 3.2,1.0 if k=='s' else .7)
    c=metal(n,h,['#160402','#5a1606','#c2481d','#f08a52','#ffd9ad','#fff6e6'])
    return m,c+spec(n,(-.5,-.9,.9),90)[...,None]*.9
def bone(n,base):
    l=np.array([-.45,-.75,.6]);l/=np.linalg.norm(l);dif=np.clip(n@l,0,1); return ramp(.12+.88*dif,base)
def marrow(k):
    m,n,d,h=form('marrow_'+k,0 if k=='s' else 3,60 if k=='s' else 26,8 if k=='s' else 3,0)
    b=bone(n,['#3a1410','#8d5b49','#dcc3a5','#f4e8d3','#fffaf0'])
    if k=='s':
        y,x=np.mgrid[:1000,:1000];r=np.hypot(x-500,(y-500)/.93);p=G(rng.standard_normal(m.shape),5);p/=p.std()
        pore=np.clip((p-1.05)*2.2,0,1)*np.clip((385-r)/90,0,1); b=b*(1-.72*pore[...,None])+hx('#a3260c')*.72*pore[...,None]
        glow=np.clip((340-r)/85,0,1)**1.6; b=b+glow[...,None]*hx('#ff4a12')*.75
    return m,b+spec(n,(-.5,-.9,.9),30)[...,None]*.2
def core():
    m=np.asarray(Image.open('m_marrow_c.png').convert('L'))/255.; y,x=np.mgrid[:1000,:1000]; r=np.hypot((x-500),(y-500)/.93)/262
    q=noise((1000,1000),16)*.05+noise((1000,1000),40)*.06; return ramp(1-np.clip(r+q,0,1)**1.5,['#5c0a04','#d92a0a','#ff6a1e','#ffb54a','#fff0c2'])
def pulp(k):
    m,n,d,h=form('pulp_'+k,7 if k=='s' else 4,85 if k=='s' else 40,10 if k=='s' else 4,2.2 if k=='s' else .8)
    c=bone(n,['#a31c2c','#e0433d','#ff6f55','#ff8d6c','#ffb08c']); rim=np.clip(1-n[...,2],0,1)**1.5; c=c+rim[...,None]*hx('#ff3d5a')*.35
    s=spec(n,(-.5,-.85,.75),160)*1.0+spec(n,(.7,.6,.9),60)*.28
    sp=np.clip((noise(m.shape,4)-1.9)*2,0,1)*.25; return m,c+(s+sp)[...,None]
def molt(k):
    m,n,d,h=form('molt_'+k,0 if k=='s' else 3,25 if k=='s' else 34,2.5 if k=='s' else 3,.0 if k=='s' else .8)
    y,x=np.mgrid[:m.shape[0],:m.shape[1]]; a=x/m.shape[1]*1.5+y/m.shape[0]*1.1+n[...,1]*.55+n[...,0]*.3
    t=(a*.9)%1; c=ramp(t,['#1b2a6b','#2f6bff','#34e3d0','#d8ff7a','#ffb35c','#ff4f8b','#7a33d6','#1b2a6b'])
    l=np.clip(.25+.95*n[...,2]-.35*n[...,1]*-1*-1,0,1); return m,c*l[...,None]+spec(n,(-.4,-.9,.8),60)[...,None]*.85
def bg(w,h,inner,outer,cy=.38):
    y,x=np.mgrid[:h,:w];r=np.hypot((x-w/2)/(w*.75),(y-h*cy)/(h*.62));b=ramp(np.clip(r,0,1)**1.2,[inner,outer]);return b+(rng.random((h,w,1))-.5)*.018
W={'ichor':(ichor,'#2a0d06','#070303','#ff6a2a',.20),'marrow':(marrow,'#4a0a08','#120203','#ff3a10',.42),'pulp':(pulp,'#dff0b8','#a9cf74',None,0),'molt':(molt,'#16181f','#040507','#3a6bff',.12)}
INK={'ichor':'#ffd9b8','marrow':'#f6ead8','pulp':'#b3222f','molt':'#f2f4ff'}
def scene(name,size,box,word=None):
    f,i,o,gl,ga=W[name];w,hh=size;B=bg(w,hh,i,o,.5 if word is None else .38);x0,y0,s=box
    def lay(m,c,px,py,scale,glow):
        nonlocal B
        M=Image.fromarray((m*255).astype('uint8')).resize((round(m.shape[1]*scale),round(m.shape[0]*scale)),3);C=Image.fromarray((np.clip(c,0,1)*255).astype('uint8')).resize(M.size,3)
        F=np.zeros((hh,w));K=np.zeros((hh,w,3));mw,mh=M.size;ax,ay=max(px,0),max(py,0);bx,by=min(px+mw,w),min(py+mh,hh)
        F[ay:by,ax:bx]=(np.asarray(M)/255.)[ay-py:by-py,ax-px:bx-px];K[ay:by,ax:bx]=(np.asarray(C)/255.)[ay-py:by-py,ax-px:bx-px]
        u=w/1080
        if gl: B=B+G(F,70*u)[...,None]*hx(gl)*ga*glow
        else: B=B*(1-.42*np.roll(G(F,22*u),int(26*u),0)[...,None]*np.array([.75,.35,.9]))
        B=put(B,K,F)
    if name=='marrow':
        cm=np.asarray(Image.open('m_marrow_c.png').convert('L'))/255.;lay(G(cm,6),core(),x0,y0,s,2.2)
    m,c=f('s');lay(m,c,x0,y0,s,1)
    if word is not None:
        m=np.asarray(Image.open(f'm_{name}_w.png').convert('L'))/255.; F=np.zeros((hh,w));F[word:word+460]=m[:hh-word]; B=put(B,np.ones((hh,w,1))*hx(INK[name]),F)
    return Image.fromarray((np.clip(B,0,1)*255).astype('uint8'))
n=sys.argv[1]; scene(n,(1080,1350),(190,120,.7),860).save(f'p_{n}.png'); scene(n,(640,640),(60,60,.52)).save(f'i_{n}.png')
