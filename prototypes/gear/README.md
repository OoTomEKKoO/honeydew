# Ein Guss: Designsprache für Module (gezeichnet, nichts gebaut)
`node draw.js`; `gear.js` = Bauteile, `sting.js` = Sting als zwei Bausteine. `heute/` = echte Bilder der App.

**Auftrag (Besitzer):** nicht mehr Funktionen, sondern Kohärenz. Keine Tabs in Modulen, weniger Balken und Kontextwechsel, einheitliche Auswahlfenster statt Listen, ein Ort pro Aufgabe, Studio-Gear mit
Geschmack (kein Spielzeug, kein billiges 3D), fast alles auf einem Bildschirm. Handy zuerst, sauber auf DeX übertragbar, auch mit Maus. DECK abgelehnt, weil es keine Tiefe zulässt.

**Regeln des Entwurfs:** vier Zonen (Kopf, Glas, 2 bis 4 Hauptregler, ruhige Werte); Farbe nur für Werte; grau = unberührt; weißer Bogen = Modulation; kein Baustein höher als das Handy quer (636 von 860 Einheiten);
große Module = zwei Bausteine, hochkant untereinander, quer nebeneinander. EQ/Comp im Mixer sind dieselben Module wie im Rack.
**Offen:** Wertfelder sind nur rund 25 dp hoch, auf dem Handy prüfen (Vergrößern beim Anfassen).

## Abstimmung (28 Ideen)
- **Will ich:** 1, 2, 3, 4 (Kopf besser nutzen, aber ohne viel Scrollen bei großen Projekten), 6 (Symbole, Wet; Leiste unten war im Weg; Scrollen darf keine Regler verstellen), 7 (Oktave, z. B. Wischen auf dem ersten Pad),
  9 (auch Automation; keine Leiste, die dauernd Platz nimmt), 10 (mit dem vorhandenen SEQ-Panel zu EINEM Groove-Panel), 12 (unten Kanalzug mit EQ, Analyser nur wenn sichtbar, Sends mit +; nichts versteckt),
  15 (hochauflösend), 16 (Knob schöner; ein einheitliches Modulations- und Mapping-System fehlt), 21 (Idee ja, Optik war Spielzeug), 30 (nur weiße Tasten + Tonart zeigen).
- **Später:** 8 (zwei Ziehtasten hoch/runter und links/rechts; Kürzer/Länger am Raster, ohne Snap stufenlos per Ziehen), 17, 18 (Optik nicht), 20, 23.
- **Anders:** 14 (kollidiert mit Steuerung, kleine Skalierung), 19 (halbe Höhe ja; an den vorhandenen Browser anknüpfen, kein Herz), 27, 28 (kohärent, kein Funktionsverlust).
- **Nein:** 22 (Themes gibt es schon), 24, 25, 26, 29.
- **31:** Grundidee klasse, muss genau ausgearbeitet werden; Modulhöhe höchstens Handy quer.

## Runde 2 (`kits.js`, `draw2.js`, Bilder `kits_1` bis `kits_5`)
Antworten auf Runde 1: Look gut, aber Knobs wie beim DECK: **Striche außen, die Striche leuchten, kein durchgehender Ring**. Slider-/Knob-/Tasten-Baukasten noch nicht gut, mehrere unterschiedliche Philosophien gewünscht.
Sting auf einer Seite gut, aber keine FX-Regler verlieren und auch nur einen Teil neben der Timeline zeigen können. **Effekte höchstens ein Baustein: quer volle Höhe, halbe Breite, Timeline daneben.**
Drum-Regler dauerhaft unten für die gewählte Reihe ist gut, aber ohne Parameterverlust und mit besserer Platznutzung.
Vorschlag: Baukästen A Riffel, B Anzeige, C Metall, D Satin (mischbar); Sting = drei Bausteine SEQ, SOUND, FX; Drums = Raster, Werte pro Schlag, Reihen-Karte (alle Regler aus `src/ui/drums.rs` `page_specs`), Groove (alle aus `step_seq/strip.rs` `GROUPS` plus SWING), Pads statt Tasten.
Offen: Mixer-Frage (EQ als gleiches Modul) hat er nicht beantwortet.

## Runde 3 (`parts.js` geteilte Teile, `draw3.js`, Bilder `system_1` bis `system_5`)
Antworten auf Runde 2: Knob-Richtung A gut, aber **Zacken wirken unecht**; **Slider A**; **Tasten C (Metall)**; Drums gut, aber erschlagend, SAMPLE und GROOVE nie gleichzeitig, Werte-Lane wirkt wie ein Fremdkörper. Sting zu voll und wieder wie Tabs.
**Seine Regeln für das System:** jeder Baustein so hoch wie das Handy quer; komplexe Module hochkant doppelt so hoch; **Hauptteil immer sichtbar, darunter ein zweiter Teil per Tab (SOUND oder FX)**; Rack und Editoren rasten in gute Zustände ein statt stufenlos, ohne zu haken und ohne neue Buttons oder Leisten.
Vorschlag: Bilder sind die Auswahl (OSC, ENVELOPE, FILTER, LFO bzw. FX 1 bis 4), Hauptknobs ziehen nie um; gewählte Drum-Reihe geht auf und zeigt die Werte in den Schlägen; Rack mit drei Plätzen SONG, HALB, VOLL; Modul-Leiste ist Griff und Navigation; zwei Finger scrollen überall; Zusammenziehen = Überblick.
Regler je Bild: ENVELOPE = Attack, Curve, Accent, Gate, Smack, >Wave, >Pitch; FILTER = Key Track, Wobble; LFO = Shape, Sync, Polar, Rate, Depth, MAP.

## Runde 4 (`parts3.js`, `draw4.js`, Bilder `ton_1` bis `ton_5`)
Antworten auf Runde 3: **Knob 1 Metallrand beschlossen. Rack mit drei Plätzen gut.** Sting: Notenfeld, Noten und ACC/SLD/TIE **wie im ersten Entwurf** (`sting.js`); Tasten noch nicht gut; Vorschau kleiner, schöner und im SOUND-Teil live (Welle, Hüllkurve, Filter folgen den Reglern), bei FX genügt ein festes Bild je Modus.
Drums: SAMPLE/GROOVE gut, **Reihe nicht aufklappen**, Werte (VEL, PAN, ...) als dritter Tab. **Farbeinsatz gefällt noch nicht.**
Vorschlag: vier Farbregeln (A Funktion, B ruhige Spurfarbe, C neutral mit Akzent, D Kupfer und Eis), drei Tasten (1 Schrift leuchtet, 2 Schiene, 3 Licht am Rand), VALUES in den Spalten des Rasters.

## Runde 5: „So bauen“ (Freigabe)
**A Farbe ist Funktion, Tasten 2 Schiene, Knob 1 Metallrand, Drums passen (später bauen).** Erster Testbuild: Sting im neuen Look und einrastendes Rack.
Auflagen für den Sequenzer: Oktavsprünge müssen sichtbar bleiben, auch wenn sie über das Bild hinausgehen; Notenlängen variabel und flüssig ziehbar (Tie wie im echten Sting heute, nicht schlechter); **Schriften dürfen nie überlappen**.
