# Sheet 84: the theme editor. python3 draw32.py, node shoot.js.
exec(open('draw29.py').read())
def dev(t,x,y,w,h,name=None,sel=False): # a theme as a small device
    o=rr(x-3,y-3,w+6,h+6,9,'#000','opacity=".5"')+metal(t,x,y,w,h,.08,-.12,7)+sheen(x+7,y,w-14,.6)
    o+=well(t,x+12,y+12,w*.5,h*.42,5)+''.join(ln(x+20+k*6,y+12+h*.21-abs(math.sin(k*.8+.6))*h*.15-1,x+20+k*6,y+12+h*.21+abs(math.sin(k*.8+.6))*h*.15+1,PAL['green'],2.6) for k in range(int((w*.5-14)/6)))
    o+=knob(t,x+w*.79,y+12+h*.24,h*.17,.7,PAL['green'])+well(t,x+12,y+h*.62,w-24,h*.25,5)
    n=4; k_=(w-28)/n; o+=cap(t,x+14,y+h*.62+2,k_-2,h*.25-4,4)
    for k,c in enumerate(('green','red','ochre','sky')): o+=rr(x+14+k*k_+k_/2-9,y+h*.745-3,18,6,3,PAL[c])
    if sel: o+=f'<rect x="{x-6}" y="{y-6}" width="{w+12}" height="{h+12}" rx="12" fill="none" stroke="{t0.g(.9)}" stroke-width="3"/>'
    return o
t0=GRAPH
def top(t,title,sub='',back=True):
    o=metal(t,0,0,860,1880,.02,-.12)+metal(t,0,0,860,96,.07,-.03)+joint(t,0,96,860)
    o+=well(t,14,20,62,54,9)+f'<path d="M50 34 L38 47 L50 60" stroke="{t.g(.85)}" stroke-width="4" fill="none"/>'
    return o+tx(96,57,25,title,t.i(.97),'start',700)+tx(846,55,16,sub,t.i(.6),'end')
def lab(t,y,n,v=''): return tx(26,y,15,n,t.i(.65),'start',700)+tx(834,y,15,v,t.i(.95),'end')
def gallery(t):
    o=top(t,'THEMES','12 + 1 own')+lab(t,136,'MY THEMES')
    own=T('Desk 1','#3d4a45','brush','#141917','#f0e6cc'); W=261; H=176
    o+=dev(own,20,156,W,H)+tx(20+W/2,366,17,'Desk 1',t.i(.9))
    x=20+W+18; o+=well(t,x,156,W,H,8)+ln(x+W/2-20,244,x+W/2+20,244,t.g(.8),5)+ln(x+W/2,224,x+W/2,264,t.g(.8),5)+tx(x+W/2,366,17,'New theme',t.i(.9))
    o+=lab(t,418,'FINISHED THEMES')
    for k,q in enumerate(TH):
        x=20+k%3*(W+18); y=440+k//3*(H+62); o+=dev(q,x,y,W,H,sel=k==0)+tx(x+W/2,y+H+34,17,q.name,t.i(.95 if k==0 else .8))
    y=1410; o+=lab(t,y,'CLASSIC THEMES')+front(t,20,y+20,820,76,8)+tx(44,y+66,18,'Melon, Paper, Console Blue, Rack Green ...',t.i(.9),'start')+chev(806,y+58,t.i(.8),9)
    y=1560; o+=well(t,20,y,820,76,10)+cap(t,23,y+3,270,70)+tx(158,y+46,17,'EDIT',capink(t,PAL['green']))+tx(430,y+46,17,'COPY',t.g(.75))+tx(703,y+46,17,'SHARE',t.g(.75))
    return o+bar(t,())
def chip(t,q,x,y,w,h,sel):
    o=well(t,x,y,w,h,8)+metal(q,x+4,y+4,w-8,h-8,.1,-.12,5)+sheen(x+9,y+4,w-18,.5)
    return o+(f'<rect x="{x-2}" y="{y-2}" width="{w+4}" height="{h+4}" rx="10" fill="none" stroke="{mx(PAL["green"],W_,.25)}" stroke-width="4"/>' if sel else '')
MET=['#1f2124','#3a3d42','#6c7076','#a3a6aa','#d3cdbf','#bda988','#614a38','#54272d','#4c523f','#29494d','#2b3853','#46385a']
def seg(t,y,names,on,h=64):
    w=(820-6)/len(names); o=well(t,20,y,820,h,10)
    for k,n in enumerate(names):
        x=23+k*w
        if k==on: o+=cap(t,x,y+3,w,h-6)
        o+=tx(x+w/2,y+h/2+6,15.5,n,capink(t,PAL['green']) if k==on else t.g(.72))
    return o
def slider(t,y,n,v,txt):
    return tx(26,y+7,15,n,t.i(.75),'start')+well(t,220,y-7,520,14,7)+rr(223,y-4,514*v,8,4,mx(PAL['green'],t.w,.15))+rr(220+520*v-15,y-22,30,46,5,'#000','opacity=".4"')+gr(220+520*v-14,y-25,28,46,4,t.sh(.42),t.sh(.05))+ln(220+520*v,y-19,220+520*v,y+15,mx(PAL['green'],W_,.2),3)+tx(834,y+7,15,txt,t.i(.9),'end')
def editor(t,mi,mat,wi,li,pal,nm):
    o=top(t,'EDIT THEME',nm)
    # the preview: a piece of the real thing
    o+=well(t,14,112,832,330,10)+f'<svg x="18" y="116" width="824" height="322" viewBox="0 700 860 336" preserveAspectRatio="xMidYMin slice">{song(t)+mixer(t,790,1776,"A",False,592)}</svg>'
    y=484; o+=lab(t,y,'HOUSING','')
    for k,m in enumerate(MET): o+=chip(t,T('',m,t.mat),20+k%6*138.4,y+16+k//6*82,128,72,k==mi)
    o+=slider(t,y+220,'BRIGHTNESS',.5,'0 %')+slider(t,y+278,'TINT',.62,'+12 %')
    y=838; o+=lab(t,y,'SURFACE')
    for k,(a,n) in enumerate(MATN.items()):
        x=20+k*166; o+=chip(t,T('',t.m,a),x,y+16,156,74,a==mat)+tx(x+78,y+114,13.5,n,t.i(.95 if a==mat else .7))
    y=1000; o+=lab(t,y,'DISPLAYS')
    for k,(a,n) in enumerate((('#17181b','Graphite'),('#0d0e10','Ink'),('#1f1a14','Warm'),('#10151f','Night'),('#0f1819','Deep sea'))):
        x=20+k*166; o+=well(t,x,y+16,156,58,8)+rr(x+3,y+19,150,52,6,a)+tx(x+78,y+51,15,n,mx(a,t.li,.85))+(f'<rect x="{x-2}" y="{y+14}" width="160" height="62" rx="10" fill="none" stroke="{mx(PAL["green"],W_,.25)}" stroke-width="4"/>' if k==wi else '')
    y=1116; o+=lab(t,y,'LIGHT')
    for k,(a,n) in enumerate((('#e6e8ec','White'),('#f2e8cf','Cream'),('#f0c987','Amber'),('#cfe2f5','Ice'),('#cdebd9','Mint'))):
        x=20+k*166; o+=well(t,x,y+16,156,58,8)+f'<circle cx="{x+34}" cy="{y+45}" r="11" fill="{a}"/><circle cx="{x+34}" cy="{y+45}" r="17" fill="{a}" opacity=".12"/>'+tx(x+92,y+51,15,n,a)+(f'<rect x="{x-2}" y="{y+14}" width="160" height="62" rx="10" fill="none" stroke="{mx(PAL["green"],W_,.25)}" stroke-width="4"/>' if k==li else '')
    y=1232; o+=lab(t,y,'TRACK COLOURS')+seg(t,y+16,['NATURAL','WARM','COOL','SOFT','DEEP'],pal)+well(t,20,y+92,820,46,8)
    for k,c in enumerate(PAL.values()): o+=rr(28+k*50.6,y+99,45,32,4,mx(c,'#c08a4a',.24) if pal==1 else c)
    y=1416; o+=lab(t,y,'KNOBS')+seg(t,y+16,['DARK','METAL','IVORY'],0)
    y=1540; o+=lab(t,y,'KEYBOARD')+seg(t,y+16,['PIANO','DARK','HOUSING'],0)
    y=1662; o+=well(t,20,y,820,84,10)
    for k,n in enumerate(('SURPRISE ME','RESET','SAVE')): 
        if k==2: o+=cap(t,23+k*272,y+3,270,78)
        o+=tx(158+k*272,y+51,17,n,capink(t,PAL['green']) if k==2 else t.g(.8))
    return o+bar(t,())
B=TH[3]; w=600; H=int(1880*w/860)
o=tx(40,62,38,'Theme-Editor: einfach antippen, immer stimmig','#fff','start',800)
for k,(s,h,l) in enumerate(((gallery(t0),'1  Themes',['Fertige und eigene Themes als kleine Geräte.','Antippen = sofort an. EDIT = anpassen.']),(editor(t0,1,'sand',0,0,0,'Graphite'),'2  Anpassen',['Oben immer die echte Vorschau. Nur Töne und','Oberflächen, die zusammenpassen, kein Neon.']),(editor(T('Desk 2','#bda988','brush','#1f1a14','#f2e8cf'),5,'brush',2,1,1,'Desk 2'),'3  Mit wenigen Tipps umgebaut',['Champagner, gebürstet, warme Anzeige. Schrift und','Kontrast stellt die App selbst passend ein.']))):
    x=40+k*(w+34); o+=phone(s,x,96,w)+cap_(x,96+H+44,h,l)
sheet('84_theme_editor',40+3*(w+34)+6,96+H+135,o)
json.dump(S,open('sizes.json','w'))
