# Tints the app's own wavetable view (target/preview/wavetable_osc.png) for each theme; the wave that sounds keeps a colour of its own.
from PIL import Image
import numpy as np, os
R=os.path.dirname(os.path.abspath(__file__)); im=Image.open(R+'/../../../target/preview/wavetable_osc.png').convert('RGB'); s=im.size[0]/915
c=im.crop([round(31*s)+3,round(216*s),round(883*s)-3,round(520*s)-3]); c=c.resize((1648,round(1648*c.size[1]/c.size[0])),Image.LANCZOS)
a=np.asarray(c.convert('HSV')).astype(float)/255; h,sa,v=a[...,0],a[...,1],a[...,2]
yel=np.clip((.27-h)/.05,0,1)*np.clip((sa-.38)*6,0,1)*np.clip((v-.2)*8,0,1)
def rgb(hh,ss,vv): return np.asarray(Image.fromarray(np.stack([np.clip(q,0,1)*255 for q in (hh,ss,vv)],-1).astype('uint8'),'HSV').convert('RGB')).astype(float)
for k,(hue,sat,yh,ys) in dict(gra=(.46,.45,.11,.8),nac=(.57,1.05,.115,.85),ber=(.075,1.3,.13,.75),por=(.56,.9,.01,.85),sal=(.38,.85,.13,.85),hon=(.27,1.0,.07,.9),rot=(.58,.12,.015,1.0),cya=(.58,.12,.525,1.0),amb=(.58,.12,.105,1.0)).items():
    g=rgb(hue+np.clip((h-.42)*.35,-.03,.03),sa*sat*1.1,v**1.12*1.05); y=rgb(np.full_like(h,yh),sa*ys,v*1.08)
    Image.fromarray(np.clip(g*(1-yel[...,None])+y*yel[...,None],0,255).astype('uint8')).save(R+f'/wt_{k}.jpg',quality=88)
