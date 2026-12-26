# Sheet 83: the finished themes. python3 draw31.py, node shoot.js.
exec(open('draw29.py').read())
w=380; H=int(1880*w/860); o=tx(40,62,38,'Zwölf fertige Themes, alle aus echten Oberflächen','#fff','start',800)
D=['fein gesandstrahlt, wie jetzt','neu: Hellgrau mit dunklen Anzeigen','gebürstetes Aluminium','gebürstet, warm wie alte HiFi-Geräte','heller Pulverlack','dunkelblauer Pulverlack','Hammerschlag-Lack, blaugrün','Pulverlack, wie altes Funkgerät','glatter Bakelit, tiefrot','Hammerschlag-Lack, warmbraun','fast schwarzer Pulverlack','gesandstrahlt, gedecktes Violett']
for k,t in enumerate(TH):
    x=40+k%6*(w+30); y=100+k//6*(H+110); o+=phone(demo(t),x,y,w)+cap_(x,y+H+42,t.name,[D[k]])
sheet('83_themes',40+6*(w+30)+10,100+2*(H+110)+10,o)
json.dump(S,open('sizes.json','w'))
