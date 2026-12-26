# Sheets 89 and 90: solid themes, mixer in three heights with symbols. python3 draw36.py, node shoot.js.
exec(open('draw35.py').read())
w=430; H=int(1880*w/860); o=tx(40,62,38,'Zwölf massive Themes in vier Richtungen','#fff','start',800)
D_={'Graphite':'wie jetzt, etwas massiver','Black Desk':'fast schwarz, graue Kappen','Night Shift':'dunkle Leisten, helle Fader','Session Gray':'wie im letzten Bild','Silver Deck':'Silber mit dunklen Leisten','White Room':'hell und ruhig, graue Leisten','Cream':'creme, braune Leisten','Champagne':'gedämpftes Champagner','Espresso':'dunkelbraun, Elfenbein-Knöpfe','Slate Blue':'Schiefer, leicht blau','Forest':'dunkles Graugrün','Oxblood':'dunkles Rotbraun, helle Fader'}
for k,(g,ts) in enumerate(TH2):
    for j,t in enumerate(ts):
        x=40+(k%2*3+j)*(w+28)+(k%2)*30; y=150+k//2*(H+190)
        if j==0: o+=tx(x,y-18,28,g,'#f0c257','start',800)
        o+=phone(demo(t),x,y,w)+tx(x,y+H+40,25,t.name,'#fff','start',800)+tx(x,y+H+72,20,D_[t.name],'#d5d8de','start',500)
sheet('89_themes_massiv',40+6*(w+28)+40,150+2*(H+190)-90,o)
t=G_; w=600; H=int(1880*w/860); o=tx(40,62,38,'Mixer: öffnet auf Modulhöhe, Geräte mit Symbolen','#fff','start',800)
for k,(y,h,l) in enumerate(((BOT-H1,'1  Öffnen',['Genau Standardhöhe wie Rack und Editoren.','Kürzere Fader, alles Wichtige ist da.']),(BOT-H2,'2  Einrastpunkt',['Fader wachsen stufenlos mit. Danach kommt das','Rack hinter der Leiste hervor, nichts ploppt.']),(68,'3  Ganz hochgezogen',['Jedes Gerät mit eigenem Symbol in Farbe.','Aus = grau (Pad, Reverb). Leere Plätze dunkel.']))): x=40+k*(w+34); o+=phone(demo(t,y),x,96,w)+cap_(x,96+H+44,h,l)
sheet('90_mixer_symbole',40+3*(w+34)+6,96+H+135,o)
# the symbols
o=tx(40,62,38,'Ein klares Symbol für jedes Modul, Farbe nach Art','#fff','start',800)
KN=dict(inst='Instrumente',note='Noten',tone='Klang / Filter',dyn='Dynamik',dirt='Verzerrung',move='Bewegung',time='Echo',room='Hall',gate='Gate',util='Werkzeug')
o+=''.join(rr(40+k%5*250,92+k//5*34,18,18,4,PAL[KC[c]])+tx(68+k%5*250,108+k//5*34,19,n,'#d5d8de','start',500) for k,(c,n) in enumerate(KN.items()))
od=sorted(SY,key=lambda n:list(KN).index(SY[n][0]))
o+=metal(t,40,180,1300,730,.05,-.07,16)
for k,n in enumerate(od+['REVERB*','WAVETABLE*','EQ*','DRIVE*'][:0]):
    x=60+k%8*158; y=200+k//8*176; o+=device(t,x,y,148,n,True,158).replace('scale(0.98)','scale(1.9)')
for k,n in enumerate(['WAVETABLE','EQ','DRIVE','REVERB']): o+=device(t,60+k*158,728,148,n,False,158).replace('scale(0.98)','scale(1.9)')
o+=tx(710,815,22,'Ausgeschaltet: das Symbol leuchtet nicht mehr.',t.i(.9),'start',600)
sheet('91_modul_symbole',1380,950,o)
json.dump(S,open('sizes.json','w'))
