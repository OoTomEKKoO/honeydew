# Sheet 88: the rack opens as high as its module. python3 draw34.py, node shoot.js.
exec(open('draw29.py').read())
t=GRAPH; B=1776; c=PAL['red']
im=lambda n,x,y,w,h:f'<image href="img/{n}.png" x="{x}" y="{y}" width="{w}" height="{h}"/>'
def rack(cards,tabs,on):
    h=92+sum(cards)+len(cards)*12; y=B-h; o=house(t,y)+well(t,10,y+18,564,58,8); w=(564-70)/len(tabs)
    for k,n in enumerate(tabs):
        if k<on: o+=cap(t,12+k*w,y+20,w-3,54)
        o+=tx(12+k*w+w/2,y+53,16,n,capink(t,c) if k<on else t.g(.6))
    o+=ln(530,y+47,554,y+47,t.g(.85),3)+ln(542,y+35,542,y+59,t.g(.85),3)+tx(636,y+53,17,'Drums',mx(c,W_,.2))+well(t,699,y+18,150,58,8)+''.join(ln(726,y+38+k*9,748,y+38+k*9,t.g(.9),3) for k in range(3))+chev(810,y+47,t.g(.9))
    q=y+86
    for h in cards: o+=im('rack_small',14,q,832,h); q+=h+12
    return song(t)+head(t)+o+im('rack_bar',0,B,860,104)
sm=686
A=[(im('rack_now',0,0,860,1880),'Jetzt: feste Höhe',['Immer 63 % des Platzes, egal welches','Modul. Unten wird etwas abgeschnitten.']),
(song(t)+head(t)+im('rack_tall',0,B-1262,860,1262)+im('rack_bar',0,B,860,104),'Neu: großes Modul',['Öffnet genau so hoch, dass das','ganze Modul zu sehen ist.']),
(rack([sm],['Dual Filter','Delay','Reverb'],1),'Neu: kleines Modul',['Öffnet niedriger. Mehr vom Song','bleibt frei, nichts ist zu hoch.']),
(rack([sm,sm],['Dual Filter','Filter 2','Reverb'],2),'Höher ziehen',['Erst beim Ziehen: leichtes Einrasten,','wenn das nächste Modul ganz passt.'])]
w=440; H=int(1880*w/860); o=tx(40,62,38,'Rack: öffnet genau auf Modulhöhe','#fff','start',800)
for k,(s,h,l) in enumerate(A): x=40+k*(w+34); o+=phone(s,x,96,w)+cap_(x,96+H+44,h,l)
sheet('88_rack_hoehe',40+4*(w+34)+6,96+H+135,o)
json.dump(S,open('sizes.json','w'))
