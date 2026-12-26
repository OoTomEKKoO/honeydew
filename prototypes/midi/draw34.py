# Sheet 88: rack and piano roll open as high as one module of the normal height. Pictures of the app itself, its heights
# set by hand (rack and roll 15.85 U, two modules 29.55 U). python3 draw34.py, node shoot.js.
exec(open('draw29.py').read())
im=lambda n:f'<image href="img/{n}.png" width="860" height="1880"/>'
A=[('rack_now','Rack jetzt',['Immer dieselbe feste Höhe (63 %),','passt zu keinem Modul.']),('rack_one','Rack neu beim Öffnen',['Genau ein Modul in Standardhöhe,','oben und unten bündig.']),('rack_two','Rack hochgeschnipst',['Einrastpunkt: genau zwei Module oder','eins mit doppelter Höhe. Danach ganz auf.']),('roll_one','MIDI-Editor beim Öffnen',['Gleiche Höhe wie ein Modul. Beim','Wechsel zum Rack springt nichts.'])]
w=440; H=int(1880*w/860); o=tx(40,62,38,'Eine Standardhöhe für Rack und MIDI-Editor','#fff','start',800)
for k,(s,h,l) in enumerate(A): x=40+k*(w+34); o+=phone(im(s),x,96,w)+cap_(x,96+H+44,h,l)
sheet('88_rack_hoehe',40+4*(w+34)+6,96+H+135,o)
json.dump(S,open('sizes.json','w'))
