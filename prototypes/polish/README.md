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
