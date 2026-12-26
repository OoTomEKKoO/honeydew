# Gestaltungsregeln (Maßstab: der Drum-Editor)

Vor jedem neuen Bild und jeder UI-Änderung lesen. Der Besitzer nennt den Drum-Editor „so gut gelungen“; alles andere sieht aus wie er.
(Stand 26.12., zweite Runde: Bilder `prototypes/midi/` 52–68, vom Besitzer freigegeben und gebaut.)

## Bauteile
1. **Platte:** graues, mattes Metall, von Rand zu Rand, leicht gerundete Ecken. Jede Leiste ist eine Platte. Nichts schwebt frei darüber. **Überall dasselbe Metall** mit feiner Körnung und Licht von oben; zwei Platten trennt nur eine dünne dunkle Fuge mit heller Unterkante (`gear::metal`, `gear::joint`).
2. **Mulde:** dunkle, flache Vertiefung in der Platte. **Jede Taste sitzt in einer Mulde**, zusammengehörige Tasten teilen sich eine.
3. **Taste:** in Ruhe nur Schrift oder Symbol in der Mulde. **Nur was an oder gewählt ist, ist erhaben und hat den Lichtstreifen.** Einzige Ausnahme: PLAY ist immer erhaben, sein Dreieck ist grün, ohne Schein. So schreit nicht alles gleich laut.
4. **Anzeige:** dunkles Feld für alles, was man sieht statt drückt (Lineal, Loop, Parts, Wellenform, Raster). Ohne Lichtverlauf, durch eine dunkle Fuge vom Raster getrennt.
5. **Knob:** Metallrand, Striche außen leuchten, Name oben, Wert unten.
6. **Farbe** nur für Werte, Licht und Spurfarbe. **Matte Farben überall** (16 Spurfarben `theme::MATTE`, auch REC und die Lichter). Kein Pastell, kein Neon, kein tiefes Schwarz, keine harten Kanten.
7. **Schrift:** Großbuchstaben für Tasten, nie überlappend. Name der Sache rechts auf der Platte in Spurfarbe.
8. **Feste Plätze** (Muskelgedächtnis): gleiche Aufgabe, gleiche Stelle in jedem Editor. Keine zweite Leiste, die von selbst aufklappt. Keine Funktion verlieren.

9. **Transportleiste bleibt fest unten.** Nur Spielflächen (Klaviatur, Pads) liegen darunter und schieben sie hoch. Editoren, Mixer, Rack und Browser setzen oben auf ihr auf.
10. **Rahmen:** Jeder Editor und das Rack haben einen dünnen, massiven Metallrahmen mit runden oberen Ecken und Lichtkante, unten schließt er bündig an die Transportleiste an. Nicht dick, nicht klobig. Der Rahmen oben ist zugleich der Griff zum Ziehen. **Rahmen und Block (auch zugeklappt) sind ein Stück Metall ohne Naht**; Loop, Lineal und Raster liegen darin wie in einem Fenster.
11. **Loop ist immer gelb** (Band, Griffe und das Wort LOOP), in jedem Bildschirm. An beiden Enden sitzt ein kleiner Griff mit Rillen, breit genug für den Finger; die Trefferfläche ist größer als das Bild.

12. **Schrank und Schublade:** Listen aus Ordnern oder Einstellungen stehen als Front in der Platte (`gear::front`), Zeilen durch Fugen getrennt, Symbole in einer kleinen Mulde. Lieblingsordner sind Schubladen mit Schild, Griffmulde und Farblämpchen.
13. **Griffe** sind Teil des Rahmens: am Clip zwei kaum sichtbare Verdickungen, Wiederholen als kleine Taste im Titel. In den Zeilen FADE und HITS sitzen Metallgriffe. Die Fingerfläche ist immer viel größer als das Bild.
14. **Genau arbeiten:** Griff 0,6 s still halten zoomt weich heran, 1 s nach dem Loslassen geht es zurück. Keine Lupe, kein schwebendes Fenster.
15. **Höhe:** Alle Editoren öffnen gleich hoch, die Klaviatur macht dafür Platz. Ein aufgeklappter Block schiebt den Editor nach oben, das Raster behält seine Größe. Am Zielpunkt rastet es leicht magnetisch mit Klick ein; beim Scrollen gibt es feine Ticks.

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
