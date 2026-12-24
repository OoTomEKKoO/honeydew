# Kleine Verbesserungen an der App, wie sie ist (kein Umbau) – VORSCHLAG, nichts gebaut
Auftrag des Besitzers (23.12.): die aktuelle App ansehen und herausfinden, wo sie in Optik, Workflow und Bedienung stark gewinnen kann, ohne Komplettumbau.
`draw.js` zeichnet nur die Änderung über echte Bilder der App (`heute/`). Die Bilder macht `survey.rs`: nach `src/app/tests/` kopieren, `mod survey;` in
`src/app.rs` eintragen, `picture` in `audio_tools.rs` `pub(super)` machen, danach wieder entfernen. Wichtig: `half_open` an, sonst zeigt der Test Editoren in voller Höhe.

1. **Drums:** Raster passt beim Öffnen einen Takt ein (`step_seq`: `NEW_BEAT_U` 3 → passend, `PITCH_MIN`); bis zu acht Klänge als große Pads statt Waben (`ui/drums.rs`).
2. **Neue Spur:** Plus-Menü mit Tasten statt 21 Textzeilen (`add_channel_menu.rs`).
3. **Leerer Clip:** öffnet groß (`piano_roll::fit_view` kann nur Clips mit Noten; ein Takt, etwa 18 Reihen).
4. **Rack:** bunter Balken wechselt die Spur (heute schließen, antippen, öffnen).
5. **Leiste:** Play und Undo oben, Ansichten mit Namen unten, Seltenes hinter MORE.

Kleine Ecke: Der Editor klappt zu, wenn die angetippte Spur keinen ausgewählten Clip hat (`app.rs`, `current_clip`); besser den ersten Clip nehmen.

## Runde 2 (24.12.): `more.js`, zehn weitere Ideen
Antwort des Besitzers zu Runde 1: **1 bis 4 gut**, 5 nur, wenn **kein Knopf verschwindet** (die Pfeile hat er absichtlich gewollt); er will deutlich mehr Politur und Kreatives.
6 Rack im unteren Bereich (NOTES | SOUND), 7 Melodie-Pads (fünfte Tastatur), 8 große Tasten für gewählte Noten, 9 KEEP (ohne REC Gespieltes behalten),
10 Drum-Reihe mit Bildern füllen, 11 Kopie mit Variation, 12 Mixer mit Pegeln und Modulen, 13 Zuletzt benutzt und Probehören, 14 Spurköpfe mit Name/M/S/Pegel,
15 Leiste mit allen Knöpfen, nur beschriftet (ersetzt 5).

## Runde 3 (24.12.): `round3.js`
Antwort zu Runde 2: **11 und 13 gestrichen**; 6 nicht unten (Module brauchen Platz), aber das Rack braucht Modernisierung; 8 Pfeile ganz rechts und ziehbar; 10 hat zu wenig Variation;
12 nicht perfekt; 14 Optik gut, aber der aufgeklappte Kopf verschiebt die Timeline zu sehr (gemessen: 8,25 bis 9,75 von 20 U = 41 bis 49 %). Kein Einwand zu 7, 9, 15. Wunsch: viel mehr, einheitlich, modern, Reibung weg.
Neu gezeichnet: 6 Rack mit Kette, voller Breite, zugeklappten Modulen mit Hauptreglern; 8 Schiebekreuz; 10 Schläge/Drehen/Betonung/Locker (171 Rhythmen pro Takt); 12 Mixer mit Pegel im Regler und
Details der gewählten Spur; 14 schmaler Kopf, M/S/R nur an der gewählten Spur. Neu: 16 CONTROL = letzter Regler, 17 Songs als Karten, 18 Projekt-Seite, 19 Samples als halbe Seite, 20 Undo mit Verlauf, 21 ein Stil für alles.
Knöpfe dürfen nirgends verschwinden (≡, Schließen, Unsolo usw. bleiben).

## Runde 4: `round4.js` (Wunsch: "noch weitere"; Runde 3 ist noch nicht beantwortet)
22 drei Farbstimmungen (Graphit, Kupfer, Nachtblau), 23 Noten mit Namen und Kraft, 24 Anschlag malen, 25 Presets zum Wischen, 26 Aufnahme-Ansicht mit Versuchen, 27 leerer Song mit Einstieg,
28 Einstellungen als Kacheln mit Suche, 29 Clip mal 2/4/8/bis Ende, 30 Tastatur mit Tonart und Akkord, 31 Querformat nebeneinander (alle Leistenknöpfe bleiben, auch die Pfeile).
Schon vorhanden und deshalb nicht vorgeschlagen: Geisternoten, Tap-Tempo, Song-Teile, Vorlagen, Wertblase am Regler, Haptik.
Gemeinsame Zeichenteile liegen in `lib.js`. Das Querformat-Vorher stammt aus einem älteren Testbild mit kleiner Tastaturfläche.

## Abstimmung (`vote/`, `python3 vote/build.py`)
Seite „App verbessern: Abstimmung“, Artefakt `2f6df103-c50a-4ad2-8a4a-b82878b3fecc`: 28 Karten (ohne 11 und 13; 5 ist durch 15 ersetzt; 1 bis 4 vorausgewählt). Schreibt der Besitzer „fertig“,
mit `db_list`, Sammlung `answers`, lesen: Kennung = Nummer der Idee, `pick` (yes, later, other, no), `extra`, `note`; `_free` = Freitext.
