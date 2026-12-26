# Nächster Build: Drum-Editor, Pads, Querformat, Neue Spur, Song-Teile (Entwurf, noch nicht gebaut)
`python3 draw.py && node shoot.js` schreibt die PNGs. Hintergründe in `img/` sind echte Bilder der App.
- **Entschieden (25.12.):** alles in eine APK; Pads passen sich an (bis 8 groß, bis 16 in zwei Reihen, darüber wischen); Griff der Schublade bleibt schlicht, nur größere Greiffläche; Clip-Leuchten bleibt, Lichtschweif dezenter; 4-Takt-Wechsel unverändert (keine Richtung gewählt).
- `1_hochkant.png`: Raster zeigt einen Takt in voller Breite, Feldhöhe = Anschlag, Vierer-Gruppen heller, Spalte am Playhead leuchtet; Song-Teile als Felder.
- `2_quer.png`: Raster links in voller Höhe, rechts Reiter PADS/SAMPLE/GROOVE/VALUES. Knobs behalten ihre Größe (im Bild etwas kleiner, der Platz reicht).
- `3_menue_details.png`: Neue-Spur-Menü, Song-Teile verschieben, Block klappt in Stufen zu, Greiffläche, runde Ecken, Loop-Rand.
- Dazu ohne Bild: leerer Clip öffnet groß, Haptik beim Drücken, Schublade schließt flüssig, Editor klappt nicht zu, wenn die angetippte Spur keinen aktuellen Clip hat.
- **Antworten Runde 1 (25.12.):** Querformat „So bauen“; Song-Teile verschieben **nur den Teil**, Clips bleiben liegen; Loop-Rand soll direkt am Track-Kopf abschließen (kein Abstand, nur kein Überlappen); zu Menü und übrigen Details kein Einwand. **Farbschema und Steps des Drum-Sequencers „zu verspielt und komikhaft“.**
- `4_raster.png` (`draw2.py`): Runde 2, drei ernstere Varianten: A Metall, B nur Spurfarbe, C gedämpfte Farben. Wartet auf die Wahl.
- **Antworten Runde 2:** A, B, C abgelehnt; der heutige Stand ist „schon ganz gut“, nur nicht comichaft; drei neue Ideen gewünscht. Loop-Rand freigegeben. Der Build ist freigegeben („so bauen“), sobald das Raster gewählt ist.
- `5_raster.png` (`draw3.py`): Runde 3, nah am heutigen Raster: D verfeinert, E Lampe hinter Rauchglas, F wie die Clips im Song. Wartet auf die Wahl.
- **Gewählt (25.12.): Raster D und Pads D, „so bauen“.** Der Build läuft.
