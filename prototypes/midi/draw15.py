# The rack in the same housing: head and frame one piece of metal, the modules in its window, the bar under it. python3 draw15.py, node shoot.js.
exec(open('draw14.py').read().split("S=[zoom_(),")[0])
HB=74; K=848/827 # a card is 827 wide in the app's pictures
IH={'rack_full':1428,'rack_half':740,'rack_effects':1428,'rack_folded':918}
def cards(n,y0,y1,y): # rows y0..y1 of a picture's cards, at y
    h=(y1-y0)*K; return f'<svg x="1" y="{y}" width="848" height="{h:.1f}" viewBox="25 {y0} 827 {y1-y0}" preserveAspectRatio="none"><image href="img/{n}.png" x="0" y="0" width="877" height="{IH[n]}"/></svg>'
def bay(kind,H): # the modules, one under the other
    if kind=='full': return cards('rack_full',97,1424,0)+rr(1,(1424-97)*K-1,848,56,0,'#282a2f')+cards('rack_half',97,330,(1424-97)*K+62)
    if kind=='half': return cards('rack_effects',97,1428,0)
    return cards('rack_folded',97,872,0)+rr(1,(872-97)*K,848,400,0,'#17181c')+tx(230,(872-97)*K+52,20,'+  Add Send','#a9adb3',w=600)+tx(620,(872-97)*K+52,20,'+  Add MIDI Send','#a9adb3',w=600)
def rack(kind,t,b):
    c=f'r{kind}{int(t)}'; w0,w1,wt,wb,R=FR,860-FR,t+HB+6,b-6,12
    on={'full':('Sting',),'half':('Dual Filter','Trance Delay')}.get(kind,('Sting','Dual Filter','Trance Delay'))
    o=rr(0,t-10,860,26,0,'#000','opacity=".35"')+f'<linearGradient id="m{c}" gradientUnits="userSpaceOnUse" x1="0" y1="{t}" x2="0" y2="{b}"><stop offset="0" stop-color="#5d6166"/><stop offset="{9/(b-t):.4f}" stop-color="#3d4044"/><stop offset="{HB/(b-t):.4f}" stop-color="#36393d"/><stop offset="1" stop-color="#33363a"/></linearGradient>'
    o+=f'<path d="M0 {b} V{t+18} Q0 {t} 18 {t} H842 Q860 {t} 860 {t+18} V{b} z" fill="url(#m{c})"/><path d="M1 {b} V{t+20} Q1 {t+1} 19 {t+1} H841 Q859 {t+1} 859 {t+20} V{b}" fill="none" stroke="#a7abb2" stroke-width="1.6" opacity=".6"/>'+rr(400,t+3.4,60,2.4,1.2,'#1c1d20')
    y=t+13; o+=cellw(9,y,536,58,11)
    for i,n in enumerate(('Sting','Dual Filter','Trance Delay')): o+=key(9+i*156,y,156,58,n,on=n in on,s=16)
    o+=f'<path d="M511 {y+20} v18 M502 {y+29} h18" stroke="{TC}" stroke-width="3" stroke-linecap="round"/>'+tx(700,y+35,16,'Wavetable Osc',TC,'end',700)+cellw(716,y,134,58,11)+lines(750,y+29)+dn(816,y+29,'#c9ccd2')
    win_=f'M{w0+R} {wt} H{w1-R} Q{w1} {wt} {w1} {wt+R} V{wb-R} Q{w1} {wb} {w1-R} {wb} H{w0+R} Q{w0} {wb} {w0} {wb-R} V{wt+R} Q{w0} {wt} {w0+R} {wt} z'
    o+=f'<path d="{win_}" fill="#141519"/><clipPath id="w{c}"><path d="{win_}"/></clipPath><g clip-path="url(#w{c})"><g transform="translate({w0} {wt+2})">{bay(kind,wb-wt)}</g></g><path d="{win_}" fill="none" stroke="#0c0d10" stroke-width="2.4"/>'
    return o+f'<path d="M{w0+R} {wb+2} H{w1-R}" stroke="#fff" opacity=".16" stroke-width="1.4"/>'
def rscr(kind):
    b=1880-BG-FOOT; t=HH+3 if kind=='full' else T1
    return (rr(0,0,860,1880,0,'#17181c')+headp(False) if kind=='full' else songtop(t+16,False,False,now=.63))+rack(kind,t,b)+barG(b,2)+rr(0,b+BG,860,FOOT,0,'#232528')
def rzoom():
    W=1500; s=rscr('half'); o=f'<rect width="{W}" height="1010" fill="#101114"/>'+tx(40,62,38,'Rack-Gehäuse aus der Nähe','#fff','start',800)
    o+=f'<svg x="40" y="100" width="1420" height="380" viewBox="0 558 860 230">{s}</svg><svg x="40" y="590" width="1420" height="290" viewBox="0 1704 860 176">{s}</svg>'
    return one_('48_rack_nah',o+tx(40,535,27,'Kopf und Rahmen sind ein Stück Metall, wie bei den Editoren. Die Module sitzen darin.','#e2e5ea','start',600)+tx(40,935,27,'Unten schließt der Rahmen bündig ab. Die Transportleiste bleibt fest darunter.','#e2e5ea','start',600),W,1010)
S=[rzoom(),
 explained('49_rack_halb',rscr('half'),'Rack, halb offen',[(330,'Song bleibt sichtbar','Gleiche Höhe wie bei jedem Editor. Nichts springt beim Wechseln.'),(T1+6,'Derselbe Rahmen','Oben rund mit Lichtkante. Hier anfassen und ziehen.'),(T1+42,'Rack-Kopf','Modulnamen in einer Mulde, sichtbare Module leuchten. Tipp springt hin, Doppeltipp klappt ein, + fügt eins hinzu. Rechts Menü und Schließen, wie im Editor.'),(1000,'Module im Gehäuse','Sie füllen die Breite und sitzen mit schmaler Fuge untereinander.'),(1820,'Transport, fest unten','RACK leuchtet, sonst ändert sich nichts.')]),
 explained('50_rack_voll',rscr('full'),'Rack, ganz offen',[(33,'Kopfleiste bleibt','In jedem Bildschirm an derselben Stelle.'),(HH+45,'Rack-Kopf','Gleicher Aufbau wie halb offen, nur höher gezogen.'),(900,'Ein ganzes Modul passt hinein','Sting ist komplett zu sehen, das nächste Modul schaut unten schon heraus.'),(1820,'Transport, fest unten','Unter dem Rack, genau wie du es wolltest.')]),
 explained('51_rack_zu',rscr('zu'),'Module eingeklappt',[(T1+42,'Rack-Kopf','Alle sichtbaren Module leuchten.'),(1000,'Nur die Köpfe','An/aus, Preset, Wet und Menü bleiben erreichbar.'),(1500,'Modul und Sends','Hinzufügen und Sends stehen unten im selben Gehäuse.')])]
json.dump(S,open('sizes.json','w'))
for q in S:
    f=q[0]+'.html'; t=open(f).read(); t=re.sub(r'\{+font-family','{font-family',t); t=re.sub(r'(400 800)\}+',r'\1}',t); open(f,'w').write(t)
