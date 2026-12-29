# Gestaltungsregeln (Maßstab: der Drum-Editor)

Vor jedem neuen Bild und jeder UI-Änderung lesen. Der Besitzer nennt den Drum-Editor „so gut gelungen“; alles andere sieht aus wie er.
(Stand 26.12., vierte Runde: Bilder `prototypes/midi/` 88–93, vom Besitzer freigegeben und gebaut. „**Gehäuse-Theme**“ nennt der Besitzer dieses Design; sagt er das zu einem Bildschirm, wirkt der wie ein Fremdkörper und muss angepasst werden.)

## Bauteile
1. **Platte:** graues, mattes Metall, von Rand zu Rand, leicht gerundete Ecken. Jede Leiste ist eine Platte. Nichts schwebt frei darüber. **Überall dasselbe Metall** mit feiner Körnung und Licht von oben; zwei Platten trennt nur eine dünne dunkle Fuge mit heller Unterkante (`gear::metal`, `gear::joint`).
2. **Mulde:** dunkle, flache Vertiefung in der Platte. **Jede Taste sitzt in einer Mulde**, zusammengehörige Tasten teilen sich eine.
3. **Taste:** in Ruhe nur Schrift oder Symbol in der Mulde. **Nur was an oder gewählt ist, ist erhaben: eine hellere Metallkappe, deren Schrift oder Symbol von hinten in der Spur- oder Zustandsfarbe leuchtet** (`gear::raised`, `gear::key_ink`). **Kein Strich, kein Streifen, kein Schein drumherum.** Einzige Ausnahme: PLAY ist immer erhaben, sein Dreieck ist grün, ohne Schein. So schreit nicht alles gleich laut.
4. **Anzeige:** dunkles Feld für alles, was man sieht statt drückt (Lineal, Loop, Parts, Wellenform, Raster). Ohne Lichtverlauf, durch eine dunkle Fuge vom Raster getrennt. **Wellenformen** sind feine Balken in **einer** Farbe und **einer** Helligkeit, mit echtem Ausschlag nach oben und unten (`gear::wave_bar`). Unterschiede zeigt nur die Form.
5. **Knob:** Metallrand, Striche außen leuchten, Name oben, Wert unten.
6. **Farbe** nur für Werte, Licht und Spurfarbe. **Eine Palette mit 16 Farben für die ganze App** (`theme::Tint`): Spuren, Clips, Parts, Mixer, Module, jede Farbauswahl. Drums haben zusätzlich helle und dunkle Töne davon. Nie feste Farben in den Code schreiben: `gear::tint(cx, …)` oder `gear::hue(…)`, Auswahl immer mit `gear::swatches`. Das Theme bestimmt, in welcher Palette alles steht (MATT, WARM, COOL, SOFT, DEEP, NEON), **nie zwei gemischt**. Normal ist MATT: kein Pastell, kein Neon, kein tiefes Schwarz, keine harten Kanten.
7. **Schrift:** Großbuchstaben für Tasten, nie überlappend. Name der Sache rechts auf der Platte in Spurfarbe.
8. **Feste Plätze** (Muskelgedächtnis): gleiche Aufgabe, gleiche Stelle in jedem Editor. Keine zweite Leiste, die von selbst aufklappt. Keine Funktion verlieren.

9. **Transportleiste bleibt fest unten.** Nur Spielflächen (Klaviatur, Pads) liegen darunter und schieben sie hoch. Editoren, Mixer, Rack und Browser setzen oben auf ihr auf.
10. **Rahmen:** Jeder Editor und das Rack haben einen dünnen, massiven Metallrahmen mit runden oberen Ecken und Lichtkante, unten schließt er bündig an die Transportleiste an. Nicht dick, nicht klobig. Der Rahmen oben ist zugleich der Griff zum Ziehen. **Rahmen und Block (auch zugeklappt) sind ein Stück Metall ohne Naht**; Loop, Lineal und Raster liegen darin wie in einem Fenster.
11. **Loop ist immer gelb** (Band, Griffe und das Wort LOOP), in jedem Bildschirm. An beiden Enden sitzt ein kleiner Griff mit Rillen, breit genug für den Finger; die Trefferfläche ist größer als das Bild.

12. **Schrank und Schublade:** Listen aus Ordnern oder Einstellungen stehen als Front in der Platte (`gear::front`), Zeilen durch Fugen getrennt, Symbole in einer kleinen Mulde. Die Startseite des Browsers hat drei Schubladen nebeneinander (FACTORY, MY SAMPLES, RECORDINGS), darunter die Favoriten als Zeilen. Dunkel ist eine Liste nur hinter der Wellenform, nicht als Ganzes. **Der Player steht fest am unteren Rand** als eigene Platte mit runder Kante und dezentem Schatten; die Liste ruht immer auf ganzen Zeilen.
13. **Griffe** sind Teil des Rahmens: am Clip zwei kaum sichtbare Verdickungen, Wiederholen als kleine Taste im Titel. In den Zeilen FADE und HITS sitzen Metallgriffe. Die Fingerfläche ist immer viel größer als das Bild.
14. **Genau arbeiten:** Griff 0,6 s still halten zoomt weich heran, kurz (0,3 s) nach dem Loslassen geht es zurück. Keine Lupe, kein schwebendes Fenster.
15. **Eine Höhe:** Alles öffnet genau **ein Modul hoch** (`split::ONE_U`, 15,85 U): Rack, Editoren, Mixer, Browser. Nur der Drum-Editor öffnet so hoch wie seine Spuren. Die Klaviatur macht dafür Platz, ein aufgeklappter Block schiebt den Editor nach oben. Zwei Module (`TWO_U`, 29,55 U) und ganz sind nur leichte Einrastpunkte beim Höherziehen (`split::places`, `pull_by`), nie die Höhe beim Öffnen. **Beim Kleinerziehen wird nur Liste oder Raster kürzer**, Player und Leisten bleiben unten stehen, nichts schiebt sich übereinander.
16. **Parts** sind mattes Beschriftungsband mit dunkler Schrift; der Name bleibt am linken Rand stehen, solange der Part im Bild ist.
17. **Schließen:** Jedes Fenster sinkt **als ein Stück** hinter die Transportleiste (`Split::housed`, `src/ui/leaving.rs`), nichts verschwindet auf den letzten Millimetern.
18. **Lichteffekte sparsam:** Nur was es an echter Hardware gibt. Lieber keiner als ein unechter.
19. **Mixer** steht im selben Gehäuse wie die Editoren: halb offen über dem Song, ganz hochgezogen zeigt er zusätzlich die Rack-Module. MASTER steht links fest.
20. **Kleine Menüs** (Tempo) sind Platten, die hinter der Transportleiste hochkommen; der Song wird dabei nicht abgedunkelt.
21. **Symbole:** Jedes Modul hat ein eigenes Symbol in der Farbe seiner Art (`rack/glyph.rs`): Rack, Mixer, Modul-Auswahl. Modul aus = Symbol grau.
22. **Menüs (Build 5):** Alles, was von unten kommt, ist eine Metallplatte mit feinem Rahmen und dunklem Griffschlitz in der Mitte. Tasten sind Metallkappen in einer dunklen Mulde (`gear::seated` in `gear::glass`), leere Plätze schließt eine Blindplatte; Gewähltes leuchtet und hat ein Lämpchen (`gear::lamp`). Kleine Menüs am Clip oder an Noten sind dieselbe Bauart im Kleinen (`gear::pod`). **Löschtasten haben überall rote Schrift** (`PopupItem::red`, `sheet::deletes`). Der gewählte Clip hat einen Metallrahmen direkt an seiner Kante (`gear::rim`).
23. **Pegel** sind überall kleine Lampen (`gear::lamps`), Fader haben überall die Metallkappe des Mixers, auch quer im Spurkopf.
24. **Arbeitsfläche im Gehäuse:** Der Rahmen läuft rundherum und geht oben in den Kopf über (`housing::field`), keine Fuge, die im Metall endet.
22. **Themes:** Massive Themes bestehen aus einem `theme::look::Look` (Metall, Glas, Licht, Kappen, Kanten, Palette). Alles wird über `gear` gezeichnet, dann passt es in jedem Theme. Auf Metall schreiben mit `gear::engraved`, im Glas mit `gear::ink`. Auf hellem Metall dreht `src/ui/contrast.rs` Schrift und Zeichen selbst ins Dunkle. Neue Bildschirme immer in einem dunklen **und** einem hellen Theme ansehen (Graphite, Silver Deck).
23. **Kein Schatten an Scrollkanten:** Was scrollt, fährt sauber unter eine Gehäusekante.

- **Tasten, die etwas auslösen** (SAVE, DELETE, EDIT …): immer eine Metallkappe in einer dunklen Mulde (`settings_tab::text_key`), mehrere nebeneinander teilen sich eine Mulde (`key_row`). Nie nur ein Umriss, nie nur ein Wort im Glas; flache Wörter im Glas gibt es nur bei Umschaltern, von denen eine Kappe leuchtet.
- **Schriften:** vier zur Wahl (`src/fonts.rs`), modern und technisch, keine Serifen. Neue Schriften müssen so breit laufen wie die erste, sonst passen Beschriftungen nicht (Test in `fonts.rs`).
- **Farbe eines Sample-Typs:** überall dieselbe (`modules_browser::tag_color`): Liste, Player, Blatt „Sample type“, neue Spur.

- **Reihen über einer Timeline (Build 8):** PARTS und LOOP sind Rinnen in einer durchgehenden Metallplatte (`gear::milled_row`), ihre Namen darauf gedruckt, kein eigenes Feld, das wie eine Taste aussieht. Der Playhead endet oben in einem schmalen Metallgriff (`timeline::paint_grip`).
- **Automation:** Punkte nur im Editor, als flache Metallscheiben (`gear::grip`), gewählt in Spurfarbe; Linien fein, darunter feine Balken. Die Skala links ist dunkel, ihre Striche stehen auf einer Metallkante.
- **Gruppen:** Das Metall des Gruppenkopfs läuft als Rahmen neben und unter den Spuren der Gruppe weiter, mit einer feinen Linie in Gruppenfarbe. Kein zweiter Farbbalken.
- **Wiederholtes** (Spurlänge, Loop im Drum-Raster) liegt versenkt und dunkler, das Ende markiert ein Metallpfosten.
- **Plattenkanten**, unter die etwas fährt oder auf die etwas folgt: `gear::shelf`.

## Tasten an und aus, MOD-Leiste (Besitzer, 28.12., gilt vor Regel 3)

- **Aus = Metallkappe, an = dunkle Mulde mit farbiger Schrift** (`Keys::Inverted`, Standard). Die anderen Arten stehen im Theme-Editor. Immer über `gear::key_cap` + `gear::key_ink` zeichnen, nie selbst.
- **MOD-Leiste** (`ui/mod_bar.rs`): eine Platte zwischen Rack und Transport. Jede Quelle ist eine Taste mit kleinem Fenster. Zettel stehen auf der Leiste. Jede Quellenart hat ihre feste Farbe (`mod_bar::color`), auch am Ring des Knobs.

## Aufbau von oben nach unten
Kopfplatte → Parts (schmal) → Loop (schmal) → Lineal (schmal) → Raster → Editor (wenn offen) → Transportplatte → Klaviatur oder Pads (wenn offen).
Editor: Loop → Lineal → Raster → Block (Reiterzeile, Knobs, eine Tastenreihe).

## Plätze
| Wo | Was |
|---|---|
| Kopfplatte links | Magnet mit Rasterwert (Tipp = an/aus, Halten = Wert), + TRACK |
| Kopfplatte Mitte | BPM (Tipp = Tempo-Menü) und Songname in einer Anzeige |
| Kopfplatte rechts | AUTO, MAP, KEYS (Tipp = Klaviatur zeigen/verstecken, Halten = Einstellungen; ersetzt HIDE), Menü |
| Transportplatte | MIXER SAMPLES SONG EDITOR RACK, REWIND PLAY REC, UNDO REDO |
| Editor, links neben Loop und Lineal | Magnet mit Rasterwert des Clips |
| Reiterzeile des Blocks, rechts | Name (im Audio-Editor MODE), Clip allein anhören (**S**), Editor schließen |
| Rack-Kopf (Teil des Rahmens, oben) | Modulnamen und + in einer Mulde, Spurname mittig zwischen den Mulden, Menü, Schließen; Module darunter im Fenster mit schmaler Fuge |
| Block, Reiter | 1 Klang, 2 Timing, 3 Einzelheiten |
| Block, Knobs | Lautstärke, Pan, Pitch, Länge/Tempo, Shift, Hold/Human (Audio: Fades in der Zeile FADE unter dem Lineal, Marker in der Zeile HITS) |

## Felder, die eine Liste öffnen (Besitzer, 27.12.)

Überall gleich: `gear::trough` (dunkle Mulde, nach innen eingelassen, siehe unten) und rechts `gear::list_sign` (drei Striche in Spurfarbe) statt eines Pfeils. Felder, die beim Tippen nur weiterschalten, bleiben Tasten ohne Zeichen. In Modulen zeichnet das `widgets/pick.rs` (`pick::pick`): kleiner Name oben, Wahl darunter, Zeichen rechts.

## Bilder im Modul (Besitzer, 29.12.)

- Ein Modul ist **genau ein Block hoch** (`panels::BLOCK`), auch die Modulatorfenster. Mehr Inhalt = Reiter, nie mehr Höhe.
- Die Wirkung eines Knobs zeigt sich **im Klang oder direkt an der Wellenform**. Kein Vorschaufenster, kein erfundenes Bild. Ausnahme, wo es wirklich nützt (Envelope): dann **exakt maßstäblich**.
- Samples als Balken, Körner als leuchtende Balken in der Welle, Wavetables als Linien-Landschaft (Balken dort verworfen).

## Kanten: Fenster und Mulden nach innen, gewählte Tasten nach außen (Besitzer, 27.12.)

- Jedes Fenster und jede Mulde ist **in die Platte eingelassen, nie aufgesetzt**: das Metall fällt zur Mulde hin ab, oben im Schatten, unten ein Hauch Licht, im Ton des Moduls oder Themes. Alles läuft über `gear::glass` und `gear::trough`; ein Fenster mit eigenem Hintergrund nimmt `gear::sunk_hole` und `gear::sunk_rim`.
- Die Stärke ist fest (Tiefe 3) und bei kleinen Mulden etwas geringer. Sehr schmale Streifen (Pegellampen) haben keine Kante.
- Die Fenster des Gehäuses (Rack, Editoren, Mixer, Browser) haben dieselbe Innenkante (`gear::well`).
- Die gewählte Taste (`gear::raised`) **sitzt leicht vertieft in ihrer Mulde**: ringsum eine dunkle Fuge, oben der Schatten der Muldenkante, nie weit herausstehend. Bei `SOFT` gerundet, bei `DOUBLE` mit einer einzelnen gefrästen Schräge, nie doppelt.
- Auch Pegellampen und schmale Schlitze sind weich eingelassen.
- **Knobs und Slider** (Theme-Editor, je drei Varianten, einzeln wählbar): Knob `SMOOTH/SEATED/KNURLED`, Lichter um den Knob `FINE LINES/LIGHT RING/SEGMENTS`, Slider-Kopf `SCOOPED/RIBBED/BEVELLED`, Slider-Bahn `FINE LINES/LIGHT BAR/SEGMENTS`. Voreinstellung: glatt, feine Striche, Griffmulde. Alle Varianten bleiben im selben Platz (Lichter höchstens 0,5 des Durchmessers), damit nie etwas überlappt. Licht auf hellem Metall leuchtet immer aus einem dunklen Schlitz. Keine Leuchtpunkte, kein Kopf mit Lichtfenster, keine dicken Striche.
- **Die Vorschau im Theme-Editor zeigt alles, was man dort ändern kann** (`theme_picture.rs`): Neues im Editor dort ergänzen.
- **Rundungen sind immer glatt**, nie kantig oder stufig: Flächen nur über `gear::slab` zeichnen, das über den letzten Pixel weich ausläuft.
- Im Theme-Editor wählbar (`RIM OF WINDOWS AND KEYS`): `SOFT` weich eingedrückt oder `DOUBLE` mit einer Stufe. In engen Reihen dürfen sich die Stufen nie berühren.
