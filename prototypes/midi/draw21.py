# Holding a handle zooms in, letting go zooms back; the bar in the owner's order. python3 draw21.py, node shoot.js.
exec(open('draw18.py').read().split("def shapes():")[0])
exec(open('draw20.py').read().split("W=1500; H=960;")[0].split("exec(open('draw17.py').read())")[1])
ORD=('mixer','samples','song','editor','rack')
barn=lambda y,on=0,ed=False,**k: barv(y,ORD,('song','editor') if ed else ('song',))
def b_warp(y,l='7 hits'): return ablk(y,'WARP',l,[('TIGHTEN',.6,'60 %',False),('SWING',0,'0 %',False),('HITS',.35,'7',False),('CLIP BPM',.5,'120.0',False)],['*SYNC','FIT','PIN ALL','UNPIN','TO BEAT','CLEAR','MORE'],extra=fieldk(81+4*139.6-60,y+98,260,90,'MODE','Beats'))
def finger(x,y): return f'<circle cx="{x}" cy="{y}" r="46" fill="#fff" opacity=".13"/><circle cx="{x}" cy="{y}" r="46" fill="none" stroke="#fff" stroke-width="2.4" opacity=".5"/>'
def g_zoom(H,z=9,c=.772,cut=False): # the same grid, zoomed in on the held hit, which stays under the finger
    y=EH; yy=y+FRH; h=H-yy; X=lambda t: WX+WW*(c+(t-c)*z)
    o=rr(0,y,860,h+FRH,0,'#202226')+edtop(0,WX,WW/4,9,(0,4),'1/64'); o=o
    o+=strip(LH,RU,WX)
    for i in range(0,17*8):
        t=i/128; x=X(t)
        if WX<=x<=WX+WW+4: b=i%8==0; o+=f'<path d="M{x:.1f} {yy} v{h}" stroke="#0e0f12" stroke-width="{2.4 if b else 1}" opacity="{.85 if b else .45}"/><path d="M{x:.1f} {LH+RU-(16 if b else 9)} V{LH+RU-5}" stroke="#fff" stroke-width="1.6" opacity="{.45 if b else .18}"/>'+(tx(x+8,LH+20,15,f'1.{1+i//32}.{1+i%32//8}','#c9ccd2','start',700) if b else '')
    o+=rr(WX,LH+RU-3,860-WX,3,0,'#0c0d10')+row(y,'HITS')
    n=int(WW/9)
    for i in range(n):
        t=c+(((i+.5)/n)-c)/z; u=t-.772; a=0.02+(.05*max(0,math.exp(-(t-.625)*22)) if u<0 else math.exp(-u*30)*abs(math.sin(u*420+.9))); H_=max(2.5,a*(h-40)/2); xx=WX+i*9+4.5
        o+=f'<path d="M{xx:.1f} {yy+h/2-H_:.1f} v{2*H_:.1f}" stroke="{AC}" stroke-width="5.2" stroke-linecap="round" opacity=".85"/>'
    o+=dbs(yy,h); g,p=X(.75),X(.772)
    return o+f'<path d="M{g:.1f} {yy} V{H}" stroke="#d9dce1" stroke-width="2.4" stroke-dasharray="9 8" opacity=".8"/>'+rr(g,yy+22,p-g,3,0,AC,'opacity=".6"')+rr(g+(p-g)/2-46,yy+34,92,30,7,'#17181c')+tx(g+(p-g)/2,yy+55,17,'22 ms','#e2e5ea',w=700)+f'<path d="M{p:.1f} {yy} V{H}" stroke="{AC}" stroke-width="3.4"/>'+pin(p,y,2)
def crop(s,t0=568,h=1180): return s
def zoomsheet():
    W=2300; H=1610; o=f'<rect width="{W}" height="{H}" fill="#101114"/>'+tx(40,70,44,'Griff halten = heranzoomen','#fff','start',800)
    px=FR+(WX+WW*.772)*(860-2*FR)/860; fy=568+FT+EH+17
    a=aud(g_warp,b_warp,'z1'); m=aud(g_zoom,lambda y:b_warp(y,'22 ms late'),'z2')
    for i,(s,hd,l,f) in enumerate(((a+finger(px,fy),'1  Halten',['Finger auf einen Griff legen und still halten.','Nach 1 Sekunde kommt ein kurzer Klick.'],1),(m+finger(px,fy),'2  Fein einstellen',['Das Bild zoomt weich heran, der Griff bleibt','unter dem Finger. Jetzt ziehst du sehr genau.'],1),(a,'3  Loslassen',['Nach 1 Sekunde zoomt es weich zurück','auf genau den Ausschnitt von vorher.'],0))):
        x=40+i*750; o+=f'<svg x="{x}" y="110" width="710" height="1083" viewBox="0 560 860 1312">{s}</svg>'+tx(x,1262,36,hd,Y_,'start',800)+''.join(tx(x,1312+j*38,28,q,'#d5d8de','start',500) for j,q in enumerate(l))
    return one_('67_halten_zoomt',o+tx(40,1450,29,'Gilt für alle Griffe im Audio-Editor: Schläge im WARP, Schnitte im SLICE und die Fades.','#e2e5ea','start',600)+tx(40,1496,29,'Wer sofort zieht, verschiebt wie bisher ohne Zoom. Wer den Griff in der Sekunde noch einmal nimmt, bleibt herangezoomt.','#e2e5ea','start',600),W,H-60)
S=[zoomsheet(),explained('68_warp_neu',aud(g_warp,b_warp,'wb'),'WARP ohne Lupe',[(568+FT+EH+17,'Zeile HITS','Antippen wählt einen Schlag, ziehen verschiebt ihn, halten zoomt heran.'),(1000,'Strich und Punkte','Farbig = der Schlag, gestrichelt = der Takt, auf den er gehört.'),(1474+148,'Keine Lupe mehr','Vier Knobs und MODE, aufgebaut wie die Seite CLIP.'),(1836,'Neue Reihenfolge','MIXER, SAMPLES, SONG, EDITOR, RACK.')])]
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
