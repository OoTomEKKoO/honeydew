# Measures what `examples/klang2.rs` rendered (needs numpy): klang2_messen.py <folder>/
import numpy as np
import sys;W=sys.argv[1]; SR=48000
L=lambda n:np.fromfile(W+n+'.st',np.float32).reshape(-1,2).astype(float)
db=lambda x:20*np.log10(max(float(x),1e-9)); rms=lambda x:np.sqrt((x**2).mean())
def spec(x):
    w=np.hanning(len(x));return np.abs(np.fft.rfft(x*w))*2/w.sum()
def harm(x,f0,n):
    x=x[24000:24000+65536];s=spec(x);bw=SR/65536
    return np.array([s[int(f0*h/bw)-4:int(f0*h/bw)+6].max() for h in range(1,n+1)])
for n in('one','uni0','uni1','chord1','chord7'):
    x=L(n);m=x.mean(1);r=[round(db(rms(x[int(a*48):int(b*48)])),1) for a,b in((0,2),(2,4),(4,10),(10,30),(30,60),(60,120),(120,240),(240,480),(480,960),(960,1900))]
    s=x[12000:];print(n,'level over time',r,'| peak all',round(np.abs(x).max(),2),'peak first 60ms',round(np.abs(x[:2880]).max(),2),'| corr',round(np.corrcoef(s.T)[0,1],2),'mono loss dB',round(db(rms(s.mean(1)))-db(rms(s)),1))
f0=440*2**((29-69)/12)
b=None
raw=L('one')
for c in('clean','warm','ladder','acid','scream'):
    for d in('0','0.5'):
        o=[]
        for r in('0','0.3','0.6','0.9'):
            x=L(f'flt_{c}_{r}_{d}').mean(1);h=harm(x,f0,60);k=int(np.argmax(h[4:]))+5
            q=harm(L(f'sin_{c}_{r}_{d}').mean(1),f0,12);thd=np.sqrt((q[1:]**2).sum())/q[0]*100
            o.append(f'r{r}: rms {db(rms(x[24000:])):.1f} low {db(h[0]):.1f} peak {db(h[k-1]):.1f}@{k*f0:.0f}Hz thd {thd:.2f}%')
        print(c,'drive',d,' | '.join(o))
for c in('clean','warm','ladder','acid','scream'):
    a=harm(L('open_'+c).mean(1),110,128);z=harm(raw.mean(1),110,128)
    print('open',c,[round(db(a[k])-db(z[k]),1) for k in(0,8,45,90,120)])
