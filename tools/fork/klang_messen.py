# Measures what `examples/klang.rs` rendered into the folder `wav` beside this script (needs numpy).
import numpy as np,glob,os,sys
W=os.path.dirname(os.path.abspath(__file__))+'/wav/'
SR=48000
L=lambda n:np.fromfile(W+n+'.f32',np.float32).astype(float)
db=lambda x:20*np.log10(np.maximum(x,1e-9))
def spec(x):
    w=np.hanning(len(x));return np.abs(np.fft.rfft(x*w))*2/w.sum()
print('== SAW against 1/h')
for k in (29,33,45,69):
    x=L(f'saw{k}')[9600:9600+32768]; f0=440*2**((k-69)/12); s=spec(x); bw=SR/len(x)
    pk=lambda f:s[max(0,int(f/bw)-3):int(f/bw)+4].max()
    h1=pk(f0); out=[]
    for f in (500,2000,5000,8000,10000,12000,14000,16000,18000,20000):
        h=round(f/f0); 
        if h>0: out.append(f'{f}:{db(pk(h*f0)/h1)+20*np.log10(h):.1f}')
    print(k,f'{f0:.1f}Hz rms {np.sqrt((x**2).mean()):.3f}',*out)
print('== PSY: energy above 400 Hz in 2 ms steps, dB, notes 3..6 (mean) and spread')
def hi(x):
    X=np.fft.rfft(x);X[:int(400*len(x)/SR)]=0;return np.fft.irfft(X,len(x))
for own in('true','false'):
    for b in(16,128,256,512,1024):
        x=hi(L(f'psy_{own}_{b}')); n=len(x)//8; r=[]
        for k in range(2,8):
            y=x[k*n:k*n+4800]; r.append([np.sqrt((y[i:i+192]**2).mean()) for i in range(0,4800-192,384)])
        r=db(np.array(r)); print('own' if own=='true' else 'MOD',b,np.round(r.mean(0),0).astype(int))
print('== FM: centroid Hz and share of tone (harmonic) by amount')
def feat(x):
    x=x[4800:4800+16384]; s=spec(x)
    fr=np.fft.rfftfreq(len(x),1/SR); edges=np.geomspace(60,20000,41)
    p=s**2; bands=np.array([p[(fr>=a)&(fr<b)].sum() for a,b in zip(edges,edges[1:])])
    return (fr*p).sum()/p.sum(), 10*np.log10(bands/bands.max()+1e-6), x
names=sorted({os.path.basename(p)[3:].rsplit('_',3)[0] for p in glob.glob(W+'fm_*')})
for w in (0,2):
  for r in ('1','3','7'):
    print('modulator',('sine','','saw')[w],'ratio',r)
    B={}
    for n in names:
        c=[]
        for a in ('0','0.1','0.3','0.6','1'):
            q=feat(L(f'fm_{n}_{a}_{r}_{w}')); c.append(int(q[0])); B[n,a]=q[1]
        print(f'  {n:18}',c)
    for a in ('0','0.3','1'):
        d=[np.abs(np.maximum(B[i,a],-50)-np.maximum(B[j,a],-50)).mean() for k,i in enumerate(names) for j in names[k+1:]]
        print(f'   difference between tables at {a}: {np.mean(d):.1f} dB')
print('== DICE'); fs=[]
for p in sorted(glob.glob(W+'dice*')):
    t=np.fromfile(p,np.float32).reshape(33,-1); m=np.abs(np.fft.rfft(t,axis=1))[:,1:513]; m/=np.sqrt((m**2).sum(1,keepdims=True)); 
    h=np.arange(1,513); g=np.array([np.sqrt((m[:,(h>=a)&(h<b)]**2).sum(1)) for a,b in((1,2),(2,3),(3,5),(5,9),(9,17),(17,33),(33,65),(65,513))]).T
    G=np.maximum(db(g),-45); fs.append(G)
    print(os.path.basename(p)[8:-4].ljust(18),'mid',np.round(G[16]).astype(int),'move',round(np.abs(np.diff(G[::8],axis=0)).mean(),1))
