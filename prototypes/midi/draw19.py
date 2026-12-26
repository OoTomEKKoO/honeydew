# Clip grips once more, and the browser with favourite folders. python3 draw19.py, node shoot.js.
LIB2=1
exec(open('draw17.py').read())
CV,CN=VIO,'Break 120'
def rep(x,y,c,z=1): return f'<g transform="translate({x} {y}) scale({z})"><path d="M-6 3 a7 7 0 1 1 2.6 3.6" fill="none" stroke="{c}" stroke-width="2.4" stroke-linecap="round"/><path d="M-10 -1 l4 5 l4.4 -4.6 z" fill="{c}"/></g>'
def grooves(x,y,h,c='#1d1f22',n=2): return ''.join(f'<path d="M{x+(i-(n-1)/2)*5} {y} v{h}" stroke="{c}" stroke-width="2" stroke-linecap="round"/>' for i in range(n))
def tagclip(x,y,w): # the title moved in for a grip before it
    return clip(x,y,w,'',CV,'wave',35,True)
def gA(x,y,w): # the loop row's grips, in the clip's own colour, in its title bar
    lt=mx(CV,'#ffffff',.28); dk='#2a1f33'
    def g(xx): return rr(xx,y+3,22,20,5,lt)+f'<path d="M{xx+4} {y+4} h14" stroke="#fff" opacity=".45"/>'+grooves(xx+11,y+8,10,dk)
    return tagclip(x,y,w)+tx(x+32,y+18.5,14.5,CN,'#15161a','start',700)+g(x+3)+g(x+w-25)+rr(x+w-25,y+58,22,22,5,mx(CV,'#1c1e22',.3))+rep(x+w-13.5,y+69,mx(CV,'#ffffff',.55),.9)
def gB(x,y,w): # the clip's own edge, thickened
    lt=mx(CV,'#ffffff',.3); o=tagclip(x,y,w)+tx(x+22,y+18.5,14.5,CN,'#15161a','start',700)
    o+=f'<path d="M{x+13} {y+2} H{x+7} q-5 0 -5 5 V{y+77} q0 5 5 5 H{x+13} z" fill="{lt}"/><path d="M{x+w-13} {y+2} H{x+w-7} q5 0 5 5 V{y+77} q0 5 -5 5 H{x+w-13} z" fill="{lt}"/>'+grooves(x+7.5,y+34,18,'#2a1f33',1)
    return o+rep(x+w-7.5,y+17,'#2a1f33',.62)+grooves(x+w-7.5,y+44,18,'#2a1f33',1)+f'<path d="M{x+w-12} {y+30} h9" stroke="#2a1f33" stroke-width="1.6"/>'
def gC(x,y,w): # nothing on the clip but two small notches in its outline
    c='#d9dce1'; o=tagclip(x,y,w)+tx(x+16,y+18.5,14.5,CN,'#15161a','start',700)
    return o+rr(x-2.5,y+26,7,34,3.5,c)+rr(x+w-4.5,y+40,7,34,3.5,c)+rr(x+w-26,y+3,22,20,5,'#1c1e22','opacity=".35"')+rep(x+w-14.5,y+13,'#15161a',.85)
def scene(f):
    s=song(1700); y=TOPH+5*ROW+1; return s.replace('</g><path d="M217','</g><path d="M217')+rr(X0+1,y,2*PX-2,84,0,'#1f2125')+f(X0+1,y,2*PX-2)
def grips3():
    W=1500; H=1395; o=f'<rect width="{W}" height="{H}" fill="#101114"/>'+tx(40,66,40,'Griffe am Clip, drei neue Ideen','#fff','start',800)
    for i,(f,h,l) in enumerate(((gA,'A  Wie der Loop',['Dieselben Griffe wie oben am Loop, in der Farbe des Clips und in seiner Titelzeile.','Unten rechts: wiederholen.']),(gB,'B  Die Kante selbst',['Der Clip bekommt links und rechts eine dickere Kante zum Anfassen.','Oben rechts in der Kante: wiederholen.']),(gC,'C  Fast unsichtbar',['Nur zwei kleine Verdickungen im hellen Rahmen. Wiederholen ist ein Symbol im Titel.']))):
        y=100+i*430; o+=f'<svg x="40" y="{y}" width="1420" height="300" viewBox="60 {TOPH+4.86*ROW:.0f} 520 110">{scene(f)}</svg>'+label(40,y+342,h,l)
    return one_('64_griffe_neu',o,W,H)
def star(x,y,c,z=1): return f'<path transform="translate({x} {y}) scale({z})" d="M0 -10 l3 6.6 7.2 .8 -5.4 4.9 1.5 7.1 -6.3 -3.6 -6.3 3.6 1.5 -7.1 -5.4 -4.9 7.2 -.8 z" fill="{c}"/>'
_br=browser
def browser2():
    global drawer,frow,rows; d_,f_,r_=drawer,frow,rows
    FV=iter((('Garage Drums','128 sounds',RED_),('Vocals','63 sounds',PAL[13]),('Field recordings','17 sounds',GRN),('Breaks','25 sounds',VIO)))
    def drawer(x,y,w,h,*a): return d_(x,y,w,h,*next(FV))+star(x+w-44,y+53,YEL,.95)
    def rows(x,y,w,h,ls,f): return r_(x,y,w,h,[('Built in','',YEL),('My Files','',GRN),('On the phone','',SKY),('Bass one shots','42',ORA),('Breaks','25',VIO)],f)
    o=_br(); drawer,rows=d_,r_
    for a,b in (('>PLACES<','>FAVORITES<'),('>MY FOLDERS<','>ALL FOLDERS<')): assert a in o; o=o.replace(a,b)
    return o
S=[grips3(),explained('65_browser_neu',browser2(),'Browser mit Lieblingsordnern',[(900,'FAVORITES','Deine Lieblingsordner als Schubladen. Einen Ordner lange drücken setzt den Stern oder nimmt ihn weg.'),(1240,'ALL FOLDERS','Alles andere als flache Liste: eingebaute Sounds, My Files, Handyspeicher und eigene Ordner. Hier geht also nichts verloren.')])]
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
