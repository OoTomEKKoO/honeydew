# FORK_STATUS.md – Stand und Auftrag (29.12.)

Kurz halten: nur, was jetzt gilt. Ist ein Auftrag erledigt und vom Besitzer bestätigt, wandert er ins `FORK_ARCHIV.md` (dort gilt: nur im Notfall lesen).

## 1. Stand

- **Zweig:** `claude/exciting-johnson-fcsrtx` (nicht `main`, siehe `CLAUDE.md`).
- **Letzte APK:** Sampler-Build, Commit `32fc07b`, Actions-Lauf 52433017027. Vom Besitzer getestet, Umfrage beantwortet.
- **Geprüft:** alle Tests, fmt, clippy, wasm und die CI des Laufs waren grün.
- **Danach nur aufgeräumt**, kein neues Verhalten: Doku neu geschrieben, überholte Entwurfsbilder gelöscht, Hilfsskripte nach `tools/fork/`.

## 2. Auftrag: der Aufräum-Build

Besitzer, 29.12.: „**Nur cleanup build.**“ Es kommen **nur Korrekturen**, keine neuen Funktionen. Danach wird der Fork selbst aufgeräumt (Abschnitt 3).

**Ablauf für die neue Sitzung:**
1. Die 22 Punkte unten am Code prüfen, Ursachen finden.
2. Zu dem, was man sieht (vor allem 9, 12, 13, 16, 17, 18, 21, 22), **erst PNG-Vorschauen** zeigen; zu 8, 10 und 19 einen kurzen Vorschlag, was die Knobs künftig tun.
3. **Bauen erst nach „so bauen“.** Block A zuerst, er ist dem Besitzer am wichtigsten.
4. Alles in eine APK, dann Umfrage-Seite.

**Passt (nichts tun):** Aufbau des Samplers („schon mal deutlich besser“), FILTER/SHAPER, Höhe der MOD-Fenster, Knob antippen = zuweisen, ENVELOPE, FM bei Notensequenzen, Farben der Modulatoren, Löschen mit Nachrücken, Import, Preset-Liste, gehaltenes Modul, CAPTURE SNAP. Alter Slicer: bleibt, „erst nach mehr Testen“.

### Die 22 Punkte (Kürzel in Klammern = Karte der Umfrage)

#### A. Bedienung der ganzen App (wichtigster Block)

1. **Panels stapeln (r1 „Kaputt“, m3; dritte Meldung, bisherige Lösung reicht nicht):** Der Noten-Editor schließt immer noch das Rack bzw. öffnet nicht darüber, auch nicht mit offenem MOD. Verlangt: alles stapelt sich; Editor öffnet **vor** dem offenen Rack; sichtbare Teile des hinteren Panels bleiben bedienbar; nichts schließt sich ungefragt (auch ein offener Modulator nicht, wenn man den Browser öffnet). Tippt man die Taste eines Panels, das **hinten** offen ist, schließt es sich **im Hintergrund** und rückt nicht nach vorn; die Taste unten zeigt „an“, solange es offen ist.
2. **Berührungen gehen durch:** Rack ganz hoch, trotzdem reagiert manchmal die Section-Leiste (PARTS) dahinter.
3. **Alle Animationen ruckeln** beim Öffnen von Panels und Hinzufügen von Modulatoren (m4, r1).
4. **S26 Ultra wird warm**, CPU-Anzeige meldet 1 %. Klären, was sie misst; unnötiges Neuzeichnen finden. Hängt vermutlich mit 3 zusammen (nicht geprüft).
5. **Mehrere Finger überall:** Während eine Taste auf der Klaviatur gehalten wird: Knobs geben teils kein Haptik-Feedback (s10), Zoom im Sampler-Fenster geht nicht (s11), Würfel im Osc nicht bedienbar (w3). Soll überall funktionieren.
6. **Playhead** endet in der Timeline am unteren Ende der letzten Spur, nicht unendlich tief (m2).

#### B. Sampler

7. **Knackt/rauscht:** FORM von CYCLES, SPECTRAL (bei Akkorden, „viel“), SPECTRAL FORM, GRAINS FORM (s6, s7, s8, s10).
8. **GRAINS klingt „meistens nicht gut, egal was man einstellt“** (s9): komplett nachbessern. Bekannte gute Granular-Synths und -Effekte ansehen; einfach, eindeutig, viel Klangvielfalt, nicht nur für Pads. FORM besser füllen als mit Echo und Ähnlichem. Kornformen ändern bisher zu wenig.
9. **CYCLES** (s5): Fenster wie im Wavetable Osc (hintere Wellen werden sonst verdeckt); Charakter des Samples besser einfangen; POSITION begrenzt manchmal den Bereich, ohne dass man versteht, warum.
10. **SPECTRAL FORM** (s8): Knobs unklar, Effekte zu schwach; bei vollem ROBOT wirken die anderen kaum. Jeder Knob braucht deutliche Wirkung.
11. **SCAN/POSITION immer ganz links**, wo sinnvoll (GRAINS, CYCLES). SPEED bei GRAINS und CYCLES ist kompliziert gelöst, geht einfacher (s15).
12. **AMP** (s13): Name unklar, Kurve „richtig schlecht“, TOUCH unklar. Hüllkurve wie im Drum-Editor und im Wavetable Osc übernehmen, optisch sauber einpassen.
13. **SLICE** (s11, s12): Änderungen an einem Slice wirken erst beim nächsten Anschlag, sollen **bei gehaltener Note sofort** wirken. CUT AT HITS: Empfindlichkeit einstellbar, zu kleine Hits werden mitgenommen, Anzahl springt von 10 auf 16; CUT AT und Anzahl gleichzeitig sichtbar. START/END neben Endmarker und DECAY ist unübersichtlich: vereinfachen.
14. **GATE auf FORM (SAMPLE)** ist nicht sinnvoll: ersetzen (s4).
15. **Schiene der Griffe** (s3) so plastisch und vertieft wie im Audio-Editor. **Leeres Fenster** (s2): keine Metalltaste mitten im Fenster.

#### C. Modulatoren und FM

16. **LFO:** DEPTH ändert das Bild nicht (m3). **MSEG:** Der Besitzer findet den Loop gar nicht (m4): Loop sichtbar und auffindbar machen.
17. **FM** (m6, ausführlich): rechtes Bild springt, verwirrt, sieht aus wie ein Scope, ist aber keins: ruhig und ehrlich machen, Aufteilung klarer. **Klang unsauber, knackst**, etwas „blutet durch“, vor allem bei Wellen außer SINE; SAW klingt nicht wie eine saubere SAW (Phasen-Zufall? Anti-Alias auch mit Oszillator und Filter dahinter?). RATIO in **beide** Richtungen gleich weit (heute 16:1, aber nur 1:4). Etwas mehr „gritty“, trotzdem sauber, nicht alles glätten.

#### D. Wavetable Osc

18. **Reihenfolge** (w1): WT POS ganz rechts unten, LEVEL darüber, PAN links neben LEVEL, der Rest in logischer Reihenfolge. Lange Namen der WARP-Modi ragen aus dem Listenfeld.
19. **WARP-Modi** (w2): STEPS gefällt. Doppelte und ähnliche raus (PM mehrfach, PM ×5 nur stärker), dafür verschiedenere Effekte mit großem Bereich.
20. **Würfel** (w3): besser. **Frage:** fertige Liste oder wird bei jedem Tipp neu erzeugt? (Antwort geben.)

#### E. Aussehen

21. **Play-Taste im Browser** ans Gehäuse-Theme anpassen, Zustände wie andere Tasten (r3).
22. **Klaviatur/Pads** (r7): untere Ecken super; oben zu wenig Rand, kein schöner Gehäuserahmen. Unter den Drum-Pads ist der Rahmen grau/schwarz mit leichten Stufen, soll zum aktuellen Theme passen.

### Fundstellen und Ursachen

Am Code nachgesehen, noch nichts geändert. „Vermutung“ heißt: nicht bewiesen.

- **1 Panels:** Ursache gefunden. Das Rack ist ein `Overlay::Rack`, Editoren, Mixer und Browser sind eine `View`. `Nav::Show` und `Nav::EditClip` (`src/ui/views/mod.rs`, `apply` → `show`) schließen alle
  Overlays; `src/app.rs` (um Zeile 735–760, `rack_waits`) merkt sich das Rack nur und holt es später zurück. So kann nie beides gleichzeitig offen sein. Nötig ist **eine geordnete Liste offener Panels**
  statt „eine View + Overlays“. Außerdem: Tasten `src/ui/main_screen/deck.rs` (um Zeile 530–560, `lit(…)` verlangt, dass nichts davor liegt), Anordnung `src/app.rs` (um 2540–2930), `src/app/panel.rs`.
  Zuerst einen Test schreiben, der den Weg des Besitzers tippt (Rack auf, MOD auf, EDITOR, Rack antippen), in `src/app/tests/`.
- **2 Durchgehende Berührung:** `src/ui/sections.rs` (PARTS) und die Höhe des Racks bei ganz hochgezogenem Panel. Test mit Tippen auf jede Stelle des Panels.
- **3 und 4 Ruckeln und Wärme:** Die CPU-Anzeige misst **nur die Audio-Engine** (`cpu_load` in `crates/audio/src/device.rs`, Anzeige `src/app.rs` um 2029), das Zeichnen fehlt darin. Rund 270 Aufrufe von
  `request_repaint` im Code; `src/app.rs` um 3710 zeichnet alle 50 ms neu, solange sich etwas regt. Vermutung: es wird zu oft und zu viel neu gezeichnet. Erst messen (Bilder pro Sekunde in Ruhe, Zeit je
  Bild beim Öffnen eines Panels), dann ändern.
- **5 Mehrere Finger:** Vermutung: egui kennt nur einen Hauptzeiger, der zweite Finger zählt nur dort, wo er eigens behandelt wird (`src/ui/gesture.rs`, `primary_down_on` in `src/ui/widgets/mod.rs`,
  Haptik `src/haptics.rs`). Eine gemeinsame Lösung suchen, nicht einzelne Stellen flicken.
- **6 Playhead:** `timeline::playhead_line` (`src/ui/timeline.rs` um 411).
- **7–15 Sampler:** Klang `crates/audio/src/sampler/` (`voice.rs`, `source.rs`, `cycles.rs`, `spectral.rs`), Karte `src/panels/fx/sampler.rs` und `sampler/` (`slices.rs`: `CUTS`, `PARTS`), Umsetzung in die Engine
  `src/audio_engine/`. Modultyp 1018, 101 Parameter. Knackser mit einem Test festnageln, der jeden FORM-Knob während einer Note dreht und Sprünge misst.
- **16 LFO/MSEG:** Fenster `src/ui/mod_window.rs`, Reihen `src/ui/mod_bar.rs`. Den Loop gibt es: RUNS auf ON NOTE, dann PLAYS auf HOLD LOOP. Steht RUNS anders, ist PLAYS gesperrt (`mod_bar.rs` um 991) und der Loop
  unsichtbar (`mod_window.rs` um 321); darum findet man ihn nicht.
- **17 FM:** Ton `crates/audio/src/fm_tone.rs` (`RATIOS`: heute 1 : 4 bis 16 : 1, neue Werte so ergänzen, dass alte Songs gleich klingen), Träger `crates/audio/src/fm_carrier.rs`, Verbindung `fm_mod.rs`, Zusammenbau
  `src/audio_engine/generators.rs`. Bewusste Kompromisse: `BESONDERHEITEN.md`.
- **18–20 Wavetable Osc:** Karte `src/panels/fx/wavetable_osc.rs`, Klang und `WARP_MODES` `crates/audio/src/wavetable_osc.rs`. WARP-Modi sind als Nummer gespeichert: alte Nummern müssen beim Laden weiter klingen.
  Würfel: `crates/audio/src/wavetable_factory.rs` (`random_table`). **Antwort auf seine Frage:** Es ist keine fertige Liste; jeder Tipp erzeugt eine neue Tabelle aus 12 Regel-Familien mit Zufallswerten.
- **21 Browser:** `src/ui/modules_browser/deck.rs`, `look.rs`. **22 Klaviatur, Pads:** `src/ui/housing.rs`, `src/ui/keyboard.rs`, `src/ui/drums/pads.rs`.

### Prüfung vom 29.12. (gemessen auf dem Cloud-Rechner, nicht am Handy)

- **7 Knackser:** CYCLES WARP 2 ist der Hauptschuldige (96 Sprünge beim Drehen, bis 0,92), dann UNISON (12, bis 0,24). Knob-Werte kommen nur alle 32 Samples an. GRAINS mit Akkord knackt auch ohne Drehen: Körner lesen über das
  Sample-Ende hinaus. SPECTRAL selbst knackt kaum, braucht aber mit 8 Tönen 13–26 % eines Audio-Blocks mit Spitzen über 50 %: das Rauschen bei Akkorden sind vermutlich Aussetzer am Handy. Last je Block verteilen und verbilligen.
- **17 FM unsauber:** Der Ton wird nur mit der einfachen Rate erzeugt. Störanteil bei 1 : 1, Amount 0,3, Wavetable Osc: SAW −6 dB (Anti-Alias aus), −16 (2x), −13 (4x), SINE −60. Lösung: Ton in der hohen Rate und bandbegrenzt. Das Bild normiert
  sich je Frame neu, darum springt es. Vermutung zu „blutet durch“: Mono-Summe bei Akkorden, Sprung von `wide` beim neuen Ton (`fm_carrier.rs`).
- **17 FM, zweite Prüfung (29.12., gemessen):** (a) Bild und Modulator haben dieselbe Welle (0 Abweichung; nur die weichen Ecken an Sprüngen fehlen im Bild; NOISE ist im Klang echter Zufall, im Bild eine feste Folge). (b) Der Modulator selbst ist
  **nie direkt hörbar**: mit stummem Träger kommt bei allen 8 Wellen genau 0 heraus. (c) Was „durchsickert“: **Spiegeltöne** der unsauberen Welle, die nicht zum Ton gehören (SAW, Wavetable Osc, Anti-Alias aus: −17 dB bei 11,9 kHz), und bei
  **Akkorden in allen anderen Synths Mischtöne** (Differenz zweier Tasten, −1 bis −9 dB, auch bei SINE), weil die ganze Ausgabe von der Summe aller Modulator-Stimmen gebogen wird. Wavetable Osc: je Stimme, Mischtöne unter −80 dB.
  Lösung: Welle bandbegrenzt in der hohen Rate; Rechnung mit idealem Filter: 4x allein reicht für einen hellen Träger nicht, die Obertöne des Modulators müssen auch zum Träger passend begrenzt werden. Akkorde: FM je Taste getrennt.
- **23 Alter Dual Filter (gemessen):** FAT addiert ungefilterten Bass unter 140 Hz: HIGH PASS 1,8 kHz lässt 60 Hz mit −1,7 statt −59 dB durch. DRIVE verzerrt **vor** dem Filter, ohne Überabtastung, und macht leise Töne bis 9,5 dB lauter. Das Bild
  stimmt bei LP bis Tilt, Comb, Formant, Resonator; bei Ladder, Diode, Sallen-Key und SVF nicht (bis 8 dB in den Höhen, laut bis 18 dB an der Resonanz), weil es die Sättigung und die Rate nicht kennt.
- **Einstellungen, Haptik:** Zurück, Zeilen und Listen rufen nur `Kind::Detent`, einen sehr schwachen Tick (`settings_tab/pages.rs`); die Tasten der Kopfleiste nehmen `Kind::Key`. Alles dort auf `Key`, auch die alten Knöpfe in `settings_tab.rs`.
- **3/4 Zeichnen** (Testbuild, nur Verhältnisse zählen): Rack kostet rund das Dreifache des Songs, Browser und MOD-Fenster noch mehr. Das erste Öffnen des Racks braucht 182 ms, das zweite 13. Beim Abspielen wird alles 60-mal je Sekunde
  ganz gezeichnet, auch der verdeckte Song hinter dem Rack; `leaving::settle` kopiert jeden Frame alle Formen offener Platten. In Ruhe ist nichts auffällig.
- **5 Finger:** `gesture::press` bricht bei zwei Fingern ab, der Zoom rechnet den Tastenfinger mit, Tasten (`clicked()`) und `haptics::pressed` kennen nur den ersten Finger.
- **6 Playhead:** Linie nimmt die ganze Höhe des Rasters (`grid.y_range()`).
- **9:** POSITION wird zur Laufposition addiert und springt innerhalb START/END um. **10:** ROBOT ersetzt das fertig bearbeitete Spektrum, darum wirken die anderen Knobs nicht mehr. **11:** SPEED und POSITION addieren sich.
- **13:** Die Stimme kopiert die Slice-Werte beim Anschlag (`voice.rs`, `start`). **16:** Nur ENVELOPE rechnet DEPTH ins Bild (`mod_window::reached`).
- **21:** Play-Taste ist immer eine Metallkappe, ohne An-Zustand. **22:** Die Pads liegen in einer Mulde ohne Rahmen, die Klaviatur stößt oben direkt an die Platte.
- **4 Akku (Besitzer, 29.12.: „17 % pro Stunde. CPU bleibt aber niedrig. Die Performance und der Verbrauch müssen runter ohne an Flüssigkeit oder Soundqualität einzubüßen.“)** Am Code gefunden, am Handy nicht gemessen:
  (a) ENVELOPE, FOLLOW und TOUCH liefern immer einen Wert, auch bei Stop (`mod_sources.rs`, `clock`), LFO/MSEG bei FREERUN. Dann verlangen `app.rs` (um 2472, `now.is_empty()`), `mod_bar.rs` (um 665) und `mod_window.rs` (um 310)
  sofort das nächste Bild: **ein einziger solcher Modulator zeichnet die ganze App dauernd mit voller Bildrate, auch wenn nichts läuft**, und hebelt beim Abspielen die Bremse auf 60 Bilder aus. (b) Verdeckte Teile werden mitgezeichnet.
  (c) Die Engine rechnet auch bei Stille alle Module weiter, und bis zu 4 Rack-Threads (rayon) werden je Audio-Block geweckt. (d) Die CPU-Anzeige sieht davon nur (c) zum Teil. Lösung: nur zeichnen, wenn sich ein **sichtbarer** Wert geändert hat;
  stille Racks schlafen lassen (Klang bitgleich, mit Test); Threads nur bei genug Last. Zum Messen am Handy eine Zeile „Bilder/s und Zeichenzeit“ neben der CPU-Anzeige.
- **2 Durchgehende Berührung:** Alles liegt in einer egui-Ebene. Liegt vorn etwas, das nur auf Tippen hört, gibt egui das **Ziehen** an das Teil dahinter (`hit_test`, „click on top of drag“), und PARTS fängt damit eine Bewegung an. Lösung: jedes offene
  Panel deckt seine ganze Fläche gegen Tippen und Ziehen ab.
- **Entwürfe:** `prototypes/aufraeum/entwurf.patch` (6, 9, 12, 13, 15–18, 21–23; `filter_draft.rs` ist nur das Bild des Filters mit gerechnetem Beispielton; nur für die Bilder, nicht geprüft; `git apply`). Nach dem Build löschen.
- **Hilfsskripte:** `run-tests.sh` und `all-lib-tests.sh` finden das Testprogramm mit dem neuen Cargo nicht mehr (liegt unter `target/debug/build/honeydew/*/out/`, Pfad steht in `target/fork/build.txt`): im Build anpassen.

### Entschieden

- **Rückmeldung zu den Entwürfen (29.12., zweite Runde):**
  - **17 FM-Fenster:** Entwurf mit „+“ und „=“ gefällt nicht. **Nur die Welle des Modulators** zeigen, sauber, vollständig, eindeutig (z. B. SAW), so wie sie wirklich moduliert; Veränderungen sofort erkennbar. Nichts vom Endklang.
    FM im Bild des Wavetable Osc: vielleicht irgendwann später, jetzt nicht.
  - **17 FM-Klang:** SAW „buzzy, aber nicht schön gritty, als wenn das nicht sauber durchgereicht wird“. Hintergrundklang, „als würde ein Modulator durchsickern“: Ursache prüfen und ihm sagen.
  - **16 MSEG:** Griffe des Loops als schmale Nadeln wie überall, keine breiten Balken; gern gelb wie der Loop in der Timeline.
  - **22 Pads/Klaviatur:** Die neue Kante unter der Transportleiste **nicht**: oben bleibt es wie bisher. Gemeint war der **äußerste Rahmen der App ganz oben (Kopfleiste)**: seine oberen Ecken sollen so sauber gerundet sein wie unten.
    Dazu nur der graue Rahmen unter den Pads.
  - **Neu: Einstellungen:** Haptik für die Zurück-Taste „und so weiter“ (alle Tasten dort).
- **23 Neuer Filter (Besitzer, 29.12., kommt mit in diesen Build; erst PNG zeigen):** Dual-Filter komplett neu denken, das Gute als Grundlage. „Unnötig kompliziert, klingt nicht wirklich schön, Bedienung nicht optimal.“
  Muss **kein** Dual-Filter sein, ein Filter reicht, „dafür aber vernünftig alles“. Ans Gehäuse-Theme angepasst, saubere Modulhöhe. FAT und DRIVE klingen falsch (FAT legt eine ungefilterte Subfrequenz darunter): **nichts darf durchbluten**.
  Vielseitige, sauber umgesetzte Filtertypen, nicht steril, mit Charakter (vielleicht Charakter-Modi). Die Vorschau zeigt **exakt**, wie der Filter wirkt, auch so, dass man versteht, warum es noch nicht richtig klingt; Visualizer aber nicht aufblähen.
  Einfach und übersichtlich, trotzdem tief.
  **Entwurf (gezeigt, Antwort steht aus):** neues Modul FILTER, ein Block, **neue Typnummer**; der alte Dual Filter bleibt für alte Songs und verschwindet aus dem Browser. Fenster: grau = was ankommt, Spurfarbe = was herauskommt, heller Teil = was
  DRIVE dazugibt, Linie = Filter, Griff = CUTOFF und RESO; bei ENVELOPE die zweite Linie = wohin die Hüllkurve fährt. Felder TYPE (LOW PASS, BAND PASS, HIGH PASS, NOTCH, BELL, TILT, COMB, PHASER, VOWEL, RESONATOR) und CHARACTER (CLEAN, WARM,
  LADDER, ACID, SCREAM). Seite FILTER: CUTOFF, RESO, vierter Knob je Typ (MORPH, GAIN, DAMP, VOWEL …), DRIVE (sitzt im Filter, überabgetastet, pegelgleich), STEREO, LEVEL; Seite ENVELOPE: AMOUNT, ATTACK, DECAY, SUSTAIN, RELEASE, KEY. Untere
  Tasten je Typ (12/24/48 dB, A E I O U, PLUS/MINUS). WET bleibt im Kopf. FAT entfällt. Test: Bild gegen gemessenen Klang für jeden Typ und Charakter.
- **Antwort zum Filter (29.12.):** „Der Aufbau des Filters ist gut. Aber der Visualizer geht gar nicht“, das Graue im Hintergrund „ist wirklich nicht schön“: mehrere ganz neue Versionen ohne Bezug zum alten Bild, passend zum Theme, nur als PNG des Fensters.
  Fünf Versionen gezeigt (`prototypes/aufraeum/visualizer.py`): 1 BALKEN (empfohlen: Balken wie unsere Wellenformen, dunkel = Filterform, hell = Klang, gold = DRIVE), 2 LAMPEN, 3 LANDSCHAFT, 4 ZEITBILD, 5 NADELN. Wahl steht aus.
  **Gewählt: LAMPEN** („am schönsten, aber zu wenig Lampen macht es ungenau“). Vier Stufen gezeigt (`visualizer_lampen.py`): A 84 x 18, B 120 x 26, C 168 x 36 (empfohlen), D 240 x 52; die oberste Lampe leuchtet anteilig. **Stufe C gewählt** („ist gut hoffentlich“).
  Wunsch dazu: Filterkurve realistisch erkennbar (Farbe oder Helligkeit), DRIVE und andere Effekte in eigenen Farben, keine echte Linie, genug Feinheit („chirurgisches Tool“). Gezeigt (`visualizer_kurve.py`): Kurve = hellste Lampe je Spalte;
  C1 nur Kurve, **C2 mit Farben (empfohlen:** Spurfarbe Klang, Ochre was RESO anhebt, Magenta was DRIVE dazugibt, Sky wohin ENVELOPE fährt), C3 dazu Steel-Blau, was der Filter wegnimmt; Griff still halten zoomt den Frequenzbereich heran, mit
  Hz, Note und dB. Die dunklen Lampen links (Filter offen, aber kein Ton dort) entfallen. Klang und Kurve im selben dB-Maßstab.
  **Antwort (29.12.):** DRIVE in anderer Farbe **nein** (Spurfarbe). ENVELOPE bewegt **die eine echte Kurve**, keine zweite. Weiße Lampen **nein**. Gut: die hellen Spitzen und was der Filter wegnimmt (Blaugrau).
  **Zoom:** Nadel halten zoomt heran, **gleichzeitig mit dem anderen Finger Knobs drehen**; der Zoom bleibt, solange gehalten oder ein Knob bewegt wird, und geht erst zurück, wenn sich nichts mehr ändert.
  Vier neue Versionen gezeigt (`visualizer_wahl.py`): **1 Kurve in hellerer Spurfarbe (empfohlen)**, 2 helle Spitzen und dunklere Kurve, 3 helle Spitzen und blaugraue Kurve, 4 RESO gelb und sandfarbene Kurve.
  **Antwort (29.12.):** Die Kurve als Linie „sieht irgendwie immer schlecht aus, macht das Bild kaputt“: keine Kurvenlinie mehr. Vier Ideen ohne Linie gezeigt (`visualizer_ohne_kurve.py`): **A Grenze zwischen Klang und Weggenommenem (empfohlen,
  dazu die Öffnung aus B nur, wenn nichts spielt)**, B das Feld selbst leicht getönt in Filterform, C Farbe je Spalte, D Lichtleiste unten.
  **Gewählt (29.12.): A mit der Öffnung aus B, nur wenn nichts spielt. „Dann alles so bauen wie besprochen und Go“: der ganze Build ist freigegeben.** Dazu:
  - Der Filter muss **wirklich besser klingen und wirken als der alte**: in normalen Einstellungen schön clean, aber mit Charakter, und klanglich extreme Bereiche.
  - **Kleine hochauflösende Filtervorschau in der Mulde, in der man den Typ wählt** (wie bei den Instrumenten). Sie und der ganze Filter **immer in Spurfarbe**.
  - Genug kreative Typen, aber **handverlesen, nicht tausend**, jeder mit guten Optionen, ihn zu verändern (z. B. SKEW), logisch und klar, mit starkem Einfluss auf den Klang.
- **24 CAPTURE:** Besitzer fragt, ob der Puffer viel CPU kostet und ob 2 Minuten gehen, weiter als Tape, **nur wenn die Kosten minimal sind**.
  Gemessen (Cloud-Rechner, Song und 8 Spuren): 30 s und 2 min kosten gleich viel, rund 0,2 % eines Kerns. Nur der Speicher wächst: je klingende Spur 23 statt 6 MB. Vorschlag: 2 min für Song und die ersten 8 klingenden Spuren
  (Grenze rund 200 MB), weitere Spuren 30 s; das Tape öffnet mit den letzten 30 s, zwei Finger zoomen auf 2 min.
  **Ja** (Besitzer, 29.12.).
- **17 FM bei Akkorden:** für jede Taste getrennt rechnen: **ja** (Besitzer, 29.12.). **14 GATE → PUNCH:** **ja** (Besitzer, 29.12.).
- **Antworten vom 29.12. zu den Vorschlägen** (Bilder gezeigt, **„so bauen“ steht noch aus**):
  - **8 GRAINS:** „1 geht in die richtige Richtung. Möglichst simpel und starke klangänderung bevorzugen“. Vorschlag 1 war: PLAY = POSITION, SCAN (Mitte steht, links rückwärts, rechts vorwärts), SIZE, DENSITY, SPRAY, PITCH RND; FORM = EDGE
    (weich bis hart), TIMING (gleichmäßig bis zufällig), COLOR (jedes Korn anders hell), REVERSE, BURST, STEREO; ECHO und SIZE RND weg (alte Songs klingen weiter). Jeder Knob muss für sich deutlich hörbar sein.
  - **10 SPECTRAL FORM:** stärker und klarer: ROBOT wirkt zuerst, die anderen danach; GATE → THIN, SCATTER → SCRAMBLE, MIRROR → FLIP.
  - **19 WARP:** 12 Modi: OFF, MIRROR, SYNC, FORMANT, BEND, PWM, STEPS, PM, neu STUTTER, SHUFFLE, FOLD, ODD/EVEN. Alte Nummern klingen weiter.
  - **4 Akku:** Bilder pro Sekunde neben der CPU-Anzeige.
- EDITOR auf einer Spur ohne Clip: **so lassen** (vibriert nur kurz).
- Alter Slicer bleibt im Menü, bis der Sampler sich beim Testen bewährt hat.
- Nicht beantwortet, also offen: die Karte „Danach“ (was nach diesem Build kommt). Vorschlag steht in `ROADMAP.md`.

## 3. Nach dem Build: Fork aufräumen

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
