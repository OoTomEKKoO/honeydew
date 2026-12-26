# The mixer and the tempo sheet in the housing. python3 draw26.py, node shoot.js.
LIB6=1
exec(open('draw25.py').read())
DEFS=DEFS.replace('</defs>','<linearGradient id="fcap" x2="0" y2="1"><stop offset="0" stop-color="#8b8f95"/><stop offset=".47" stop-color="#5b5f64"/><stop offset=".53" stop-color="#46494e"/><stop offset="1" stop-color="#6a6e74"/></linearGradient><radialGradient id="whl" cx=".5" cy=".28" r=".8"><stop offset="0" stop-color="#62666c"/><stop offset=".6" stop-color="#46494e"/><stop offset="1" stop-color="#303337"/></radialGradient></defs>')
def pan(cx,cy,v,c,r=25):
    o=f'<circle cx="{cx}" cy="{cy}" r="{r+9}" fill="none" stroke="#17181b" stroke-width="6"/>'; import math as m
    for i in range(21):
        q=i/20; a=m.radians(-225+270*q); on=min(v,.5)-.01<=q<=max(v,.5)+.01; o+=f'<path d="M{cx+(r+6.5)*m.cos(a):.1f} {cy+(r+6.5)*m.sin(a):.1f} L{cx+(r+12)*m.cos(a):.1f} {cy+(r+12)*m.sin(a):.1f}" stroke="{c if on else "#6b6f75"}" stroke-width="2" opacity="{1 if on else .5}"/>'
    a=m.radians(-225+270*v); return o+f'<circle cx="{cx}" cy="{cy+3}" r="{r+1}" fill="#0b0c0e" opacity=".7"/><circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#whl)" stroke="url(#chr)" stroke-width="2"/><path d="M{cx+r*.35*m.cos(a):.1f} {cy+r*.35*m.sin(a):.1f} L{cx+r*.8*m.cos(a):.1f} {cy+r*.8*m.sin(a):.1f}" stroke="#e6e8ec" stroke-width="3" stroke-linecap="round"/>'
def fader_(cx,y,h,v,lv,c,w=118): # scale and slot, the level as a lit bar beside it, a metal cap
    o=rr(cx-7,y,8,h,4,'#0d0e10')+f'<path d="M{cx+1.6} {y+4} v{h-8}" stroke="#fff" opacity=".12"/>'
    for i,q in enumerate(('+6','0','-6','-12','-24','-48')): yy=y+16+(h-32)*(0,.16,.32,.5,.72,.96)[i]; o+=f'<path d="M{cx-22} {yy} h10" stroke="#8f9297" stroke-width="{2.4 if q=="0" else 1.4}"/>'+('' if abs(yy-(y+16+(h-32)*(1-v)))<36 else tx(cx-27,yy+4.5,12,q,'#a9adb3' if q=='0' else D2,'end',700))
    n=int(h/9)
    for s in (0,1):
        for i in range(n):
            q=1-i/n; on=q<=lv-(.03*s); o+=rr(cx+26+s*10,y+i*h/n+1,8,h/n-3,1.5,(PAL[0] if q>.93 else c) if on else '#1b1c1f')
    yy=y+16+(h-32)*(1-v); d=f'M{cx-24} {yy-27} h42 v54 h-42 z'
    return o+rr(cx-28,yy-25,50,60,7,'#000','opacity=".45"')+rr(cx-27,yy-28,48,56,6,'#0b0c0e')+rr(cx-25.5,yy-26.5,45,53,5,'url(#fcap)')+grain(d,.07)+''.join(f'<path d="M{cx-19} {yy+k} h32" stroke="#1d1f22" stroke-width="1.6" opacity=".6"/>' for k in (-17,-11,11,17))+f'<path d="M{cx-23} {yy} h40" stroke="{c}" stroke-width="3.4"/>'+f'<path d="M{cx-21} {yy-25} h36" stroke="#fff" opacity=".5" stroke-width="1.4"/>'
MT=[('MASTER',STL,.84,.78,.5,()),('Drums',RED_,.84,.9,.5,('EQ','COMP')),('Bass',ORA,.76,.7,.5,('DRIVE','EQ')),('Wavetable',GRN,.72,.62,.38,('CHORUS','DELAY','EQ')),('Pad',SKY,.6,.4,.64,('REVERB',)),('Break 120',VIO,.7,.66,.5,('OTT',)),('SuperSaw',YEL,.55,.3,.5,())]
def mixer_(full):
    b=B; t=HH if full else 700; global V
    o=(under(HH) if full else under(t))+(cut('app_drums_open',0,HH,0) if full else '')
    body=f'M0 {b} V{t+18} Q0 {t} 18 {t} H842 Q860 {t} 860 {t+18} V{b} z'; i=f'mx{int(t)}'
    o+=rr(0,t+(16 if full else -12),860,30 if not full else 10,0,'#0b0c0e','opacity=".5"')+f'<linearGradient id="{i}" gradientUnits="userSpaceOnUse" x1="0" y1="{t}" x2="0" y2="{b}"><stop offset="0" stop-color="#5a5d62"/><stop offset=".01" stop-color="#45484d"/><stop offset="1" stop-color="#3b3e42"/></linearGradient><path d="{body}" fill="url(#{i})"/>'+grain(body)+f'<path d="M3 {t+15} Q5 {t+1.2} 19 {t+1.2} H841 Q855 {t+1.2} 857 {t+15}" fill="none" stroke="url(#hl)" stroke-width="2"/>'+rr(400,t+3.6,60,2.6,1.3,'#1c1d20')
    # the head: the chosen track, unsolo, close
    y=t+16; o+=tx(22,y+36,22,'MIXER','#e2e5ea','start',700)+tx(112,y+36,17,'Wavetable',GRN,'start',700)
    o+=cellw(560,y,206,54,11)+tx(663,y+33,15,'UNSOLO ALL','#6b6f75',w=700)+cellw(778,y,70,54,11)+dn(813,y+28,'#c9ccd2')
    y+=66; w=[132]+[118.5]*6; x=8
    for k,(n,c,v,l,p,fx) in enumerate(MT):
        W_=w[k]; sel=k==3; cx=x+W_/2-1; h=b-y-10
        if x>860: break
        o+=(face(x+2,y,W_-6,h,'cap',9) if sel else rr(x+2,y,W_-6,h,9,'#000','opacity=".10"'))+(top(x+2,y,W_-6) if sel else '')
        if k==1: o+=f'<path d="M{x-1} {y} v{h}" stroke="#0b0c0e" stroke-width="3"/><path d="M{x+1} {y} v{h}" stroke="#fff" opacity=".12" stroke-width="1.4"/>'
        yy=y+10; o+=rr(x+8,yy,W_-18,30,4,mx(c,'#1c1e22',.2))+f'<path d="M{x+12} {yy+1.2} h{W_-26}" stroke="#fff" opacity=".28" stroke-width="1.3"/>'+tx(cx,yy+21,14.5,n,'#15161a',w=800); yy+=42
        if full: # the rack's modules
            o+=slot(x+8,yy,W_-18,148,7)
            for j in range(4):
                q=fx[j] if j<len(fx) else None; ya=yy+6+j*34.5
                o+=(rr(x+13,ya,W_-28,31,4,'url(#face)')+f'<circle cx="{x+23}" cy="{ya+15.5}" r="3.6" fill="{GRN}"/>'+tx(cx+6,ya+20.5,12.5,q,'#d5d8de',w=700) if q else tx(cx,ya+21,17,'+','#6b6f75',w=700) if j==len(fx) else '')
            yy+=164
        o+=pan(cx,yy+38,p,c)+tx(cx,yy+88,13,'center' if p==.5 else ('L 24' if p<.5 else 'R 28'),mx(c,'#ffffff',.12),w=700); yy+=104
        fh=b-10-yy-(150 if full else 138); o+=fader_(cx+2,yy,fh,v,l,c); yy+=fh+10
        o+=rr(x+14,yy,W_-30,32,5,'#17181b')+tx(cx,yy+22,15,('-0.4','0.0','-3.2','-4.8','-9.1','-5.5','-11.2')[k]+' dB',mx(c,'#ffffff',.12),w=700); yy+=42
        if k: hw=(W_-20)/2; o+=cellw(x+8,yy,hw-2,60,9)+cellw(x+8+hw,yy,hw-2,60,9)+key(x+8,yy,hw-2,60,'M',k==4,c=PAL[0],s=18)+key(x+8+hw,yy,hw-2,60,'S',False,c=Y_,s=18)
        else: o+=slot(x+8,yy,W_-18,60,8)+tx(cx,yy+25,11,'PEAK',D2,w=700)+tx(cx,yy+48,17,'-0.4',GRN,w=700)
        x+=W_
    return o+bar_(b,('mixer',))+rr(0,b+BG,860,200,0,'#2d3034')
def tempo_():
    b=B; t=1138; o=under(t)+bframe(t,b,'TEMPO','')
    y=t+88; o+=slot(12,y,836,128,10)+tx(40,y+30,14,'BPM',D2,'start',700)+tx(330,y+100,92,'120.0','#e9ebee',w=700)+f'<path d="M640 {y+18} v92" stroke="#fff" opacity=".1" stroke-width="2"/>'+tx(744,y+44,14,'TIME',D2,w=700)+tx(744,y+92,40,'4 / 4','#c9ccd2',w=700)
    y+=146; o+=cellw(12,y,410,88,12)+cellw(438,y,410,88,12)
    for i,n in enumerate(('-10','-1')): o+=tx(12+205*(i+.5),y+54,28,n,'#c9ccd2',w=700)
    for i,n in enumerate(('+1','+10')): o+=tx(438+205*(i+.5),y+54,28,n,'#c9ccd2',w=700)
    # the thumbwheel
    y+=106; h=150; o+=rr(12,y,836,h,14,'#0d0e10'); o+=f'<linearGradient id="roll"><stop offset="0" stop-color="#1d1f22"/><stop offset=".25" stop-color="#4b4e53"/><stop offset=".5" stop-color="#70747a"/><stop offset=".75" stop-color="#4b4e53"/><stop offset="1" stop-color="#1d1f22"/></linearGradient>'+rr(20,y+10,820,h-20,8,'url(#roll)')
    for i in range(-32,33): a=i/33*math.pi/2; xx=430+408*math.sin(a); o+=f'<path d="M{xx:.1f} {y+12} v{h-24}" stroke="#101114" stroke-width="{max(1,5*math.cos(a)):.1f}" opacity=".75"/><path d="M{xx+4*math.cos(a):.1f} {y+12} v{h-24}" stroke="#fff" stroke-width="1.3" opacity="{.25*math.cos(a):.2f}"/>'
    o+=rr(427,y+4,6,h-8,3,Y_); y+=h+16
    o+=cellw(12,y,410,106,12)+cellw(438,y,410,106,12)+lit(12,y,410,106,GRN)+ink(217,y+62,22,'METRONOME',GRN)+tx(643,y+62,24,'TAP','#c9ccd2',w=700)
    return o+bar_(b,('song',))+rr(0,b+BG,860,200,0,'#2d3034')
wrap([finer(),three('74_browser','Browser mit drei Schubladen',BR),three('75_mixer','Mixer im Gehäuse',[(mixer_(False),'Halb offen',['Song bleibt zu sehen. Name, Pan, Fader mit','Pegel, M und S. MASTER steht immer links fest.']),(mixer_(True),'Ganz hochgezogen',['Dazu die Module der Spur: Tipp öffnet sie im','Rack, + fügt eins hinzu. Metallkappe = gewählt.'])],700),three('76_tempo','Tempo-Menü',[(tempo_(),'Kommt von unten, nichts dunkelt ab',['Rad drehen = stufenlos (auch 92,5). TAP, METRONOME','und die Schritte wie heute, nur an festen Plätzen.'])],700)])
