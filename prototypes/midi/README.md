# Entwürfe: Piano Roll und Audio-Editor (25.12.)

Nur Bilder, nichts davon ist in der App. `python3 draw.py`, dann `node shoot.js`.

1. `1_piano_roll.png`: A = Block unter dem Raster wie im Drum-Editor (EDIT, VALUES, CREATE), B = großes Raster, Blatt nur bei Auswahl.
2. `2_audio_editor.png`: CLIP, WARP, SLICE mit Balken-Wellenform.
3. `3_quer.png`: beide im Querformat, links Raster, rechts Seitenteil.
4. `4_noten.png` (`draw2.py`): vier Looks für die Noten, weil der erste „zu spielzeugmäßig“ war.
5. `5_piano_roll.png` (`draw3.py`): matte Noten, echte schmale Klaviertasten in zwei Farbvarianten, Tonleiter nur über die Zeilen.
6. `6_tasten.png` (`draw4.py`): Tasten weiß/schwarz, jede genau so hoch wie ihre Zeile. A = Klavierform, B = volle Zeile.
7. `7_block.png` (`draw5.py`): der Block genau im Look des Drum-Editors, EDIT mit und ohne Loop-Zeile.
8. `8_generate.png`: GENERATE mit Kurve, acht Ideen auf einmal, Regeln als Blatt.

## Runde nach dem Handy-Test (26.12., `draw6.py`)
- `9_schlank.png`: Lineal und Loop in einem Streifen, Doppeltipp öffnet ohne Block, EDIT ohne Diagramm, GENERATE enger.
- `10_transport.png`: drei Vorschläge für die Transportleiste (A Punkte-Menü, B wischen, C passt sich an).
- `11_audio.png`: Audio-Editor mit Raster, Fades als Kurvenpunkten und Licht; Balken-Wellenform in der Timeline.
- `12_transport.png` (`draw7.py`): zweite Runde Transport. D = jede Taste wohnt, wo sie wirkt; E = eine Ansichts-Taste; F = Text-Reiter.
- `13_hochschieben.png`: ein geöffneter Block schiebt alles nach oben, das Raster bleibt gleich hoch.
- `14_generate.png` (`draw8.py`): GENERATE neu gedacht: Kurve im Raster, Klangfeld, Ideen-Karten, Regeln als Satz.
- `15_edit.png`: EDIT mit großen Wertefeldern oder vier großen Reglern; VALUES direkt im Raster.
- `16_gleiche_plaetze.png`, `17_piano_roll.png`, `18_audio.png` (`draw9.py`): ein Muster für Drums, Piano Roll und Audio, ohne GENERATE. Ein Handy pro Bild.
- `19_groove` bis `22_slice`, `23_playlist`, `24_quer_roll`, `25_quer_audio` (`draw10.py`): die übrigen Reiter im freigegebenen Muster, die Playlist mit Leiste D, Querformat.
- `26_lineal`, `27_playlist`, `28_piano_roll`, `29_groove` (`draw11.py`): Kopf ohne Geräte-Look, drei Lineale, dasselbe Lineal im Piano Roll, GROOVE nur mit heutigen Funktionen.
- `30_playlist`, `31_drums`, `32_piano_roll`, `33_audio` (`draw12.py`): alles aus den Bauteilen des Drum-Editors, Regeln in `DESIGN.md`. Kopfplatte, Parts, Loop, Lineal; Transportplatte mit drei Mulden.
- `34_regel` bis `39_playlist`, `41_doppeltipp` (`draw13.py`): Transport fest unten, Editoren im dünnen Metallrahmen darauf, Spielflächen darunter, mit Erklärungen. `40_vorher_nachher` nutzt einen Screenshot des Besitzers und liegt deshalb nicht im Repository.
- `42_loop_und_metall` bis `47_audio`, `43_deine_liste` (`draw14.py`): Loop immer gelb mit Griffen, Rahmen und Block ein Stück Metall, Audio ohne Fade-Knobs, Prüfliste aller Punkte.
- `48_rack_nah` bis `51_rack_zu` (`draw15.py`): das Rack im selben Metallgehäuse, echte Karten aus `target/preview` (auf Spurgrün umgefärbt), Transport fest darunter.

## Runde nach Build 2 (26.12., `draw22.py` bis `draw24.py`)
- `69_tasten.png`: eingeschaltete Tasten in vier Arten. `70_hoehen.png`: wo die Editoren einrasten. `71_wellen.png`: Wellenformen mit mehr Charakter. `72_parts.png`: Parts immer in ihrer Farbe.
- `73_wellen_fein.png`, `74_browser.png` (`draw25.py`): drei Feinheiten der Balken, Browser mit drei Schubladen. `75_mixer.png`, `76_tempo.png` (`draw26.py`): Mixer halb und ganz offen, Tempo-Menü als Platte von unten.
- `77_browser_neu.png`, `78_tempo_neu.png` (`draw27.py`): Startseite in drei Arten und Ordnerseite auf blankem Metall; Tempo-Menü ohne Lichteffekte in drei Arten.
- `79_fertig_browser_tempo.png`, `80_fertig_editoren.png` (`draw28.py`): die gewählten Arten fertig gezeichnet, letzte Bilder vor dem Bauen.
