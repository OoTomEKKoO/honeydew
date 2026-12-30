# Measures what `examples/klang4.rs` rendered (needs numpy): klang4_messen.py <folder>/
import numpy as np,glob,os
import sys;W=sys.argv[1]
db=lambda x:20*np.log10(np.maximum(x,1e-9));L=lambda n:np.fromfile(W+n+'.st',np.float32).reshape(-1,2).astype(float)
f=np.fft.rfftfreq(2048,1/48000);e=np.geomspace(100,20000,22)
def st(x):
    return np.array([[np.sqrt((s[(f>=a)&(f<b)]**2).sum()) for a,b in zip(e,e[1:])] for s in (np.abs(np.fft.rfft(x[i:i+2048]*np.hanning(2048))) for i in range(9600,len(x)-2048,1024))])
def side(x):return db(np.sqrt(((x[:,0]-x[:,1])**2).mean()))-db(np.sqrt(((x[:,0]+x[:,1])**2).mean()))
for k in('saw','tex'):
    o=L(k+'_original')[:126000];O=st(o[:,0]);m=O.mean(0)
    for n in('original','repitch','cycles_stand','cycles_go','spectral_stand','spectral_go','spectral_best_go','grains_start','grains_go','grains_tiny','grains_tiny_up'):
        x=L(f'{k}_{n}')[:126000];X=st(x[:,0]);a=X.mean(0);d=db(a)-db(m);d-=np.median(d)
        lv=db(np.sqrt((x[9600:]**2).mean()));r=np.sqrt(x[9600:,0][:115200].reshape(-1,240)**2).mean(1)
        print(k,f'{n:17} level {lv:6.1f} peak {np.abs(x).max():.2f} | colour against original: low {d[1:7].mean():5.1f} mid {d[7:14].mean():5.1f} high {d[14:20].mean():5.1f} | life in bands {np.std(db(X+1e-4),axis=0).mean():4.1f} dB | flutter {np.std(r)/np.mean(r)*100:3.0f}% | side {side(x):6.1f} dB')
    x=L(f'{k}_grains_tiny')[24000:24000+65536,0];s=np.abs(np.fft.rfft(x*np.hanning(65536)));p=np.argsort(s)[::-1][:400]*48000/65536
    q=[]
    for v in p:
        if all(abs(v-w)>30 for w in q):q.append(v)
    print('   tiny grains, strongest lines Hz',np.round(sorted(q[:8])))
