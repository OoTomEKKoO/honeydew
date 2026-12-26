# The heights the editors fall into, put together from the app's own pictures. python3 draw23.py, node shoot.js.
LIB3=1
exec(open('draw22.py').read())
P='app_playlist_playing'; B=1776
def cut(n,y0,y1,at,h=None): h=h or y1-y0; return img('now_'+n,0,y0,860,y1-y0,0,at,860,h,860,1880)
def under(top): return cut('app_drums_open',0,min(top+30,880),0)+''.join(cut('app_drums_open',560,880,880+320*i) for i in range(3)) # the playlist
def drums(rows,open_):
    head,rr_,snd=(574,650),86*rows,(1338,1404); bl=448 if open_ else 74
    t=B-(76+rr_+66)-bl; y=t+76+rr_+66
    o=under(t)+rr(0,t+14,860,B-t,0,'#17181b')+cut('app_drums',574,650,t)+cut('app_drums',650,650+rr_,t+76)+cut('app_drums',snd[0],snd[1],t+76+rr_)
    return o+(cut('app_drums_open',1328,1880,y) if open_ else cut('app_drums',1702,1880,y)),t
def other(n,top,cutat,block,h,open_n): # a picture n whose frame starts at top and whose block starts at cutat; its grid gets the height h
    t=B-(1776-cutat)-h-80; return under(t)+rr(0,t+14,860,B-t,0,'#17181b')+cut(n,top,top+80,t)+cut(n,top+80,cutat,t+80,h)+cut(n,cutat,1880,t+80+h),t
def phone23(s,t,x,y,hd,ls,w=420):
    k=w/860; o=f'<svg x="{x}" y="{y}" width="{w}" height="{1880*k:.0f}" viewBox="0 0 860 1880">{s}</svg><rect x="{x}" y="{y}" width="{w}" height="{1880*k:.0f}" rx="6" fill="none" stroke="#4a4d52" stroke-width="2"/>'
    yy=y+t*k; o+=f'<path d="M{x-14} {yy:.0f} h{w+28}" stroke="{Y_}" stroke-width="3" stroke-dasharray="10 7"/>'
    return o+tx(x,y+1880*k+42,25,hd,Y_,'start',800)+''.join(tx(x,y+1880*k+76+i*30,20,l,'#d5d8de','start',500) for i,l in enumerate(ls))
def heights():
    W=1440; H=2320; o=f'<rect width="{W}" height="{H}" fill="#101114"/>'+tx(40,66,40,'Wo die Editoren einrasten (gelbe Linie)','#fff','start',800)
    fl=[(*drums(8,False),'Drums, 8 Sounds',['Öffnet genau so hoch wie seine Reihen,','kein leerer Platz mehr.']),(*drums(8,True),'Drums, Block offen',['Schiebt sich hoch, alle Reihen bleiben','sichtbar, der Block passt genau.']),(*drums(4,False),'Drums, 4 Sounds',['Weniger Sounds = niedriger. Die Playlist','bekommt den Platz.']),
     (*other('app_audio_fades',340,1468,0,0,0)[:0],) if 0 else None]
    fl=[f for f in fl if f]
    # audio: the frame's top at 340, block at 1470
    fl+=[(*audio_(False),'Audio, Block zu',['Deutlich niedriger als heute, die Welle','bleibt gut lesbar.']),(*audio_(True),'Audio, Block offen',['Der Block schiebt die Welle nach oben,','sie behält ihre Größe.']),(*roll_(),'Piano Roll',['Neun Töne sind zu sehen, scrollen wie immer.','Mit Block schiebt er sich hoch wie Audio.'])]
    for i,(s,t,h,l) in enumerate(fl): o+=phone23(s,t,40+i%3*470,110+i//3*1080,h,l)
    return one_('70_hoehen',o,W,H)
def audio_(open_):
    g=560; bl=B-1470 if open_ else 74; t=B-bl-g-140; y=t+140+g
    o=under(t)+rr(0,t+14,860,B-t,0,'#17181b')+cut('app_audio_fades',340,480,t)+cut('app_audio_fades',480,1470,t+140,g)
    return o+(cut('app_audio_fades',1470,1880,y) if open_ else fold('CLIP','WARP','SLICE',y)),t
def fold(a,b,c,y): # a folded block's tabs over the bar
    s=cut('app_editor_home',1702,1880,y); return s+cellw(14,y+8,476,58,11)+''.join(tx(14+159*(i+.5),y+43,16,n,'#a9adb3',w=700) for i,n in enumerate((a,b,c)))+rr(520,y+4,240,64,0,'#393c40')+cellw(498,y+8,238,58,11)+tx(617,y+31,11,'MODE',D2,w=700)+tx(617,y+53,16,'BEATS','#e2e5ea',w=700)
def roll_():
    # rows are ~86 px: a good octave of the picture's
    t=B-74-76-774; return under(t)+rr(0,t+14,860,B-t,0,'#17181b')+cut('app_editor_home',574,652,t)+cut('app_editor_home',650,1424,t+76)+cut('app_editor_home',1702,1880,t+76+774),t
def wrap(S):
    json.dump(S,open('sizes.json','w'))
    for q in S:
        f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
if 'LIB4' not in globals(): wrap([ksheet(),heights()])
