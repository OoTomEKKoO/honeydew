# FORK_STATUS.md – Stand und Auftrag (29.12.)

Kurz halten: nur, was jetzt gilt. Ist ein Auftrag erledigt und vom Besitzer bestätigt, wandert er ins `FORK_ARCHIV.md` (dort gilt: nur im Notfall lesen).

## 1. Stand

- **Zweig:** `claude/exciting-johnson-fcsrtx` (nicht `main`, siehe `CLAUDE.md`).
- **Großer Build (29.12.):** alle Punkte aus 1b gebaut und geprüft, Commit `5138312`, Actions-Lauf 52627669367, Umfrage https://claude.ai/artifact/Bo4vV3RshJLFajRSESFmTT (Slug `576a0461-d421-445d-9754-049d99ecf24e`, Antworten in `answers`). Wartet auf den Test des Besitzers.
- **Akku-Build (29.12.):** Commit `0fef64f`, Actions-Lauf 52599197260, Umfrage https://claude.ai/artifact/XNjPCkZKj6JkXE79hqtZko (Slug `f5fae5f7-0353-49db-b133-66f75c274664`, Antworten in `answers`). Wartet auf den Test des Besitzers.
- **Aufräum-Build (29.12.):** fertig und geprüft, Commit `cc704a4`, APK im Actions-Lauf 52539823745, Umfrage https://claude.ai/artifact/CmE2hd41Pe5XXhs8f7hbpz (Antworten in `answers`). Vom Besitzer getestet, Rückmeldung in Abschnitt 2.
- **Letzte APK, getestet:** Sampler-Build, Commit `32fc07b`, Actions-Lauf 52433017027.
- **Geprüft:** alle Unit-, Integrations- und Audio-Tests, fmt, clippy und wasm auf dem Cloud-Rechner. Klang, Wärme, Akku und Bediengefühl kann nur der Besitzer prüfen.

## 1b. Auftrag „so bauen und Go“ (Besitzer, 29.12. abends): gebaut, wartet auf den Test

Ohne Rückfragen durchziehen, **alles in eine APK**, offene Fragen ans Ende. Nummern wie in Abschnitt 2.
1. **Distortion** (21) nach Entwurf 4: eine Seite, Balken-Fenster mit zwei Griffen in der Rinne, A und B aus 12 Arten, DRIVE SHAPE SKEW A-B MIX LEVEL, A + B / A INTO B / LOW A HIGH B / MID A SIDE B. Oversampling. Alte Distortion und Waveshaper aus dem Menü, alte Songs laden weiter.
2. **Filter One** (15–17): Lampen, neue schwarze Platte mit Rinne, Nadel von oben mit Spitze in der Rinne, Vorschau aus Lampen. **Kein orangener Schimmer hinter dem Klang; die Filterform nur ohne Ton oder wenn der Filter aus ist, wie bisher.** Zoom etwa 2-fach statt 7-fach.
3. **Sampler** (10–13): SCAN in SPECTRAL, alle SCAN auf 0 %; Doppeltipp zoomt hinein und wieder heraus; erster Slice mit Nadel; Hüllkurve bleibt im Slice; REPEAT gleichmäßig in der Zeit des Slices; PUNCH deutlich stärker; VOLUME prüfen, klarerer Name.
4. **WARP-Modus BOOST** (14).
5. **Modulmenü** (18): Tipp auf den Namen ohne Wirkung; Gain, Wet, Panning als Regler oben im Listenmenü, darunter die Aktionen in Gruppen.
6. **Texte direkt eintippen** (19): Songtitel, Spurnamen und Ähnliches.
7. **Alter Slicer** (20) aus dem Menü.
8. Was beim Testen des Akku-Builds auffällt.
**Danach:** Filter aus Sample oder Wavetable, dann Fork aufräumen. Dabei auch die **Unit-Tests schneller machen** (Besitzer fragte, warum sie so lange brauchen): Testversion optimiert bauen (`opt-level` messen), langsamste Tests finden; nichts weglassen.

**Selbst entschieden (dem Besitzer gesagt):** Name „Distortion One“, 8-faches Oversampling, Lautstärkeausgleich; „VOL ENV“ statt VOLUME; POSITION-Knob in SPECTRAL (LEVEL liegt auf VOL ENV); REPEAT-Stufen 1 bis 16; Doppeltipp auf der Seite SLICE schneidet weiter.
**Tippen (nur am Handy prüfbar):** `src/android_text.rs` und `editTextLive` in `HoneydewActivity.java`; die App rutscht hoch (`lift`), wenn die Tastatur das Feld verdecken würde. Rückweg: Einstellung „Classic text dialog“.

## 1c. Gemerkt für später (nicht bauen, erst abstimmen)

- **Zwei Modulatoren auf demselben Knob** (Besitzer, 29.12.): Der AMOUNT von jedem soll am Knob zu sehen sein. Beispiel: einer 50 %, der andere 100 % → die ersten 50 % in der Farbe des ersten, die übrigen 50 % in der Farbe des zweiten. Oder: die Farbe schaltet auf den Modulator um, den man unten zuletzt berührt hat.

## 1d. Nächster Build in Planung: ein Raum-Modul (Besitzer, 30.12.; erst PNG, dann abstimmen, nicht bauen)

- **Mixer:** Die Reihenfolge muss immer der Track-Reihenfolge im Song entsprechen.
- **Delay komplett neu**, passend zum Gehäuse, alles unter einem einzigen Modul (kein Trance Delay und Tape Delay mehr). **Reverb danach genauso.** Vorbild für die Verbindung beider: Ableton Echo („da man eh meistens beide zusammen benutzt“), mit genügend Einstellungen für beides, aber eigene, sinnvolle Optik. Auch gut: BLEASS Tides, kreative Effekte im Feedbackpfad. „Es wird das ultimate room plugin für Räumlichkeit im Klang.“
- **Fehler am jetzigen Trance Delay:** klingt nie richtig gut, kommt nicht deutlich raus, wird sofort verwaschen; Ducking drückt das Delay komplett weg, solange die Spur Ton sendet; DRIVE verstärkt sich schon bei wenig immer weiter bis zum Übersteuern; das Timing klang nie richtig.
- **Entwurf 1 gezeigt (30.12.), wartet auf Rückmeldung:** „Room One“ (`prototypes/room/`, Bilder und `entwurf.patch`). Eine Karte, vier Seiten: ECHO, LOOP FX (zwei Plätze, 12 Effekte im Feedbackpfad), ROOM (AFTER ECHO / BESIDE / IN THE LOOP), DUCK + OUT. Fenster: was ein Schlag hinterlässt, über die Takte, links oben, rechts unten; Echos in Spurfarbe, Raum blaugrau, Griffe für Zeit und Länge.
- **Rückmeldung zu Entwurf 1 (30.12.):** Fenster „sieht erstmal gut aus“. Erst das ganze Room One als ein Modul; **später ein eigenes Convolution Reverb**. Effekte gut, aber: „muss sauber sein und sich cool kreativ einbringen lassen, sodass es nicht sofort messy ist, sondern Ear Candy. Trotzdem stark genug für Glitch.“ Jeder Effekt braucht sinnvolle eigene Knobs („nicht nur on off“), die Vorschaubilder sollen eindeutiger und sinnvoll sein. Reverb: „richtig einfach, gute Einstellungen zu finden“. **10 nützliche Presets** als Startpunkte. Hörproben: noch nicht beantwortet.
- **Entwurf 2 gezeigt (30.12.), wartet auf Rückmeldung:** je Effekt drei eigene Knobs und eine Reihe, welche Echos ihn bekommen (ALL / 2ND / BUILD / DICE); ROOM mit LENGTH, DISTANCE, BRIGHT, MOTION, CLEAR und fünf Arten direkt antippbar; klarere Effektbilder mit einem Satz; 10 Presets mit Bild; SWING im Echo wurde TONE; GATE wurde STUTTER.
- **Hörproben** (er wollte sie): https://claude.ai/artifact/LUeAxRpeqp6z6w1Ur3Yurt (Slug `9db99fc9-c5af-4363-b612-e716d73bfbf5`), zehn Karten alt/neu oder ohne/neu. Klangkern und Beispiele: `prototypes/room/sound.rs` (`rustc --edition 2024 -O`), nur Skizze, noch ohne WIDTH, L-R und die übrigen Effekte. Gemessen: alter Drive bei 30 % läuft etwa 30 dB hoch, der neue nicht.
- **Rückmeldung zu Entwurf 2 und Hörproben (30.12.):** „Gefällt alles schon sehr sehr gut!“ Fragt, ob es genug Hall-Arten sind, und will ein Bild mit **mehr Farben** statt alles in der Spurfarbe, für mehr Übersicht. (Alte Delays/Reverbs nur aus der Auswahl nehmen: noch nicht beantwortet.)
- **Entwurf 3 mit Farben gezeigt (30.12.), wartet auf Rückmeldung:** feste Farben aus der 16er-Palette, in jeder Spur gleich: ECHO Orange, ROOM Sky, DUCK + OUT Green (im Fenster: was das Ducking wegnimmt); Effekte in vier Familien, je eine Reihe der Liste: Red (TUBE, TAPE, CRUSH), Teal (FILTER, PHASER, CHORUS), Violet (PITCH, SHIFT, BLUR), Ochre (REVERSE, GRAINS, STUTTER); Knobs und Echos im Fenster tragen die Farbe ihres Effekts. ROOM hat jetzt **neun Arten** in einer Bildliste: ROOM, CHAMBER, PLATE, HALL, SPRING, CLOUD, SHIMMER, GATED, REVERSE.
- **Ursachen im alten Trance Delay** (`crates/audio/src/lib.rs`, `TranceDelayState`), im Code gefunden:
  - Verwaschen/leise: das Signal geht schon vor dem ersten Echo durch FEEDBACK (Standard 40 % → erstes Echo −8 dB, zweites −16 dB).
  - DRIVE: der Verstärker (`push` bis 8-fach) wird bei leisem Signal nicht ausgeglichen; bei FEEDBACK 50 % ist die Schleife ab etwa 15 % DRIVE über 1 und schaukelt sich auf.
  - Ducking: misst den festen Pegel; schon ein Signal um −16 dB duckt voll.
  - Timing: Mirror verzögert links auch das Original; Ping-Pong spielt bei Mono-Signal beide Seiten gleichzeitig; lange Zeiten werden bei 4 s abgeschnitten; beim Ändern der Zeit bleibt Altes im Speicher stehen.
- **Mixer:** `Song::rack_order()` sortiert nach Datei statt nach Playlist; `src/ui/mixer.rs` und `mixer/housed.rs` müssen `playlist()` folgen (das Schreiben der Datei behält seine Ordnung).

## 2. Rückmeldung zum Aufräum-Build (Umfrage vom 29.12., alle 35 Karten)

**Nächster Schritt:** Antworten zum Akku-Build; PNG-Entwürfe für Distortion, Filterfenster und Modulmenü, dann C bis G bauen. Worte des Besitzers in „“.

**Passt:** Panels liegen übereinander (Grundsatz), Berührungen, Animationen, mehrere Finger, Playhead-Ende, Haptik (bis auf eine Stelle), SCAN, CYCLES-Fenster, SLICE HITS, Griffe, LFO, MSEG-Loop, FM-Fenster, FM RATIO, Knob-Reihenfolge und WARP im Wavetable Osc, Filter One
(„klingt sehr sehr gut bis jetzt“, wird noch getestet), Play-Taste, Pads-Rahmen, CAPTURE. **Testet er noch:** GRAINS, GRAINS FORM, SPECTRAL FORM, PUNCH, VOLUME.

### A. Akku und Wärme (zuerst, „müssen wir unbedingt in den Griff kriegen“)
1. Verbrauch immer noch hoch, wird warm, „deutlich erhöht seit heute“ (29.12.). Verdacht des Besitzers: ausgewählter, blinkender Clip läuft dauerhaft mit 120 FPS; der Sampler; läuft alle Grafik sauber über die GPU?
2. Wenn die Ursache nicht sicher zu finden ist: Performance-Anzeige in den Einstellungen umbauen, sodass sie je Spur und Modul den Verbrauch zeigt.

**Entschieden (Besitzer, 29.12. abends, Fragen-Panel):**
- **Erst eine kleinere APK nur mit Akku (A) und Fehlern (B)**, damit er den Verbrauch sauber messen kann. Währenddessen PNG-Entwürfe für Distortion, Filterfenster und Modulmenü. **„So bauen“ gesagt (29.12. abends)**, Performance-Seite wie im Entwurf: „Passt so“.
- Verbrauchsanzeige je Spur und Modul: „Ja, gleich mit, aber nur im Performance Panel in den Settings. Sollte auch schön sein, übersichtlich, optisch ansprechend im Gehäusethema.“
- Ton schläft: „Auswahl in den Settings dafür einbauen“ (AUS / im Hintergrund / auch in der App nach 30 s; was voreingestellt ist, dem Besitzer sagen).
- Modulator-Fenster **gehört fest zum Rack**: Rack, MOD-Zeile und Modulator sind ein Stück; Browser und Editor fahren davor und verdecken alles bis zur Transportleiste; beim Schließen steht das Rack darunter wie vorher.

**Gebaut im Akku-Build (29.12., wartet auf den Test des Besitzers):** A1, A2 und B3 bis B9.
- Zu oft gezeichnet: Blinken nur noch 10 Bilder je Sekunde und Ruhe nach 12 s; alles Bewegte hält sich an 60 Bilder. In Ruhe verlangt kein Bildschirm ein Bild (Asserts in `src/app/tests/calm.rs`).
- Zu viel gezeichnet: Verdecktes fällt weg (`src/ui/covered.rs`). Bildschirm-Flächen übereinander: Song 4,1 → 2,0; Rack 7,7 → 4,1; Rack mit Modulator 14 → 6,1; Mixer 6,7 → 3,1; Browser 8,0 → 3,7.
- Ton schläft (`rest_audio`), Performance-Seite (`src/ui/settings_tab/performance.rs`, Messung `crates/audio/src/cost.rs`, `src/ui/usage.rs`).
- **Nur in der Cloud gemessen, nicht am Handy.** Der Mehrverbrauch „seit heute“ ist nicht sicher erklärt: Die Performance-Seite soll zeigen, was übrig bleibt.

### B. Fehler (alle gebaut, warten auf den Test)
3. Modulator-Fenster: der Sound-Browser öffnet sich dahinter; das Fenster schwebt dann in der Luft, weil der Browser die MOD-Zeile nicht kennt. Editor öffnen legt sich darüber, beim Schließen „ploppt“ der Modulator wieder auf. Gut ist, dass der Modulator das Instrument nach oben schiebt.
   Gesucht: eine Lösung, die „die Immersion nicht zerstört“. (Karte a2: „Modulator schließt sich“.)
4. Sound-Browser: tiefe Kicks schnell hintereinander knacken, der vorige Sound wird hart abgeschnitten.
5. FM: bei langem RELEASE hört FM vorher auf, der unmodulierte Synth kommt durch.
6. WARP-Namen ragen aus der Mulde (z. B. ODD/EVEN): kürzen oder umbenennen.
7. Kopfleiste oben rechts: beim Menü-Zeichen eine winzige Kante, bei Themes mit Doppelkante/Stufe.
8. Zurück-Taste im Theme-Editor ohne Haptik.
9. Fades im Audio-Editor: SLOW und FAST beim Fade-out vertauscht (`src/song/fades.rs`; Vorschlag: nur die Namen tauschen).

### C. Sampler
10. SPECTRAL bekommt einen SCAN-Knob; alle SCAN-Knobs stehen am Anfang auf Stillstand (0 %).
11. Einfach ins Sample zoomen, „wie bei einer Bildgalerie“: Doppeltipp zoomt auf einen guten Bereich, zweiter Doppeltipp wieder heraus (vor allem GRAINS).
12. SLICE: der erste Slice hat keine Nadel, sein Anfang soll verschiebbar sein. REPEAT kommt sehr schnell: soll in derselben Zeit des Slices den Sound gleichmäßig verteilt doppelt spielen (prüfen). Linien der Lautstärke-Hüllkurve ragen aus den Slice-Rändern.
13. PUNCH: „zu schwach“, schien keinen Effekt zu haben (vielleicht falsches Sample). VOLUME: „Name unklar“, „Effekt fraglich“.

### D. Wavetable
14. WARP-Modus BOOST: verstärkt die Extrempunkte, Tiefen tiefer, Höhen höher, Charakter bleibt. „Aber nur, wenn du sagst, das könnte interessant klingen.“

### E. Filter One
15. Zoom zoomt viel zu stark, vor allem in der Höhe; soll helfen, nicht verwirren.
16. Fenster: in einer zusätzlichen Vertiefung (3D), Platz ausnutzen; Lineal auf einer realistischen Leiste. Von den Lampen nicht ganz überzeugt, man erkennt nicht gut, was passiert: neue Ideen als PNG.
17. Kleine Vorschau in der Auswahlmulde: Idee sehr gut, hört aber in der Mitte eckig auf; realistischer.

### F. Module allgemein
18. Tipp auf den Modulnamen öffnet noch das alte Menü (Gain, Wet, Panning). Das soll in das Listenmenü oben rechts, übersichtlich; Vorschläge für weitere Einstellungen als PNG. Der Name ist danach ohne Wirkung (gut zum Scrollen).
19. Songtitel und Ähnliches direkt im Interface tippen, ohne Pop-up.
20. Alter Slicer: aus dem Menü nehmen (alte Songs laden weiter).

### G. Neu: das Distortion-Modul
21. „Ein ultimatives Distortion-Plugin“, zusammengefasst aus dem jetzigen Distortion und dem Waveshaper: krasse Verzerrung mit viel Tiefe, aber auch feine Sättigung und eigene kreative Ideen, passend zur App. Ideen als PNG gewünscht.
    **Entwurf 1 (29.12. abends) gezeigt, Antwort steht aus:** zwei Stufen A und B aus zwölf Arten (TUBE TAPE DIODE TRANSISTOR CLIP FUZZ FOLD OCTAVE BITS RATE TEAR MELT); Verbindung A INTO B, A + B, LOW A HIGH B, MID A SIDE B;
    Seiten SOUND (Welle vorher/nachher), RANGE (nur dieser Bereich wird verzerrt), TOUCH (reagiert auf die Anschlagstärke; SAG, CHAOS, GATE). Zeichnung: `prototypes/distortion/entwurf.patch` (`git apply`, Test `dist_drafts`), nach dem Build löschen.
    **Antwort des Besitzers zu Entwurf 1 (29.12.):** „An sich ganz cool, aber der Waveshaper-Teil fehlt“ (Frage: überhaupt sinnvoll oder unnötig kompliziert?). Gewünscht: ein Twist, „den man so noch nicht kennt“, mit „quasi unendlich vielen Variationsmöglichkeiten“.
    Optik „noch nicht aufpoliert“, das Feedback zu Filter One (15–17) gilt auch hier: Mulden im Display, immersiv, „muss geil aussehen“. **RANGE-Fenster „sieht am besten aus“, die anderen Visualizer nicht.** „Visualizer soll nur Sinnvolles zeigen, nicht einfach was, nur damit es cool aussieht.“
    **Entwurf 2 gezeigt (29.12.), Antwort steht aus:** Der Waveshaper ist kein eigener Teil, sondern der Kern: jede Art ist eine Kurve. **LAND**: A vorn und B hinten spannen eine Landschaft auf, der Klang läuft darüber (quer = Lautstärke, Höhe = was herauskommt);
    in die Tiefe bewegt ihn TOUCH, NOTE, PITCH oder ITSELF, TIMES schickt ihn mehrmals darüber. **CURVE**: Kurve selbst zeichnen oder aus einem Stück eines eigenen Sounds schneiden (FROM SOUND), DICE. **RANGE** wie Entwurf 1, Griffe laufen auf der Leiste.
    Fenster: Mulde in der Mulde, Lineal in eine Metallleiste geschnitten, Vorschau im Listenfeld in eigenem kleinen Fenster. Dieselbe Bauart ist für Filter One gedacht (15–17).
    **Antwort des Besitzers zu Entwurf 2 (29.12. abends):** Landschaft, Linien und Kurven aus Samples **verworfen** („ziemlicher Müll“, „nicht logisch verständlich“, „kein so cooles Konzept“). Auch Freizeichnen nicht: „Wenn wir genug Charaktere und Formen haben und die durch Skew anpassen können, reicht das.“
    **Gewollt:** das **Balken-Fenster aus RANGE für das ganze Modul** (Farbe = Klang, helle Spitzen = das Verzerrte); A und B mischen ist gut; „nicht zu kompliziert“, schnell und einfach; „ein vernünftiges, klanglich sauberes, vielseitiges Waveshaper-Modul“. Kleine Vorschau der Kurven noch besser.
    **Fenster-Bauart:** Mulde in der Mulde ist gut. Die Leiste unten **nicht aus Metall**, sondern Teil der Mulde: schwarz, leicht erhöht und gerundet, darauf Beschriftung und Akzente. **Filter One** im heutigen Stand, aber mit diesen Balken statt der Lampen (Bild gewünscht).
    **Idee für Filter One:** aus einem Sample eine Filterkurve oder einen „Filtertable“ berechnen, „bringt da mehr“.
    **Entwurf 3 gezeigt (29.12. abends), Antwort steht aus** (`prototypes/distortion/entwurf.patch`, enthält auch Filter One mit Balken): eine einzige Seite. Balken-Fenster mit zwei Griffen (LOW/HIGH direkt im Fenster), A und B mit Balken-Vorschau,
    DRIVE, SHAPE, SKEW, A - B, MIX, LEVEL; unten A + B, A INTO B, LOW A HIGH B, MID A SIDE B. 12 Arten: Tube, Tape, Diode, Transistor, Clip, Fuzz, Fold, Octave, Bits, Rate, Tear, Sine.
    **Antwort des Besitzers zu Entwurf 3 (29.12. abends):** Das Lineal „liegt lose drin“; es soll **Teil des Displays** sein, als **Rinne wie die Loop-Rinnen**. Filter One: **Nadel wieder von oben wie bisher**, zeigt unten auf die Rinne. Balken im Filter sind gut, aber die **Filterform** ist schlecht zu erkennen:
    dezent andeuten, ohne dass es „kacke wirkt“. **Vorschau im Auswahlfeld breiter**, möglichst viel gefüllt, ohne den Namen zu überlappen. (Zu Distortion selbst, zum Filter aus einem Sample: noch keine Antwort.)
    **Entwurf 4 gezeigt (29.12. abends), Antwort steht aus:** Fenster und Lineal-Rinne sind in dieselbe schwarze Platte gefräst; Nadel von oben mit Spitze in der Rinne; Vorschau reicht vom längsten Namen bis zum Listenzeichen. Filterform: A leise getönte Fläche hinter den Balken (Empfehlung), B kleine Striche über jedem Balken.
    **Antwort des Besitzers zu Entwurf 4 (29.12. abends): Distortion ist gut so, abgenommen.** Filter One mit Balken **verworfen** („sieht alles nicht gut aus“): **Lampen wie bisher**, aber mit den genannten Verbesserungen (Rinne im Display, Nadel von oben mit Spitze in der Rinne, breitere Vorschau). Dazu noch ein Bild, dann den **vollen Plan abstimmen**.
    **Entwurf 5 (nur Filter One) gezeigt, Antwort steht aus:** Lampen in der neuen Platte mit Rinne, Nadel von oben; im durchlässigen Bereich glimmen die Lampen schwach mit, auch während Klang läuft (die Form war bisher weg, sobald etwas spielte); Vorschau im Auswahlfeld aus denselben Lampen.

## 3. Danach: Fork aufräumen

Erledigt am 29.12.: alte Doku ins Archiv, überholte Entwurfsbilder (230 MB) gelöscht, tote Verweise in Kommentaren entfernt.

Noch zu tun, **jeweils erst mit dem Besitzer absprechen**, was weg kann:
- **Alte Ansichten**, die nur noch Tests benutzen (Layout ohne `sheet::styled`, z. B. der alte Mixer). Vorher prüfen, ob wirklich kein Weg in der App dorthin führt.
- **Java-Teil der alten App-Updates** (`installApk`, `HoneydewUpdate`, Installationsrecht).
- **Workflows** `ios.yml`, `release.yml`, `lemon-effects.yml`: gebraucht oder nicht?
- **GitHub:** Der offene Pull Request Nr. 1 (22.12., „Park the Flux synth draft…“) lässt jede CI doppelt laufen; schließen nur mit Zustimmung. Die Zweige `claude/rack-architektur-1796416907` und
  `claude/elegant-hopper-7ava93` sind vollständig in unserem enthalten; löschen kann sie nur der Besitzer am Handy.

**Bleibt absichtlich, auch wenn es ungenutzt aussieht:** GENERATE (`src/ui/piano_roll/ideas.rs`, `generate_page.rs`, kommt ganz zuletzt) · alter Slicer und FM Mod (alte Songs) · ZONES im Sampler (`zones.rs`, alte Songs) ·
`prototypes/flux` und `shard` (Ideen des Besitzers) · Reader für FL-Dateien.

## 4. Wichtige Stellen unserer Erweiterungen

| Was | Wo |
|---|---|
| Aussehen, Bauteile, Themes | `src/ui/widgets/gear.rs`, `pick.rs`, `src/theme/look.rs`, `src/ui/contrast.rs`, `src/ui/housing.rs` |
| Öffnungshöhen, Einrasten, Schließen | `src/ui/split.rs`, `src/ui/panel_resize.rs`, `src/ui/leaving.rs`, `src/panels/mod.rs` |
| Kopf- und Transportplatte | `src/ui/main_screen.rs`, `src/ui/main_screen/deck.rs` |
| Modulatoren | Daten `src/song/mods.rs`, Engine `src/audio_engine/mod_sources.rs`, Leiste `src/ui/mod_bar.rs`, Fenster `src/ui/mod_window.rs` |
| CAPTURE, ROUNDS, Menüs von unten | `src/ui/capture.rs`, `src/ui/rounds.rs`, `src/ui/sheet.rs` |
| Editoren (untere Blöcke) | `src/ui/piano_roll/deck.rs`, `src/ui/audio_editor/deck.rs`, `src/ui/step_seq/deck.rs` |
| Browser, Mixer | `src/ui/modules_browser/`, `src/ui/preset_picker.rs`, `src/ui/mixer/housed.rs` |

## 5. Fallen, in die wir schon getappt sind

- **Höhen auf ganze Pixel runden** (`panel_resize::collapsed`), und zwar überall mit derselben Funktion; sonst springt etwas um 1 px, oder der erste Tipp auf KEYS tut nichts.
- **Knob-Wert beim Drehen:** Klang und Bild müssen denselben Weg nehmen; eine neue Hüllkurvenstufe beginnt bei 0, sonst wird die Spitze nie erreicht.
- **Eingebaute Sounds sind keine Dateien:** Pfade über `project_files::built_in` auflösen.
- **Tests im alten Layout beweisen nichts** für die App: `roomy_menus = true` setzen.
- **Was im Testbild stimmt, kann am Handy fehlen**, wenn ein Zustand jeden Frame neu gebaut wird. Den Weg über `src/app/tests/` nachstellen, nicht nur das Bauteil.
- Clippy der CI (1.91.0) ist strenger als das lokale: genau diese Version nehmen.
