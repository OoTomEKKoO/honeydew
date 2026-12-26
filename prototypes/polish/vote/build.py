"""The voting page for the improvements: cuts each idea out of its drawing and fills ../../vote/page.html. python3 build.py"""
import json, os
from PIL import Image
H = os.path.dirname(os.path.abspath(__file__)); P = os.path.dirname(H)
L, R, B = 'L', 'R', 'B'  # the left phone, the right phone, the right one with both in the full picture
# id, group, title, text, drawing, phone, (top, bottom) of the cut in the phone's pixels, question, options, several, already said yes
Y = 'Antippen zeigt vorher und nachher. Dazu hast du schon „gut“ gesagt, deshalb ist es vorausgewählt. Du kannst es ändern.'
C = [
 (21, 'Aussehen', 'Ein Stil für alles', 'Heute stehen sechs verschiedene Knopfarten nebeneinander. Daraus wird eine Familie für die ganze App. Mein Vorschlag für den Anfang, weil alles andere darauf aufbaut.', 'runde3_6_ein_stil', None, (180, 1260)),
 (22, 'Aussehen', 'Farbstimmung', 'Gleicher Aufbau, andere Farben. Alle drei können wählbar sein, einer ist der Standard.', 'runde4_1_farbstimmung', None, (160, 1570), 'Welche soll der Standard sein?', ['A Graphit', 'B Kupfer', 'C Nachtblau']),
 (15, 'Aussehen', 'Leiste mit Namen', 'Alle Knöpfe bleiben an ihrem Platz, auch die Pfeile. Neu sind Namen, ein leuchtendes Play und ein Strich für alles, was an ist.', 'ideen_5_optik_und_leiste', R, (1380, 1880)),
 (14, 'Aussehen', 'Spurkopf bleibt schmal', 'Die Timeline verschiebt sich nicht mehr. M, S und R erscheinen nur an der gewählten Spur, Lautstärke regelst du mit Halten und Ziehen.', 'runde3_3_spuren_knopf', L, (0, 960), 'Soll der breite Kopf wählbar bleiben?', ['Ja, behalten', 'Nein, weg damit']),
 (23, 'Aussehen', 'Noten mit Namen und Kraft', 'Tonname in jeder Note. Laute Noten sind kräftig, leise blass. Der Grundton ist leicht getönt.', 'runde4_2_noten', L, (740, 1500)),
 (30, 'Aussehen', 'Tastatur, die mitspielt', 'Weiße Tasten sind wieder weiß, passende Töne leuchten heller. Die App nennt den Akkord und was gut danach passt.', 'runde4_5_clips_tastatur', R, (1310, 1880), 'Was davon?', ['Weiße Tasten', 'Tonart zeigen', 'Akkord nennen', 'Folgeakkorde'], True),
 (1, 'Schneller Musik machen', 'Drums: mehr Platz für die Finger', 'Ein Takt füllt die Breite, dazu acht große Pads statt kleiner Waben. ' + Y, 'polish_1_drums', B, (700, 1880), None, None, False, True),
 (2, 'Schneller Musik machen', 'Neue Spur mit großen Tasten', 'Statt 21 kleiner Textzeilen. Drums und Instrument stehen vorn. ' + Y, 'polish_2_neue_spur', B, (500, 1500), None, None, False, True),
 (3, 'Schneller Musik machen', 'Leerer Clip öffnet groß', 'Ein Takt und 18 Reihen, du kannst sofort zeichnen. ' + Y, 'polish_3_leerer_clip', B, (700, 1880), None, None, False, True),
 (7, 'Schneller Musik machen', 'Melodie-Pads', 'Zwei Oktaven große Pads, nur mit Tönen, die zur Tonleiter passen. Eine zusätzliche Tastaturart.', 'ideen_1_klang_und_pads', R, (1450, 1880)),
 (8, 'Schneller Musik machen', 'Schiebekreuz für Noten', 'Ganz rechts. Tippen verschiebt einen Schritt, Ziehen verschiebt schnell wie bei einem Joystick.', 'runde3_2_noten_drums', L, (740, 1500), 'Was hast du mit „dragbar“ gemeint?', ['Noten durch Ziehen schieben', 'Das Kreuz selbst verschieben', 'Beides']),
 (24, 'Schneller Musik machen', 'Anschlag malen', 'Du wischst über die Balken statt jede Note einzeln anzufassen. Auch für Panorama, Länge, Chance und Pitch.', 'runde4_2_noten', R, (740, 1500)),
 (10, 'Schneller Musik machen', 'Drum-Muster mit Reglern', 'Schläge, Drehen, Betonung und Locker. Das ergibt 171 Rhythmen pro Takt, mit Betonungen über 600.', 'runde3_2_noten_drums', R, (640, 1320)),
 (9, 'Schneller Musik machen', 'KEEP: Gespieltes behalten', 'Du hast ohne REC gespielt und es war gut? Ein Tipp, und es ist ein Clip.', 'ideen_2_noten_und_behalten', R, (1200, 1880)),
 (29, 'Schneller Musik machen', 'Clips vervielfachen', 'Mal 2, 4, 8 oder bis zum Ende mit einem Tipp. Beim Ziehen steht die Anzahl am Finger.', 'runde4_5_clips_tastatur', L, (0, 930)),
 (4, 'Klang', 'Spur wechseln im Rack', 'Ein Tipp auf den bunten Balken statt Rack schließen, Spur antippen, Rack öffnen. ' + Y, 'polish_4_rack', B, (0, 860), None, None, False, True),
 (6, 'Klang', 'Rack modernisiert', 'Volle Seite, das offene Modul wird 14 % größer. Oben die Modulkette, darunter zugeklappte Module mit ihren zwei wichtigsten Reglern.', 'runde3_1_rack_mixer', L, (0, 1484), 'Was gefällt dir daran?', ['Kette oben', 'Größeres Modul', 'Zugeklappte Module'], True),
 (12, 'Klang', 'Mixer mit Details', 'Sieben Spuren nebeneinander, der Pegel läuft im Regler. Unten Module, EQ und Sends der gewählten Spur.', 'runde3_1_rack_mixer', R, (0, 1484), 'Was passt noch nicht?', ['Passt so', 'Zu voll', 'Regler zu klein', 'Farben', 'EQ weglassen'], True),
 (16, 'Klang', 'CONTROL zeigt den letzten Regler', 'Groß, mit Feineinstellung und Aufnahme der Bewegung. Heute sind dort oft sechs von acht Zeilen grau.', 'runde3_3_spuren_knopf', R, (930, 1650)),
 (25, 'Klang', 'Presets zum Durchwischen', 'Der Song läuft weiter, während du Klänge wechselst. Mit Vorher-Nachher-Vergleich.', 'runde4_3_presets_aufnahme', L, (680, 1820)),
 (19, 'Klang', 'Samples als halbe Seite', 'Mit Wellenform, Favoriten und Filtern. Der Song bleibt oben sichtbar.', 'runde3_5_suchen_undo', L, (580, 1760)),
 (26, 'Klang', 'Aufnahme-Ansicht', 'Großer Pegel, mehrere Versuche hintereinander, danach behältst du den besten.', 'runde4_3_presets_aufnahme', R, (0, 1484)),
 (17, 'Ordnung', 'Songs als Karten', 'Mit einem Bild deiner Anordnung. Der letzte Song steht ganz oben unter „Weitermachen“.', 'runde3_4_projekt', L, (130, 1300)),
 (18, 'Ordnung', 'Projekt-Seite', 'Tempo, Tonart und Export zuerst statt vieler leerer Textfelder.', 'runde3_4_projekt', R, (130, 1400)),
 (27, 'Ordnung', 'Leerer Song lädt ein', '„Womit fängst du an?“ mit Beat, Melodie, Akkorden oder Aufnahme. Das Plus bleibt.', 'runde4_4_start_einstellungen', L, (150, 1480)),
 (28, 'Ordnung', 'Einstellungen mit Suche', 'Kacheln statt einer langen Liste. Was auf Android nichts tut, verschwindet.', 'runde4_4_start_einstellungen', R, (70, 1510)),
 (20, 'Ordnung', 'Undo mit Verlauf', 'Eine kurze Meldung sagt, was zurückgenommen wurde. Gedrückt halten zeigt die letzten Schritte.', 'runde3_5_suchen_undo', R, (620, 1660)),
 (31, 'Ordnung', 'Querformat nebeneinander', 'Links der Song, rechts die Noten. Alle Knöpfe bleiben, auch die Pfeile.', 'runde4_6_querformat', None, (160, 2010), 'Hältst du das Handy beim Musikmachen quer?', ['Oft', 'Manchmal', 'Nie']),
]
out = []
for n, g, title, text, src, side, (a, b), *more in C:
    im = Image.open(f'{P}/{src}.png').convert('RGB'); s = im.width / 1930; q, o, many, pre = (more + [None] * 4)[:4]
    if side is None: box = full = (20, a, 1910, b)
    elif side == B: box, full = (1012, 274 + a, 1872, 274 + b), (20, 160, 1910, 2164)
    else: x = 52 if side == L else 1012; box, full = (x, 274 + a, x + 860, 274 + b), (x, 274, x + 860, 2154)
    for name, r in ((str(n), box), (f'{n}-f', full)): c = im.crop([int(v * s) for v in r]); c.save(f'{H}/img/{name}.jpg', quality=86)
    c = dict(id=str(n), group=g, title=f'{n}  {title}', text=text, w=box[2] - box[0], h=box[3] - box[1], fw=full[2] - full[0])
    if q: c['ask'] = dict(q=q, o=o, many=bool(many))
    if pre: c['pre'] = 'yes'
    out.append(c)
s = open(f'{P}/../vote/page.html').read()
def r(a, b):
    global s; assert s.count(a) == 1, (s.count(a), a); s = s.replace(a, b)
r('/*CARDS*/[]', json.dumps(out, ensure_ascii=False, indent=1).replace('<', '\\u003c'))
r('<title>Ideen auswählen</title>', '<title>App verbessern: Abstimmung</title>'); r("KEY = 'ideen-v1'", "KEY = 'polish-v1'")
r('Abstimmseite für Entwürfe einer Musik-App.', 'Abstimmseite für 28 Verbesserungen an einer Musik-App.')
r('dann lese ich deine Antworten und baue daraus den gemeinsamen Entwurf.', 'dann lese ich deine Antworten und mache daraus den Plan für die Builds.')
r('Fehlt etwas? Was ist dir am wichtigsten?', 'Was sind deine drei wichtigsten Nummern? Fehlt etwas?')
r("i.src = $('img').src; i.style.width = Math.max(innerWidth, Math.min(c.w,", "i.src = 'img/' + c.id + '-f.jpg'; i.style.width = Math.max(innerWidth, Math.min(c.fw,")
r('Tippen vergrößert', 'Tippen zeigt das ganze Bild')
# what the owner already agreed to is picked; any answer of theirs is newer
r('> st.a[k].at) st.a[k] = s.a[k]; } show(); };', "> st.a[k].at) st.a[k] = s.a[k]; } for (const c of CARDS) if (c.pre && !st.a[c.id]) st.a[c.id] = { pick: c.pre, extra: [], note: '', at: 1 }; show(); };")
r('#pick{display:grid', '#title{white-space:pre-line}#pick{display:grid')
open(f'{H}/index.html', 'w').write(s); print(len(out), sum(os.path.getsize(f'{H}/img/{f}') for f in os.listdir(f'{H}/img')) >> 10, 'KB')
