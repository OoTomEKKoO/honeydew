# One pattern for all three editors (owner: "coherence, for muscle memory"), one phone a picture. python3 draw9.py, node shoot.js.
exec(open('draw8.py').read().split("S=[('14_generate'")[0])
def block(y,names,on,label,ks,keys,c=TC,lit_=(),h=300):
    global TC; keep=TC; TC=c; NAMES[:]=names
    o=base(y,on,label)+''.join(kn(81+i*139.6,y+148,v,n,t,b) for i,(n,v,t,b) in enumerate(ks))
    w=(832-7*(len(keys)-1))/len(keys)
    for i,k in enumerate(keys):
        x=14+i*(w+7); o+=cellw(x,y+226,w,62)+(lit(x,y+226,w,62,c) if k in lit_ else '')+tx(x+w/2,y+263,15,k,'#e2e5ea' if k in lit_ else '#d8857e' if k=='DELETE' else '#a9adb3',w=700)
    TC=keep; return o
KD=[('LEVEL',.75,'0.0 dB',False),('PAN',.5,'center',True),('PITCH',.5,'0',True),('STRETCH',.5,'1.00',True),('SHIFT',.5,'0',True),('HOLD',.0,'0',False)]
KN=[('VELOCITY',.62,'+12 %',True),('PAN',.5,'center',True),('PITCH',.5,'0',True),('LENGTH',.6,'+1/16',True),('SHIFT',.45,'-4 ms',True),('HUMAN',.2,'8 %',False)]
KA=[('LEVEL',.75,'0.0 dB',False),('PAN',.5,'center',True),('PITCH',.5,'0 st',True),('SPEED',.5,'1.0x',True),('FADE IN',.15,'20 ms',False),('FADE OUT',.3,'80 ms',False)]
TD=['SAMPLE','GROOVE','VALUES']; TN=['NOTE','GROOVE','VALUES']; TA=['CLIP','WARP','SLICE']
def bdrum(y): return block(y,TD,'SAMPLE','Synth Kick',KD,['LOAD','M','S','POLY','REV','CUT','AUX'],AR,('POLY',))
def bnote(y): return block(y,TN,'NOTE','3 notes',KN,['QUANT','SLIDE','SLICE','COPY','PASTE','DELETE','MORE'])
def baud(y): return block(y,TA,'CLIP','Break 120',KA,['LOAD','M','LOOP','NORM','REV','COPY','MORE'],AR)
def same():
    o=rr(0,0,860,1180,0,'#0f1013')
    for i in range(6): o+=rr(18+i*139.6,56,126,1090,14,'#fff','opacity=".035"')
    for i,(t,f) in enumerate((('DRUMS',bdrum),('PIANO ROLL',bnote),('AUDIO',baud))): o+=tx(20,44+i*376,21,t,'#e2e5ea','start',700)+f(62+i*376)
    return o
def clipbg(b,y): # the plates end where the picture does
    return b
def sel_(mode):
    global NOTES,barA; y=300; by=1880-300; e=y+BH; px=(860-KW)/4.05
    o=songview(y).replace(rr(770,0,90,64,0,'#141517')+menu_ic(806,34),head())+barD(y)
    if mode=='roll':
        keep=NOTES; o+=slimrule(e,px,4,1.8,(0,8))+roll(e+RL,by-e-RL,67,px,1.8,sel=(3,2,5),ghost=False); return o+bnote(by)
    o=o.replace(head(),head()+clipbars()); yy=e+RL; h=by-yy; wx,ww=20,800
    o+=slimrule(e,200,4,-1,(0,4),20).replace(rr(0,e,20,RL,0,'#2a2c30')+ic('snap',26,e+23,'#c9ccd2',.62)+ic('play',62,e+23,'#c9ccd2',.62),'')+wavebg(yy,h)
    P=[(0,0),(.07,.86),(.9,.86),(1,0)]
    def env(t):
        for (a,b),(c_,d) in zip(P,P[1:]):
            if a<=t<=c_: return b+(d-b)*(t-a)/(c_-a)
        return 0
    Y=lambda v:yy+h-24-(h-60)*v
    o+=wave(wx,yy+20,ww,h-40,.53,env=env)+f'<path d="M{wx} {Y(0)} Q{wx+ww*.02} {Y(.8)} {wx+ww*.07} {Y(.86)} L{wx+ww*.9} {Y(.86)} Q{wx+ww*.98} {Y(.8)} {wx+ww} {Y(0)}" fill="none" stroke="#e6e8ec" stroke-width="3"/>'+adot(wx+ww*.07,Y(.86))+adot(wx+ww*.9,Y(.86))
    return o+baud(by)
def one(name,o,h=1880):
    global DEFS; return (name,)+sheet(name,[('',o)],860,h)
S=[one('16_gleiche_plaetze',same(),1180),one('17_piano_roll',sel_('roll')),one('18_audio',sel_('audio'))]
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
