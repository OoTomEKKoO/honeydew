# FORK_STATUS.md – Stand und Auftrag (31.12.)

Kurz halten: nur, was jetzt gilt. Ist ein Auftrag erledigt und vom Besitzer bestätigt, wandert er ins `FORK_ARCHIV.md` (dort gilt: nur im Notfall lesen).

## 0. Stand (31.12.): der Build „Performance, OTT, Browser mit OK“ ist gebaut, die Rückmeldung fehlt

**Umfrage:** https://claude.ai/artifact/JB35tiMgAMzK5c5sfA9ASw (slug `8b121456-190d-473f-a2e5-786114aa7634`, Sammlung `answers`). **APK:** der jüngste Lauf von „Android debug APK“ auf dem Zweig.

**Jetzt dran:** auf „Fertig“ warten, Antworten lesen, hier sichern, den nächsten Build abstimmen. **Nicht sofort losbauen.** Danach stehen an: Distortion One, Room One, Drums, Einzelstücke, EQ One, Gruppen-Solo.

**Geprüft:** alle Tests, clippy, wasm, Klang-Wächter gegen `2bc7d7e`. **Nur am Handy prüfbar:** Zurückkommen aus dem Hintergrund (schwarzes Bild), Last, Rasten von POSITION, Klang.

**Neu gemeldet (Besitzer, 31.12., nach dem Build), für später gemerkt, noch nicht gebaut:**
- **Fehler, Spur klonen (lokal behoben 1.1.):** Die Modulatoren werden mitgeklont, zeigen in der UI aber noch die alten Mappings. Sie steuern in der geklonten Spur nicht dieselben Parameter, sondern keine, oder es wird in der ursprünglichen Spur dazugerechnet.
  **Ursache (im Code gelesen):** `Song::clone_channel` kopiert `file.mods` samt `ModTarget.channel`, der noch die alte Spur nennt. Lösung: Ziele auf die eigene Spur (auch `file.modulations`, `hears`, `sidechain` auf sich selbst) auf die neue ID umschreiben, Ziele auf fremde Spuren lassen; Test über die ganze App. Schon geklonte Spuren lassen sich nicht sicher reparieren (neu klonen).
- **Last, nur wenn sichtbar:** Wavetable Osc mit mehreren Modulatoren auf POSITION und den WARP-Modi braucht viel CPU, aber nur, solange er eingeblendet ist. Öffnet man das Performance-Fenster, geht der Verbrauch sofort schnell runter.
  **Wahrscheinliche Ursache (gelesen, noch nicht gemessen):** `tunnel`/`drive` in `src/panels/fx/wavetable_osc.rs` rechnet bei bewegten WARPs jedes Bild bis zu 10 Wellen neu; bei PULL/SHIFT/SMEAR baut `bent` dafür je Welle eine ganze Tabelle, und sein Speicher greift nicht, weil sich der Wert jedes Bild ändert. Idee: hintere Wellen seltener oder gröber rechnen, die vordere bleibt flüssig. Klang bleibt unberührt. Erst messen.

**Auftrag Sting (Besitzer, 31.12.), Entwurf fertig, wartet auf seine Antworten:** dieselbe Modernisierung wie zuletzt Wavetable Osc und FM, vor allem **Klang und Workflow**. Heute: eng gedrungen, schwer zu bedienen, sehr viele Parameter; Wellenformen, Akzente und Effekte klingen „noch nicht so rund“. Gewünscht: komplett prüfen, **viele Klangbeispiele** mit Verbesserungen, **Bilder zur deutlichen Vereinfachung** ohne riesigen Verlust im Sound, genau an unser Theme angepasst, **vor allem auch der Sequencer**. Noch nichts bauen.

**Rückmeldung zum Sting-Entwurf (Besitzer, 31.12.), noch nichts bauen:**
- **Klang: Hörseite fertig, „sehr zufrieden“.** Das neue Interface findet er „ziemlich gut“, „clean“, „durchdacht und fokussiert“.
- **Das große Wavetable-Fenster in Sting ist ihm nicht wichtig:** Sting ist dafür da, Acid-Lines nach Gehör zu formen. Der Sound soll gut einstellbar bleiben, aber ohne komplexe eigene Seite.
- **Sting nur als Noten-Effekt vor dem Wavetable Osc** (der dann Accent und Slide versteht)? Er ist unsicher, das eigene Synth-Modul findet er „schon ganz cool“.
- **Sting 2.2 (Max for Live) genau ansehen:** Variationen, **Selective Randomness** (nur den Rhythmus neu würfeln, der Rest bleibt), verschiedene Engines für Bass, Leads und anderes.
- **Resonator mit Saiten und Metall**, klang schon einmal bei einem Modul wie echte angeschlagene Saiten; mit Akzenten und Filter im Sting vermutlich stark.
- **Gewünscht: zweiter Entwurf als Bilder**, dann entscheidet er zwischen beiden. Klang in Kurzform hinten anhängen, wenn Claude etwas einfällt.

**Hörseite Sting, ausgewertet (47 Karten):** fast überall **Neu**, Drives, Effekte und ganze Lines alle Neu. Richtung **Rund** (Bissig nie gewählt), Sweep **Klar**, ACCENT-Mitte bei 50 richtig, neuer Drive **Tear**, Akzent-Echo **Mit**. **Nicht gut:** Rolls (beide), die Welle Lean (und SINE>SAW). „Acid-Line, Saw“: kaum ein Unterschied.

**Sting 2 (Iftah, Max for Live 2.0 bis 2.2 und Plugin), aus Suchergebnissen, die Seiten selbst sind hier gesperrt:** vier Erzeuger Algo (Acid), Arp (spielt aus den gehaltenen Noten), Bass (findet den Grundton und baut einen Bass dazu), Counterpoint (zwei Linien, Akkorde, Bass auf vier Kanälen); Types (von zufällig bis klassisch Acid) und Density; Selective Randomness: Noten, Akzente, Gate, Oktaven einzeln vor dem Würfeln schützen; Begrenzung des Oktavbereichs; Tie; 8 Speicher, zu einer Kette verbunden (Plugin 16); Steps und Offset; Anzeige in Reitern je Spur.

**ARBEITSWEISE JETZT (Besitzer, 1.1.): keine neue APK**, weil er die letzte noch nicht ausführlich testen konnte. Die geplanten Punkte **nacheinander lokal committen, auch EQ One und den EQ im Mixer, aber nicht pushen**, bis er es erlaubt. Achtung: Was nur lokal liegt, geht mit der Cloud-Sitzung verloren; gefragt ist, ob ein Push mit `[skip ci]` (baut keine APK) als Sicherung in Ordnung ist.

**PLAN STING (Hörseite 4 ausgewertet, 1.1.), ergänzt den gültigen Stand unten:**
- **FLIP kommt:** Playmodi „Alle gut“, Flips kombiniert „Alle sind gut“ (Flip 1 am liebsten: Rhythmus verschoben, Melodie gespiegelt, Swing); einzeln am besten **Melodie** (MIRROR).
- **GROOVE mit MORPH:** der Morph gefällt („Morph“), die einzelnen Grooves aber nicht („Kaum ein Unterschied“, „Keins davon ist gut“). Also deutlich stärkere Unterschiede: nicht nur Zeit und Anschlag, auch Notenlänge und Akzente je Step; weniger, dafür klare Grooves. Vor dem Festlegen noch einmal kurz anhören lassen.
- **Filter:** Low Pass **Acid** aus Filter One gewinnt gegen Runde 1 und wird Voreinstellung; dazu Ladder (Runde 1), Clean, Scream und **Vowel**. Band Pass und Phaser nicht gewählt, **High Pass und Comb nicht gut: weglassen**.
- Altes Sting wird ganz ersetzt. Schritte beim Bau: 1. Stimme und Filter, 2. Sequencer (Reihen, Engines, CHANGE, VARY, CHAIN), 3. FLIP, 4. FX, 5. Karte, 6. Tests und Presets.

**Antworten (Besitzer, 1.1.):** Sichern mit `[skip ci]` erlaubt (Push ohne APK, bis er eine APK will). EQ je Spur fest am Ende nach dem Rack, vor dem Fader: **ja**, der ganze EQ kommt mit in diesen Stand. **Multieffekt „Stärke je Step malen“ hat ihn „so gar nicht geflasht“**: er denkt selbst nach, nicht weiter vorschlagen, bis er sich meldet. Presets für alle Plugins **später** (Ablauf: Hörseite, Behalten/Weg), auch die für Wavetable Osc. Er schrieb „Snake Umbau“; verstanden als Sting, im Chat so gesagt.

**STING, STAND DES BAUS (1.1.):**
- **1 fertig:** `crates/audio/src/sting_voice.rs` (Stimme, 15 Wellen, Filter Acid/Ladder/Clean/Scream/Vowel, 6 Drives, alles gleich laut) und `sting_effects.rs` (8 Effekte, 3 Plätze). Gegen den Entwurf gemessen: 0,15 dB (altes `klang9`, Commit 52cecb5).
- **2 fertig:** `sting_line.rs` (Step als ein Wert, DICE mit 4 Engines, VARIATION, FILL, FLIP, 7 Playmodi, 8 Grooves mit MORPH).
- **Hörseite 5** (Grooves, Engines, Variation): https://claude.ai/artifact/PxH6NVAf1d98DiYrH8sLbS (slug `b9e0e012-8d1f-426c-9194-9c3a32686779`, Sammlung `answers`, `cards10.json`, Jobs `n_*`).
- **3 bis 6 fertig (1.1.): das neue Sting ist in der App, das alte ist weg.** `sting.rs` (Takt, Chain, Parameter, `toss` für FLIP), Karte `src/panels/fx/sting.rs` und `sting/steps.rs`, ein Block hoch, fünf Seiten. Bilder: Test `the_sting_card`, `target/preview/sting_*.png`.
- **Alte Songs:** `sting::upgrade` (erkannt an der Marke in Parameter 71) nimmt Steps, Skala, Key, Länge, Rate, SWING und gleiche Knobs; `settle_stings` in `flm/read.rs` zieht Automation und Modulatoren um.
- **Selbst entschieden, ihm zeigen:** STEPS heißt auf SEQ und FLIP gleich (ein Regler); GATE hat keinen Knob auf der Karte, ist aber automatisierbar; KEEP schreibt ins nächste unberührte Pattern, sonst ins eigene; FLIP dreht höchstens drei Dinge auf einmal; + in der Chain wiederholt den letzten Eintrag.
- Unbenutzt geblieben: `Extras` in `transistor_bass.rs` (Zusätze des alten Sting). Absichtlich nicht angefasst, weil dort der Klang der Transistor Bass liegt.
- **Offen:** Presets (später, mit den anderen Modulen), Klang und Last am Handy.
- **Selbst entschieden:** ENV bewegt bei Tabellen auch SHAPE (kein eigener Knob); Mouth, Snarl, Feedback Saw heißen die drei alten Wellen; Ladder wird bei voller Resonanz klarer („Klar“).
- **CPU des sichtbaren Wavetable Osc, erledigt (1.1.):** nicht die Wellen waren teuer (unter 0,4 von 3 ms), sondern das Metall des ganzen Racks, das in jedem Bild neu gerechnet wurde. `src/ui/widgets/gear/kept.rs` merkt sich die Teile: 3,0 → 0,8 ms je Bild am Rechner, auch für alle anderen Module; gleiches Bild (Test `what_is_kept_is_what_would_be_made`). Messen: `calm_moved_wavetables` in `src/app/tests/calm.rs`. Umrisse zum Ausblenden merken brachte nichts. Am Handy noch zu prüfen.
- **EQ One und EQ je Spur (1.1.): gebaut**, nicht als APK. Modul in `crates/audio/src/eq_one*`, Karte `src/panels/fx/eq_one.rs`. Spur-EQ = letztes Modul des Racks mit `ModuleInstance::fixed` (`Rack::own_eq`, `open_eq`, `shown`), im `.flm` als `HDEq`; das Rack legt ihn beim Zeichnen beiseite (`RackPanel::show`), der Mixer öffnet ihn allein (`RackPanel::alone`). Bilder: `app_mixer_eqs_playing`, `app_mixer_eq`, `eq_one_*`.
  - **Selbst entschieden, ihm zeigen:** alte EQs bleiben in der Liste, EQ One steht vorn; Tipp auf ein Band wählt es, nochmal Tipp schaltet es aus; Doppeltipp auf einen Punkt macht ihn flach; bei LOW/HIGH CUT zieht hoch/runter die Betonung; AGAINST bleibt gespeichert; LISTEN endet, wenn das Fenster zugeht; FIND meldet erst ab 9 dB, sonst hält es gemeinsame Obertöne für Störungen; der EQ des Masters sitzt hinter einem Limiter im Rack.
- **Distortion One (1.1.): gebaut**, nicht als APK: Tube, Tape, Fold neu, Rate folgt der Taste, neuer Knob FEEDBACK (acht in einer Reihe, Bild `distortion_soft`). Sting behält die alten Kurven (`DistortionState::steady`), sein Klang bleibt gleich.
  - **Hörseite 6** (heute gegen neu, aus dem echten Modul): https://claude.ai/artifact/NYq8Vp3rZDEenjUeQG8xJM, slug `ae81a122-c0df-4a4d-88a5-feb8e247bdd2`, Sammlung `answers`. Noch nicht beantwortet, ebenso Hörseite 5 (Sting-Grooves).
- **Antworten Hörseite 6 (Besitzer, 1.1.):** Tube, Tape, Fold, Rate: **Neu**. FEEDBACK: **100 %**. PUNCH: **„Kaum ein Unterschied“**, muss deutlich stärker werden. **Erledigt:** sprang nur bei lauten, freistehenden Schlägen an; jetzt 4 bis 6 dB mehr Anschlag bei jedem kräftigen Schlag. Neue Hörseite 7: https://claude.ai/artifact/LQ5vNrDv9MZKtET6HDATmJ, slug `9d16c603-1c8c-4cdb-b859-9688b37b3519`, noch offen.
- **Antworten Hörseite 5 (Besitzer, 1.1.):** Grooves 1: keine Wahl, „Die werden aber als flüssig eingebaut also kein hartes on Off?“; Grooves 2: **Push**; **Morph**; **Mit Variationen**. Engines: keine Wahl, „Was unterscheidet die engines sind sie wirklich fundamental anders oder nur unterschiedliche presets Einstellungen der knobs im Hintergrund“.
- **Antworten Hörseite 7 (Besitzer, 1.1.):** PUNCH auf Clip „Kaum ein Unterschied“, auf Fuzz „Keins davon ist gut“. **Ursache gemessen:** Der gewählte Entwurf „Clip mit Punch“ hatte nicht mehr Anschlag (Crest 4,9 gegen 6,1 dB), sondern nur viel weniger Verzerrung (-13,7 gegen -6,2 dB); „Heute“ lief damals mit 26 dB DRIVE. Der Vergleich war also schief. Empfehlung: PUNCH raus. **Entschieden (1.1.): PUNCH ist raus.** Danach erst eine APK, dann Room One (Hörproben zuerst).
- **APK vom 1.1. (Commit `0b66799`, Lauf 53133004852):** Sting, EQ One, EQ im Mixer, Distortion One, CPU des Racks, geklonte Modulatoren. **Umfrage:** https://claude.ai/artifact/RtYsTku67qTLo27ZbtjVrQ, slug `c98de694-e00f-4dbe-9716-5da190e3af21`, Sammlung `answers`. Auf „Fertig“ warten. Die Umfrage zum Build davor ist noch unbeantwortet.
- **Erste Rückmeldung zur APK vom 1.1. (Besitzer):** (1) „Der ganz alte runde plus Button ist zurück. Der war vorher weg eigentlich glaube ich.“ (2) „bei Sting kann man Noten jetzt nicht mehr selbst verschieben?“ (3) „Was ist mit längeren Noten also Former tie ist das auch raus?“
  **Geprüft:** (1) Das runde Plus steht seit je in einem Song ohne Spur (`add_first_track`, `src/ui/main_screen.rs`), auch im Build davor; nicht durch diesen Build gekommen. (2, 3) Auf SEQ geht beides, aber nur wenn unten NOTE gewählt ist: hoch/runter Tonhöhe, zur Seite Länge (Test in der ganzen App: `src/app/tests/sting.rs`). Früher ging es immer. Auf einen anderen Step schieben ging nie. **Geklärt (Besitzer, 1.1.):** „Mein Fehler es geht über Note nicht über rythm“. Kein Umbau gewünscht.
- **Besitzer, 1.1.: „Wo finde ich den jetzt Gate beim Sting“.** Der Knob fehlt auf der Karte (stand früher auf SOUND, selbst entschieden weggelassen). Vorschlag: GATE auf SOUND zurück, neben DECAY. Antwort abwarten.
- **Antworten der Umfrage zur APK vom 1.1. (Besitzer: „noch nicht sooo intensiv getestet“).** Passt: SEQ, DICE („Steuerung braucht ein bisschen um sich einzugewöhnen“), FLIP, SOUND, EQ One, FIND, CLASH, EQ im Mixer und geöffnet, Distortion One, geklonte Spur. Wünsche und Fehler:
  - **Sting, Filterbild:** Der Punkt für den Cutoff springt bei laufendem Sound nach oben, wenn man den Knob CUTOFF dreht. „Es sind drei FX Plätze geworden.“
  - **EQ One:** einfacher A/B-Vergleich bei Änderungen, „genauso easy wie die anderen Funktionen“; ist DYNAMIC schnell genug, um auch für Kicks Platz zu machen? Band halten und Zoom-Möglichkeit; Punkte nur als Ringe mit der Nummer darüber (sie verdecken sonst die Kurve, das Fenster ist klein); Nummern überall, weil die Bandnamen nach dem Verschieben nicht mehr klar zuzuordnen sind.
  - **CPU, wichtigster Punkt:** Eine Spur mit Sting, EQ One und Distortion One kostet 30 % SOUND. „Ich Frage mich ob irgendwas ineffizient ist.“ „Beim legacy konnte man massig Module stapeln. Hier … hat nur CPU für eine Spur.“ Klang „deutlich besser geworden“, „sie sollen auch gut klingen das ist wichtig“. Offenes Rack: „Schon besser was hast du denn geändert“.
- **Antworten der Umfrage zum Build davor (`9c54fc5`, 1.1.).** Passt: FM-Wavetables, SPACE, Knopf zeigt was er tut, FM-Platte, CAPTURE, FOLLOW, Ring am Knob, Browser OK, Presets, Rack-Ordner, Rack bleibt stehen, Zurück in die App. Sonst:
  - **Klang:** „ich will keine Pferde scheu machen“, aber Wavetable Osc, FM und Filter klangen vorher „gefühlt besser“, vielleicht Einbildung; „insgesamt ein Hit der Soundqualität im vergleich zum vorigen build“. Er will beide APKs nacheinander vergleichen.
  - **OTT:** Knobs „viel zu klein geworden“, FAT kaum Wirkung, Presets bringen kaum etwas, Ergebnis nicht optimal, 5 % CPU je Stück.
  - **DROPS:** „Immernoch komischer Effekt. Rest des Sounds überlagert den Klang des Drops“ (zum zweiten Mal: Ursache suchen).
  - **Würfel im Wavetable Osc:** zu verwandte Klänge; vorne in der Tabelle am besten, hinten „müll“, nur kleine raue Spitzen. Will mehr Zufall, nicht nur eine Richtung, die rauer wird, sondern Überraschungen und „accidents“.
  - **QUALITY, Eco sound:** „Sound nicht anders wirklich null Gewinn bei CPU“. **Eco screen:** begrenzt auf 60 FPS; gut, wenn es auch das Rechnen spart und nicht nur die Ausgabe.
  - **Export:** Frage nicht gefunden; Export-Menü und seine Popups sind noch im ganz alten Aussehen.
  - **Haptik:** in der ganzen App schwammig, verzögert, auf „strong“ noch zu schwach, nicht clicky. Fehlt, wenn man einen Knob dreht und gleichzeitig eine Taste hält (SPECTRAL). Wunsch: **mehrere Haptik-Muster als Artefakt zum Ausprobieren**, für alle Bereiche.
  - **MSEG:** DRAW erzeugt viele Punkte, sie kommen zu spät, einzelne Punkte lassen sich nicht einfach löschen.
- **Haptik-Seite (1.1.):** https://claude.ai/artifact/FqD8ojq3KaM1UzG3bLWCbt, slug `781b1ed2-b36d-489a-8456-1d31c919d76b`, Sammlung `answers`, Quelle `tools/fork/haptik/`. Zehn Bereiche, je drei Muster; eine Webseite kann nur an und aus. **Ursachen im Code gelesen, am Handy nicht geprüft:** (1) `composeHaptic` in `HoneydewActivity.java` stellt bei Play, Ziehen, Karte auf und langem Drücken ein Anschwellen (QUICK_RISE, SLOW_RISE) vor den Klick: er kommt später als der Finger. (2) `haptics::play` verschluckt Tick, On, Off, Confirm, Play und Stop, solange irgendwo ein Knopf gehalten wird (`pressed_id`, von `navigation` frisch gehalten): deshalb fehlt es beim Knob, während eine Taste gehalten wird. (3) Der Tick ist das schwächste Muster (LOW_TICK), Taste auf Strong nur etwa halbe Kraft.
- **CPU gemessen (1.1., Cloud, `--release`, `tools/fork/messen/cost.rs` nach `crates/audio/examples/` kopieren; Anteil eines Kerns):** Sting 1,8 %; Distortion One 1,0 bis 1,8 % mit einer Art, 2,9 % mit A und B, 3,4 % mit FEEDBACK (rechnet alles mit 8-facher Rate); OTT 2,0; Room One 1,3; Filter One Werk 0,5 bis 0,7; EQ One Werk 0,14. Zum Vergleich alte Module: meist 0,05 bis 0,4, Distortion alt 0,07, Reverb 0,8 bis 0,9. LTO mit einer Codegen-Unit: nicht schneller, eher langsamer. APK ist schon `--release`.
  **Zusammen etwa 5 %, das Handy zeigt 30 %.** Vermutung, nicht geprüft: Android taktet den Kern bei wenig Last herunter, die Anzeige misst Zeit je Puffer; das würde auch „Eco bringt null“ erklären. Die App gibt Android keinen Hinweis (Performance Hint API, ab Android 12). Eco und QUALITY wirken außerdem nur auf Filter One und FM, nicht auf Sting, Distortion One, OTT, Room One.
- **FREIE IDEEN (Besitzer, 1.1. abends): kritisch bewerten, nicht alles aufnehmen, nichts bauen.** Er sucht Grundlegendes („nicht noch ein weiterer Saturation-Modus“), auch was der App insgesamt fehlt.
  - **FM:** klingt ihm trotz allem nicht, egal welches Verhältnis und welches Wavetable: es fehlen **Fülle und Gritt, keine hohen kratzigen Töne**. „Vielleicht ist es nicht die richtige Syntheseform.“ FM soll bleiben, aber nicht mehr im Mittelpunkt.
    **Gemessen 1.1. (ganze Engine, Taste 55 Hz, Ton gehalten, BITE 0, Modulator Sinus):** Gesamtpegel bleibt, aber der Bereich 30–120 Hz fällt mit AMOUNT und springt dabei. Sinus 1:1: -10,5 dB ohne FM, -24 bei 50, -18 bei 60, -15 bei 70, -22 bei 80. 2:1 bei 30: -34. 4:1 ab 20: -19 bis -30. Saw 1:1 ab 60: -25 bis -30 (ohne FM -13,7). Das ist das Wesen jeder FM, kein Rechenfehler; nur 1:2 bleibt eher voll (-10,5 bis -20). Nebenbefund: mit Saw steht die Welle schief (Gleichanteil bis -15 dB, kostet Aussteuerung). **Idee:** den Körper unter etwa 150 Hz vom ungebogenen Ton nehmen, FM nur darüber, Sättigung danach in den Mitten. Nur als Hörprobe heute gegen neu, noch nicht bewiesen, dass es das ist, was ihm fehlt.
  - **Herzstück: Audio und Resampling**, weil vielseitig, berechenbarer und sparsamer. Sampler „sehr nice“, SPECTRAL und GRANULAR sehr wichtig. Wunsch: ein Upgrade oder eine fehlende Funktion, einfacher, alle Funktionen behalten, Klang „richtig krass aufwerten“.
  - **Sting als MIDI-Effekt** vor jedem Instrument, Accent und Slide wirken dort passend. Seine beste Fassung: liegt Sting davor, erscheint unten in der MOD-Leiste von selbst eine Karte, und Accent/Slide lassen sich frei auf Knobs legen. Er sieht selbst die Gefahr von „viel Müll“.
  - **CAPTURE** macht Spaß (jammen, klick, rausholen). Wunsch: statt 4 Fächern viele, die Lade wächst mit; noch einfacher herausholen; mehrere markieren und zusammen herausziehen; eigene Kniffe willkommen.
  - **Arrangieren fällt ihm schwer.** Aus der Sound-Palette in CAPTURE generativ einen ersten Flow/eine Line setzen lassen, danach flippen. Stil: Techno, Psytrance, Dark, Hardtekk, nicht Hip-Hop.
- **Antwort auf Claudes Vorschläge dazu (PRINT, LINE, GRAB, Karte für Sting, FM mit festem Bass; 1.1. nachts): „Ne bin nicht überzeugt von deinen Ideen. Davon möchte ich nichts.“** Nicht bauen, nicht wieder vorschlagen. Er kennt seinen eigenen Workflow noch nicht: hat kaum produziert, immer Neues gebaut.
- **NEUER AUFTRAG (Besitzer, 1.1. nachts):**
  1. [ ] **Analyzer modernisieren, erst als PNG** (Entwurf 1.1. gezeigt: `src/ui/snapshot/analyzer_draft.rs`, Seiten SPECTRUM, PHASE, SCOPE, LEVEL, STEREO; nur die offene Seite soll rechnen; **offen: wohin PITCH, 3D und SETTINGS**). CPU war zu hoch; Scope und die anderen „sehr ungenau“, helfen nicht, Anpassungen zu finden. Beispiel: ob Kick und Bass sich in der Phase überlappen, sieht man im Scope nicht. Sinnvolle Funktionen, die Erkenntnisse bringen, gute einfache Bedienung.
  2. [x] **Drum-Editor, Plus** (fertig, lokal; `src/app/tests/drum_browser.rs`; der nächste Sound gilt immer dem, was im Kopf des Browsers steht, Plus macht einen neuen; Sounds direkt aus „My Samples“ heißen jetzt wie die Datei)**:** Der Sample-Browser auf halber Höhe soll offen bleiben, auch wenn man in der Sequenz tippt: mehrere Samples hintereinander hinzufügen, Sequenz dabei anpassen und vorhören.
  3. [x] **Browser-Filter** (ONE-SHOT und LOOP stehen fest vorne, die Typen wischt man daneben; aus dem Kopf musste nichts weg; was nirgends „Loop“ oder ein Tempo im Namen oder Ordner hat, zählt als One-Shot)**:** ONE SHOT und LOOP weiter nach vorn oder oben als Filter-Tasten (braucht man oft zusätzlich); Unwichtiges ins Drei-Punkte-Menü.
  5. [ ] **Limiter neu (1.1., danach geschrieben):** „ein richtig guter limiter/maximizer … mit ein paar anständigen presets. Nicht zu kompliziert aber universal anwendbar. Auch nicht nur ein Knopf.“ Kennt sich mit Limitern nicht gut aus. Die anderen Entwürfe will er danach ansehen. Erst PNG und Hörprobe.
     **Hörseite 9 (1.1.):** https://claude.ai/artifact/MsF31M9AWPnXJATBcfwvgm, slug `a8fa9c5e-bec7-4310-a27a-5b1245e21da6`, Sammlung `answers`, Karten `tools/fork/klang/cards14.json`. Bild: `src/ui/snapshot/limiter_draft.rs`. Klang-Entwurf: `crates/audio/examples/maximizer` (Stile CLEAN, PUNCH, WARM, HARD; LOUD, BODY, LOW, RELEASE, CEILING). Gemessen bei gleicher Lautheit: Bass unter Schlägen bewegt sich 3 statt 10 dB, Spitzen zwischen den Samples bleiben unter der Decke (heute bis 0,0 dB bei −0,3), etwa 1 bis 2 % eines Kerns hier. Noch nichts davon in der App. Geplante Presets: Club Master, Streaming, Loud Clean, Drum Bus, Bass, Synth, Vocal, Safety.
  6. **Rückmeldung zu den Analyzer-Bildern (1.1., spät):** „sieht schon wirklich ziemlich gut aus“. Ändern:
     - **Zweite Fassung verschickt (1.1., 22:30):** SCOPE als glatte Linie mit Fläche, LEVEL mit grünem Zielband statt Spitzen-Linie (Kästchen CLIPPING), STEREO von vorn (links/rechts quer, tief unten, hoch oben, rot = in Mono weg), Fenster mit Pin als Montage. Wartet auf seine Meinung.
     - [ ] **SCOPE:** Wellenform „sehr hakelig“, soll „richtig schön sein oder der Realität enorm entsprechen“, damit man damit arbeiten kann.
     - [ ] **STEREO:** gefällt noch nicht, im Visualizer „nicht eindeutig dargestellt“.
     - [ ] **PHASE** soll für alles taugen, nicht nur Kick und Bass.
     - [ ] **PIN:** Ein Pin-Symbol löst nur den Visualizer heraus; er schwebt dezent über allem, lässt sich verschieben und frei skalieren, damit man parallel am Sound schrauben kann. Ein X schließt ihn ganz, kein Minimieren. Nur beim Analyzer, andere Module bekommen keine Fenster.
  7. [ ] **Limiter:** Auf dem Master klingt damit „auf einmal vieles besser“. Richtung gut, soll „intelligente Funktionen“ haben, die den Prozess ein wenig automatisieren (Algorithmus oder mehrere), und Presets. Er ist da „noch intermediate“.
     - **Antworten Hörseite 9 (1.1.):** Drums, Beat, Akkorde: „Kaum ein Unterschied“ zwischen heute und allen Stilen; Lead: HARD, auch PUNCH; BODY: auf Drums 100 %, auf Beat und Lead kaum ein Unterschied; LOW und RELEASE: kaum ein Unterschied. Folge: Die Stile liegen bei gleicher Lautheit zu nah beieinander und fünf Regler sind zu viele; was zählt, ist die Lautheit und dass er sich selbst einstellt.
     - **„Die Darstellung von True Peak verstehe ich nicht … wie man die lesen soll … der Visualizer ist verwirrend“** → einfacher, ohne den Begriff.
     - **Neuer Entwurf:** SAFE · STREAM · CLUB · MAX (Ziel, AUTO findet den Pegel selbst), LOUD, BODY, BITE, CEILING, BEFORE. Bild verschickt; `limiter_draft.rs`.
     - **Hörseite 10 (1.1.), 20 Karten:** FLIP-Effekte STOP, ROLL, HALF, HOLD, SUCK, THROW; Limiter ohne/mit; FM mit festem Bass: https://claude.ai/artifact/8hBvvqhiJiyM2ti6NCEVCD, slug `3e4c7507-97e8-4085-b655-8a863e409712`, Sammlung `answers`, `cards15.json`, `flip.py`.
     - **Antworten Hörseite 10 (1.1.):** FLIP: STOP ja (Drums, Lead), SUCK ja (Drums, Lead), ROLL ja (Lead; Drums offen), HALF nur auf dem ganzen Beat, HOLD nein, THROW nein; die gemischten Würfe alle „Neu“. Limiter: CLUB (Beat und Drums). FM: Sinus 1:1 heute, Sinus 2:1 „Wärmer“, Säge „Bass bleibt“ (nur Idee, nichts ändern).
     - **FLIP: er will noch mehr Ideen hören und die besten sammeln**, „weil das Flip-Prinzip so gut funktioniert“.
       **Hörseite 11, 23 Karten:** LADDER, BOUNCE, BOOMERANG, SPIN UP, DOUBLE, MICRO, DIVE, TRIPLET, LATE, SCRATCH und ganze Würfe: https://claude.ai/artifact/YRxPvaLM8ypF1FsLJfpyow, slug `fe874997-6f46-409a-9938-ca650cbfb99a`, Sammlung `answers`, `cards16.json`. STEREO dritte Fassung verschickt.
       **Antworten Hörseite 11 (2.1.):** SPIN UP ja (Drums und Lead); nur auf dem Lead ja: LADDER, DIVE, MICRO, TRIPLET; nein: BOUNCE, BOOMERANG, DOUBLE, LATE, SCRATCH. Würfe: A (STOP, ROLL, SUCK) auf Drums und Lead, B auf dem Beat. Notizen: „nicht 3 Mal Roll-Effekte, das wird too much“; „die Rolls wie LADDER in einem einzigen Knob zusammenfassen, der Roll heißt und zufällig die unterschiedlichen verwendet … es dürfen nicht zu viele Knobs werden im Panel“.
       **Plan (bestätigt 2.1.):** weiter sechs Knobs: ORDER (+ MICRO), REVERSE (+ SUCK), ROLL (bisher REPEAT; gleichmäßig, schneller werdend, LADDER, TRIPLET), PITCH (+ DIVE), TAPE (STOP, SPIN UP), GATE (mit DROP zusammen).
     - **STEREO „wird wohl so passen“** (2.1.).
       Danach: „Ich fände doch deinen ersetzten Stereo-Scope-Entwurf besser“ → nachfragen, welche der drei Fassungen (Bild A/B/C verschickt).
     - **Flip-Fach:** die vier Felder bleiben, mit dem Song gespeichert, KEEP hält fest, Ziehen auf Timeline und in den Sampler.
     - **Umfang bestätigt: FLIP, Limiter, Analyzer, alles wie abgesprochen, aber: „vorher nochmal nennen was drin ist und auf mein Go warten“.** Bis zum Go nichts bauen.
     - **GO (2.1.): „A und Go“.** STEREO wird Fassung A (Balken über der Tonhöhe, `git show c5313c2^:src/ui/snapshot/analyzer_draft.rs`). Gebaut wird lokal, APK erst auf Ansage. Stand: [x] FLIP-Klang (`clip_edit/figure.rs`) [x] FLIP speichern (`song/flips.rs`, Chunk `HDFl`) [x] FLIP ziehen [x] Limiter (`limiter_one`, Typ 1023; Presets im Kopf der Karte statt eines zweiten Felds unten) [x] Analyzer-Seiten (`crates/audio/src/analyzer.rs`, `analysis/analyzer.rs`, `panels/fx/analyzer.rs`) [x] Pin-Fenster (`ui/pinned.rs`). **Alles gebaut; APK bestellt (2.1.: „baue schon die Apk“), Lauf 53259822570 auf `7551397`. Umfrage-Seite: Artefakt `3af49631-cda1-4c26-9700-5513e617f75e` (Sammlung `answers`); Hörseite 8 (OTT/DROPS, noch ohne Antworten): `2f563651-e828-4544-bb88-26ce43df60f8`. Danach: sein Feedback hier sichern, dann Übergabe an eine neue Sitzung.** Selbst entschieden: 3D weg, INPUT, TUNING, HEARS, METER, SCALE, DC BLOCK im ☰-Menü; Seite wechseln ist kein Undo-Schritt; zweiter Tipp auf den Pin schließt das Fenster
     - **Analyzer: 3D fällt weg** (braucht er nicht). STEREO: „Prinzip ist gut, sieht aber optisch halbgar aus“ → schöner zeichnen.
  8. [ ] **FM-Klang: erstmal nichts ändern**, nur die Hörprobe mit Claudes Idee (voller Bass) zeigen.
  9. **FLIP im Audio-Editor** („ziemlich nice“, das Würfeln der Flips „ziemlich geil“):
     - [ ] Fehler: Der Stand hält nicht, wenn die App geschlossen wird.
     - [ ] Die gewürfelten Flips unten sollen dauerhaft gespeichert bleiben und sich direkt aus dem Fach auf die Timeline oder in den Sampler ziehen lassen wie bei CAPTURE. Das Ergebnis ist ein neues Sample, das Geflippte fest eingerechnet.
     - [ ] Ein paar neue Effekte für FLIP ausdenken: sinnvoll, nicht übertrieben, nicht heftig, nicht einfach Saturation; im Geist von PITCH, REVERSE, ORDER, REPEATS. **Erst Hörprobe**; die Bedienung danach gemeinsam.
  4. **Für später auf der Liste:** ein guter **Drum Synth**, gut zu bedienen, Richtung „Tekno“ von Baby Audio, aber besser (damit war er sehr unzufrieden).
- **AUFTRAG (Besitzer, 1.1.): kleiner Build mit den Fixes, lokal, noch keine APK** („falls nochwas dazu kommt bei meinem testen“). Zur Leistung: „Die App sollte schon in der Lage sein die Leistung zu bekommen von meinem Gerät … wenn wir auf Sparflamme regeln bringt das nix“, Klang darf nicht leiden, „Es soll nur nicht wieder auf 10% Akku und warmen Prozessor gehen. Aber wir können es probieren.“ Reihenfolge bestätigt:
  1. [x] CPU: Distortion One, OTT, Sting sparsamer, Ausgabe Zahl für Zahl gleich (Tube 3,1 → 1,8 %, Tape 2,7 → 1,7, OTT 1,8 → 0,9, Sting etwa ein Fünftel weniger Befehle); Android bekommt gesagt, wie lange der Klang braucht (`Tempo` in `HoneydewActivity.java`, ab Android 12). **Ob das Handy dadurch weniger % zeigt und kühl bleibt, kann nur der Besitzer prüfen.**
  2. [x] Haptik: Ticks beim Halten einer Taste, kein Anschwellen vor dem Klick, und seine Muster von der Haptik-Seite (Besitzer, 1.1.; Dauer in ms wie dort gefühlt, in `chosenHaptic` in `HoneydewActivity.java`, gilt für STRONG, darunter weicher): Knob **Trocken** und Taste/Pad **Klick** bei 60 % Stärke; bei 150 %: Knopf/Menü **Satt**, Schalter **Trocken**, Liste **Trocken**, Play/Stop **Satt**, Fenster rastet **Klick**, lange drücken **Klick**, geht nicht **Trocken**. Zum Ziehen (Note, Clip) keine Antwort: bleibt wie bisher. Knöpfe (`Kind::Button`) und Listenzeilen (`Kind::Row`) haben jetzt eigene Haptik. **Gefühl nur am Handy prüfbar.**
  3. [x] EQ One: Ringe mit Nummer darüber (auf Wunsch vom 1.1. schlank, „filigraner“), Nummern überall, Zoom mit zwei Fingern (doppelt tippen stellt zurück), A/B im Fuß (A = wie beim Öffnen). DYNAMIC gemessen: weicht der Kick nach etwa 12 ms aus und ist erst nach 260 bis 330 ms ganz zurück; schneller wäre eine Klang-Änderung, kommt auf die Hörseite
  4. [x] Sting: GATE zurück auf SOUND neben DECAY; Cutoff-Punkt springt nicht mehr
  5. [ ] OTT: größere Knobs fertig; mehr Wirkung offen (erst Hörprobe)
     **Ursache (gemessen 1.1.):** FAT ändert fast nichts, weil die Bänder nach dem Drücken etwa 20 bis 26 dB unter voll liegen und die weiche Kante dort noch gerade ist; und DEPTH 100 ist 4 dB leiser als 70.
     **Hörseite 8 (1.1.):** https://claude.ai/artifact/6r2k6RmvPDzKopWuC7oSeb, slug `2f563651-e828-4544-bb88-26ce43df60f8`, Sammlung `answers`, Karten `tools/fork/klang/cards13.json`. OTT: A Fett (FAT-Antrieb 9x, Endstufe 2x), B Dicht (FAT 4x, Anheben 0,92 statt 0,76, 18 statt 60 ms, RELEASE halb, bis −90 dB, Linie +5 dB, Höhen +1, Endstufe 2,5x), C Beides und heller (FAT 10x, wie B, Höhen +4, Endstufe 3x). EQ DYNAMIC beim Kick, Steigen/Fallen/Pegel in ms: heute 8/140/10, Mittel 4/90/6, Schnell 2/60/4. Noch nichts davon eingebaut.
  6. [x] runder Plus-Button weg: fertig. MSEG: fertig (nach DRAW nur noch die nötigen Punkte, nach 1,5 s; Löschen verzeiht einen wackelnden Finger). Export-Menü: **„So einbauen“ (Besitzer, 1.1.)**, eingebaut (`src/ui/save_dialog/sheets.rs`), auch für Presets, Sample-Namen und Spur als MIDI; das alte Band ist weg. Tipp daneben schließt nur erst die Tastatur, dann das Menü. Der MIDI-Import hat noch das alte Aussehen, nicht beauftragt.
  7. [x] **Stufen greifen (Besitzer, 1.1.; `src/ui/stairs.rs`: Linie hebt und senkt die Stufe, Kante schiebt die Grenze, Löschen schließt die Lücke, Punkte an Stufen nicht mehr gezeichnet):** in gestufter Automation und im Modulator (MSEG) nicht die einzelnen Punkte verschieben, sondern die Stufen, also die Linien, die zwei Punkte verbinden: „Draw stepped erst zeichnen dann verschieben“.
  Danach mit Hörproben: DROPS, Würfel im Wavetable Osc, Room One.
- **Danach:** Room One (kleiner Raum), Drums, Gruppen-Solo, Einzelstücke.

**Lokal erledigt:** Spur klonen nimmt die Ziele der Modulatoren auf die neue Spur mit (`Song::clone_channel`, Test `a_cloned_tracks_modulators_move_its_own_knobs`). Danach: Last des sichtbaren Wavetable Osc.

**MULTIEFFEKT, Besprechung (1.1.), noch nicht entschieden.** Handbuch von Infiltrator jetzt ganz gelesen (Datei nur in dieser Cloud-Sitzung). Kern dort: 10 Plätze in Reihe; je Platz ein Hauptknob, den eine eigene gezeichnete Kurve bewegt; ein Raster mit 32 Steps und einer Reihe je Effekt schaltet die Plätze an und aus; Reihen würfeln (auch „immer nur einer je Step“); Kurve neu starten bei lautem Ton oder Note; Hauptknob rastet auf eine Skala; je Platz Glide, Stereo, Gain, Mix; am Ende Drive, Kompressor, Clean Bass; Macros.
- **Vorschlag:** ein Modul, das auch SHARD ablöst. Sechs Reihen (je ein Effekt) über 16 Steps, der Finger malt je Step die Stärke; Tipp auf eine Reihe zeigt Kurve und Knobs. Effekte aus unseren guten Modulen, wenige und ausgesucht. DICE je Reihe, FLIP und GROOVE wie in Sting, LOW KEEP. Kein eigenes LFO- und Macro-System (MOD-Leiste).

**STING, GÜLTIGER STAND (Besitzer, 1.1.): Klang aus Hörseite 1, einfache und tiefe Bedienung, perfekte Details statt neuer Ideen.**
- „Die erste Runde war noch am besten, der Rest war nichts mehr.“ **Verworfen: zweiter Klang je Akzent, LOOP, Saiten und Metall.** Nicht wieder vorschlagen. Wichtig sind ihm Abwechslung in den Sequenzen und ein Workflow mit „Flow“.
- **Antworten Hörseite 3:** überall „Normaler Akzent“ und „Ohne“. Von den alten Wellen nur **Vowel, Growl, FB Saw** neu gemacht gut; Sync, Bytebeat, Spectra, Metal, Pluck nicht; Notiz bei Reso: klingt neu alles nach Saw. Comb Saw ohne Antwort.
- **Klang für den Build:** Stimme „Rund“ aus `examples/klang9.rs` (Werte der ersten Runde), Sweep „Klar“, ACCENT-Mitte 50, Rolls **Gleichmäßig** (`Roll::Even`), Wellen ACID, die neuen aus Runde 1 ohne Lean, dazu Vowel, Growl, FB Saw der alten; Drives Tube, Clip, Fold, Bits, Transistor, Tear; Effekte aus Runde 1 (Phaser, Comb, Formant, Ring, Shift, Ensemble, Widener, Accent Echo).
- **Bild für den Build:** `sting_last_*` aus `prototypes/sting/draft.rs`: SEQ (Reihen mit eigenem Würfel, SWING), DICE (ENGINE Acid/Bass/Lead/Arp, WILD bis VARY, CHANGE, DICE/VARIATION/FILL/BACK, CHAIN), SOUND (Filterkurve, 12 Knobs, WAVE, DRIVE), FX (drei Plätze mit je vier Knobs).
- **Rückmeldung (Besitzer, 1.1.):** Keine Songs mit Sting, die gleich klingen müssen: **altes Sting darf ganz ersetzt werden.** Trotzdem noch nicht zufrieden: zu wenige Wellen und Filter? Vorhandenes weiter ausfeilen, z. B. statt einfachem SWING **viele sinnvolle Groove-Presets, durch die man morpht**; eine vorhandene Sequenz schnell und einfach **flippen** (verwandt und vertraut, trotzdem komplett anders), ebenso **Playmodi**; **Filter aus Filter One** übernehmen. Fragt, was sonst für den Build geplant war. Noch nicht bauen.
- **Vorschlag dazu (1.1.), wartet auf „Fertig“:** neue Seite **FLIP** (`sting_flip` in `draft.rs`). Die geschriebene Sequenz bleibt unverändert (grau im Fenster), farbig läuft die gedrehte Fassung. GROOVE-Liste mit MORPH (fährt durch alle Grooves) und DEPTH (Zeit, Anschlag je Step; ersetzt SWING), PLAY-Liste (Forward, Backward, Ping-Pong, Random, Zigzag, Dreier, Spirale) mit LENGTH und REPEAT, sechs Knobs RHYTHM, NOTE, ACCENT (Reihen gegeneinander drehen), MIRROR, SPREAD, THIN. Alle auf null = Original. Tasten FLIP (würfelt nur diese Knobs), ORIGINAL, KEEP (in den nächsten freien Platz).
- **Filter:** Hörseite 1 hatte nur ein Filter. Vorschlag: das Filter der ersten Runde bleibt die Voreinstellung, dazu Arten und Charaktere aus Filter One (im Entwurf klingt es, Last am Handy offen). Liste oben links in der Filterkurve.
- **Hörseite 4:** https://claude.ai/artifact/RKW1RsryWQgy6vVbdy1kwW (slug `c4f09796-9fd4-42f7-97bf-5414263c20e5`, Sammlung `answers`, 9 Karten, `cards9.json`).
- **Wartet auf:** sein Ja zu den Bildern und „so bauen“. In denselben Build die zwei gemeldeten Fehler (geklonte Modulatoren, CPU des sichtbaren Wavetable Osc).

**Rückmeldung zu Entwurf 2 (Besitzer, 31.12.), noch nichts bauen:**
- **Hörseite 2 (Saiten, Metall, Rolls) überzeugt nicht:** Effekte wirken nicht nützlich und färben nicht vielseitig. Hörseite 1 war „echt ziemlich gut“, die Verbesserungen am Grundklang sind wichtig und bleiben.
- **Die alten 41 Wellen:** viele Grundideen gut, nur redundant (mehrere FM-Fassungen). Sie sollen „gepimpt“ werden, nicht einfach wegfallen.
- **Effekte:** nicht überladen, aber vielseitig; Spaß am Graben, neue Sweet Spots finden.
- **Bedienung:** „ganz okay“, aber der letzte Schliff fehlt, der Workflow „klickt“ nicht. Gesucht: ein **Twist**, der das Modul auf ein neues Level hebt, logisch und sinnvoll, ohne es auseinanderzunehmen oder aufzublähen (im Rack kann man Effekte dahinter schalten).
- Fragt nach Modi (Engines) und Selective Randomness, und ob er unrealistische Erwartungen hat.

**Hörseite 2, Antworten:** Saiten und Tear „Keins davon ist gut“ (Notiz: klingt wie ein Sample obendrauf, nicht wie ein Resonator, der den Klang färbt), Metall und Menge ohne Wahl, Rolls **Gleichmäßig**. Der STRING-Platz ist damit verworfen.

**Dritter Sting-Entwurf (31.12.), wartet auf „Fertig“ und sein Urteil zum Twist:**
- **Twist: Jeder Akzent ist ein zweiter Klang.** NORMAL und ACCENT umschalten; in ACCENT zeigt jeder Knob mit dem Ring der MOD-Leiste (orange), wohin ein Akzent ihn bringt. Stärke je Step = wie weit; Slides gleiten hinüber. Die Steps stehen oben auf SOUND und FX als Balken. Der Würfel daneben würfelt nur den Akzent-Klang. Das kann kein Effekt dahinter im Rack, weil er die Akzente nicht kennt.
- **LOOP und TUNE** statt Saiten: der Klang läuft hinter der Lautstärke zurück ins Filter, auf die Note gestimmt.
- **Alte Wellen** behalten und säubern, Doppelte zusammenlegen (mehrere FM-Fassungen).
- **Seiten:** SEQ und DICE aus Entwurf 2 (Engines, CHANGE = Selective Randomness), SOUND und FX neu (`sting_three_*`). FX nur zwei Plätze, dieselben vier Knobs. ATTACK und BITE ohne Platz, GLIDE und SWING sollen auf SEQ.
- **Hörseite 3:** https://claude.ai/artifact/PiRo3wkcRZFMCiNZMNBN1L (slug `b7f1d32e-1609-4448-85e7-27d6364b47e7`, Sammlung `answers`, 17 Karten, `cards8.json`). Engines sind noch nicht hörbar gemacht.

**Zweiter Sting-Entwurf (31.12.), wartet auf seine Wahl (Entwurf 1 oder 2) und „Fertig“ zur Hörseite:**
- **Hörseite 2:** https://claude.ai/artifact/PFinvDcB4wqj7rn7ojCKze (slug `b43737e5-0be7-4259-b1a9-9765f74af3af`, Sammlung `answers`, 6 Karten: Saiten, Metall und Holz, Menge, Länge, mit Tear, Rolls; `cards7.json`).
- **Bilder:** `sting_two_*` aus `prototypes/sting/draft.rs`. **SOUND** ohne Wavetable-Fenster: Filterkurve zum Ziehen (CUTOFF, RESO; blass, wie weit ein Akzent öffnet), WAVE nur eine Liste mit SHAPE, DRIVE eine Liste mit Knob. **SEQ:** Reihe RHYTHM/NOTE/ACCENT/SLIDE/ROLL und ein Würfel, der nur die gewählte Reihe würfelt. **DICE:** ENGINE (Acid, Bass, Lead, Arp), WILD, DENSITY, RANGE, ACCENT, SLIDE, Reihe CHANGE (leuchtet = wird gewürfelt), DICE, VARIATION (Abwandlung in den nächsten freien Platz), FILL, BACK, CHAIN. **FX:** STRING als fester erster Platz (Steel, Nylon, Sitar, Plate, Bell, Wood; RING, BRIGHT, ACCENT, MIX), dann zwei freie Plätze.
- **Gegenüber Entwurf 1 ohne eigenen Platz:** ATTACK, VARY, SWING, HOLD (Halten durch Ziehen der Note), LOCK (dafür CHANGE), ein FX-Platz.
- **Empfehlung zur Frage Synth oder Noten-Effekt:** Synth bleiben, eigene schlanke Stimme, nur die Tabellen mit dem Wavetable Osc teilen; später eine Taste, mit der Sting das nächste Instrument samt Accent und Slide spielt (ROADMAP „Sting als MIDI-Effekt“).

**Sting geprüft (31.12.), in der App ist nichts geändert:**
- **Hörseite** https://claude.ai/artifact/71g4VJfgQWfDWZ4gDQcJ5P (slug `30aee753-fd4e-49ac-98bb-c3765d84790a`, Sammlung `answers`, 47 Karten; `examples/klang9.rs`, `tools/fork/klang/cards6.json`). **Bilder:** `prototypes/sting/draft.rs` (oben steht, wie man sie wieder zeichnet). Schreibt er „Fertig“: Antworten lesen, dann Build abstimmen.
- **Gefunden, Klang:** gebundene Noten fallen bis 40 dB ab, weil das Filter schon zu ist; CUTOFF reicht ohne Hüllkurve nur bis etwa 1 kHz; der Hochpass (205 Hz) macht Sting ab Werk dünn (BODY 0); Akzente sind ein kurzer Knall ohne Aufbau, nur an/aus; Filter ohne Sättigung; Unison mono; Sub läuft durchs Filter; Drives ohne Oversampling (Crush: Störtöne nur 11 dB leiser als der Ton); LFO stellt den Cutoff in Stufen von 64 Samples; Comb und Ring haben feste Tonhöhen; Widener löscht in Mono.
- **Gefunden, Bedienung:** etwa 260 Parameter, 41 Wellen, zwei eigene LFOs (doppelt zur MOD-Leiste), zwei Sätze für vier FX-Plätze, drei winzige Reihen ACC/SLD/TIE.
- **Entwurf Klang:** Stimme mit doppelter Rate und weicher Sättigung im Filter, CUTOFF 30 Hz bis 6 kHz plus Hüllkurve, Akzentstärke je Step und Aufbau über mehrere Akzente, FM-Wavetables statt der Wellenliste (plus ACID), Drives aus Distortion One, Comb und Ring auf die Note gestimmt, Accent Echo.
- **Entwurf Bild:** Seiten SEQ, DICE, SOUND, FX in **einem Block**; im Sequencer wählt eine Tastenreihe NOTE/ACCENT/SLIDE/HOLD/ROLL, was der Finger ändert (wie VALUES im Drum-Editor). Zweite Fassung mit zwei Blöcken, Sequencer immer sichtbar.
- **Fiele von der Karte weg:** eigene LFOs (dafür MOD-Leiste), NOISE, PW, WOBBLE, KEY TRACK, DIR, LOOP, SEED, TRANSPOSE, LIVE, Hüllkurvenformen, zweiter FX-Satz. **Offen:** alte Sting-Songs. Vorschlag: sie behalten den alten Klang, nur neue Stings bekommen den neuen.

**Von Claude selbst entschieden:** DROPS SHORT/MID/LONG 20/45/80; SPACE DELAY bis 8/16; FOLLOW heißt THRESHOLD/ATTACK/RELEASE; FAT im OTT ab Werk 90 %, gilt auch in vorhandenen Songs; Eco screen 30 Bilder/s; Racks ohne Instrument in „Effects“; POSITION höchstens 9 Rasten; OK nicht bei Slicer-Loops, Effekten, Plugins.

**Erste Rückmeldung (Besitzer, 31.12., Chat; Genaueres folgt), erst nur prüfen, Commit nur nach Absprache und nur lokal:**
- Klang „tausend mal besser“, FM „deutlich deutlich besser“, Filter One deutlich besser: **so lassen.**
- Filter One braucht zu viel CPU (S26: 15 % für ein Modul, der Wavetable Osc mit FM 0,1 % laut Anzeige). Ursache suchen, **Klang darf nicht schlechter werden.**
- FM mit Sinus: Beim Drehen von AMOUNT springt der Klang etwa alle 10 Schritte schlagartig. Normal oder Fehler?
- Rack: Filter One stand oben im Fokus (letztes Modul). Öffnet man die MOD-Platte (RANDOM auf CUTOFF), springt das Rack zum Wavetable Osc darüber. Das Modul im Fokus soll oben bleiben.

**Geprüft (31.12.), noch nichts geändert, wartet auf Absprache:**
- **Rack, Fehler bestätigt:** Mit offener Platte wird das Rack höher (`TWO_U` in `src/app.rs`), der Scrollbereich dadurch kürzer, und die Position wird aufs Ende geklemmt. Auch nach dem Schließen bleibt der Synth oben. Lösung: Modul im Fokus merken und unter dem letzten Modul leeren Platz erlauben, solange die Platte offen ist. Test: Rack mit Wavetable Osc und Filter One, RANDOM, auf „Filter One“ im Header tippen, Platte auf und zu, das Filter bleibt oben.
- **Filter One:** Fast alles kostet das Rechnen mit 4-facher Abtastrate für zwei Seiten (Cloud: Clean 1,6 %, Warm 3,1 %, Ladder/Acid 3,9 %; das Ausrechnen der Knöpfe nur 0,2 %, RANDOM kostet nichts extra). Ideen ohne Klangverlust: sind beide Seiten gleich, nur eine rechnen (etwa halbe Last, bitgleich); sonst beide Seiten zusammen in einem Schritt rechnen (Gewinn noch zu messen).
- **FM-Stufen, kein Rechenfehler:** Mit Sinus als Träger ist alles stufenlos. Bei Trägern mit steiler Kante (Säge, Rechteck) läuft die Welle ab einer Schwelle an der Kante kurz rückwärts, und eine neue Falte erscheint auf einen Schlag (1:1 und 1x bei AMOUNT 38,5; bei 4x bei 10; Verlauf passt zur Theorie). Gilt für jede FM dieser Art. Der Startpunkt der FM-Welle könnte das verschieben, wäre aber eine neue Funktion.

**Zweite Rückmeldung (Besitzer, 31.12.), noch nicht gebaut, Plan wird abgestimmt:**
- **Klang von FM und Wavetable Osc im Stand `2bc7d7e` ist gut: sichern, darf nicht wieder kaputtgehen** (Eintrag in `STAENDE.md`). „Der Sound ist heilig“: CPU nie auf Kosten des Klangs sparen.
- FM-Stufen: klingen echt, so lassen. Erledigt.
- Rack: die Lösung „perfekt, genau so“.
- Filter One: Halbierung bei gleichen Seiten gewünscht. Mehr Last bei echtem Stereo ist ok, FM darf auch etwas kosten; das Filter soll nicht noch einmal so viel brauchen.
- Prüfen, ob Multicore und GPU sauber genutzt werden. Dazu Einstellungen, mit denen man **bewusst und zeitweise** Leistung gewinnt (außer Puffergröße).
- **FM-Wavetables überarbeiten:** die eingebauten klingen nicht gut (Saw in Basic Shapes nicht wie besprochen). Alle prüfen, Unnötige raus, vielseitige sinnvolle Startpunkte für FM. Statt Sinus, Saw usw. einzeln **ein Wavetable „Basic Shapes“**, automatisch geladen, Start auf Sinus, saubere Wellen.
- **POSITION rastet ganz leicht ein** und klickt kurz, wo eine echte Welle des Wavetables steht (alle Wavetables, darf die normale Knob-Vibration nicht stören).
- FM-Platte: POSITION (Scan) ganz nach rechts wie im Wavetable Osc, FEEDBACK und BITE rücken eins nach links.
- FM-Fenster: BITE und FEEDBACK auch bei Wavetables in der Welle zeigen, nicht nur bei den Grundwellen. Klang bleibt gleich.
- Fehler: Mit eigenem Wavetable im FM wird die Liste der Standard-Wavetables eine einzige lange Spalte, obwohl Platz ist.
- **Browser, wenn er über ein Instrument geöffnet wird (Preset, Sample, Wavetable):** Tipp lädt den Sound sofort ins Instrument, die Sequenz läuft damit weiter; kein normales Vorhören. Der Play-Knopf wird zum OK-Knopf, sobald ein anderer Sound probiert wird. OK behält und schließt. Schließen ohne OK (runterschieben, Pfeil) stellt den alten Sound wieder her. Über SAMPLES in der Transportplatte bleibt alles wie bisher, Wavetables sweepen dort einmal durch.
- **Rack-Presets:** beim Speichern automatisch in einen Ordner mit dem Namen des Hauptinstruments (das erste Instrument im Rack; Note-Effekte davor zählen nicht).

**Entschieden (31.12., Fragen-Panel):**
- Ablauf: **erst Hörseite (FM-Wavetables heute gegen neu) und Bilder** (FM-Platte, Browser mit OK), dann bauen. Bis dahin nichts am Code ändern.
- Sparmodus: **ECO SOUND** (Filter One und FM beim Abspielen 2x statt 4x) und **ECO SCREEN** (weniger Bilder je Sekunde), beide normal aus, **eindeutig unter den Sound-Einstellungen der App**. Am normalen Modus darf nichts kaputtgehen; Export und Freeze immer voll.
- FM-Liste: **nur Wavetables** (Basic Shapes und die neuen, ohne NOISE). Alte Songs behalten ihre Welle.
- Notizen dürfen auf den Arbeitszweig hochgeladen werden (gilt nur für Notizen).

**Hörseite und Bilder gezeigt (31.12.), warten auf Antwort:**
- Hörseite „Hörproben FM-Wavetables“, 13 Karten: https://claude.ai/artifact/Ht5hSMCoMEw1sQ5ihs29sQ (slug `88b40baa-e223-401d-99f7-51bf0c087213`, Sammlung `answers`). Die Formeln der neuen (Lean, Fold, Kick, Stack, Zap, Talk, Deep, Stairs, Swirl, Metal, Growl, Basic Shapes mit steigender Saw) stehen in `examples/klang8.rs`, die Karten in `tools/fork/klang/cards4.json`.
- Bilder: FM-Platte (POSITION rechts, Welle mit FEEDBACK und BITE auch bei Wavetables), FM-Liste, Browser mit OK, Gruppe ECO in Einstellungen → Audio.
- **Ursache der langen Spalte:** Ein langer Dateiname macht jede Spalte so breit wie er selbst (`widest` in `src/ui/sheet.rs`). Lösung: seine Breite auf ein Drittel begrenzen.
- **„Multi core“ ist auf Android von Haus aus aus** (`src/settings.rs`). Erst die Lücke mit den 64 Frames schließen, dann neu messen und über den Startwert reden.
- Alte Songs müssen die alten FM-Wavetables behalten (Nummer in `ours`): neue Nummern hinten anhängen, alte nur nicht mehr anbieten.

**„SO BAUEN“ (Besitzer, 31.12., nach Hörseite 5). OTT: Fassung A (feine Balken). Basic Shapes: nur Rund.** Ohne Rückfragen durchbauen, Fragen ans Ende. **Wenn nur noch gewartet wird (CI, APK): Push-Nachricht an ihn, damit schon weiter geplant werden kann.**

Neu gemeldet, mit prüfen (nicht kritisch): Seit einem der letzten Builds kommt die App nach dem Verlassen manchmal mit **schwarzem Bild** zurück, lädt alles nach, und Fenster sind nicht mehr so offen wie vorher.

Baufortschritt (Häkchen = im Zweig, geprüft in den eigenen Tests):
- [x] 1 Klang-Wächter gegen `2bc7d7e`
- [x] 2 FM-Wavetables neu (Basic Shapes Rund, Lean, Fold, Kick, Stack, Zap, Deep, Twist, Metal, Growl; alt bleiben Vowels, Phase Scramble), Liste nur Wavetables, RING raus
- [x] 3 Würfel etwas glatter
- [x] 4 DROPS Langer Fall, Kurve mit Deckel
- [x] 5 SPACE neu
- [x] 6 OTT: Klang Fett, Karte A
- [x] 7 Filter One: eine Seite rechnen, wenn beide gleich sind
- [x] 8 Mehrere Kerne auch bei bewegtem ENVELOPE
- [x] 9 QUALITY je Spur, Eco sound, Eco screen, Frage vor dem Export
- [x] 10 Rack: Modul im Fokus bleibt oben
- [x] 11 Browser mit OK aus dem Instrument (Samples, Wavetables, Presets; nicht bei Slicer-Loops und Plugins)
- [x] 12 Rack-Presets in Ordnern, auch die alten
- [x] 13 FM-Platte: POSITION rechts, Welle mit BITE/FEEDBACK, lange Spalte, POSITION rastet leicht ein
- [x] 14 MSEG: Punkte 5 s nach DRAW; CAPTURE: Play rechts; Ring am Knob; Begriffe; VAR und Überlappung; Envelope-Linie
- [x] 15 Schwarzes Bild beim Zurückkommen
- [x] 16 Prüfungen, APK, Umfrage, Push-Nachricht

**Dritte Rückmeldung (Besitzer, 31.12.): Umfrage, Hörseite, Chat. Alles gelesen:**
- **Klang ist „wirklich gut“: Stand `2bc7d7e` als optimal sichern**, Verbesserungen im nächsten Build. GRANULAR mit DENSITY „unfassbar viel besser, genau was ich wollte“, FORM › TONE „perfekt“, SPECTRAL „wirklich gut“. FM flüssig: 16x, 7 Stimmen und Akkord bei 50 % ohne Knacken, „angemessen“.
- **Passt:** Bilder (FM-Platte, FM-Liste, Browser mit OK, ECO-Schalter in den Einstellungen). **Rack-Presets: auch die schon gespeicherten einsortieren.**
- **Hörseite:** neu gewinnt bei Saw, Lean, Fold, Kick, Stack, Zap, Deep, Metal, Growl. **Alt behalten: Vowels und Phase Scramble** (statt Talk und Swirl). **Keins gut: Basic Shapes (ganzer Weg) und Stairs/Bit Crush.**
- **RING** klingt gegen FM „richtig kacke“.
- **DROPS:** klingt auch bei Mix 100 % wie parallel zum ungefilterten Klang, zwitschert schlechter als in der Hörprobe; die Kurve im Fenster stößt oben an und wird abgeschnitten.
- **Wavetable Osc:** VARY heißt VAR, auch bei GLIDE und DRIFT überlappt der Text bei 100 %.
- **Würfel:** Richtung stimmt, aber oft viele feine, rauschartige Stellen mit hoher Frequenz und wenig Höhe.
- **Envelope:** sehr gut. Fehler: SUSTAIN auf 0 und DECAY ganz nach oben gekrümmt, dann fällt die Linie am Ende senkrecht auf den Punkt; sie soll sauber bis zum Punkt laufen.
- **MSEG:** 5 Sekunden nach DRAW sollen von selbst die Punkte kommen und SHAPE auf OWN wechseln.
- **CAPTURE:** PLAY und SNAP tauschen, PLAY ganz rechts und mit unserem Play-Zeichen statt Text.
- **FORM › SPACE:** kaum ein Unterschied (Antwort „später“).
- **Ring am Knob:** Die Farbe des Modulators liegt immer oben. Heute deckt bei bipolar die Farbe des Knobs einen Teil zu.
- **Bekannte Begriffe bei den Modulatoren:** nicht „What moves it“, nicht SWINGS, sondern POLARITY mit UNIPOLAR/BIPOLAR usw.
- **OTT** klanglich und optisch auf das neue Niveau heben, klingt nicht so fett, wie er sollte.
- **Qualität je Spur:** eigentlich nicht global, sondern in den Track- oder Rack-Optionen ein Schalter mit etwa 3 Stufen, der Klangqualität und CPU senkt („überleg dir mal, was da sinnvoll wäre“). Die beiden ECO-Schalter in den Einstellungen bleiben zusätzlich.

**Entschieden nach der dritten Rückmeldung (31.12., Fragen-Panel):**
- **Ein Build, vorher zweite Hörseite** (OTT, DROPS, Würfel, SPACE, Basic Shapes, Ersatz für Stairs) **und Bilder** (OTT-Karte, Begriffe, Ring am Knob, QUALITY, CAPTURE). Dann „so bauen“.
- **QUALITY je Spur** im Menü ☰ des Racks: FULL (genau wie heute), ECO (Filter One und FM 2x), LOW (1x). **Vor dem Export fragen**, ob alles auf FULL gerechnet wird oder wie eingestellt (nur wenn eine Spur nicht auf FULL steht).
- **RING komplett raus**, ohne Rücksicht auf alte Songs (es gibt noch keine damit). TYPE fällt weg.
- Formeln, Karten und Hörproben dürfen auf den Arbeitszweig (baut keine APK).

- **Klang-Wächter zuerst:** Vor der ersten Code-Änderung des Builds Tests schreiben, die den Klang der Sound-Referenz `2bc7d7e` (`STAENDE.md`) festhalten.

**Hörseite 5 und Bilder gezeigt (31.12.), warten auf Antwort:**
- „Hörproben Runde 5“, 13 Karten: https://claude.ai/artifact/NdiezxNmasopE9tZZp91Jy (slug `af305bc5-9479-48d1-92ff-bf5b2067d4c2`, Sammlung `answers`). Rechnen: `klang8 <F> second`, `neu5.py <F> <Klänge> twice`, `klang7 <Klänge> liste5.txt`, `neu5.py <F> <Klänge>`, `seite.py <F> cards5.json <out>`. Formeln: `examples/klang8.rs` (Basic Shapes Rund und Voll, Chop, Twist, `mown` für den Würfel), `neu5.py` (OTT, DROPS, SPACE).
- Bilder: OTT-Karte (Balken wie Distortion One, je Band zwei Linien mit Griff, Zahl je Band, neuer Knob FAT), Begriffe, Ring am Knob, QUALITY im Menü ☰ des Racks, CAPTURE.
- Vorgeschlagene Begriffe: SWINGS → POLARITY (BIPOLAR, UNIPOLAR +, UNIPOLAR -), RUNS → TRIGGER (SYNC, NOTE, FREE), STARTS → TRIGGER (RETRIGGER, LEGATO), HEARS → INPUT, FROM → SOURCE, MODE STEPPED/SMOOTH/PER NOTE, MOVES n KNOBS → n TARGETS, INTO SONG → TO AUTOMATION, „moves knobs by itself“ → Modulators.

**Hörseite 5 beantwortet (Besitzer, 31.12.):**
- **OTT: „Fett“** (dreimal). **DROPS: „Langer Fall“** (zweimal). **Ersatz für Stairs/Bit Crush: Twist** (Chop entfällt). **SPACE: „Neu“.** **Würfel: „Etwas glatter“** (dreimal; einmal „Heute“), also `mown(2.0, 160.0)`.
- **Basic Shapes:** als Lead „Rund“, als Bass „Voll“. Vorschlag: Basic Shapes ist Rund (automatisch geladen), Voll kommt als eigenes Wavetable „Full Shapes“ dazu.
- **Bilder 5 bis 8 „sehen gut aus“**, Begriffe damit ok. **Nur OTT noch nicht:** die alten farbigen Balken machten es klarer, „es fehlt was“; Bedienung klarer, „nicht ganz klar, was welcher Knob tut“. Neues Bild zeigen.

**OTT, zweites Bild gezeigt (31.12.):** drei gleich breite Bänder, Zonen DOWN (orange) und UP (grün) wieder farbig, was weggedrückt wird orange, was angehoben wird grün, darunter die Zahl je Band; LOW/MID/HIGH genau unter ihrem Band; Knobs in Gruppen in der Reihenfolge des Signals: INPUT (GAIN), COMPRESSION (DEPTH, UP grün, DOWN orange, TIME), COLOR (FAT). A feine Balken, B ein breiter Balken je Band. Idee: Beim Anfassen eines Knobs leuchtet im Fenster auf, was er bewegt.

**Ursachen, am Code gelesen (31.12.):**
- **OTT zu dünn:** Jedes Band wird auf −28 dB gehalten, und danach hebt nichts den Pegel wieder an (`crates/audio/src/ott.rs`). Laute Klänge werden dadurch leiser statt fetter.
- **DROPS wie parallel:** Es sind nur Allpässe: jede Höhe bleibt gleich laut und kommt nur später, und zwar fast nur an einer Stelle. Man hört es an kurzen Schlägen, an gehaltenen Tönen kaum. Die Kurve (`Eq::shown`) hat keinen Deckel.
- **OTT gemessen:** macht den Klang 7 bis 10 dB leiser.
- **Ring am Knob:** nur bei der Optik LIGHT RING wird die Modulation zuerst und der Knob darüber gemalt (`knob_lights` in `src/ui/widgets/gear.rs`): Reihenfolge tauschen.
- **Begriffe:** `src/ui/mod_bar.rs` um 761 und 1095–1240, `WAYS`, `START`, `BEGINS`, `THROWS` in `src/song/mods.rs`, Tipp in `src/ui/rack.rs`.

**Dazu gemessen (31.12., Cloud):**
- **Multicore bringt fast nichts:** 6 Spuren mit Wavetable Osc und Filter One: ein Kern 29 %, mehrere 23 %. **Bewegt sich ein MOD-ENVELOPE, ist es ganz aus** (26 gegen 34 %): dann rechnet die Engine in Stücken von 64 Frames (`FINE` in `mod_sources.rs`), und mehrere Kerne gibt es erst ab 128 (`run_racks` in `src/audio_engine/mod.rs`). Eine einzelne Spur läuft immer auf einem Kern, auf Android höchstens 4 Arbeiter.
- **GPU:** zeichnet die Oberfläche (glow/OpenGL), der Klang rechnet auf der CPU. So richtig: die GPU antwortet für Echtzeit-Klang zu langsam.
- **Saw im Basic-Shapes-Wavetable fällt**, für FM war die umgedrehte (steigende) abgesprochen. Die einzelne Welle SAW ist umgedreht, das Wavetable nicht. Die zwölf anderen FM-Wavetables sind die alten Entwürfe.

**Im Build** (Zweig-Stand mit `RELEASE_NOTES.md` oben; Umfang in 0a): FM in den Stimmen des Wavetable Osc, jeder Wavetable als Modulator, RING; Unisono mit festen Startpunkten, PULL/SHIFT/SMEAR, VARY, Würfel nur extrem; Filter One neu gesättigt, MORPH, DROPS, GROWL; ein Envelope-Fenster für alle; MSEG mit Lineal, Ringen und SHAPE; GRANULAR mit DENSITY FREE/NO GAPS/KEY, Seiten GRAIN und TONE, HITS; SPECTRAL mit LIFE und SPACE; CYCLES in Stereo; Fader im Modulmenü stehen still (Ursache: `gear::is_low`, die Zeile war genau so hoch wie die Grenze).

**Von Claude selbst entschieden** (er kann widersprechen): neues GRANULAR beginnt mit NO GAPS, OVERLAP 4x; LIFE steht in neuen Modulen auf 40, alte Songs behalten ihren Stillstand; bei DENSITY KEY steht FORMANT am Platz von DENSITY; TO BEAT mit NO GAPS zählt wieder Körner; SAMPLE und CYCLES behalten LOOP…KEY auf FORM; das Filter des Samplers bekam auch SUSTAIN, CUTOFF und RESO stehen nur noch auf FILTER; Namen PULL/SHIFT/SMEAR und VARY; MONO beginnt jeden Schlag neu, auch ohne FM; zwölf fertige MSEG-Formen.

**Offene Fragen an ihn:** Bass im Unisono mono halten? Start-Presets? Wie viele Stimmen FM schafft sein Handy (gerechnet kostet FM bei 4x gut dreimal so viel wie vorher)? Dazu die älteren: Slices Doppeltipp und Löschen; Reverb 2 zurück in die Liste; Freeze sperren mit Option; Knob in der Farbe des zuletzt berührten Modulators; Spur mit Sampler zeigt zuerst das Rack.

**Danach:** Distortion One, Room One (mit neuem kleinen Raum), Drums, Einzelstücke (gezupfte Saite, Sub, Flanger, AIR); wann EQ One (LISTEN, FIND, CLASH, ohne ALL; vorher erklären, wo die EQs liegen), noch abstimmen. Gruppen-Solo. **Knackser und Performance:** „erstmal nicht, später“. **Rest des Aufräumens** nur auf „Zieh das Aufräumen durch“ (`tools/fork/cleanup/README.md`).

**Umgang:** Der Besitzer achtet auf Zeit und Kontingent: vor großen Arbeiten Dauer und Kosten nennen, bei deutlich mehr nachfragen.

## 0a. Rückmeldung zur Planung (Besitzer, 30.12., Chat): der Klang ist das Hauptproblem

„Wir haben viel gebaut. Jetzt muss es richtig gut werden.“ Module mit vielseitigen Techniken und „schier unendlicher Klangvielfalt“, ohne alles studiomäßig aufzublähen.
- **FM:** für Psytrance (Grid-Synths, FM-Leads). Tutorials (Projector u. a., Serum) nehmen zwei Wavetables, oft aber auch nur Sinus oder Säge als Modulator: „klingt bei uns richtig kacke und immer gleich“. Es sollen interessante Morphing-Klänge entstehen. Eigener Wavetable als Modulator ist nur ein Punkt: schon mit Sinus klingt es nicht gut.
- **Zufällige Wavetables:** oft schlecht, z. B. Rechteck mit Sync gestapelt, kaum Unterschiede. Gewünscht: krasse Texturen, „happy accidents“.
- **Psybass:** Wavetable Osc mit Filter One taugt nicht, auch mit einfacher SAW. In Serum klingt eine Säge schon „fett, warm“, und ein Filter mit Envelope „drückt richtig“, bei uns nicht.
- **Modulator-Envelope und MSEG:** „viel zu sehr Spielzeug“, Optik 80 % gut, Funktionen nicht professionell. Das Gleiche gilt für GRANULAR.
- **GRANULAR, CYCLES, SPECTRAL:** als Textur-Generator, oft SPRAY 0 %, hohe Dichte, sehr kurze Körner; danach im Sample „geile Stellen“ für Soundeffekte suchen und weiterverwenden (Resampling). **Weniger für Pads.**
- Fragen zu EQ, Tonleiter und den fünf kleinen Punkten sind **noch nicht beantwortet**.

### Hauptfund FM (30.12., `examples/klang3.rs`): kein Schlag klingt wie der andere
- `FmTone::note_on` (`crates/audio/src/fm_tone.rs`): Wird dieselbe Taste angeschlagen, solange der letzte Ton noch klingt oder vor weniger als 60 ms endete, **läuft der Modulator weiter** (`..if on { old }`), der Wavetable Osc beginnt aber bei Phase 0. Sechzehntel auf einer Taste, RAND 0: Schläge weichen um bis zu 177 % des Pegels voneinander ab, bei 1:1 bis 25 dB in einem Frequenzband. Ohne FM: 0 %.
- Probe `let on = false;`: 0 % bei allen Ratios und Pausen. Wieder zurückgenommen.
- Richtige Lösung braucht je Anschlag eine eigene Modulatorstimme (der alte Ton klingt mit seiner weiter), sonst knackst der ausklingende Ton, der sich heute die Stimme mit dem neuen teilt.
- **Unisono ohne Zufall:** feste, aber verschiedene Startphasen je Unisono-Stimme (jeder Schlag gleich, kein Knall am Anfang).

### Sampler gemessen (30.12., `examples/klang4.rs`; Säge und eine rauschige Stereo-Textur, gespielt auf ihrer eigenen Taste)
- **Die Rechnung ist sauber:** REPITCH und laufendes SPECTRAL klingen wie das Original (Farbe auf 0,0 dB). Das Problem sind Stillstand, Startwerte und fehlende Werkzeuge.
- **SPECTRAL steht beim Start still** (X_SCAN Mitte): Textur eingefroren, Bewegung in den Bändern 0,4 statt 5,8 dB, 7,6 dB leiser: blechern.
- **CYCLES:** macht jeden Umlauf mono und wiederholt einen einzigen; bei der Textur Stereo −11 bis −14 statt 0 dB, stehend Bewegung 1,4 statt 5,8 dB, Tiefen −16 dB. Der Umlauf wird über die ganze Länge mit dem davor überblendet (`turn` in `cycles.rs`).
- **GRANULAR:** Startwerte (20 Körner/s zu 71 ms, also 1,4 übereinander) zerhacken den Klang: Schwankung bei der Säge 48 statt 11 %, Textur 6 dB leiser. Körner beginnen auf ganzen Samples (`waits`), für Körner als Oszillator zu grob (nur gelesen).

### Vorbilder nachgelesen (nur Technik und Funktionen)
- **Grainferno** (Handbuch gelesen): Kornrate bis in den Tonbereich und an die Taste gebunden; Größe als Vielfaches des Abstands (bis 32-fach); Filter, Kompressor (hebt leise Körner an) und Feedback („Blur“) **je Korn**; SCAN, SCATTER; Tonhöhe rastet auf Skala, Oktaven, Quinten; Startvorlagen: Grain, Tonal, Stretch, Rhythmic.
- **Graindad:** bis 64 Körner, Zufall je Regler, Transienten-Erkennung, ein Regler bewegt alle zwölf. **Transfigure:** Bänder einzeln einfrieren und verzögern, Neuaufbau aus erkannten Tonhöhen, Skalen, XY-Feld. Beides nur aus Produkttexten: `sugar-bytes.de` ist von der Cloud aus gesperrt.
- **Vital:** zwei Stufen je Oszillator, erst das Spektrum verbiegen (Obertöne strecken, verschieben, verschmieren), dann die Phase; FM und Ringmodulation aus dem anderen Oszillator. Handbuch nicht erreichbar.
- **Filter** (Fachaufsätze): Sättigung am Eingang **und in jeder Stufe** („1+4“) statt nur am Eingang; mindestens 2x Oversampling. Unser Ladder sättigt nur am Eingang (`run`, `Shape::Ladder`).

### FM-Phase in allen Spielweisen (30.12., `examples/klang5.rs`, Ratio 1:1)
- **Die eine Zeile aus dem Hauptfund reicht nicht**, sie heilt nur POLY. Schläge weichen heute ab: POLY überlappend 8,7 dB, MONO überlappend 19,2, MONO mit GLIDE 18,3, DRIFT 8,8 (ohne FM 1,9). Mit der Zeile: POLY 0, die anderen unverändert.
- **Phasing im gehaltenen Ton:** Der Modulator kennt nur die Taste, nicht die Tonhöhe des Osc. Mit FINE +10 Cent wandert die Farbe um 21,5 dB, mit DRIFT 24,0 (ohne FM 2,1), Unisono 18,9 (ohne FM 15,0). SEMI, OCTAVE und GLIDE gehen denselben Weg (nur gelesen).
- **Lösung:** Der Modulator gehört in die Stimme des Osc: Phase und Tonhöhe kommen je Unisono-Stimme aus der des Trägers mal RATIO. Bewegung gibt es dann nur, wo man sie einstellt (FINE von FM). Jeder neue Anschlag beginnt neu, auch in MONO; nur LEGATO läuft weiter. Beim Neustart in MONO kurz überblenden. `klang5` wird danach zum Test.
- Besitzer (30.12.): „Die Richtung stimmt.“ Er bietet die Handbücher der Plugins an.

### Handbücher vom Besitzer (30.12.): Serum 1, Graindad, Transfigure gelesen; Infiltrator nur überflogen
Als Vorbild für Technik, nicht 1:1. **Filter One und Wavetable Osc schauen auf Serum**, GRANULAR auf Graindad (und Grainferno), SPECTRAL auf Transfigure. **Alles Folgende ist Vorschlag, noch nicht abgestimmt.**
- **Wavetable Osc (Serum):** der FM-Modulator ist dort ein ganzer zweiter Oszillator → bei uns jeder Wavetable als Modulator, mit POSITION und einem WARP. Unisono spreizt je Stimme auch POSITION und WARP. Das Handbuch nennt den Unisono-Knall am Anfang selbst und löst ihn über Zufall; wir über feste Phasen. Es fehlen uns FLIP und Ringmodulation; die übrigen Warps haben wir weitgehend.
- **Zufalls-Wavetables, Rezept aus Serum:** 4–5 verwandte Eckbilder, dazwischen über das Spektrum gemorpht, sortiert von dumpf nach hell, Grundton-Phase überall gleich.
- **Filter One (Serum):** FAT je Filterart, DRIVE, MIX (haben wir nicht), Kamm mit Filter im Feedback. AMOUNT über den ganzen Bereich statt 5 Oktaven. Was FAT genau rechnet, sagt das Handbuch nicht: bei uns der Bassausgleich bei RESO.
- **GRANULAR (Graindad):** DENSITY auf drei Arten: Takt, an SIZE gebunden (keine Löcher), **an die Taste** (Körner werden zum Ton, PITCH verschiebt dann die Formanten). Tonhöhe bewegt sich im laufenden Korn. Mehr Fensterformen, darunter hart und Spitze. ENHANCE am Ausgang: Mehrband-Kompressor, darüber Röhrensättigung.
- **SPECTRAL (Transfigure):** Auflösung 64–4096 (bei uns 2048/4096; klein ist rau). Eingefrorenes lebt über die Phase: gehalten, vom laufenden Klang, zufällig, Unisono, links/rechts verschieden. RESHAPE gibt die alte Lautstärke zurück. ATTACK/RELEASE und DELAY je Frequenzband; auf Skala ziehen.
- **Envelope/MSEG (Serum, Transfigure):** AHDSR mit ziehbaren Punkten, Anzeige füllt sich selbst mit Zeitlineal; Grid mit Einrasten, Stufen malen, Loop-Punkt, Formen laden/speichern, Kopieren, Spiegeln, Schieben, Normalisieren, Zufall.
- **Weglassen (Vorschlag):** Harvester, XY-Feld, Resynthese mit 120 Oszillatoren, Kompressor je Korn, Formel-Editor.
- **Infiltrator** ist für ein eigenes Plugin **später** (Besitzer): 10 Effekt-Plätze in Reihe, jeder mit eigener Hüllkurve, Sequencer, am Ende Drive und Kompressor.

### Antwort auf den Vorschlag (Besitzer, 30.12.)
- **SPECTRAL startet absichtlich mit SCAN 0 %: so lassen.** Besser werden muss nur, wie der stehende Klang klingt (Leben, Lautstärke). Für CYCLES keinen anderen SCAN-Startwert annehmen, ohne zu fragen.
- Fragt: „Ist das wirklich alles? Denke wirklich an alle wichtigen Punkte.“ Will ein **Klang-Artefakt mit vielen Beispielen**, um zu hören, was wirklich etwas bringt. (Entwürfe, App unverändert.)

### Hörseite alt gegen neu (30.12.): 28 Karten, 60 Klänge
- Seite: `93246a40-964c-45f5-a446-a634900e9304` (https://claude.ai/artifact/KAr3dNzeRuitWDyHUbftyy), nur für den Besitzer. Antworten: Sammlung `answers` (`pick`, `note`; `_free` ist der Schlusstext). **Beantwortet.**
- Rechnen: `cc -O2 -shared -fPIC -o <Ordner>/ladder.so tools/fork/klang/ladder.c -lm`, `neu.py prep <Ordner>`, `examples/klang6.rs <Ordner>`, `neu.py new`, `neu.py loop`, `seite.py <Ordner> cards.json <Ausgabe>`. `hits_new.st` ist `hits` mit der Probe `let on = false;` in `fm_tone.rs`.
- „App“ kommt aus der echten Engine, „Entwurf“ aus `neu.py`/`ladder.c`. Alles gleich laut (K-Filter).
- **Gelernt für den Build:** gleichmäßig verteilte Startphasen im Unisono löschen den Grundton aus (−9 dB, FM-Lead wurde hohl). Feste Phasen so wählen, dass die ersten Obertöne sich wie zufällig addieren (`PHASES` in `neu.py`, höchstens 2 dB daneben).
- Säge als Modulator, umgedreht: bei kleinem AMOUNT kaum anders, bei großem bricht die heutige Richtung ein (−24 statt −10 dB). Kein Wundermittel.
- Übersehen bisher und auf der Seite dabei: hartes Abschneiden lauter Akkorde (`clip`), Dichte an SIZE (`gran`). Noch offen, nicht auf der Seite: MONO und GLIDE mit FM, Bass im Unisono mono halten, Velocity auf FM, Rechenlast auf dem Handy, Start-Presets.

### Antworten zur Hörseite, Runde 1 (Besitzer, 30.12.): 23 von 28 für das Neue
- **Neu gewählt:** FM startet neu, FM folgt dem Osc, Säge umgedreht, Wavetable als Modulator, Ringmodulation, feste Startpunkte, Stimmen gespreizt, volle Säge, ATTACK 1 ms, Zufalls-Wavetables „Extrem“, drei neue WARPs, Psybass neu, Sättigung in jeder Stufe, AMOUNT über alles, Acid neu, Dichte passt zu SIZE, Dichte = Taste, Ton bleibt stehen (Formant), ENHANCE, SPECTRAL „Lebt“, RELEASE/DELAY je Frequenz, ganze Schleife neu.
- **FAT:** „Neu ohne FAT“ gewinnt: das neue Filter ja, voller Bassausgleich nein.
- **Heute besser:** Modulator mit WARP (Sinus bleibt schöner). „Wild geht gar nicht“ (Wavetable-FM mit zwei wilden Tabellen).
- **FM mit 7 Stimmen:** „Neu klingt total verwaschen und hat kaum transient“. Unisono mit FM braucht einen gemeinsamen Anschlag.
- **Limiter:** kaum ein Unterschied.
- **Fließender Modulator-Envelope:** nicht zu beurteilen, „bei alt ist mehr transient drin, neu klingt dumpfer“; anderes Beispiel nehmen.
- **CYCLES in Stereo:** schwer zu beurteilen, Notiz „keine automatische Bewegung“ (offen, ob er sie nicht will oder nicht gehört hat).
- „Diese Art der Testung hilft mir sehr.“ Will weitere Vergleiche und den Sound „in vielen Bereichen auf ein neues Level heben“.

- **Runde 2 (Besitzer, 30.12.):** „nicht nochmal die gleichen Bereiche … komplett andere Bereiche der App“: Distortion, Filter, Room, Granular und eigene sinnvolle Ideen, „die deutlich was bringen könnten“. **50 Karten, nicht redundant.**
  Seite: https://claude.ai/artifact/8pmuxca9LSUQFKUtmPTWP3 (slug `3f5b9b42-5910-44a6-a0ed-296954e27d42`, Antworten in `answers`). **Beantwortet.**
  Rechnen: `cc -O2 -shared -fPIC -o <F>/kerne.so tools/fork/klang/kerne.c -lm`, dazu `ladder.so`, `loop_new.st` und `psy_new.st` aus Runde 1; `klang7 kits <F>`; `neu2.py src <F>`; `klang7 <F> tools/fork/klang/liste2.txt`; `neu2.py new <F>`; `seite.py <F> tools/fork/klang/cards2.json <out>`. `klang7 dump` zeigt alle Module mit Knöpfen. Alle Entwürfe sind nur in Python/C, die CPU-Last am Handy ist ungemessen.

### Antworten zur Hörseite, Runde 2 (Besitzer, 30.12.): 35 von 50 für das Neue
- **Neu gewählt.** Distortion: Tube, Clip mit Punch, Fold, Rate folgt der Taste, Tape, Feedback. Filter One: Comb, Vowel, Phaser, Resonator, High Pass, CUTOFF im Tonbereich (Knurren), Morph Low/Band/High („Beide gut“: Band Pass behalten), Tropfen. Room One: Plate, Hall, Cloud, Gated, Spring, Hall, der ansaugt, Band-Echo. GRANULAR: Filter je Korn, gleich laute Körner, Körner im Kreis (Feedback), gleitende Tonhöhe, Start am Anschlag, Schwarm. Drums: Kick, Snare, Hi-Hats, PUNCH. Sonst: gezupfte Saite, Sub mit Obertönen, Flanger, AIR.
- **Comb:** „Neu klingt zwar besser, aber immer diese Melodie ist auch nicht gut“: Klang ja, Ton bestimmt der Nutzer, keine eingebaute Melodie.
- **Heute besser, so lassen:** Fuzz, Transistor (keine Box), Echo Clean, ein Sample in GRANULAR (nicht zwei verweben), Texture, Compressor, Trance Gate.
- **Beides nicht gut:** Room (kleiner Raum), Shimmer, altes Tonband (Wow & Flutter). Brauchen einen neuen Entwurf.
- **Kein Gewinner:** Chorus (kaum ein Unterschied), Breite (beides gut), Reese („klingt gut“, aber SuperSaw ist ihm nicht wichtig: zu wenig Klangvariation).
- **Nicht gewollt:** Vocoder („Brauchen wir nicht“), Lemon Limiter „nicht relevant“.
- Er findet: gute Sachen dabei, „aber zum Schluss hast du den Fokus verloren“. Künftig bei den Modulen bleiben, um die es geht.
- **Neue Arbeitsweise (steht in `CLAUDE.md`):** vor Klang-Änderungen erst Hörproben; Klang, Aussehen und Bedienung getrennt beurteilen.
- **Nächster Build:** alles aus Runde 1 und unsere Absprachen **auf jeden Fall**. Was aus Runde 2 dazukommt, sagt er nach der Zusammenfassung (Pakete A bis F im Chat: A Filter One, B GRANULAR, C Distortion One, D Room One, E Drums, F Einzelstücke). **Bestätigt (Besitzer, 30.12.): „So wie du gesagt hast machen wir es.“**
- **Umfang des Klang-Builds:** alles aus Runde 1, die Absprachen (Envelope/MSEG-Umbau, MSEG-Linien, Fader-Sprung, Filter-Vorschau, SKEW, GRANULAR mit Skala und klaren Namen), dazu **A Filter One** und **B GRANULAR**. **C bis F im Build danach**, dann oder danach EQ One (Reihenfolge noch abstimmen).
- Altes Tonband (Wow & Flutter) und Shimmer sind ihm „nicht so wichtig“: kein neuer Entwurf nötig. Kleiner Raum bekommt einen, wenn Room One dran ist.
- **Vor „so bauen“ noch zeigen:** Hörproben FM mit 7 Stimmen (kräftiger Anschlag), fließender Modulator-Envelope, CYCLES in Stereo ohne Bewegung; Bilder für Envelope und MSEG.
  - Hörseite Runde 3, 4 Karten: https://claude.ai/artifact/XUKhV44FyjsoC3Df8yzcdy (slug `f6c2c3bf-51d4-4f32-9888-83860bd2ed94`). **Beantwortet:** FM mit 7 Stimmen „Alle zusammen“ (alle starten an einem Punkt, je Stimme ein eigener Modulator), Envelope „Mit Punch“ (10 ms halten), CYCLES zweimal „Echtes Stereo“ (jede Seite ihr eigener Umlauf). Rechnen: `klang6 <F> three` (braucht `tex*.wav`, `fmuni.st` aus Runde 1), `neu3.py new <F>`, `seite.py <F> cards3.json <out>`.
  - Bilder: `tools/fork/bilder/envelope_mseg.py <Ordner>` zeichnet sie über `target/preview/mod_plate_*.png` (Test `the_plates_show`). 
    **Urteil (Besitzer, 31.12.):** Fenster **nicht höher als heute** („sieht zwar gut aus, aber weicht von unserem Prinzip ab“). Kein STEPS im MSEG (gibt es als eigenes Modul). SKEW-Knob beim Envelope weg, die Ringe reichen. Keine Infokästchen im Fenster, das Lineal reicht. Envelope braucht kein Speichern (kein SHAPES). Neue Fassung: HOLD anstelle von SKEW; MSEG mit einer Reihe wie heute plus Taste SHAPE (Formen, Speichern, Spiegeln, Schieben, Zufall); Zeichnen geht weiter durch Wischen im Fenster.
    Erster Vorschlag: höheres Fenster mit Zeitlineal, Punkte und Ringe ziehen, HOLD, SHAPES (Formen laden und speichern), STARTS; MSEG mit POINTS/DRAW/STEPS und EDIT (Kopieren, Spiegeln, Schieben, Zufall).
  - **GRANULAR und Filter One** (`tools/fork/bilder/grains_filter.py <Ordner>`, Tests `the_sampler_is_written_in_grains`, `the_filter_one_card`): gezeigt, **warten auf sein Urteil.** Vorschlag, alles in der heutigen Höhe:
    GRANULAR PLAY: Liste DENSITY (FREE wie heute, NO GAPS an SIZE gebunden mit Knob OVERLAP, KEY Körner folgen der Taste) statt SHAPE. FORM bekommt unten Unterseiten wie FILTER: GRAIN (EDGE, JITTER = heute TIMING, REVERSE, BURST, GLIDE neu, STEREO; Liste SHAPE) und TONE (FILTER = heute COLOR, EVEN, SWARM, FEEDBACK, FORMANT, ENHANCE; Liste SCALE = heute GRAIN NOTES), dazu Taste HITS (Körner starten am Anschlag). LOOP, REV, FREEZE, TO BEAT, KEY nur noch auf PLAY.
    Filter One: FILTER wie heute, TYPE bekommt MORPH und DROPS; ENVELOPE mit HOLD, KEY zieht auf die Unterseite GROWL (GROWL, PITCH, KEY).
  - **Urteil (Besitzer, 31.12.):** MSEG **ohne Speichern** (SHAPE behält nur fertige Formen, Spiegeln, Schieben, Zufall). **Überall die Ringe** statt SKEW-Knob, auch im Wavetable Osc. **Der Envelope sieht überall gleich aus** (MOD-Leiste, Wavetable Osc, Sampler, Filter One: Lineal, Punkte, Ringe, HOLD). Zu GRANULAR und Filter One kein Einwand; „alle restlichen Bilder jetzt“.
  - **Restliche Bilder** (`tools/fork/bilder/rest.py <Ordner>`): gezeigt, **warten auf sein Urteil.** Ein Aussehen für jeden Envelope: Wavetable Osc (HOLD steht am Platz von LEVEL, solange der Envelope zu sehen ist, wie bisher SKEW), Sampler VOL ENV und FILTER › ENVELOPE, Filter One ENVELOPE (Fenster zeigt dort den Envelope statt der Kurve), FM OVER TIME. FM: WAVE nimmt jeden Wavetable, Knob POSITION, Liste TYPE (FM, RING), OVER TIME neu mit HOLD und SUSTAIN, Fenster zeigt den Wavetable. SPECTRAL FORM: Unterseiten SHAPE (wie heute) und SPACE (LIFE, RELEASE, DELAY, LOW / HIGH, FEEDBACK, ENHANCE; LOW / HIGH verteilt RELEASE und DELAY auf tief oder hoch). Filter One: MORPH (Knob MORPH statt SKEW), DROPS (PINCH, MIX, SHORT/MID/LONG).
    **„So bauen“ (Besitzer, 31.12.).** Dazu: **ENHANCE ganz raus** (GRANULAR und SPECTRAL). **MSEG: DRAW (freies Zeichnen) als Eintrag unter SHAPE.** **Würfel im Wavetable Osc: nur noch „Extrem“**, echt zufällig, keine vorgefertigte Liste, die Tabellen müssen sich wirklich unterscheiden (keine starren Regeln, durch die alle ähnlich werden). Er schläft: alles durchbauen, Fragen gesammelt ans Ende.
  - **Gemessen, warum „alt mehr Transient“ hat:** Der Stufen-Envelope hält seinen Höchstwert bis zu 10,7 ms. Über 8 kHz: heute −37 dB, fließend −52, fließend mit 10 ms Halten −30. Der glatte Envelope braucht also HOLD, sonst wird es dumpfer.

### Auftrag (Besitzer, 30.12., Chat): gründlich weitersuchen
- **RAND steht bewusst auf 0**: FM-Leads müssen bei jedem Schlag gleich klingen. Unisono darf das nicht über Zufall lösen.
- „Wir übersehen etwas.“ Wavetable Osc mit FM, das Filter und der Sampler (CYCLES, GRANULAR, SPECTRAL) brauchen den „richtigen Klang-Kick“: drücken, fett, sauber, vielseitig; **nicht blechern, hohl, enttäuschend, kratzig**.
- Danach nachlesen (nur Funktionen und Technik, nichts übernehmen): GRANULAR bei Graindad (Sugar Bytes) und Grainferno (Baby Audio), SPECTRAL bei Transfigure (Sugar Bytes), Wavetable Osc bei Vital, Filter bei den besten Quellen. Mit FabFilter Volcano 3 war er klanglich auch nicht zufrieden: also kein Maßstab.

### Nachtrag (Besitzer, 30.12., Chat)
- **Klang-Build zuerst: ja**, EQ One danach.
- MSEG: Die Linien liegen nicht immer sauber an den Punkten.
- Filter One, ENVELOPE: „klingt okay, aber trotzdem fehlt dem Sound was“. AMOUNT geht ganz voll nicht hoch genug. Darstellung des Envelope „sehr basic“.
- Der Wavetable-Synth klingt auch allein „nicht so krass geil“. „Wir haben schon mehrmals versucht, das zu fixen“: die Ursachen vollständig suchen.

### Gemessen am 30.12. (`examples/klang.rs`, `tools/fork/klang_messen.py`; noch nichts geändert)
- **MOD-Envelope läuft in Stufen:** ein Wert je Audio-Block (`modulate` in `src/audio_engine/modulation.rs`; in der App bis 512 Samples, 10,7 ms), ebenso MSEG, LFO usw. Psybass gegen einen fein gerechneten Envelope: Abweichung −25 dB bei 128, −23 bei 256, −16 bei 512 Samples. Der eigene ENVELOPE im Filter One rechnet alle 16 Samples und ist bei jeder Blockgröße gleich.
- **SAW hat oben ein Loch:** `Basic Shapes` hat nur 200 Obertöne (`PARTIALS` in `wavetable_factory.rs`). F1 endet bei rund 8,7 kHz, A1 bei 11 kHz. Höhere Töne enden bei rund 14 kHz, weil `level_for` in ganzen Oktaven abschneidet.
- **FM mit SAW als Modulator, 1:1:** bei AMOUNT 30 % (dem Startwert!) fast stumm, −16 dB (Sinus) und −21 dB (Säge): die fallende Säge hält die Phase an. Rechnerisch richtig, musikalisch schlecht; eine steigende Säge hat das nicht und ist heller.
- **FM mit Sinus rechnet richtig** (1:1 und 3:1 stimmen mit dem Ideal überein). Die Vermutung „der Schutz gegen Zischen macht den Wavetable stumpf“ ist damit **widerlegt**. Tabellen werden durch FM einander ähnlicher (Unterschied 11,6 → 7 bis 8,5 dB mit Sinus, 6,4 mit Säge). Es fehlen Wavetable als Modulator und Bewegung.
- **Zufalls-Wavetables:** bei 32 von 60 steckt über die Hälfte der Energie im Grundton, 38 von 60 haben im Mittel unter 5 % über dem 16. Oberton, 21 an keiner Stelle mehr.
- **GRANULAR (nur im Code gelesen):** Körner ab 10 ms, höchstens 200/s; bei 10 ms liegen also nur 2 übereinander. `alike` schiebt Körner dorthin, wo die Welle glatt weitergeht: gut für Töne, glättet aber Texturen.

### Zweite Messrunde (30.12., `examples/klang2.rs`)
- **RESO nimmt dem Filter One den Körper** (`give` / `v[POST]`, `v[PRE]` in `crates/audio/src/filter.rs`). Säge F1, CUTOFF Mitte, Grundton bei RESO 90 % gegen 0 %: Clean −11,7 dB, Warm −8,7, Ladder −3,6, Acid −6,3, Scream −17,5. Auch ganz offen ist es mit den Startwerten 2 bis 4 dB leiser.
- **Ohne DRIVE sind die Charaktere fast ideal sauber:** Klirr mit Sinus 0,00 bis 1 %. Keine Sättigung, also keine Wärme.
- **Unisono startet gleichphasig** (RAND ist 0): 7 Stimmen sind am Anfang 7 dB lauter als allein, fallen nach 250 ms auf 4 dB darunter. Mit RAND 100 % bleibt es in den ersten 240 ms bei ±1 dB.
- **Kein Headroom:** Akkord aus 4 Tönen kommt auf Spitze 2,2, mit 7 Stimmen 3,9; `device.rs` schneidet bei 1,0 hart ab (leerer Song ohne Limiter, Regler auf Startwert).
- **Anschlag:** Startwert ATTACK 4 ms, linear: in den ersten 4 ms 8 dB leiser.
- **ENV AMOUNT:** höchstens 5 Oktaven (`ENV_OCTAVES`), der Bereich hat 10.
- **MSEG-Linie:** `trace` tastet in gleichen Abständen ab, ohne die Stellen der Punkte (`src/ui/mod_window.rs`, `fine`); Spitzen werden abgeschnitten. SMOOTH zieht die Hauptlinie zusätzlich von den Punkten weg.

## 1. Stand

- **Zweig:** `claude/exciting-johnson-fcsrtx` (nicht `main`, siehe `CLAUDE.md`).
- **Room-One-Build (30.12.):** alle zwölf Punkte aus 1b gebaut und geprüft, Commit `2c30fbd`, Actions-Lauf 52741440248, Umfrage https://claude.ai/artifact/CxxpjB8gzt5EZhD6ZSzuJt (Slug `60e4d5ad-cbce-4dd7-befb-515d21332615`). Vom Besitzer getestet, Rückmeldung in 1f.
- **Großer Build (29.12.):** alle Punkte aus 1b gebaut und geprüft, Commit `5138312`, Actions-Lauf 52627669367, Umfrage https://claude.ai/artifact/Bo4vV3RshJLFajRSESFmTT (Slug `576a0461-d421-445d-9754-049d99ecf24e`, Antworten in `answers`). Wartet auf den Test des Besitzers.
- **Akku-Build (29.12.):** Commit `0fef64f`, Actions-Lauf 52599197260, Umfrage https://claude.ai/artifact/XNjPCkZKj6JkXE79hqtZko (Slug `f5fae5f7-0353-49db-b133-66f75c274664`, Antworten in `answers`). Wartet auf den Test des Besitzers.
- **Aufräum-Build (29.12.):** fertig und geprüft, Commit `cc704a4`, APK im Actions-Lauf 52539823745, Umfrage https://claude.ai/artifact/CmE2hd41Pe5XXhs8f7hbpz (Antworten in `answers`). Vom Besitzer getestet, Rückmeldung in Abschnitt 2.
- **Letzte APK, getestet:** Sampler-Build, Commit `32fc07b`, Actions-Lauf 52433017027.
- **Geprüft:** alle Unit-, Integrations- und Audio-Tests, fmt, clippy und wasm auf dem Cloud-Rechner. Klang, Wärme, Akku und Bediengefühl kann nur der Besitzer prüfen.

## 1b. Auftrag vom 30.12.: Room One und das Feedback zum großen Build („baust du schon mal alles“)

**Ablauf:** alles bauen, was ohne Rückfrage geht; Fragliches zuletzt, Fragen gesammelt ans Ende. Alles in eine APK. Nur bei einer Entscheidung, die wirklich alles blockiert, vorher fragen.

**Passt:** Namen eintippen und Tastatur, neues Modulmenü, alte Module aus dem Menü, SCAN, PUNCH, VOL ENV. „Performance scheint sich verbessert zu haben, Handy wird nicht mehr warm.“ Distortion: „Visualizer ist sehr schön und das Abgrenzen klappt sehr gut und intuitiv“ (den Klang testet er noch).

Gebaut (30.12.), wartet auf APK und Test:
1. [x] **Room One** (1d) und die alten Delays und Reverbs aus der Liste.
2. [x] **Mixer** in der Reihenfolge der Tracks im Song.
3. [x] **Distortion One:** (a) Wellenform-Vorschau unten und in der Auswahl „lässt kaum was erkennen, weil sie auch die Balken nutzt“: als klare Wellenform zeichnen. (b) **OFF** als Typ für A und B. (c) DRIVE für jeden einzeln. (d) „Mir ist nicht ganz klar, wie man das Plugin für schöne Sättigung verwenden kann.“
4. [x] **Rinnen:** Schrift auf der Skala in Weiß; das Lineal bleibt immer schwarz, weil es Teil der Mulde ist (auch in hellen Themes).
5. [x] **Filter One:** (a) Vorschau in der Auswahl mit doppelt so vielen Lampen. (b) Wechsel der Filterform weich überblenden, „als wenn die Lampen das machen“. (c) Die Lupe wird immer ausgelöst: nur, wenn die Nadel gehalten und 0,5 s nicht bewegt wird.
6. [x] **Modulatoren:** Modulator ein zweites Mal halten schaltet das Zuweisen ein; dann einen schon zugewiesenen Knob antippen nimmt die Modulation wieder weg. Haptik sinnvoll einbinden.
7. [x] **Sampler verliert manchmal das Sample**, wenn man die App schließt und das Projekt nicht gespeichert hat.
8. [x] **SLICE:** REPEAT „wird teilweise gar nicht repeatet und manchmal mit falscher Anzahl, und dann steckt es fest, wirkt kaputt“. Doppeltipp auf Slice zoomt heran. Doppeltipp oben in der Nadelleiste setzt einen Slice, Doppeltipp auf eine Nadel löscht sie.
9. [x] **FM:** Anti-Aliasing 8x und 16x; Klang des Anti-Aliasing besser und CPU geringer, „nur wenn möglich ohne Qualitätsverlust“. „Es fehlt noch irgendwie an Biss und Grit, egal was man einstellt; stärkerer AMOUNT schraubt scheinbar nur die Frequenz hoch. Der letzte Sparkle fehlt.“
10. [x] **Freeze Track** im Spurmenü: „einfache, saubere Logik“, rendert eine Spur vorübergehend als Audio, darf kurz laden, Unfreeze schnell und einfach.
11. [x] **WARP BOOST:** macht scheinbar nur lauter. Gemeint war „eine Art OTT-Modus auf Wavetable-Ebene“: leise Stellen hervorheben, laute dämpfen, den Charakter mehr herausheben.
12. [x] Frage beantworten: Was ist Oversampling, und wo bringt es in der App etwas?

**Danach:** Filter aus Sample oder Wavetable, Convolution Reverb, Fork aufräumen und **Unit-Tests schneller machen** (`opt-level` messen, langsamste Tests finden; nichts weglassen).

**Selbst entschieden (30.12., im Test abfragen):**
- Room One: Lemon Reverb und Lemon Delay sind auch aus der Liste. Die Suche findet Room One unter „Reverb“, „Delay“, „Echo“ und „Hall“. 2ND wirkt auf das 2., 4., 6. … Echo. BUILD verstärkt sich mit jedem Echo, ALL/2ND/DICE nie.
- Bildlisten (Room One, Distortion One, Filter One): Im Gehäuse-Theme kam die Liste als Blatt ohne die Bilder; jetzt zwei nebeneinander, mit Bild und kurzem Satz.
- Freeze: taut von selbst auf, sobald man die Spur ändert. Lautstärke, Panning, Mute und Sends bleiben frei. Dateien in „My Recordings/<Projekt>/Frozen“, beim Auftauen gelöscht. Eine gefrorene Spur spielt keine Tasten live. Undo nimmt Freeze nicht zurück. Eine Kopie ist nicht gefroren.
- FM: 16x nur bei Wavetable Osc, andere Instrumente laufen dabei mit 8x.

## 1c. Gemerkt für später (nicht bauen, erst abstimmen)

- **FLIP (Besitzer, 2.1., zum Build vom 2.1.): Das Original lässt sich nicht mehr behalten.** „Das Original sollte immer da sein und non-destruktiv zurückholbar.“ Nächster Build, wichtig. Befund: Es ist noch da (`Flips::base`), aber nur versteckt über einen zweiten Tipp auf das leuchtende Feld; und wer danach von Hand ändert, überschreibt `base`. Vorschlag (im Entwurf gezeichnet): eigenes festes Feld ORIGINAL vor den vier Feldern.
- **COMP im Audio-Editor (Idee Besitzer, 2.1.), für Frage-und-Antwort-Sequenzen:** ein zweites (bis drittes) Sample in den Editor ziehen. Dann Frage: **REPLACE, ADD TO END, MIX (sauber in ein Audio verschmolzen), COMP (eigene Lane)**. Bei COMP teilt sich das Bild in Lanes (halbe Höhe, bis 3), jede einzeln anwählbar, flippbar, einstellbar. Unten ein Reiter oder Button COMP: an = alle anderen Einstellungen gesperrt, man wischt farbig, welche Lane wann spielt (wie Quick Swipe Comping), es kommt immer nur eine Audiospur heraus. Auftrag: als PNG zeichnen und für unseren Workflow ausarbeiten.
  - **Entwurf gezeigt (2.1.), Antwort fehlt:** `src/app/tests/comp_draft.rs` (Bilder `draft_comp_{ask,flip,two,three}`). Frage als Blatt von unten mit vier Bildern. Lanes A/B/C in eigenen Farben, Taste links wählt die Lane, CLIP/WARP/SLICE/FLIP gelten für sie. COMP-Seite: CUT und FADE weg, Lanes höher, Wischen holt den Teil in diese Lane, Raster ist das oben links, Zeile PLAYS zeigt das Ergebnis; unten fertige Muster (TRADE, ANSWER, 3 + 1, FILL END, HALVES), DICE, vier Felder, KEEP wie bei FLIP.
  - Ideen dazu: ANSWER hört, wo A Pause macht, und setzt dort B ein; B wird beim Reinziehen an Tempo und Länge von A angepasst; kurze Blenden an den Nähten von selbst; Felder auf Timeline/Sampler ziehbar.
- **Automations-Build (Besitzer, 2.1., nach dem Build vom 2.1.):**
  - Sehr viele der neuen Knobs und Buttons sind nicht automatisierbar. Einmal alles durchgehen und als Ziele führen, auch Buttons der Module und des Gehäuses, soweit es Sinn macht. Erst Liste zeigen, dann bauen.
  - Automations in der Timeline übersichtlicher gestalten (erst PNG).
- **DECAY ganz nach oben gekrümmt: ZUM ZWEITEN MAL gemeldet (2.1., zuerst 31.12.).** Die Linie läuft kurz vor dem Punkt senkrecht hinunter statt sauber bis zum Punkt.
  Vermutete Ursache (im Code gelesen, noch nicht im Test nachgestellt): `over_time` in `src/ui/mod_window.rs` zeichnet `1 - fall(exp(-4.6 t), bend)`. Am Punkt (t = 1) ist der Rest 0,01; `fall` nimmt bei voller Krümmung die 4. Wurzel, also 0,32, und dort springt die Linie auf 0. `bent_stage` (`src/song/mods.rs`) für die MOD-Leiste ebenso prüfen.
  **Besitzer (2.1.): gesehen in Wavetable Osc und FM** (beide zeichnen mit `fall`).
  Bild und Klang müssen zusammen stimmen: Ändert sich dafür die Kurve im Klang, erst Hörprobe. Test: Linie bei SUSTAIN 0 ohne Sprung bis zum Punkt.

- **Zwei Modulatoren auf demselben Knob** (Besitzer, 29.12.): Der AMOUNT von jedem soll am Knob zu sehen sein. Beispiel: einer 50 %, der andere 100 % → die ersten 50 % in der Farbe des ersten, die übrigen 50 % in der Farbe des zweiten. Oder: die Farbe schaltet auf den Modulator um, den man unten zuletzt berührt hat.

## 1d. Room One, das Raum-Modul (Besitzer, 30.12.)

- **Mixer:** Die Reihenfolge muss immer der Track-Reihenfolge im Song entsprechen.
- **Delay komplett neu**, passend zum Gehäuse, alles unter einem einzigen Modul (kein Trance Delay und Tape Delay mehr). **Reverb danach genauso.** Vorbild für die Verbindung beider: Ableton Echo („da man eh meistens beide zusammen benutzt“), mit genügend Einstellungen für beides, aber eigene, sinnvolle Optik. Auch gut: BLEASS Tides, kreative Effekte im Feedbackpfad. „Es wird das ultimate room plugin für Räumlichkeit im Klang.“
- **Fehler am jetzigen Trance Delay:** klingt nie richtig gut, kommt nicht deutlich raus, wird sofort verwaschen; Ducking drückt das Delay komplett weg, solange die Spur Ton sendet; DRIVE verstärkt sich schon bei wenig immer weiter bis zum Übersteuern; das Timing klang nie richtig.
- **Abgenommen (30.12.):** Entwurf in `prototypes/room/` (Bilder, `entwurf.patch`), vier Seiten ECHO, LOOP FX, ROOM, DUCK + OUT, zehn Presets, neun Hall-Arten, Hörproben gefallen „sehr sehr gut“. **Aber keine eigenen Farben:** „lassen wir komplett weg, weiterhin alles in Spurfarbe. Es verwirrt nur.“
- **Alte Delays und Reverbs** bleiben im Code, tauchen aber nicht mehr in der Liste auf. Er hat keine alten Songs.
- Später: ein eigenes **Convolution Reverb**.
- **Ursachen im alten Trance Delay** (`crates/audio/src/lib.rs`, `TranceDelayState`), im Code gefunden:
  - Verwaschen/leise: das Signal geht schon vor dem ersten Echo durch FEEDBACK (Standard 40 % → erstes Echo −8 dB, zweites −16 dB).
  - DRIVE: der Verstärker (`push` bis 8-fach) wird bei leisem Signal nicht ausgeglichen; bei FEEDBACK 50 % ist die Schleife ab etwa 15 % DRIVE über 1 und schaukelt sich auf.
  - Ducking: misst den festen Pegel; schon ein Signal um −16 dB duckt voll.
  - Timing: Mirror verzögert links auch das Original; Ping-Pong spielt bei Mono-Signal beide Seiten gleichzeitig; lange Zeiten werden bei 4 s abgeschnitten; beim Ändern der Zeit bleibt Altes im Speicher stehen.
- **Mixer:** `Song::rack_order()` sortiert nach Datei statt nach Playlist; `src/ui/mixer.rs` und `mixer/housed.rs` müssen `playlist()` folgen (das Schreiben der Datei behält seine Ordnung).

**Frühere Reihenfolge (30.12., überholt, siehe Abschnitt 0):** 1. Tests schneller machen (**erledigt 30.12.: 45 → 4 min**, alle Tests bleiben; Näheres in `CLAUDE.md` unter „Prüfen“), „aber nur wirklich ohne Qualitätsverlust“; was sicher ist, darf Claude umsetzen und danach berichten, Kritisches vorher abklären. 2. Aufräumen (Abschnitt 3, jeweils absprechen). 3. EQ One komplett (1e). Der Besitzer testet derweil die Room-One-APK. Artefakte und Hörproben-Seite findet er „wirklich super“, bitte beibehalten.

**Für den nächsten Build mit aufnehmen (Besitzer, 30.12., beim Testen der Room-One-APK):**
- [ ] Beim Aufklappen des neuen Modulmenüs springen die Fader für GAIN usw. Ursache suchen, Aufklappen im Test Bild für Bild prüfen.
- [ ] Filter One: Wird CUTOFF moduliert, soll sich die Vorschau im Auswahlfenster entsprechend mitbewegen („hilft enorm“).
- [ ] Wavetable Osc, Envelope: SKEW ist seit dem Umbau der Knobs verschwunden (wurde früher eingeblendet) und muss wieder da sein.

**Aufräumen, entschieden (30.12.):** Tests **vor dem EQ** auf das echte Aussehen umstellen, dann alten Code entfernen. Altes App-Update und Lemon-Automatik raus. iPhone-Bau **nur ruhen lassen**, nicht löschen (vielleicht später). Pull Request Nr. 1 schließen.

## 1e. Nächster Auftrag: EQ One und der EQ im Mixer (Besitzer, 30.12.)

**Stand:** erst PNG-Vorschläge zeigen und abstimmen, nicht bauen.

- **Den bestehenden Equalizer auf unser Level bringen**, in Design und Funktion. Er ist „schon eine gute Basis, weil er gut und einfach zu bedienen ist“; optisch deutlich aufwerten, mit Analyser. „Wir brauchen nicht 10 Bänder.“
- **Analyser:** der vorhandene ist „schon ganz gut“, verbraucht aber „komischerweise viel CPU“: Ursache suchen.
- Gern ein kreativer Twist oder eine Spezialfunktion, „die nützlich und vielseitig ist“. Im Grunde aber „ein wirklich guter Equalizer, der schön aussieht und gut funktioniert“.
- Es geht „weniger um kreatives Sounddesign als um sauberes Mixing, Erkenntnisse und Chirurgie mit simplem, effektivem Workflow“. Überlegen, was dafür sehr nützlich wäre.
- **Jede Spur hat einen EQ** in einem festen Slot: immer da, frisst im Rack keinen Platz, sitzt automatisch am Ende der Kette. Aus = kein CPU, 100 % transparent, keine Phasenverschiebung (echter Bypass). Wie genau: überlegen.
- **Im Mixer** die EQs aller Spuren im Kanal nebeneinander sehen; Tipp darauf öffnet unten einen Editor mit dem Modul dieser Spur.
- Auch einzeln als Modul im Rack.
- **Alle EQs des Projekts in einem Fenster** (wie bei Pro-Q 4): an- und ausschalten, übereinander zeigen, schnell wechseln, welchen man steuert, „weil man genau sehen kann, wo es clasht, bei Kick und Bass z. B.“ Eigene Optik, nichts übernehmen.

**Entwurf vom 30.12.** (`prototypes/eq/`, Bilder und `entwurf.patch`; noch nicht abgenommen):
- Sechs feste Bänder LOW CUT, LOW, MID 1, MID 2, HIGH, HIGH CUT; Punkte ziehen wie bisher. Knobs FREQ, GAIN, WIDTH, DYNAMIC (greift nur, wenn es dort zu laut wird), MID - SIDE, OUT. Im Fenster: Spurfarbe = was herauskommt, grau = weggenommen, hell = dazugegeben.
- LISTEN (nur dieses Band hören), FIND (zeigt störende Resonanzen, FIX setzt einen schmalen Cut), CLASH (andere Spur dahinter, Überschneidung rot, MAKE ROOM senkt die eigene Spur dort ab, solange die andere spielt), ALL (alle EQs übereinander, Spur-Tasten mit Lampe), SAME LEVEL (gleicht die Lautstärke aus, damit „lauter“ nicht als „besser“ täuscht).
- Mixer: kleines EQ-Fenster in jedem Kanal unter dem Namen, Tipp öffnet den EQ von unten über dem Mixer.
- **Analyser-CPU:** `crates/audio/src/analysis/analyzer.rs` rechnet immer alle Ansichten (Spektrum, Scope, True Peak, LUFS, Stereobild, Korrelation, Tonhöhe), auch wenn keine zu sehen ist. Im EQ nur ein Spektrum, und nur solange das Fenster sichtbar ist.

## 1f. Rückmeldung zum Room-One-Build (Besitzer, 30.12., Umfrage und Chat)

**Reihenfolge jetzt:** siehe Abschnitt 0.

**Performance (nur prüfen, Ideen geben, dann berichten):** „Gibt es noch Möglichkeiten, die Performance deutlich zu verbessern ohne Qualitätsverlust?“ Handy wird nicht mehr heiß.
- **Knackser, wenn er die Puffergröße erhöht** (müsste umgekehrt sein: Ursache suchen).
- 6 Spuren mit einigen neuen Modulen: teils 40 % Last. Screenshot in gutem Moment: SOUND 30 %, 86 FPS, Drawing 4,7 ms, 0 Dropouts. Spur Wavetable Osc 14 %: Wavetable Osc 2,2, Filter One 3,9, Distortion One 4,0, OTT 1,1, Room One 3,0. Manchmal ziehen Filter One oder Wavetable Osc mit FM über 10 %.
- „What asked for pictures, last minute“: Clock and meters, Device, Selected clips or notes je 2996, bis 96 je Sekunde; MOD row 2613.

**Wavetable Osc und FM (kommt vor dem Sampler dran):**
- FM klingt fast immer gleich, „egal welchen Wavetable ich verwende“, egal welcher AMOUNT und RATIO; hoher AMOUNT fast nur Rauschen. In Serum (Sinus-Osc plus guter Wavetable als Modulator) „deutlich krassere Klangvielfalt“. „Der Wavetable Osc bügelt irgendwie auch vieles in eine ähnliche Richtung.“ OCTAVE macht wenig Unterschied.
- BITE: nur flacher oder gedämpft, nicht besser. Anti-Aliasing: kein hörbarer Unterschied, CPU hoch.
- WARP BOOST bringt nicht viel, bleibt aber drin; erst den Klang des Wavetable Osc überarbeiten.

**Room One:** Seite ECHO, Aussehen, DUCK und Presets passen. LOOP FX: „Knobs machen zu wenig“, „zu brav“. Hall: „klingen alle wie ein Windhauch“, meistens Rauschen, kaum Vielfalt, klingt nicht wie ein guter Reverb; wichtige Optionen eines klassischen Reverbs fehlen. **Keine neuen Namen für Standardfunktionen**, sonst lassen sich Tutorials nicht übertragen (gilt für alle Module). **Reverb 2 zurück in die Liste.**

**EQ One (Antworten zu 1e):**
- Grundaufbau „genau so“. LISTEN und FIND „unbedingt“; FIND muss „schlau genug sein, dass die Stellen wirklich gut sind“. CLASH „unbedingt“.
- **ALL weglassen:** Linien der anderen EQs „verwirren nur“; EQs im Mixer plus CLASH mit zwei Spuren reicht.
- Mixer „genau so“, aber **vorher erklären, wo die EQs genau liegen**, denn im EQ-Fenster ist ein Plus-Symbol.
- **Muss exakt rechnen:** Frequenz und Höhe jedes Bands müssen genau stimmen (mit Messung im Test belegen, auch die gezeichnete Kurve).

**Filter One:** passt; die Vorschau soll sich bei Modulation mitbewegen (steht schon in der Liste oben).

**Sampler:**
- Beim ersten Öffnen einer Spur mit Sampler gleich das Rack zeigen, weil erst ein Sound geladen werden muss; „generell ist ja erst Rack irgendwie besser, immer außer bei Audiospur“ (abstimmen).
- SLICE: Doppeltipp klappt nicht. Tipp auf einen Slice spielt ihn vor; ein schneller Doppeltipp soll zusätzlich zoomen. **Löschen geht auch nicht.** (Zweite Meldung: echten Bedienweg nachstellen.)
- **GRANULAR** (jetzt im nächsten Build, erst Vorschläge): deutlich besser, aber noch nicht das gewünschte Niveau, „es soll ein richtiger Granular-Modus sein“. Knob-Namen teils unklar. Vorbilder für Funktionen: Quanta 2 (z. B. Tonhöhen auf eine Skala rasten), Sample Alchemy in Logic Pro für iPad (sehr einfach, viel Klangvielfalt). Keine mehreren Playheads.

**Freeze:** Änderungen **sperren, bis er auftaut**, mit Option in den Settings (statt Auftauen von selbst).
**Zwei Modulatoren am Knob:** Farbe des zuletzt berührten Modulators. Er merkt an, dass beide Bilder den Knob nicht richtig zeigten (Notiz: „Beides Bilder zeigen nicht not“).
**Gruppen:** Solo auf einer Gruppe muss alle Tracks darin mit solo schalten (nach Wavetable und EQ).
**Passt ohne Anmerkung:** Distortion One, Mixer-Reihenfolge, Modulator lösen, Rinnen und die übrigen Karten.

## 3. Danach: Fork aufräumen

Erledigt am 29.12.: alte Doku ins Archiv, überholte Entwurfsbilder (230 MB) gelöscht, tote Verweise in Kommentaren entfernt.

Noch zu tun, **jeweils erst mit dem Besitzer absprechen**, was weg kann:
- **Alte Ansichten – angehalten am 30.12., wartet auf „Zieh das Aufräumen durch“ (Besitzer, abends oder nachts).** Alles dafür liegt in `tools/fork/cleanup/README.md`: Schritte, Regeln, Werkzeuge, angefangener Teil als Patch. Vorher nichts daran machen. Fertig (`9f04f6a`, 5036 Unit-Tests grün): alle Tests im echten Aussehen; alte Menüs, Dialoge, Klaviatur und Drum-Mixer über dem Raster entfernt. Was übrig ist, erreicht man in der App nicht.
- **Vor der nächsten APK noch offen:** clippy, wasm, Audio, Integration; in `RELEASE_NOTES.md` die beim Umstellen behobenen Fehler: hohe Karte im Rack rastet auch am Fuß ein, FACTORY-Klänge ohne Ordner lassen sich vorhören, zugeklappte Tasten werden nicht mehr unsichtbar gezeichnet und gehaltene Akkorde enden, Strg+K öffnet und schließt die Tasten, Strg+F in SONGS.
- **Große Arbeiten ohne sichtbaren Nutzen** vorher mit Dauer und Kontingent anmelden und bei deutlich mehr Aufwand nachfragen (Besitzer, 30.12.).
  - Schon weg, weil es das nur in der alten Ansicht gab: `sample_row::the_row_replaces_the_keyboard_while_an_audio_clip_is_current`; DICE in `a_held_slice_moves…`.
  - Gehen erst **mit** dem alten Code (Drum-Mixer über dem Raster, den kein Tipp mehr öffnet, `deck::header_tap`): `the_drum_mixer_starts_folded_in…`, `the_expanded_column_is_15_u…`, `the_drum_mixer_column_is_15_u…`, `a_new_song_keeps_the_drum_mixer…`, `a_new_song_keeps_the_free_grids_drum_mixer…`, `a_folding_mixers_spacer…`.
- **Erledigt 30.12.:** Java-Teil der alten App-Updates samt Installationsrecht und `lemon-effects.yml` entfernt. `ios.yml` ruht (startet nur von Hand), `release.yml` bleibt für spätere Veröffentlichungen.
- **GitHub:** Pull Request Nr. 1 ist geschlossen (30.12.). Die Zweige `claude/rack-architektur-1796416907` und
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
