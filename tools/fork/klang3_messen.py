# Measures what `examples/klang3.rs` rendered (needs numpy): klang3_messen.py <folder>/
import numpy as np
import sys;W=sys.argv[1]
def sp(x):
    s=np.abs(np.fft.rfft(x*np.hanning(len(x))));s=s/np.sqrt((s**2).sum());f=np.fft.rfftfreq(len(x),1/48000)
    e=np.geomspace(80,16000,25);return 10*np.log10(np.array([(s[(f>=a)&(f<b)]**2).sum() for a,b in zip(e,e[1:])])+1e-5)
for r in('off','1','3','3.5'):
    for g in(2,8,20,30):
        x=np.fromfile(W+f'hit_{r}_{g}.f32',np.float32).reshape(12,-1)[1:,480:3000]
        S=np.array([sp(k) for k in x]); d=max(np.sqrt(((a-b)**2).mean())/np.sqrt((x**2).mean()) for a in x for b in x)
        print(f'ratio {r:4} gap {g*2.67:.0f} ms: biggest difference between hits {100*d:.1f}% of the level; colour up to {np.ptp(S,axis=0).max():.1f} dB in a band; level swing {20*np.log10(np.sqrt((x**2).mean(1)).max()/np.sqrt((x**2).mean(1)).min()):.1f} dB')
