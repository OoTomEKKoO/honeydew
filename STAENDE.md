# Rücksprung-Punkte (bekannte gute Stände)

Jeder Eintrag ist ein Commit im Verlauf von `claude/exciting-johnson-fcsrtx`, von dem eine APK gebaut wurde und der sich auf dem Handy
des Besitzers bewährt hat (oder getestet wurde). Der Branch wird nie überschrieben (kein Force-Push), alle Commits bleiben erhalten.
Git-Tags lassen sich aus der Cloud-Sitzung nicht auf GitHub setzen (der Proxy erlaubt es nicht), deshalb steht der Commit hier.

## So kommt man zurück

Sag Claude: **„Geh zurück auf Stand `<Commit>`"**. Das passiert ohne Verlust: Claude legt einen neuen Commit an, der den Zustand
des alten Standes wiederherstellt (`git revert`), der Verlauf bleibt vollständig. Danach lässt sich jederzeit wieder nach vorn gehen.
Die APK eines alten Standes lässt sich auch ohne Zurücksetzen neu bauen: GitHub, Actions, „Android debug APK", „Run workflow", im Feld
`ref` den Commit eintragen.

## ★ SOUND-REFERENZ: `2bc7d7e` (31.12.)

**Der wichtigste Rücksprungpunkt für den Klang.** Vom Besitzer ausdrücklich als „extrem guter“ Stand markiert: „tausend mal besser“, GRANULAR „unfassbar viel besser, genau
richtig was ich wollte“, SPECTRAL „wirklich gut“, FM „wirklich sauber“. **Der Klang darf dahinter nicht zurückfallen.**
- **Gilt für:** Wavetable Osc mit FM, Filter One, Sampler (GRANULAR, SPECTRAL, CYCLES), Envelopes und MSEG. Nicht gut waren dort: OTT, DROPS, RING, SPACE, die eingebauten FM-Wavetables.
- **Zurück:** „Geh zurück auf die Sound-Referenz“ genügt. Nur den Klang zurückholen (`crates/audio` und `src/audio_engine` von dort) geht auch, dann bleiben neue Bilder und Bedienung.
- **APK:** Actions-Lauf 52878799323 (Datei bis 30.01.2027, danach mit `ref` = `2bc7d7e` neu bauen).
- **Vor jeder Klang-Änderung:** Hörprobe gegen diesen Stand, und die Klang-Wächter (Tests, kommen als Erstes im nächsten Build) müssen grün bleiben.

## Die Stände (neuester oben)

| Commit | Datum | Was funktioniert | Build |
|---|---|---|---|
| `2bc7d7e` | 31.12. | **Klang-Build, Referenz für FM und Wavetable Osc:** „tausend mal besser“, FM klingt „so, wie ich mir das vorgestellt habe“ (Besitzer). Bei Klangproblemen hierher vergleichen | Lauf 52878799323 |
| `32fc07b` | 29.12. | **Sampler-Build:** neuer Sampler mit SAMPLE, SLICE, GRAINS, CYCLES, SPECTRAL und FORM, Modulatoren und Wavetable Osc neu; vom Besitzer getestet („schon mal deutlich besser“), Liste der Korrekturen in `FORK_STATUS.md` | Lauf 52433017027 |
| `f613b11` | 28.12. | **Gehäuse-Build 9:** Tasten versenkt, MOD-Leiste, FLIP, CAPTURE, ROUNDS, AUTO-Modi, Slices ziehen; vom Besitzer getestet, danach Build 10 beauftragt | Lauf 52294854684 |
| `54b81f0` | 27.12. | **Gehäuse-Build 8:** gefräste Reihen, Gruppen-Rahmen, CUT-Reihe, Swing je Zeile; vom Besitzer getestet, danach Build 9 beauftragt | Lauf 52188795796 |
| `a7285fe` | 27.12. | **Gehäuse-Build 7:** eingelassene Kanten, Tasten in der Mulde, Theme-Editor mit Formen, neue Schriften, PROJECT und SONGS neu; vom Besitzer getestet | Lauf 52150131945 |
| `ffb225d` | 27.12. | **Gehäuse-Build 6:** Playhead und Pads aus Metall, Menüs im Gehäuse, Klaviatur im Gehäuse | Lauf 52114740310 |
| `8965ab8` | 27.12. | **Gehäuse-Build 5:** Menüs von unten als Metallplatten, Metallrahmen am Clip; vom Besitzer getestet | Lauf 52075541143 |
| `0f0b056` | 27.12. | **Gehäuse-Build 4:** eine Öffnungshöhe, zwölf Themes mit Theme-Editor, eine Palette, Modul-Symbole, neuer Browser; vom Besitzer getestet („echt sehr gelungen“) | Lauf 52020436318 |
| `f006081` | 26.12. | **Gehäuse-Build 3:** ein Metall überall, Tasten von hinten beleuchtet, feine Wellen, Mixer im Gehäuse, Tempo-Platte, neuer Sample-Browser. Vom Besitzer: „flüssig und stabil“ | Actions-Lauf 51993990517 |
| `bc4b6b1` | 26.12. | **Gehäuse-Build 2**: ein Metall überall, matte Farben, Fades/WARP/SLICE neu, Lieblingsordner, Settings-Schränke; vom Besitzer getestet („flüssig und stabil“) | Lauf 51953841722 |
| `bb307bf` | 26.12. | **Gehäuse-Build**: Kopfplatte, fester Transport, Editoren und Rack im Metallrahmen; vom Besitzer getestet (Rahmen und Rack gelobt; bekannte Schwächen: Editoren öffnen im Vollbild, Transport zittert beim Hochziehen) | Lauf 51923236863 |
| `889aa18` | 25.12. | **Korrektur-Build**: Listen als Blätter von unten, Balken-Wellenform mit Schweif, Einrasten der Höhe, Tasten am Rand; vom Besitzer getestet („alles gut soweit“) | Lauf 51834001090 |
| `bbec8a7` | 25.12. | **Menüs und Browser**: neuer Sound-Browser, Einstellungen, Blätter von unten, leuchtende Drum-Wellenform; vom Besitzer getestet („flüssig und stabil“; Querformat des Drum-Editors fehlt hier noch) | Lauf 51791154444 |
| `6ca9be3` | 25.12. | **Feinschliff und Querformat**: Song-Teile, Drum-Editor im Querformat, neue Pads und Steps, Neue-Spur-Blatt; vom Besitzer getestet | Lauf 51769736378 |
| `33a3447` | 25.12. | **Großer Build**: neue Playlist, Transport mit Schublade, Drum-Hüllkurve mit CURVE, neuer Snake; vom Besitzer getestet | Lauf 51751439341 |
| `ac763a4` | 24.12. | **Neuer Sting im Studio-Look + Rack zum Einrasten (Hochformat)**, vom Besitzer gelobt | Lauf 51569788668 |
| `e3e09bd` | 23.12. | **EXPERIMENT, nicht bewährt:** DECK Build 1 (Regler, Schritte, Pads im Hochformat), nur zum Wiederfinden | Lauf 51436985010 |
| `0b7cf3c` | 23.12. | **Normale App vor dem DECK-Experiment** (Warp und Slice im Audio-Editor); auf Wunsch des Besitzers wiederhergestellt | Lauf 51155777609 |
| `ae807c6` | 19.12. | **Sting-Abschluss (Cleanup-Build):** weißer LFO-Ring etwas weiter vom Knob, UNI zeigt echte Einseitig-Spanne | Lauf 50460018888 |
| `4d61bc5` | 18.12. | **Sting 10:** Kreativ entfernt, Drive LP/HP als zwei Knobs (je 0 % außen), alle FX-Knobs und WAVE als LFO-Ziele, Raten-Wechsel-Fix, SOUND/FX eingeklappt auf SEQ-Höhe mit Makro-Knobs, EXPAND-Kachel wie der Würfel, LENGTH Rate links, abgerundete Slider | Lauf 50370864963 |
| `7b58325` | 17.12. | Sting: stapelbare FX-Plätze, Drive-Band, PAT/SEED nach unten scrubben | Lauf 50342725003 |
| `5df93f9` | 12.12. | **Cleanup-Build:** vier neue Themes (Session Gray, Console Blue, Rack Green, Dark), Doppeltipp auf Navigator-Pille, Automation-Ansicht im MIDI-Clip entfernt | Lauf 48944727980 |
| `210a576` | 12.12. | **Letzter großer Build:** kein Knob-Sprung, Haptik in Timeline/Browser, Bogen-Knobs überall plus Legacy-Schalter, Settings eingeklappt | Lauf 48892888018 |
| `e712714` | 11.12. | Automation: gehaltener Regler spielt allein, A-Knopf toggelt, Combine, Take-Merge, Gleiten zurück | Lauf 48881325091 |
| `acd480b` | 4.12. | Paket 28 (MSEG, Builds 4–6): neues Rack-Modul MSEG mit Kurvenfenster (Skew pro Segment, Smooth, Phase), Modi Loop/One-Shot/Envelope, MIDI- und Audio-Trigger auch ohne Transport, Map-Button, Dest-Dropdown, Farbe pro Modul, Ring mit wanderndem Punkt am Ziel-Regler (Regler bleibt in Grundstellung), Amount exakt (Unipolar 100 % = ganzer Regler, Bipolar ±100 % = beide Enden), Haptik am Raster und Map; bekannt: Kurve bei eng liegenden Punkten (1/32) nicht sauber, Trigger-Optionen sollen ausgegraut werden | Lauf 47211218534 |
| `90f9c5b` | 2.12. | Paket 24: Snake komplett bis auf die Ziele 2 und 3: 4×4-Raster im App-Design (kompakt/erweitert), spielender Schritt leuchtet nur während der Note, Seiten-Container, Buttons über die ganze Breite, Schritte hinter Steps ausgeblendet, Notes rasten auf die Scale, Haptik, Custom-Seite moduliert per langem Druck gewählten Parameter (M.Amount); bekannt: Regler anderer Module zeigen die Modulation nicht (Übergabe in `FORK_STATUS.md`) | Lauf 46932654503 |
| `f9121f0` | 1.12. | Paket 20: Clip-Editor statt Tastatur (Knopf mit MIDI-Clip-Symbol in der Transportleiste, Editor in der Tastaturfläche, kein Aufblitzen, keine Pads darüber), Stift für den Zeichenmodus der Automation in der Transportleiste (Treppe fehlt noch, kommt als Popup), P-Locks: Lock-Menü mit Modulen und Parametern, Effekt-Locks, Locks folgen Einfügen/Duplizieren; vom Besitzer getestet, Rest siehe `FORK_STATUS.md` | Lauf 46730185448 |
| `de7327d` | 1.12. | Slicer-Umbau abgeschlossen (Pakete 13 bis 19): Marker von Hand/Raster/Notenwerte, Zoom mit Scrollbalken und FOCUS, Slice-Einstellungen (Gain, Pan, Pitch, Attack/Decay als S-Kurve, Start/End, Mode, Reverse, NORM) live ohne Stopp, Playheads, ZERO-Einrasten, Anhören beim Antippen, Drag and Drop vom Browser und aus Clips bis in den Slicer, neues Sample setzt auf Standard; hellere kompakte Dropdowns in der ganzen App | Lauf 46695502045 |
| `043ac07` | 30.11. | Paket 12: Pad-Längen im Drum-Sequencer wieder zurückgebaut, Track-Name in einer Zeile oben in der bunten Zelle (Loop-Griffe in der Playlist: oben wiederholt, unten verlängert) | Lauf 46309579724 |
| `11a131c` | 29.11. | Paket 10: Zweitfinger-Tipp raus, Track-Name links, Navigator nur per Ziehen, Clip-Leiste mit größerer Schrift, neue Haptik (stark/fein), Loop-Griff, Pad-Schrittlängen (Loop-Griff und Pad-Längen werden in Paket 11 nachgebessert) | Lauf 46293649690 |
| `c6fde65` | 28.11. | OSC-Seite in einer Zeile, DEST OFF, Editoren auf halber Höhe mit Inhalt im Fokus, Browser/Picker beim Ziehen ausgeblendet und nach dem Drop zu, weiches Einrasten, Ablegen von außen, Mehrfachimport (Teile noch im Test) | Lauf 46229506390 |
| `f1b60c0` | 28.11. | Synth-Paket: Wavetable-Bild passt, Custom-WAV mit Frames, Hüllkurven mit Zeitachse, Raster und Stimmen-Punkten, LFO-Punkt | Lauf 46194423759 |
| `7162300` | 28.11. | Theme Graphite (invertierte Tastatur mit Schatten von oben, Bogen-Regler, Modulationsring mit Live-Punkt), Seiten-Routen sichtbar, Locks folgen Noten, Untermenüs für die Oszillatoren, Wavetables, Matrix, P-Locks | Actions-Lauf 46145534973 |
| `50a113a` | 28.11. | Graphite (erste Fassung), glatte Wavetable-Position (kein Knistern), LFO-Hinweis | Lauf 46136772112 |
| `9ef5e41` | 27.11. | Wavetable-Oszillatoren (12 Werks-Tabellen, POS A/B, 3D-Vorschau) | Lauf 46074618290 |
| `f67060f` | 4.12. | **MSEG abgeschlossen (Builds 13–15):** Free-Loop in Hz, Rate-Multiplikator, wartende Punkte, Envelope startet bei jeder (Arp-)Note | Lauf 47381203572 |
| `5ad4a12` | 4.12. | **MSEG fertig (Builds 7–12):** Lupe, Stift, Reset, 3 Seiten mit Tabs/Off, 10 Farben, Copy/Paste pro Seite, Seitenfarbe auf Reglern | Lauf 47337429022 |
| `43653b9` | 27.11. | Drive stärker, Matrix mit Off, Modulate-Dialog, Lock-Lane im Drum-Editor-Look, Reset mit zweitem Finger | Lauf 46069301189 |
| `45d52a7` | 27.11. | Erste P-Locks im Piano Roll | Lauf 46065487648 |
| `9115dd9` | 27.11. | Mod-Matrix, Modulationsring, Inspektor, Filter-DRIVE | Lauf 46062946158 |
| `92b3eb3` | 27.11. | GM Synth Seiten: feineres Spektrum, bewegter Filter, LFO-Notenwerte | Lauf 46057166993 |
| `a053c5b` | 27.11. | GM Synth: neue Seiten, Hüllkurven-Anzeige, LFO-Modi | Lauf 46051083907 |
| `ed8fb6c` | 20.11. | **Unverändertes Honeydew 0.5.5** (Original, Ausgangspunkt) | per `ref` baubar |

Neue Einträge trägt Claude nach jedem Build ein, der sich auf dem Handy bewährt hat.

## Entwurfs-Stände (nur Bilder und Beschreibung, keine APK)

| Commit | Datum | Inhalt |
|---|---|---|
| `77eae9e` | 22.12. | **FLUX** (Synth, „Continua“-Prototyp, acht Seiten) und **SHARD** (sieben Seiten, 30 Effekte), vom Besitzer so abgespeichert. Ordner `prototypes/flux` und `prototypes/shard`, je mit `README.md` |
