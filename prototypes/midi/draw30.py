# Sheets 81 and 82: the mixer pulled up, its name plates. python3 draw30.py, node shoot.js.
exec(open('draw29.py').read())
t=GRAPH
full=metal(t,0,0,860,1880)+head(t)+mixer(t,70,1776,'A',True,868)+bar(t,('MIXER',))
half=song(t)+head(t)+mixer(t,760,1776,'A',False,592)+bar(t,('MIXER',))
o=tx(40,62,38,'Mixer: Module als kleine Geräte','#fff','start',800)+phone(half,40,96,700)+phone(full,780,96,700)
Y=96+1880*700/860+44
o+=cap_(40,Y,'Halb offen',['Wie bisher. Beim Hochziehen gleitet die ganze','Platte hoch, die Fader wachsen stufenlos mit.'])+cap_(780,Y,'Ganz hochgezogen',['Kleine Geräte mit Lampe und Mini-Anzeige, darunter','Blindblenden. Nichts ploppt auf, nichts ist nur Text.'])
sheet('81_mixer_geraete',1520,int(Y+100),o)
o=tx(40,62,38,'Namensschilder im Mixer: drei Arten','#fff','start',800)
for k,(kind,h,ls) in enumerate((('A','A  Band in der Mulde',['Mattes Band, flach eingelassen,','gedämpfte Farbe, dunkle Schrift.']),('B','B  Dunkle Anzeige',['Wie ein kleines Display:','Name leuchtet in Spurfarbe.']),('C','C  Graviert',['Name ins Metall graviert, darunter','ein schmaler Farbstreifen.']))):
    x=40+k*590; s=metal(t,0,0,860,1880)+mixer(t,0,1100,kind,False,592)
    o+=f'<svg x="{x}" y="96" width="550" height="560" viewBox="126 74 500 509">{s}</svg><rect x="{x}" y="96" width="550" height="560" fill="none" stroke="#4a4d52" stroke-width="2"/>'+cap_(x,704,h,ls)
sheet('82_namensschilder',1810,810,o)
json.dump(S,open('sizes.json','w'))
