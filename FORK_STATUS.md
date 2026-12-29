# FORK_STATUS.md – Stand, Entscheidungen und offene Punkte (Honeydew-Fork)

Übergabe zwischen Sitzungen. **Zuerst lesen, wenn eine neue Sitzung beginnt** (Abschnitt 0 genügt für den Start). `CLAUDE.md` hat die
Arbeitsregeln und die Architektur; diese Datei den Stand. Nach jedem Schritt hier nachtragen. Erledigtes und Überholtes liegt in
`FORK_ARCHIV.md` (nur bei Bedarf lesen). Stand: 19.12. (Tag 15), Rücksprung `ae807c6`.


## GEHÄUSE-BUILD 7 (27.12., Besitzer: „Gesamtes Feedback mit dem neuen build nochmal als großes Feedback, erst bauen“)

**APK:** `a7285fe`, Lauf 52150131945 (fertig, noch nicht vom Besitzer getestet). Enthält alle gesammelten Wünsche seit Build 6 (`ffb225d`): eingelassene Kanten (weich/doppelt), Tasten in der Mulde, Knobs/Lichter/Slider zur Auswahl, neue Vorschau im Theme-Editor, Listenfelder, Hüllkurve, Slices, Swing je Drum-Zeile, Basic Shapes u. a.
**Danach: ein großes Feedback in Panels zu Build 5 (Reste), 6 und 7 zusammen, jede Änderung eine Frage.** Schon beantwortet: Themes löschen „funktioniert gut“.

### Rückmeldung zu Build 7 (27.12., Freitext; noch NICHT gebaut: erst Umfrage mit Bildern, dann Plan)

**Form der Abfrage (Besitzer): keine Fragen-Panels mehr für das große Feedback, sondern ein Artefakt mit PNGs als Umfrage.**
1. **Slicer-Zoom:** Reinzoomen geht nicht auf die Stelle, die man verschieben will; sie wandert aus dem Bild. (Slicer sonst besser.)
2. **Decay 100 % → 96 %** ist ein riesiger harter Sprung.
3. **Reverse + Repeat:** es wird immer der Anfang wiederholt; bei Reverse steht der Transient am Ende und fällt heraus. Elegant lösen: Reverse und Repeat müssen zusammen passen; bei Repeat den wiederholten Teil **durchschieben** können (wählen, was wiederholt wird).
4. **Fade-Griffe oben verdecken die Slice-Marker**, Slices lassen sich fast nicht mehr von Hand verschieben.
5. **Audio-Editor öffnet immer noch mit dem Sample auf halber Breite**, soll volle Breite nutzen.
6. **Rand links/rechts am Editor-Panel zu dünn**, minimal breiter; ebenso die **obere Kante der Transportleiste** wieder in schöner Höhe.
7. **Untere Kante der Transportleiste** (zu den Keyboard-Tasten) hat noch nicht das runde/doppelte Kantendesign.
8. **Theme-Editor:** gescrollter Inhalt läuft unter die Reiter (HOUSING, COLOURS …); deren Unterseite hat noch keine Kante.
9. **Automation-Editor:** Punkte sehen comichaft aus; viele Linien: unsicher; Punkte auch in der Timeline gefallen nicht, sonst ist die Timeline-Darstellung okay.
10. **Kontextmenü-Rahmen** (Clip, Noten, Automationspunkte) hat noch den „Schlauchboot“-Rahmen: schöner Metallrahmen.
11. **Automation-Lineal links** hat Gehäusefarbe, liegt aber innen: lieber dunkel wie der Hintergrund, trotzdem abgegrenzt, Striche nicht frei schwebend.
12. **Loop-Leiste und Lineal oben in der Timeline** veraltet: eher wie Mulden; Section und Loop leicht voneinander getrennt (schmale Kante, dunkel oder Gehäusefarbe, offen). Ideen gewünscht.
13. **Feld mit „Loop“/„Section“ links** zu flach: sauberes Schild, aber nicht wie eine Taste (nicht schwarze Mulde).
14. **Track-Header:** Materialdesign mit Metallkanten fehlt noch.
15. **Absturz im Theme-Editor** bei bestimmten Knob-/Slider-Kombinationen, danach bei jedem Auswählen des Themes. **Gefunden und behoben (`ce8a996`, noch in keiner APK):** die Breite des Lichtrings um kleine Knobs (LIGHT RING/SEGMENTS) brachte `clamp` zum Abbruch; Test `every_control_of_the_theme_editor_is_drawn_at_any_size`. Bis dahin FINE LINES nutzen. Voller Prüflauf (clippy, wasm, alle Tests) für diesen Stand steht noch aus.

**Umfrage mit Bildern:** Artifact „Feedback zu Build 7“ (Slug `dc5a46c2-b93b-45f6-82e5-a7f4924012d2`, 41 Karten). Antworten lesen: `db_list`, Sammlung `answers` (Dokument-ID = Kartennummer, `pick` yes = Passt, other = Ändern, no = Kaputt, later = Nicht getestet; `extra` Stichworte, `note` Notiz; `_free` = Gesamttext). Danach hier eintragen, Plan abstimmen, erst nach „so bauen“ bauen. CI von Build 7: grün.

**Antworten der Umfrage (27.12., alle 41 beantwortet; 30 Passt, 9 Ändern, 2 Kaputt). Alles nicht Genannte: „Passt“, auch Mixer/Pegel (MASTER-Fader-Hänger damit erledigt), Haptik, Tempo, Knobs, Schriften, Menüs, Querformat.**
- **KAPUTT, 22 Drum-Editor auf SAMPLE:** öffnet nicht direkt mit der Hüllkurve, funktioniert also noch nicht.
- **KAPUTT, 23 GROOVE:** Swing macht gar nichts. Bei Lane Length ist noch die alte Optik mit feinem weißem Strich: ans Gehäuse-Thema anpassen. Die schwach angedeuteten Loop-Steps sind schlecht zu sehen: neue, schönere Idee.
- 13 Sample-Typ: vielleicht „Wavetable“ als Typ mit eigener Farbe.
- 16 Playhead: der Kopf sieht nicht gut aus („einfach kacke“).
- 17 Gruppen: Zugehörigkeit nicht eindeutig, alter Farbbalken ist zu viel; gehäusetechnisch sauber, Pfeil eindeutiger, vielleicht in einer Mulde; Tracks eindeutig als zur Gruppe gehörig erkennbar. Mini-Vorschau zugeklappt ist gut.
- 20 Automation-Editor: Punkte passen nicht zum Theme, mehr von unserer Designsprache. 21 Timeline: ebenfalls weniger Comic.
- 26 Slices leuchten passt; Griffe ändern, weil Slices sich nicht von Hand verschieben lassen (Punkt 4).
- 30 Sting: Envelope-Darstellung im Sound-Panel immer noch nicht schön.
- 31 Wavetable Osc: Table jetzt sehr flach und tief nach hinten, man erkennt nicht mehr alles; generell überdenken, wenn das Modul erweitert/umgebaut wird.
- 33 Sends: SENDS und Add Module schweben im Rack „im Nichts“, sind aber Metall; optimieren.
- 38 Drum-Editor quer passt, aber: Sample heruntergepitcht wird länger und läuft hinten aus dem Fenster; mit Reverse wird es dann nicht mehr komplett gezeigt.

**Ursachen (im Code nachgesehen, noch nichts geändert):**
- SAMPLE: `Deck::opened` setzt zwar die Seite, lässt aber `open = None`; unter `LOW` (19 U) bleibt der Block dann zugeklappt, und auf dem Handy hoch ist der Editor niedriger. Das Bild `app_drums_open` setzt `open = Some(true)` von Hand und hat das verdeckt; `app_drums.png` zeigt den echten Start. Test muss über den echten Weg öffnen.
- Swing: `edit::set_pad_swing` verschiebt nur Treffer auf ungeraden Steps (2, 4, 6 …). Zeilen ohne solche Treffer (Kick auf 1/5/9/13, Offbeat-Hat auf 3/7/11/15) ändern sich nicht. Idee: hat die Zeile keine, schwingen die Achtel (3, 7, 11, 15); sagen, wenn nichts schwingen kann.

**Plan Build 8 (27.12. abgestimmt: alles in EINER APK, Optik zuerst als PNG, gebaut wird erst nach „so bauen“; Swing „automatisch passend“; keine Extra-Features, die kommen in Build 9):** (1) Fehler: Punkte 1–5, Absturz (fertig), 22, 23 Swing, 38 Pitch/Reverse-Fenster. (2) Optik, erst als PNG: Punkte 6–14, Playhead-Kopf, Gruppen mit Pfeil, Lane Length und Loop-Steps, Automation-Punkte, Sting-Envelope, SENDS/Add Module, Typ „Wavetable“.

**Stand Build 8 (27.12., gebaut: `54b81f0`, APK Lauf 52188795796; Umfrage-Artefakt 8bfc86eb-ab43-4e27-b856-75d8fbe23373, Rückmeldung offen):**
- Fehler behoben: Absturz im Theme-Editor; Decay 100→96 % ohne Sprung; Reverse + Repeat behält den Anschlag, der wiederholte Teil ist verschiebbar (Balken am Fuß des Slice und Knob PART); eigene Zeile CUT über FADE für die Schnittmarken; Zoom läuft nicht mehr weg; Audio-Editor öffnet auf ganzer Breite; Drum-Editor öffnet auf SAMPLE mit Hüllkurve (Ursache: `fold_blocks` klappte ihn mit zu); Swing je Spur wirkt; tief gestimmte Samples passen ganz ins Fenster.
- Optik: Rinnen für PARTS und LOOP in einer Metallplatte (`gear::milled_row`), Namen darauf gedruckt; Spurköpfe aus Metall; Gruppen als Rahmen mit feiner Farblinie, Pfeil in Mulde; Automation ohne Punkte in der Timeline, im Editor kleine Metallgriffe (`gear::grip`), Skala dunkel; Kontextmenüs mit Metallrahmen (`gear::pod`); Spurlänge: Metallpfosten, Wiederholungen versenkt; Sting-Bilder mit Balken und Metallrahmen; Add Module + SENDS auf einer Fußplatte; Kante unter den Theme-Reitern und über den Tasten (`gear::shelf`).
- **Auswahl des Besitzers (Bilder):** Kopf der Timeline = Metallplatte, Playhead = schmaler Griff (rot bei scharfer Aufnahme), Automation = Metallscheiben, alles andere „Passt alles“. Dazu Sample-Typ „Wavetable“ mit eigener Farbe (Steel). Umfrage: Artefakt „Feedback zu Build 8“.

**Rückmeldung zu Build 8, vorab im Chat (28.12.; noch NICHT umsetzen, erst Umfrage auswerten, dann Plan mit PNGs):**
- Gelbe Tönung des Loop-Bereichs über dem Lineal **weg** („sieht kacke aus“). Das dunkle Lineal selbst: **sehr gut, behalten**.
- Kopffeld links neben PARTS/LOOP (über den Spurköpfen): wirkt leer, braucht **später eine sinnvolle Verwendung** (Ideen vorschlagen). Material passt nicht zum übrigen Gehäuse, Übergang nicht sauber/hochwertig.
- Farbstreifen am Spurkopf: etwas **weniger hoch** und **3D**, wie ein Label, das dort darüber hängt.
- Starker **Glow bei der ausgewählten Spur weg**.

**Umfrage zu Build 8 (28.12., 22 Karten; CI grün):** Passt: Playhead, Track-Köpfe, Automation in der Timeline, Metallscheiben, Drum-Editor auf SAMPLE, Swing, Spurlänge, tiefe Samples, wiederholter Teil/PART, DECAY, Zoom, Add Module/SENDS, Sting, Kante über Tasten, Theme-Editor, Sample-Typ Wavetable, Tempo der App. Offen für Build 9:
1. **PARTS/LOOP-Kopf:** Beschriftung am Anfang der Reihe wirkt noch unecht. Gelber Rand/Fläche auf dem Lineal weg, die **gestrichelte Linie bleibt**; genauso **in allen Editoren**.
4. **Gruppen: „nicht gelungen, sieht komisch aus“** → mehrere neue Ideen als PNG. Pfeil ist gut, sitzt einen Tick zu hoch; soll sauber im Gehäuse sitzen; offen klebt er am PAN-Knob → mehr Abstand.
5. **Fehler:** offenes Kontextmenü bleibt auch in SETTINGS und überall im Vordergrund sichtbar → beim Wechsel der Ansicht schließen.
7. Automation-Skala: Innenseite mit feiner Metallkante sauber mit dem Gehäuse verbinden, auch oben beim Snap-Magnet.
12. **Slicer:** Fade-Griffe bei allen Slices wirken unruhig → nur beim gewählten Slice zeigen; die Reihe FADE bleibt.
16. **Glow um Schalter (Lampen an/aus) wirkt überall in der App unecht** → neu, app-weit.
22. Feature für Build 9: **Klarerer Ablauf für Audio und Aufnahme**.

**Abgestimmt (28.12., Panel): erst alles als PNG, anfangen mit dem Audio-Ablauf, gebaut wird erst nach „so bauen“.**
- **Audio-Ablauf = Resampling im Nachhinein:** egal wo man herumspielt, „happy accidents“ behalten, zurückholen und direkt weiterverarbeiten: Audio-Resampling, MIDI-Capture, Automation usw., **ohne vorher REC zu drücken**. Es geht nicht um Mikro-Aufnahme.
  - **Rückmeldung zum 1. CAPTURE-Entwurf (28.12.):** „**Einfacher**“. Optik „schon ganz cool als erste Idee“, aber **der Workflow entscheidet**: schnelles Resampling per **Drag-and-drop aus dem Panel, überall in der App ablegbar**. **Keine eigene Taste** in der Transportleiste (zu voll): CAPTURE ins **Long-Press-Menü von REC**, das insgesamt modernisiert wird; Touch/Latch usw. ziehen kontextabhängig woanders hin (selten gebraucht). **Einstellung 30 s / 1 min / 2 min.** Läuft kein Audio, wird der Speicher **nicht überschrieben**. AS PLAYED landet dort, **wo gespielt wurde**. Extra: **mehrere Spuren getrennt** zurückholen; weitere Ideen, die es simpel und trotzdem detailliert machen.
  - **Rückmeldung zum 2. Entwurf (28.12.):** KNOBS und NOTES **getrennte Reiter**, Reihenfolge SOUND, KNOBS, **NOTES ganz zuletzt**. Er will Ablauf und Einschränkungen erklärt haben, Vergleich mit „Rolling Sampler“ (Bird's) und Ideen, die es flexibler machen, ohne es zu verkomplizieren. Fragen zu Flow-Ideen und weiteren Zielen blieben offen (nicht als Ja werten).
  - **Rückmeldung zum 3. Entwurf (28.12.):** „Ja, mit Änderungen“. Gewählt: **Editor geht nach dem Ablegen gleich auf**; Ziele zusätzlich **Sampler-Instrumente** und **offener Editor**. **Nicht gewählt** (weglassen): REC hochziehen, SET für Knobs, alte Spur stumm, Ordner CAPTURES. Das vorhandene Ziehen (1 s über einer Taste halten öffnet Rack/Editor) findet er **noch nicht optimal**; er will Ideen beschrieben haben.
  - **Ziehen und Ablegen (28.12., Panel):** gewählt **Alles ziehbar** (Clips, Slices, Drum-Sounds) und **Ablage** (bis vier Sounds über der Transportleiste). **Nicht**: Zielleiste, kürzeres Warten, Mithören beim Ziehen. CAPTURE ist für ihn „noch nicht perfekt“.
- **Ultimate Sampler (neu, 28.12.):** Bild gewünscht, „genau in unserem Stil, aber mit extrem deepen Fähigkeiten“, Vorbild ist der Sampler von Bitwig 6.1 (nur Funktionen als Vorbild, keine Grafik übernehmen).
  - **Entwurf 1 gezeichnet** (Entwurfs-Module gelöscht; für Build 10 im Commit `4420352` nachsehen: `src/ui/sampler_draft.rs`, Tests `the_draft_of_the_sampler_*`, noch ohne Funktion): fünf Spielarten REPITCH, CYCLES, TEXTURE, SPECTRAL, GRAINS mit je fünf eigenen Knobs und drei Charakteren; Seiten SOUND, SLICES, ZONES; RESAMPLE und MAP. Rückmeldung steht aus.
  - **Rückmeldung Sampler Entwurf 1 (28.12.):** „schon ziemlich gut für den ersten Entwurf“; Bau **nach Build 9**. Klang und Einstellungen „extrem sauber und hochwertig“; das **Fenster soll wie beim Wavetable Osc zeigen, was gerade eingestellt wird** (Vorbild: DETUNE dort).
  - **Stand Build 11, lokal (28.12., „schonmal lokal den nächsten build angehen den sampler“, noch KEINE APK, kein „so bauen“):** Sampler Stufe 1 steht als echtes Modul (Typ 1018). Klang `crates/audio/src/sampler/`, Karte `src/panels/fx/sampler.rs` mit `window.rs` (Fenster, Fahnen START/LOOP/END, Slices), `turned.rs` (großes Bild des gedrehten Knobs), `slices.rs` (Effekte je Slice: FILTER, CHANCE, ROLL, BEND …). Spielarten REPITCH, TEXTURE, GRAINS. Bilder: `cargo test --lib the_sampler_is_written` → `target/preview/sampler_*.png`. Abweichungen vom Entwurf: TUNE FIX heißt TONE, FORMANT heißt SHIMMER, kein eigener LFO (macht die MOD-Leiste), noch kein CAPTURE/ZONES/RESAMPLE. Der Slicer bleibt vorerst im Menü (fragen, ob er dort weg soll); alte Songs laden ihn weiter. **Offen für Build 11:** Rückmeldung zu den Bildern, Effekte je Slice im Audio-Editor/FLIP, MOTION LENGTH. **Stufe 2:** CYCLES, SPECTRAL, ZONES.
  - **Auftrag (28.12.):** „Ich kann leider noch nicht testen baust du den sampler einfach komplett fertig und ich teste dann anschließend alles zusammen?“ → Stufe 2 (CYCLES, SPECTRAL, ZONES) gleich mitbauen, danach eine APK zum Testen.
  - **Stufe 2 fertig (28.12.):** `crates/audio/src/sampler/cycles.rs` (schneidet einzelne Schwingungen passend zur Tonhöhe, liest sie wie eine Wavetable), `spectral.rs` (eigener Phasen-Vocoder; höchstens 8 Stimmen, pro Rechenschritt darf nur eine Stimme einen Frame rechnen, damit Akkorde nicht knacken), Zonen `Zone` in `mod.rs`, Speicherung `src/audio_engine/zones.rs` (`HDZ0` = eigener Sound, `HDZn` = weitere mit Pfad), Karte `src/panels/fx/sampler/zones.rs`. Welcher Sound geladen wird, sagt `table_target` (0 = eigener). Neue Params nur hinten (62–71). Abweichungen vom Entwurf: PHASE MOD heißt **WARP** (wirkt je nach PURE/SYNC/FOLD), TO SCALE heißt **TO NOTE** (zieht zur gespielten Taste), **RESAMPLE weggelassen** (CAPTURE kann das schon), LAY OUT verteilt die Sounds (SPLIT, BY HIT, IN TURN, LAYERS). Mit SLICE an spielt nur der erste Sound. Messung mit 8 Stimmen: SPECTRAL rund 8 %, BEST rund 18 % eines Kerns (Cloud), Test `how_long_each_way_takes` (`--ignored`).
  - **APK Sampler:** Lauf `52388145555` (Commit `946a2ca`). Die Umfrage `e8932f19-…` enthält jetzt Build 10 **und** den Sampler (Karten `s1` bis `s14`); Antworten in der Datenbank unter `answers`, noch keine da.
  - **RÜCKMELDUNG VORAB (nach APK `52388145555`, „Das schonmal vorab. Merken“): nur gemerkt, noch nicht bauen; weitere Rückmeldung folgt.**
    1. **Panels, Reihenfolge (wichtig für den Workflow):** Ist ein Rack ganz hoch offen, lässt sich kein Editor (MIDI oder Audio) davor öffnen. Regel: Panels öffnen sich immer in der Reihenfolge, in der man sie antippt, das zuletzt angetippte liegt vorn; noch einmal antippen schließt es.
    2. **Modulator löschen:** die übrigen rücken sanft, aber zügig nach, ohne Sprung.
    3. **FM, Anzeige:** klingt „ganz gut“, aber die Wellenform ist unklar und wird im Visualizer nicht sauber dargestellt.
    4. **FM, FEHLER:** wirkt beim Live-Spielen auf der Tastatur, aber **nicht bei einer Notensequenz** (Clip).
    5. **RANDOM, Farbe:** unpraktisch, Modulation kaum zu sehen, weil die App viel Grau benutzt; andere Farbe.
    6. **Modulationspunkt am Knob** am besten auch in der Farbe des Modulators.
    7. **Browser:** Animation beim Öffnen eines Ordners ruckelt etwas, schöner machen.
  - **UMFRAGE Build 10 + Sampler (29.12., „Fertig“), Antworten (P = passt, Ä = ändern, – = nicht getestet):**
    - **SAMPLER, Gesamturteil: „der aktuelle Stand ist schlecht“**, Slicer bleibt im Menü, bis der Sampler „wirklich gut geworden ist“. Bedienung/Aufbau neu denken, Klang scheint brauchbar.
      - s1 Ä: **hält die abgesprochene Größe nicht ein** (auch s13); Fahnen schwer zu treffen, zu wenig Übersicht. Beim Ablegen eines Sounds kurz schwarzer Bildschirm „Importing“: **muss komplett weg, Import sauber im Hintergrund**.
      - s2 Ä: „mit den Bildern übertrieben“, nur Comic-Darstellungen (z. B. erfundene Peaks unter dem Filter). Bild soll unterstützen, nie Selbstzweck; an vielen Stellen unnötig.
      - s3 REPITCH P (Workflow unklar, funktioniert aber). s4 CYCLES Ä: Klang ok, aber Sample zeigen und erst beim Drehen die Wavetable ist „nicht rund“. s5 Ä: WARP **direkt an der Wavetable** zeigen, ohne Vorschaufenster.
      - s6 TEXTURE/GRAINS Ä: Unterschied unklar, **kein echter Granular-Modus**: man kann nicht durch das Sample scrubben, keine Form der Körner. Modi nicht richtig eingefangen, zu kompliziert; Interface insgesamt schön, aber unruhig durch die Fensterwechsel. LOAD in Weiß im Visualizer wirkt fehl am Platz, Fahnen beherzigen unser Theme nicht.
      - s7 SPECTRAL Ä: Visualizer „Katastrophe“, nicht reaktiv. **Regel: Wirkung eines Knobs zeigt sich im Klang oder direkt an der Wellenform, kein Overlay, außer wo wirklich nützlich (z. B. Envelope), dann exakt der Realität entsprechend.** Modi sollen Spaß machen, tief und extrem formen, trotzdem kompakt und einfach.
      - s9 SLICES Ä: „total kompliziert und umständlich“, unklar was wo geändert wird, **komplett überarbeiten**. s11 ZONES: Ablauf unverständlich, kompliziert, „für was?“. s8, s10, s12, s13 –.
    - **MOD:** 1, 6, 9(–), 10, 20 P. 2 P: Modulatorfenster sollen auch die **einfache Modulhöhe** einhalten. 3 LFO Ä: **FREERUN** als Modus, **16 Takte** Länge. 4 MSEG Ä: Loop schwer zu greifen, wenn Punkte in der Nähe sind. 5 FOLLOW P: Schatten in der Modulatorleiste poppt plötzlich auf und ist zu stark. 7 ENVELOPE Ä: muss **exakt zeigen, was moduliert wird**; SKEW soll immer den **zuletzt bewegten Knob** (Abschnitt) krümmen, eine Sekunde lang gezeigt. 8 FM Ä: Anzeige der Wellenformen unschön und nur Schema; **FEEDBACK kippt ab 50 % plötzlich** in Klang und Bild; Fenster zu hoch; Klang auf das nächste Level; muss fest wirken, nicht nur live; andere Ziele möglich? 11 INTO SONG P: „Knob antippen als Zuweisung für Modulator sollte ausreichen“.
    - **WAVETABLE OSC:** 12 Ä: Table schwer zu erkennen, Animation nicht perfekt, spielende Welle zu dick. **Seiten tauschen:** WARP-Modi ganz links, dann die Knobs, alles von rechts nach links. **WARP-Modi haben kaum Wirkung**, visuell und klanglich sehr schwach. 13 Ä: beim Ausblenden bleibt kurz etwas Schwarzes stehen. 13/15 Würfel Ä: zu ähnlich, zu lasch; soll **wirklich frisch generieren** nach Regeln, vielseitig, keine Datenbank. 14 P: Farben im Browser teils doppelt, **jede Kategorie braucht eine eigene Farbe**.
    - **REST:** 16 Preset-Menü Ä: Mini-Tastatur raus, nur Liste. 17 Modul halten Ä: Schatten mit Stufen „sieht scheiße aus“, **am besten ganz ohne**. 18 CAPTURE Ä: kleine Taste, um **SNAP** auszuschalten. 22 Gruppen Ä: Schatten zu stark. 25 Ecken Ä: **Tastatur-Tasten auch** abrunden, **Oberkante der Transportleiste ist zu dünn** („endlich“). 27 P: **Slider-Bahnen überall** aufpolieren, nicht nur im Theme-Editor. 19, 21, 23, 24, 26, 28 P. 30 noch nicht getestet.
  - **PLAN NÄCHSTER BUILD (29.12., Fragen-Panel):** „Alles in einem Build“, **nur Korrekturen** (keine neuen Extras; FM-Ziele, MOTION LENGTH und Effekte je Slice im Audio-Editor später). Erst Bilder vom neuen Sampler abstimmen, dann alles zusammen bauen, gepusht wird nach „so bauen“. **Sampler neu:** genau **ein Modul hoch** wie der Wavetable Osc, **vier Spielarten** (SAMPLE, CYCLES, SPECTRAL, GRAINS echt granular mit Scrubben, Größe, Dichte, Form der Körner). **Slicing** soll im Sampler funktional sehr ähnlich wie im Audio-Editor gehen („da funktioniert es ja bereits gut, sinnvoll übernehmen und ggf. anpassen“). Zu ZONES hat er nichts gesagt (nachfragen).
  - **Sampler neu, Entwurf 1 (29.12., Bilder geschickt, Rückmeldung offen):** `src/ui/sampler_next.rs` (nur im Test, `the_next_sampler_is_written_as_pictures` → `target/preview/next_{sample,sample_column,cycles,spectral,grains,slice,amp}.png`). Ein Modul hoch, Aufbau wie der Audio-Editor: Rinne mit Metallgriffen (START, LOOP, END, Schnitte, Körnerstelle), Wellenform, Reiter PLAY/PITCH/FILTER/AMP/SLICE, sechs Knobs, eine Tastenreihe. A = MODE als Feld, B = Spielarten als Spalte links.
    - **Entwurf 2:** Listenfelder als Mulden, neue Seite FORM mit extremen Knobs je Spielart, SPECTRAL mit echtem Live-Spektrum, Wavetable in zwei Looks (0 Relief, 1 einzelne große Welle mit Balken). Zwischenruf: „**Grains geht auch gar nicht, bitte anders darstellen**“ (Körner als Berge verworfen) → Körner leuchten in der Wellenform (0) oder als Striche nach Tonhöhe (1).
    - **Wunsch (29.12.):** „Ich mag sehr diesen **Balken-Look** bei Samples“, mehr Wavetable-Vorschauen mit Balken, „aber nicht komisch“. → sechs Balken-Ansichten `target/preview/wavetable_balken.png` (`sampler_next::bars_look`), gilt für CYCLES und Wavetable Osc.
    - **Antwort zu Entwurf 1 (29.12.):** ZONES erst mal weglassen. MODE und **alle Felder, die eine Liste öffnen, müssen eine Mulde mit Text und Listensymbol sein** (keine Metallkappe). „Wo ist SPECTRAL?“ „Was ist mit den extremeren Sound-Möglichkeiten?“ „Der Wavetable ist nicht schön.“ Zu Aufbau A/B nichts Ausdrückliches.
    - **ENTSCHIEDEN zu Entwurf 2 (29.12.):** Balken-Ansichten für Wavetables **alle verworfen** („sind alle kacke, erstmal so lassen“): **Wavetable Osc behält seine Ansicht, nur optimieren, Animation klarer** (Welle dünner, kein schwarzer Rest beim Ausblenden). **CYCLES wie im Entwurf 1** (Landschaft aus Linien, Commit `4621540`, `sampler_next.rs`). **GRAINS = leuchtende Balken in der Wellenform** (Look 0). **FORM passt so** (alle gezeichneten Knobs, Regelweg bis ins Extreme). **SPECTRAL mit Live-Spektrum passt.** Listenfelder immer Mulde + Listensymbol. ZONES weg.
  - **„SO BAUEN“ (29.12., nachts):** „alles was du ohne mich bauen kannst zuerst fertig machen. Wenn du eine Frage stellst, dann erst die anderen Punkte abarbeiten“, damit morgens möglichst viel fertig ist. **Arbeitsliste (x = fertig):**
    - [x] 1 FM wirkt nicht bei Notensequenz (erst Test) · [x] 2 FM FEEDBACK gleichmäßig, Klang besser, Anzeige echt · [x] 3 Import ohne „Importing“-Bildschirm
    - [x] 4 Panels in Tipp-Reihenfolge, zuletzt getipptes vorn, nochmal tippen schließt · [x] 5 Modulator löschen: Rest rückt sanft nach · [x] 6 RANDOM andere Farbe, Punkt am Knob in Modulatorfarbe · [x] 7 Ordner im Browser flüssig
    - [x] 8 MOD-Fenster ein Modul hoch, Schatten der Leiste weg/ohne Aufpoppen · [x] 9 LFO FREERUN + 16 Takte · [x] 10 MSEG Loop besser greifen · [x] 11 ENVELOPE exakt, SKEW je zuletzt bewegtem Abschnitt · [x] 12 Knob antippen = zuweisen
    - [x] 13 Osc: WARP-Modi links, stärkerer WARP, dünnere Welle, klare Animation, kein schwarzer Rest · [x] 14 Würfel vielseitig · [x] 15 Browser: jede Kategorie eigene Farbe
    - [x] 16 Preset-Menü ohne Mini-Tastatur · [x] 17 gehaltenes Modul ohne Schatten · [x] 18 CAPTURE SNAP-Taste · [x] 19 Gruppenschatten schwächer · [x] 20 Tastatur-Ecken, Transport-Oberkante dicker · [x] 21 Slider-Bahnen überall
    - [x] 22 Sampler neu (Entwurf 2) · [x] 23 alle Prüfungen, APK (letzter Lauf „Android debug APK“ des Zweigs `claude/exciting-johnson-fcsrtx`), Umfrage
  - **Entscheidungen der Nacht (dem Besitzer sagen):** Knob antippen weist mit halber Tiefe zu. Osc-Hüllkurve bleibt links nach rechts. Die Seite SLICE im Sampler schneidet den Sound beim Öffnen (CUT AT → OFF schaltet es ab). BEATS/NOTES der Grains heißen TO BEAT / GRAIN NOTES. SHAPER sitzt auf FILTER, Anschlag/Pan/Loop-Fade auf AMP → TOUCH. M an einem Slice = Chance 0. **Offene Frage:** EDITOR auf einer Spur ohne Clip vibriert nur kurz; soll er dann einen leeren Clip anlegen?
  - **RÜCKMELDUNG VORAB zum Sampler-Build (29.12., APK-Lauf `52433017027`; nur aufgenommen, noch nicht gebaut, Ursachen noch nicht untersucht):**
    1. **FEHLER, Rack ganz hochgezogen:** manchmal bedient man trotzdem die Section-Leiste (PARTS) dahinter, obwohl sie gar nicht zu sehen ist. Berührungen dürfen nie durch ein Panel hindurchgehen; bei allen Panels prüfen (Rack, Editoren, Mixer, Browser), mit Test.
    2. **S26 Ultra wird etwas warm**, obwohl die CPU-Anzeige oben nur 1 % meldet. Klären: was die Anzeige überhaupt misst (nur Audio?), wie oft im Ruhezustand und beim Abspielen neu gezeichnet wird, Bildrate und Grafiklast. Ziel: im Ruhezustand kein unnötiges Zeichnen, Anzeige ehrlich.
  - **Umfrage zum Sampler-Build:** Slug `d9aa7747-7a1d-4372-a1a5-bba9cb438448` (https://claude.ai/artifact/Tswe3UX4KwZiRqmsSuzoVq), 38 Karten, Antworten in der Datenbank unter `answers`.
  - **Noch offen für den Rest von Build 11:** Effekte je Slice im Audio-Editor/FLIP, MOTION LENGTH; fragen, ob der alte Slicer aus dem Menü soll.
- **Ablage** für 4 Sounds: „super“, bleibt.
- **CAPTURE neu denken (28.12.):** Platte bei REC braucht Verfeinerung; Idee: **nur Audio**. Für Automation und MIDI **eigene** Ideen, die Jammen und Groovebox-Gefühl auf die nächste Stufe heben; nicht vermischen.
- **Modulation komplett neu (28.12.):** Modulatoren sind heute meist Module; vielleicht besser **global, eigener Bereich zum Aufklappen, auf mehrere Ziele überall mappbar**. Einfacher Ablauf, tiefe Möglichkeiten, schöne Optik, ein wiederverwendbares System (Muscle Memory), ohne jedes Modul vollzustellen, Hardware-Gefühl behalten. Er will **Vorschläge als PNG mit Erklärungen** und den Ablauf im Ganzen durchdacht. Wavetable Osc braucht noch Arbeit, der **Continua-Synth** steht auch noch aus.
- **Entwürfe 28.12. (Umfrage-Seite, Slug `a179bf93-fd88-49dc-916c-e4e0f9fff108`, Sammlung `answers`, beantwortet, siehe unten):** MOD-Leiste über der Transportleiste (`src/ui/mod_draft.rs`; Quelle halten + Knob drehen = Tiefe; antippen klappt auf; acht Quellen; TRACK/SONG; EACH NOTE), MOTION (Knob-Bewegung läuft im Takt weiter, INTO SONG schreibt Automation), ROUNDS (gespielte Noten blass im Editor, KEEP / ON TOP), CAPTURE nur Audio mit Ablage auf der Platte, Sampler-Fenster zeigt den gedrehten Knob, ein Aufbau für alle Klangerzeuger. Technik: Die Engine bewegt schon heute jeden Param jeder Spur (`audio_engine/modulation.rs`, `HDMd`), aber je Quelle ein Ziel, einen Block später und für alle Noten gemeinsam; mehrere Ziele mit eigener Tiefe sind machbar, EACH NOTE geht nur in eigenen Instrumenten.
- **ANTWORTEN zur Umfrage „Modulation und Jammen“ (28.12.): alle Karten 1–11 „Passt“.** Notizen:
  - 1 MOD-Leiste: **nur bei Bedarf zeigen**; Standard-Modulhöhe und doppelte Höhe dürfen **nicht** beeinträchtigt werden; Frage: wie ein- und ausblenden?
  - 3 Quelle aufgeklappt: Zielnamen im Gehäuse-Stil einfassen statt freiem Text; sinnvolles **Maximum an Zielen**.
  - 4 Quellen: Farben von RANDOM und TOUCH zu ähnlich. 5 Knob-Platte: X und Text ebenfalls schön im Gehäuse.
  - 6 MOTION passt; CAPTURE braucht deshalb keine Knobs mehr.
  - 7 ROUNDS: **keine dauerhafte Leiste**, sondern **Reiter im erweiterten Panel unten**; Runden als **Mulden mit farbigen Noten** (Visualiser), keine Tasten; immer **nicht-destruktiv**: tippen = hören, erst KEEP schreibt.
  - 8 CAPTURE: **fest 30 Sekunden**, keine Auswahl; öffnet mit **REC 0,5 s halten**; Touch/Latch/Write wandern auf **langes Halten von AUTO** oben.
  - 12 Reihenfolge: MOD-Leiste **und** ROUNDS schon in Build 9, Wavetable Osc früher, Sampler vor Continua. **FM Mod** als Modul vielleicht weg, dafür sauberer FM-Bereich in MOD (Wellenform wählbar, wenig schlechte Klangstufen); Frage, welchen Knob man dann mappt.
- **AUFTEILUNG (Besitzer, 28.12.): zwei Builds.** Erst Oberfläche und Globales, danach die neuen Module. **Bestätigt (28.12.): „Ja, weiter zeichnen“.** FM Mod als Modul fällt für neue Songs weg, FM nur noch in MOD (Ziel PHASE des Wavetable Osc, saubere Verhältnisse, runde Wellen), alte Songs laufen weiter. Ein-/Ausblenden der MOD-Leiste: **beide Wege als PNG zeigen** (Taste MOD im Rack; RACK halten). Maximum 8 Ziele je Quelle, 8 Quellen je Spur; Rack rückt um die Leiste nach oben.
  - **Build 9:** MOD-Leiste, MOTION, ROUNDS, CAPTURE + Ablage, Ziehen/Ablegen, Aussehen-Punkte, Menü-Fehler. **Build 10:** Wavetable Osc, FM in MOD, Sampler in Etappen, EACH NOTE. Danach Continua, EQ/Comp, Sting als MIDI-Effekt, Paletten, Identität, GENERATE.
- **Bilder für Build 9 gezeichnet (28.12., Rückmeldung offen):** MOD-Leiste ein/aus (Taste MOD oder RACK halten), Ziele und Knob-Platte im Gehäuse, ROUNDS als Reiter mit Mulden, CAPTURE fest 30 s. **Schon im echten Zeichen-Code** (nicht gebaut, volle Tests/clippy stehen aus): Kopffeld (`deck::row_names`; Tasten PARTS/LOOP und Tippen auf die Position noch **ohne Funktion**), Label (`mini_mixer::tag`), Glow am Track weg, Lampen (`gear::lens`), Skala-Kante (`housing::post`), Fades nur am gewählten Slice, gelbe Fläche im Lineal weg, Pfeil der Gruppen. **Gruppen: vier Ideen** (`mini_mixer::group_side`, Test `ideas_for_groups_are_pictures`): 1 Stufe, 2 Kabel, 3 Rack-Schiene, 4 langes Label; nach der Wahl die anderen löschen.
  - **Achtung:** langes Halten von AUTO öffnet heute CONTROL. Vorschlag: CONTROL kommt als Taste auf die neue Platte mit TOUCH/LATCH/WRITE.
- **Rückmeldung zu diesen Bildern (28.12.), eingearbeitet, zweite Runde gezeigt:** Gruppen = **1 Stufe** (M/S dürfen den unteren Rand nicht überlappen; übrige Ideen beim Bauen löschen). MOD = **Taste in EINER Mulde** mit Menü und Pfeil (der Track-Name daneben entfällt). **3D-Label verworfen** („macht es unruhig“), möglichst minimalistisch: drei Varianten (`mini_mixer::TAGS`: 1 feine Linie am Rand, 2 kurze Linie im Metall, 3 ohne). PARTS **keine Taste**, nur Aufschrift bei offenen Köpfen; LOOP eigene Taste; Zeitfenster kleiner; saubere Metallkante unter dem Kopffeld (`gear::shelf`). Zu Lampen, Skala, Fades, MOD-Zielen, ROUNDS, CAPTURE kam nichts (nicht als Ja werten). Wahl offen, noch nicht „so bauen“.
- **Dritte Runde (28.12.):** Trackfarbe = **2 kurze Linie im Metall** (andere gelöscht). **„Passt“:** Lampen, Skala, Fades, MOD-Ziele, ROUNDS, CAPTURE. Neu gezeichnet: Kopffeld ohne aufgesetzte Kante, rund ins Gehäuse (`housing::mouth`); LOOP dunkle Mulde mit gelber Schrift, an = Taste darin; CUT/FADE/HITS als gefräste Rinne vom Namen bis unter die Griffe (`rows::paint`); Griffe schmal wie der Playhead (`timeline::slim_grip`, Greifbereich unverändert). Rückmeldung dazu offen. Beim Bauen: kleiner Absatz rechts neben MASTER (Ende des Schattens von `mouth`) glätten; volle Tests, clippy, wasm stehen aus.
- **Vierte Runde (28.12.):** Kopffeld **passt** (weiche Fuge `housing::seam`), CUT/FADE und schmale Griffe **passen**.
  - **An-Zustand der Tasten:** Aus sieht „geil“ aus, An „einfach nicht schön“, überall in der App. Gezeichnet (`gear::ON`, `on_look`, `gear::rest`; Tests `keys_that_are_on_are_pictures_*`): 1 getauscht, 2 Licht unter dem Wort (Empfehlung), 3 dunkle Kappe, 4 farbige Kappe, 5 dunkle Kappe mit Licht. Wahl offen; danach die anderen löschen.
  - **FLIP (neuer Wunsch):** Shuffle liegt versteckt unter MORE, ist für ihn aber „fundamental“, um einen Loop zu flippen: direkt slicen, mehrere Effekte, vielseitiger, schneller erreichbar. Entwurf `capture_draft` 24 (`the_draft_of_flip_is_a_picture`): vierter Reiter FLIP, schneidet beim Öffnen selbst; Knobs ORDER, REVERSE, REPEAT, PITCH, GATE, DROP; Taste FLIP würfelt neu, vier Takes zum Vergleichen, KEEP übernimmt. Alles nutzt vorhandene Slice-Felder. **Heute** setzt `clip_ops::dice` alle Slices zurück (Handarbeit geht verloren): beim Bauen vermeiden. Rückmeldung offen.
- **„SO BAUEN“ für Build 9 (28.12.).** An-Zustand: neuer Standard = **getauscht** (aus = Metall, an = dunkle Mulde mit farbiger Schrift). Im **Theme-Editor wählbar**: getauscht, wie heute, dunkle Kappe, farbige Kappe, Licht unter dem Wort. „Dunkle Kappe mit Licht“ fällt weg. FLIP **ja, in Build 9**, dazu **Slices festhalten** (lange halten sperrt); Stile, Weiterwürfeln, nur ein Bereich: nicht gewählt.
  - **CHECKLISTE BUILD 9** (abhaken, jeder Schritt ein Commit mit `[skip ci]`, der letzte ohne):
    - [x] 1 Tasten-Stile + Theme-Editor, Entwurfs-Varianten löschen
    - [x] 2 Kopffeld: Position springt, LOOP schaltet; Kontextmenü schließt beim Ansichtswechsel
    - [x] 3 FLIP mit Takes und Sperre
    - [x] 4 AUTO halten: TOUCH/LATCH/WRITE + CONTROL; REC-Menü entfällt
    - [x] 5 ROUNDS im Noten- und Drum-Editor
    - [x] 6 CAPTURE (30 s Ring, Spuren einzeln) + Ablage
    - [x] 7 Alles ziehbar, neue Ziele, Editor geht nach dem Ablegen auf
    - [x] 8 MOD-Leiste (`src/song/mods.rs`, `src/audio_engine/mod_sources.rs`, `src/ui/mod_bar.rs`), Knob halten → „What moves it…“
    - [x] 9 MOTION
    - [x] 10 Entwurfs-Module löschen, DESIGN/RELEASE_NOTES, volle Prüfungen, APK, Umfrage
- **BUILD 9 IST FERTIG:** Commit `f613b11`, APK Lauf 52294854684. Umfrage-Artefakt `6d99762a-335d-4d13-8653-ad3ba56d15da` (Sammlung `answers`), **beantwortet**, siehe „Antworten der Umfrage“.
- **ERSTE RÜCKMELDUNG ZU BUILD 9 (28.12., S26 Ultra, helles Theme, drei Screenshots). Gesammelt, noch nicht „so bauen“.** Gesamturteil: „sieht schon ziemlich gut aus, muss nur minimal besser werden, dass die Illusion perfekt ist“.
  1. **UNDO/REDO** bleiben in hellen Themes weiß (Pfeil und Schrift, wenn nichts rückgängig zu machen ist): müssen dunkel/gedämpft lesbar sein. Auf dem Screenshot ist auch das EDITOR-Symbol weiß statt dunkel.
  2. **Geräte-Ecken:** Am S26 Ultra schneiden die runden Bildschirmecken die unteren äußeren Pads, die Magnet-Mulde und das Menü oben leicht ab; unter den Pads ist eine weiße Kante. Wunsch: Eckenradius des Geräts beachten, sodass das Gehäuse Teil des Geräts wirkt. **Nichts kleiner, nichts komisch abgeschnitten; gibt es keine elegante Lösung, bleibt es so.** (Technik: Android `WindowInsets.getRoundedCorner`; nur die Ecken der äußeren Mulden/Pads und des Gehäuses mitrunden.)
  3. **Drum-Pads/Tastatur schließen:** Die Animation springt nach, die Pads skalieren mit. Sollen starr wie Hardware hinausgleiten.
  4. **Obere Kante der Transportleiste** ist noch sehr scharf: realistischer gerundet, minimal dicker.
  5. **Gruppen:** Der Schatten liegt nur auf dem ersten Kopf, der zweite wirkt dadurch wieder normal hoch, obwohl eingerückt. Schatten hat sichtbare Stufen: weich machen.
  6. **Module halten (umsortieren):** sinnvolle Haptik fehlt; Umrandung um das gehaltene Modul wirkt unrealistisch (überlappt aber nicht mehr: so lassen).
  7. **Audio-Editor, Wechsel auf SLICE:** Die Rinnen für CUT/FADE springen oben; Übergang realistischer.
  8. **Lineal links** (Audio-Editor): wie die Rinnen darüber mit Metallkante sauber abtrennen.
  9. **Wellenform beim langsamen Zoomen:** Balken wackeln hin und her, wirkt unscharf. Ruhig bleiben und sauber in die feinere Stufe übergehen, ohne Springen (Springen ist heute schon weg: so lassen).
  10. **FLIP:** Die Reiterzeile wird breiter und FLIP rutscht nach rechts. Fester Platz.
  11. **Tastatur unten:** Startbreite = genau eine Oktave (Screenshot 2, C5 bis C6). Nur die Breite, nicht die Höhe.
  12. **Enge Slices:** Schilder (REV usw.) ragen aus dem Slice heraus (Screenshot 3).
  13. **Kopffeld, neue LOOP-Taste:** Die Metallkante steht zum Lineal hin ein kleines Stück über, wie ein kleiner Stiel.
  14. **Theme-Editor:** Slider-Bahn „Segments“ wirkt, als stünde sie nach außen: plastischer, eingelassen. „Light bar“ ist auch noch nicht perfekt.
  15. **Clip-Optionsmenü überlappt immer noch** mit Rack usw., wenn es offen ist und man dann das Rack öffnet. Es soll auf der **Ebene der Timeline** liegen, also unter allen Editoren und Panels verschwinden, und darf im Hintergrund offen bleiben (statt sich zu schließen).
- **ANTWORTEN DER UMFRAGE ZU BUILD 9 (28.12.), gesammelt für Build 10, noch nicht „so bauen“.** **Passt ohne Notiz:** Tasten an/aus, Tasten im Theme-Editor, Kopffeld, AUTO halten, CUT/FADE-Rinnen, Slice ziehen, Quelle an Knob geben, Knob-Menü.
  - **Gruppen (ändern):** Wo der Schatten aufhört, wirkt der Track, als wäre er nicht mehr in der Gruppe. Er ist unsicher, ob ein Schatten über viele Tracks gut aussieht: Lösung zeichnen.
  - **FLIP (passt):** mehr Effekte. **Gesperrtes Slice:** Schloss-Symbol statt LOCK; Symbole passend zum Design.
  - **CAPTURE (ändern):** (a) Haptik beim Halten von REC **und** AUTO kommt verzögert, passt nicht zur Animation. (b) Puffer läuft auch **ohne Transport**: startet, sobald ein Track Ton macht, pausiert nach ein paar Sekunden Stille, überschreibt nur das Älteste (wie Tonband). Nach Kanal getrennt bleibt. (c) Wellenform muss den echten Inhalt zeigen, mit weißem Lichtschweif beim Vorhören (dann kein extra Player). (d) Anderer Teil gewählt = laufendes Vorhören stoppt. (e) Platte öffnet beim Halten manchmal nicht, nur wenn neues Audio da ist. (f) Zeitauswahl oben und Takt-Tasten unten verwirren: einfacher.
  - **Ablage (passt):** Das X sieht nicht nach Gehäuse aus.
  - **ROUNDS (passt):** Unterschied KEEP / ON TOP unklar.
  - **Drum-Sounds ziehen (passt, „nice to have“):** Drum-Editor scrollt beim Ziehen wild mit, Haptik feuert dauernd, am Rand erscheint das alte Rack-Symbol.
  - **MOD-Leiste (passt, Grundlage gut):** eingebaute Mods der Noten-Effekte (Snake) auch im Knob-Menü zeigen; „What moves it“ → **„Modulators“**; Ringe: unipolar/bipolar sauber darstellen (bei halbem Knob leuchten schon Striche, wirkt unipolar, Punkt springt bipolar); „+“ und MOD/TRACK-Taste in eigene feine Metallmulden; Zettel **blockiert nicht** die übrige App und schließt nicht beim Tippen in die Timeline (wie Editoren); Anzeige folgt den Knobs eindeutig (FOLLOW: nur ein Punkt am Rand, unverständlich); SMOOTH muss die **Kurve** verändern, Punkt läuft immer auf der Kurve; Aufklappen weicher; mehr Shapes und SKEW-Optionen.
  - **Quellenarten:** Klang noch nicht getestet. FM fehlt. **Ausgeklappt (ändern):** gute MSEG, SKEW für ENVELOPE, Retrigger und Sample & Hold für RANDOM, Anzeigen aktualisieren sich sichtbar.
  - **MOTION (nicht getestet):** unten zeigen, was aufgenommen wird; die volle Länge aufnehmen, nicht nach kurzer Zeit abbrechen.
  - **INTO SONG (Fehler):** Timeline zeigt die Automation richtig, der **Automation-Editor ist leer**.
  - **Tempo (passt):** ruckelt beim Scrollen („Stellen habe ich schon genannt“).
  - **Entscheidungen:** Handy-Ecken = nur äußere Ecke von Pad und Mulde mitrunden, **in den Einstellungen schaltbar**. Tastatur = eine Oktave nur beim ersten Mal, danach letzte Breite. Gehaltenes Modul = hebt sich an, nur Schatten, keine Umrandung; Tick bei jedem Platzwechsel, fester Klick beim Ablegen.
  - **Neue Module gewünscht:** Wavetable Osc neu mit lesbarer Table, FM über MOD, Ultimate Sampler Stufe 1, Effekte je Slice.
- **PLAN (28.12. abgestimmt): zwei Builds, erst Bilder, gebaut wird nach „so bauen“.** **Build 10:** alle Verbesserungen (15 Punkte + Umfrage), Wavetable Osc neu, FM über MOD. **Build 11:** Ultimate Sampler Stufe 1, Effekte je Slice. CAPTURE = Auswahl direkt auf dem Band (zwei Griffe, rasten am Takt ein, Tippen spielt mit Lichtschweif, Takt-Tasten fallen weg). ROUNDS-Tasten heißen **REPLACE** und **ADD**. Als PNG zeigen: Gruppen-Schatten, CAPTURE-Band, MOD (Anzeigen, Mulden, Ringe, MSEG), Wavetable Osc.
- **STAND BUILD 10 (28.12., „Dann so bauen alles“): Code fertig.** Alle 15 Punkte und die Umfrage sind umgesetzt. MOD neu: `src/ui/mod_window.rs` (Fenster je Quelle, MSEG mit Punkten, Biegen, HOLD LOOP, Freihand), `sheet::beside` (Platte ohne Sperre), `crates/audio/src/fm_tone.rs` (FM-Ton, acht Wellen; hängt in `generators::fm_chains` im `FmLink` vor dem Instrument), Dateiformat `HDMo` Version 2 (Version 1 lädt weiter, Test `a_source_of_version_1_keeps_what_it_did`), bis 16 Quellen je Spur. INTO SONG schreibt jetzt echte Punkte (`points::set_points`). Entwürfe (`draft10.rs`) gelöscht. Scrollen gemessen: 1–4 ms je Bild (Drum-Editor am meisten), die Rechenzeit ist nicht der Grund für Ruckeln.
  - **APK:** Lauf `52365747524` (Commit `0c2cd42`). **Umfrage Build 10:** Artefakt `e8932f19-5a46-4ded-9f87-61ad4e509fec` (https://claude.ai/artifact/ViisoUdBuLMSERxn7qXDJs), Antworten in der Datenbank unter `answers`.
  - **Noch nicht drin:** Effekte je Slice (Build 11), Preset-Menü im Stil des Sound-Browsers (später).
  - **Bilder gezeigt (28.12., Rückmeldung offen):** `src/ui/draft10.rs` (nur im Test, Tests `draft10_*`): 1 CAPTURE-Band, 10–15 MOD (FOLLOW, LFO, MSEG, FM, RANDOM, MOTION, Leiste mit drei Mulden), 20/21 Wavetable Osc B/A, 22 UNISON, 23 WARP; Gruppen A/B (`mini_mixer::group_look`, `tests::DEEP`). **Schon echt:** Ring zeigt die Modulation auch unter dem Wert (`gear::knob_lights`), Schatten ohne Stufen (`mini_mixer::shadow`). Neuer Osc-Aufbau hat Seiten (TABLE, UNISON, WARP, ENV) statt aller zwölf Knobs auf einmal: Frage gestellt.
  - **ANTWORTEN ZU DEN BILDERN (28.12.):** Gruppen = **B** (ganze Gruppe tiefer). CAPTURE-Band = **passt**. MOD-Quellen = **passt alles**; FM braucht genug sinnvolle **Wellenformen**, **Anti-Aliasing als Taste** und **Multiplier**; aus dem alten FM Mod übernehmen, was passt. **Wavetable Osc: Entwurf A/B verworfen** (Vorschau „sieht nicht sehr gut aus“). Die **alten Overlays (DETUNE usw.) waren sehr gut**: nicht alles ändern, nur sinnvoll ans Theme anpassen und Funktionen ergänzen, wo klanglich mehr geht. Neues Bild dazu nötig.
  - **Wavetable Osc neu (Code fertig, Bild gezeigt, Rückmeldung offen):** alles bleibt am Platz; Landschaft und Overlays in der Trackfarbe auf dem Glas des Themes, klingende Welle fast weiß, Overlay-Titel in der Titelzeile (`title`, `veil`). Pfeiltaste am Ende der Wertezeile (`swap_fields`, Flag `FIELDS`) zeigt PLAY (Poly/Mono/Legato), GLIDE, STACK, SUB, DRIFT (Params 25–29). WARP: 17 Modi statt 9, die neuen stehen zwischen den alten (alte Songs behalten ihren Modus). Bilder: Tests `osc_card_*`.
  - **FM-Plan:** Quelle in MOD mit Wellenformen SINE, TRIANGLE, SAW, SQUARE, PULSE, ORGAN, FORMANT, NOISE; RATIO; vom alten FM Mod: MULTIPLIER (1x/2x/4x/8x), ANTI-ALIAS (OFF/2x/4x) als Tasten, VELOCITY, KEY TRACK, ATTACK/DECAY.
  - **ANTWORTEN (28.12., zweite Runde):** FM = **alle acht Wellenformen**. **Noch nicht bauen**, erst neue Bilder. Wavetable Osc: Gehäuse des letzten Bildes ist **gut**; Visualiser schlecht erkennbar, **Preset-Name, Pfeile, Durchschalten altbacken**, Overlays (DETUNE, PHASE) optisch auch auffrischen; **die Wertezeile kommt unter den Visualiser**; Zusatzfunktionen hinter dem Pfeil hat er nicht gefunden (Taste beschriften). Wunsch: **mehrere Ideen** für Vorschau, Preset und Durchschalten, alles im Gehäuse-Thema.
  - **Neue Wünsche (28.12.):** **Zufalls-Wavetables per Knopfdruck** (klangliche Vielfalt, saubere, gute Ergebnisse, kein Müll, aber auch keine vorgefertigte Palette). **Wavetable- und Preset-Verwaltung** schön und schnell über den Browser. **In allen Modulen** ist das Preset-Auswahlmenü im Kopf altbacken und passt nicht zum Gehäuse: neu zeichnen.
  - **Bilder gezeigt (28.12., Rückmeldung offen):** vier Ideen `wavetable_osc::look()` 1–4 (Tests `osc_card_look_*`, Schalter `tests::LOOK`), dazu je ein Preset-Kopf für alle Module (`rack::preset_draft`), Würfel- und Listentaste neben dem Fenster, Wertezeile darunter mit Taste VOICE/TUNE, Browser (`draft10::browser`, DRAFT 30/31; Preset-Namen dort sind Platzhalter). **Schon echt:** Zufalls-Wavetables `wavetable_factory::random_table(seed)` mit Prüfungen. Nach der Wahl die übrigen Looks löschen.
  - **ANTWORTEN (28.12., dritte Runde):** Vorschau = **Nr. 2, der Tunnel** (klingende Welle vorn, die anderen laufen nach hinten). Preset-Kopf in allen Modulen = **Nr. 4, Pfeile im Glas** in der Trackfarbe. **Kein eigener Browser** (macht es komplizierter): Wavetables laufen über den **vorhandenen Soundbrowser**, der ist „sehr gelungen“; das Preset-Menü soll **in dieselbe Richtung** gehen (jetziges und der Entwurf gefallen nicht). **Fehler:** im Soundbrowser gibt es Tasten, die sich im **hellen Theme** nicht umfärben. **Noch nicht bauen, erst ein Bild.**
  - **Tasten am Visualiser (28.12., entschieden):** links oben **Würfel**, links unten **Pfeil links**, rechts oben **VOICE/TUNE**, rechts unten **Pfeil rechts**; Listentaste **entfällt** (Tippen auf das Fenster öffnet den Soundbrowser mit aktivem Filter **WAVETABLE**). Im Soundbrowser: Wavetables als eigene Kategorie, im **Balkendesign** wie Samples, aber als Tunnel angedeutet; **alle in derselben Kategoriefarbe, nicht bunt**; vorderste Welle hell wie im Player des Entwurfs. **Nur im Osc** Trackfarbe (wechselt mit).
  - **Vorhören eines Wavetables (28.12.):** nicht nur eine Welle abspielen, sondern ein Ton mit kurzem **Sweep durch den ganzen Table**; das Bild im Player des Browsers läuft mit (vorderste Welle verwandelt sich, Stand als Prozent).
  - **ANTWORTEN (28.12., vierte Runde):** Osc mit neuen Tasten = passt. Wavetable-Bild im Browser: **mehr wie Samples, helle Linie schwächer, hochauflösend, nicht kantig/pixelig**. Preset-Menü im Soundbrowser-Stil = ja, **später für alle Module**. Noch einmal ein Bild, noch nicht bauen.
  - **Sweep im Browser (28.12.):** die leuchtende Welle **fährt sichtbar durch den Table** (von vorn nach hinten durch den Tunnel), schön und flüssig. VOICE-Taste dem Besitzer erklären.
  - **„SO BAUEN, ALLES“ (28.12.):** Wavetable-Bild A (Balken vom Boden), Sweep wie Animation. **Browser für Wavetables = exakt der Soundbrowser für Samples, keine anderen Tasten/Schubladen;** nur Vorschaubild (und Sweep beim Hören) anders, wenn es ein Wavetable ist. Danach Build 10 komplett ohne Rückfrage bis zur APK.
  - **Schon echt (28.12.):** Preset-Fenster mit Pfeilen in allen Modulen (`rack::preset_window`), Zeichen des Soundbrowsers und schwache Zeichen (UNDO/REDO aus) werden auf hellem Metall dunkel (`contrast::FAINT`, `deck::sign`).
- **Kopffeld links:** Position und Zeit (Tippen springt) **und** PARTS/LOOP als echte Tasten.
- Danach Bilder zu: gelber Rand weg, 3–4 Gruppen-Ideen, Label am Track-Kopf, echte Lampen statt Glow (app-weit), Automation-Skala, Fades nur am gewählten Slice. Menü-Fehler direkt beheben.

## GEHÄUSE-BUILD 4 (26.12., „so bauen in einer APK“) – ZUERST LESEN

Bilder 88–93 in `prototypes/midi`, alles gebaut. APK: Actions-Lauf 52020436318 (`0f0b056`); Rückmeldung des Besitzers offen.
- **Eine Höhe:** `split::ONE_U`/`TWO_U`, `places`, `pull_by`, `Split::housed`. Drum-Editor nach Inhalt.
- **Themes:** `src/theme/look.rs` (`Look`, `Skin`, `Palette`, `Tint`, `finished()`), IDs 9, 10, 20–31; die alte Graphite ist jetzt „Graphite Classic“. Neue Installationen starten mit Graphite (9). Lesbarkeit auf hellem Metall: `src/ui/contrast.rs`.
- **Theme-Seite:** `src/ui/main_menu/theme_desk.rs` (Galerie und Editor, Vorschau = echter Mixer). Die Transportleiste bleibt darunter bedienbar und räumt die Seite weg. Klassische Themes: EDIT öffnet den alten Theme creator. Ungespeichertes steht als „(not saved)“ in MY THEMES, bis die App schließt. Löschen eigener Themes gibt es noch nicht.
- **Browser:** `src/ui/modules_browser/deck.rs`. **Mixer:** `mixer/housed.rs`. **Symbole:** `rack/glyph.rs` (Rack, Mixer, Modul-Auswahl).
- **Farben:** jede Auswahl über `gear::swatches`; alte Songs bekommen die nächste matte Farbe (`Tint::of_hue`, `drums::lane_look`).
- **Kleinigkeiten:** Loop-Kerbe sitzt im Clip-Kopf, Doppeltipp setzt Knobs und Fades mit spürbarem Klick zurück, Fade-Griffe ticken an Rasterlinien.
- **Bilder der App:** `target/preview/themes_*.png`, `theme_*_mixer/rack.png`, `browser_*`, `modules_*`.
- **Danach (erst Bilder):** EQ/Comp im Mixer, klarerer Audio-Ablauf; Universal-Osc, Ultimate Sampler (ersetzt Slicer), Sting als MIDI-Effekt; weitere Paletten (Comic); Vibration insgesamt neu bewerten; GENERATE zuletzt.

### Rückmeldung zu Build 4 (Freitext; noch NICHT gebaut: erst PNG und Plan abstimmen)
- **Track-Header:** Lautstärke-Balken wie im Mixer mit realistischen Lampen; ausgeklappt mit Fadergriff. **Erst PNG.**
- **Rack-Scroll:** immer auf das nächste Modul einrasten (nie abgeschnittene Module), mit eigener Haptik bzw. dem Einrast-Klick, da größerer Weg.
- **Playhead bei Aufnahme:** Rot ist noch die alte Palette.
- **MIDI-Editor:** Öffnungshöhe perfekt, aber die Notenhöhe soll dabei genau **eine Oktave** zeigen (jetzt weniger).
- **Loop-Taste am Clip** ragt immer noch leicht aus dem Clip-Kopf.
- **Mixer ganz offen:** nur zwei Modulkarten, darunter „+3“: schlecht. Den Platz ganz füllen, dann scrollbar wie im Rack-Kopf. Optik gut.
- **Mixer-Kopf:** braucht eine Fuge zum Rest. Gewählte Spur bekommt plötzlich runde Ecken und Fugen, die es sonst nicht gibt; Fugen zwischen allen Kanälen könnten Sinn machen.
- **Mixer zuschieben:** Pan-Knob verschwindet ruckartig, Fader springen auf die kleinere Größe. Muss fließend sein. „Der Rest ist echt sehr gelungen.“
- **Play-Taste im Browser:** optische Reaktion umkehren (außer dem grünen Symbol).
- **Session Gray** mit der Palette: „sieht wirklich unglaublich gut aus“.

**Panels zu Build 4:**

**Build 5, Stand (27.12.):** 15 der 16 Punkte sind lokal umgesetzt, Bilder an den Besitzer geschickt, Freigabe steht aus.
Offen: Das kurze Hängen der anderen Pegel beim MASTER-Fader; die Ursache ist im Code nicht gefunden (Audio-Weg und
Pegel-Ausgabe sind für alle Fader gleich).

**Antworten zu den Bildern (Build 5):** Spurkopf „Passt so“. Mixer: „Fuge unter dem header sieht nicht echt aus weil die nicht bis
zum Rand geht wie metall es soll doch die Illusion haben das der Mixer den selben keinen Rahmen ganz oben Besitzt wie der drum
editor … Der geht dann in in header über“. Track-Einstellungen: Farben als Kacheln, MIDI anders. Dazu: Das Menü beim Halten
eines Tracks (Karte von unten) und das Clip-Menü (Copy usw.) sollen realistisch werden, mit Metallrahmen und unseren Tasten,
erst als PNG. **Erst Bilder ändern, noch nicht bauen.**

**Zweite Bilderrunde:** alles „Passt so“, **„Ja, so bauen“**. Offene Überlegung des Besitzers: Soll das Clip-Menü auch von unten
kommen? (nach dem Test fragen). Zusatzwunsch, umgesetzt: alle Menüs von unten mit feinem Metallrahmen, dunklem Griffschlitz und
Hardware-Tasten in einer Mulde.
Zweiter Zusatzwunsch, umgesetzt: Öffnet ein Editor über dem Clip, schiebt er dessen Spur mit hoch, bis der Clip ganz über ihm steht (`MainScreen::lift`); danach frei scrollbar.
Dritter Zusatzwunsch, umgesetzt: Löschtasten überall mit roter Schrift.
Vierter Zusatzwunsch, umgesetzt: Auswahlrahmen am Clip bündig und aus Metall (`gear::rim`), Griffe aus demselben Metall.

**Gesammelt für Build 6 (27.12.; Build 5 wird jetzt doch getestet; erst PNGs, es kommen noch Wünsche dazu, nicht bauen vor „so bauen“):** Playhead aus Metall; Sting in halber Höhe
genau so hoch wie alle anderen Module, die unterste Knob-Reihe des Sequencers ganz sichtbar; Notenfeld der Piano Roll im Gehäuse-Design wie
der Drum-Editor; kleine Slider der ganzen App: Striche dunkel (hell wie dunkel), bis zum Stand in Akzentfarbe leuchtend, Köpfe wie im Mixer
mit Leuchtstrich in der Mitte.
Dazu: Die Instrumentenauswahl ist noch Vollbild und im älteren Design. Sie soll als Blatt von unten kommen (Metallrahmen, Griffschlitz, Tasten in
Mulden wie die anderen Menüs); die leuchtenden Kategorie-Symbole sind gut und bleiben. Offen: Clip-Menü auch von unten?
Fehler aus dem ersten Test von Build 5 (für Build 6): (a) Mixer ganz offen, Transport-Block hochgeschoben: die Modul-Karten springen, werden
skaliert und ploppen; der Block soll sich einfach darüber schieben, als lägen sie physisch dahinter. (b) Untere Kante der Modul-Mulden: beim
MASTER schwarz, bei den anderen hell, beim Scrollen wechselt es; muss überall gleich sauber abschließen. (c) Schnelles Zuschnippen von ganz offen
auf die kleinste Stufe springt unten bei Editor und Mixer. (d) Mixer: Hochschnippen etwas unflüssig.
(e) Track Settings (auch Section und Tempo): Tasten rutschten beim Zuziehen über die Transportleiste; behoben und getestet (`sheet::stand` meldet
`leaving::shown` nur den Teil über dem Transport), noch nicht in einer APK.
(f) Wunsch Build 6: GROOVE-Seite im Drum-Editor überarbeiten (Tasten echter, logische Aufteilung), DICE auf der Seite VALUES verfügbar machen. Erst PNG.
   Entwurf 1 gezeigt (27.12., Bilder `drums_groove*`, `drums_values*`): je Werkzeug eine Zeile (EUCLID, RANDOM, LANE, FEEL), Tasten in Mulden, DICE mit AMOUNT
   von GROOVE nach VALUES gezogen; dabei Punkt 4 (kleine Slider: dunkle/leuchtende Striche, Mixer-Köpfe, app-weit) mit umgesetzt. Wartet auf Rückmeldung.
(g) Wunsch Build 6: Drum-Pads aus Metall im Gehäuse-Theme (hochkant und quer). Erst PNG.
(g2) Wunsch Build 6: Klaviatur unten auffrischen, Tasten realistisch, Teil des Gehäuses. Erst PNG.
(h) Mixer in der mittleren Stufe (hochgeschnippt, nicht ganz voll): Name der zweiten Modulkarte war minimal abgeschnitten; es müssen genau zwei ganze Karten zu sehen sein.
   Entwurf 1 zu (g), (g2) gezeigt (27.12., Bilder `next_keys_*`, `next_piano_dark`, `next_pads_*`; Code `keyboard::paint_housed`, `pads::metal_plate`), wartet auf
   Rückmeldung. (h) behoben: `housed::two_devices` bestimmt die mittlere Stufe des Mixers.
(i) Wunsch Build 6: Tipp auf den Kopf einer Drum-Spur spielt das Sample bei jedem Tipp; die kleinen Pegel im Kopf auffrischen (Lampen) oder weglassen.
   Eigene Identität (Name, Symbol, GPL sauber) steht für später in `ROADMAP.md`, Abschnitt 8.
(j) Wunsch Build 6: Sends-Menü im Rack ist teils alt, teils neu: ans Gehäuse-Theme anpassen.
(k) Wunsch Build 6: Blatt „New Track“ (+ TRACK) ans Gehäuse-Theme anpassen (gehört zu Punkt 5, Instrumentenauswahl von unten).
(l) Wunsch Build 6: Automationsclips in der Playlist wirken dünn und unrealistisch; Kurve soll zum Gehäuse-Theme passen (Vorbild: Audioclips).
(m) Wunsch Build 6: Was aus dem Browser in die Timeline gezogen wird (z. B. Audio), bekommt zuerst die Farbe, die sein Typ im Browser hat, statt einer zufälligen.
(n) Fehler Build 5: Bei aufgeklapptem Spurkopf öffnet sich das Clip-Menü am Clip nicht (Vermutung: passt nicht ganz ins Bild). Muss immer aufgehen.
(j2) „Add Module“ im Rack wie die Tasten der Sends (Metalltaste im Trog).
(o) Wunsch Build 6: **Querformat:** Mixer, Browser, Editor und Rack brauchen ein einheitliches Verhalten: gleiche Richtung hinein und hinaus. Heute kommt der Browser von links und
   verschwindet nach unten; Schließ-Animationen fehlen teilweise. Hochformat ist perfekt und bleibt.
(p) Wunsch Build 6: Menüseiten PROJECT und SONGS (Einstellungen) haben noch kein Gehäuse-Theme.
(q) Wunsch Build 6: Tab UPDATES im Menü entfällt, die App sucht auch nicht mehr nach Updates von daijro.
(r) Fehler: Knopf HITS im Slice-Bereich des Audio-Editors hat kein haptisches Feedback.
(s) Wunsch Build 6: Der Automations-Editor öffnet immer passend gezoomt: der ganze Clip ist im Bild.
(t) Wunsch Build 6: Skala links im Automations-Editor ans Gehäuse-Theme anpassen.
(u) Wunsch Build 6: Erster Tipp auf einen Clip wählt ihn nur aus; das Clip-Menü kommt erst beim Tipp auf den bereits gewählten Clip.
(v) Wunsch Build 6: Die Navigationsleiste (Schalter MAP) sitzt immer fest direkt über der Transportleiste; alles andere schiebt sich darüber und dockt sauber an.
(w) Wunsch Build 6: Bei starkem Herauszoomen das Loop-Symbol am Clip ausblenden, statt dass es neben den Clip springt.
(x) Wunsch Build 6: Spurkopf von Automations-Spuren schöner und auf einen Blick erkennbar.
**Antworten (27.12.):** Querformat: alle vier (Mixer, Browser, Editor, Rack) kommen von unten und gehen nach unten weg. DICE nur auf VALUES. Clip-Menü bleibt am Clip. (y) Kurve im Automations-Editor wie im Clip: kräftige leuchtende Linie, Balken darunter, Metallköpfe.
(z) **Querformat, Höhe:** Zwischen Kopfzeile und Transportleiste passt kein ganzes Modul mehr. Lösung mit Skizzen (PNG) abstimmen, bevor etwas umgebaut wird (eine Leiste statt zwei / Transport als Spalte an der Seite / niedrigere Module).
(aa) Wunsch Build 6: Im Automations-Editor leichte Geisternoten der Noten derselben Spur im Hintergrund, ein- und ausblendbar in der Leiste unten im Editor (neben POINTS/DRAW/STEPS).
Erledigt (27.12., Nachmittag): (o) im Querformat kommen Mixer, Browser, Editor und Rack von unten und gehen nach unten weg; (y) Automations-Kurve wie im Clip; (aa) Geisternoten mit Taste NOTES. Offen: (z), Skizzen A (eine Leiste unten, Modul 77 %), B (Leisten als Spalten links/rechts, Modul 87 %; Fang, + TRACK, BPM, AUTO, MAP, KEYS brauchen dann einen neuen Platz), C (Leisten bleiben, flaches Modul) sind dem Besitzer gezeigt. Ein Modul ist mit 13,35 U höher als das ganze Handy im Querformat (rund 12,4 U).
Antworten (27.12., abends): (z) **Lösung A** (eine Leiste unten), „perfekt ist es nicht, es muss nur gehäusetechnisch sauber sein“: erst als sauberes PNG zeigen. (aa) Geisternoten „Passt so“. (bb) NEU: Aufgeklappter Kopf der Automationsspur: Modulname zum Parameter dazu, und der Text ganz links oben sieht komisch aus, besser setzen.
Erledigt (27.12., abends): (bb) Kopf der Automationsspur: Parameter, darunter Modul (bei Lautstärke, Pan usw. der Spurname), Kurvenfenster größer, ohne Regler mittig. (z) Entwurf A als PNG: eine Leiste unten; Rack-Tabs, +, Menü und Schließen als schmale Spalte links am Rack; + TRACK, AUTO, MAP, KEYS hinter MORE. Wartet auf Antwort.
**Antwort auf die 16 Bilder von Build 6 (Besitzer):** Alles gut außer: (1) New Track: obere Kante ist einfach grau, ohne Material; ändern, ohne PNG. (2) Menüs PROJECT und SONGS „vollständig und sinnvoll überarbeiten“, waren unübersichtlich und umständlich, bisher nur Optik angenähert; sauber ins Design einfügen, an Animationen denken; PNG. (3) Mini-Clips der eingeklappten Gruppe: angedeutete Kopfzeile wie ein echter Clip; PNG. Danach sagt er „so bauen“ und alles wird gebaut.

**Umgesetzt und als 5 Bilder gezeigt (wartet auf „so bauen“):** PROJECT und SONGS neu geordnet im Aufbau von SETTINGS (`main_menu/project/desk.rs`, `main_menu/songs/desk.rs`): Song-Karte mit Tasten, feste Suche, ⋯-Menü je Song, Ordner und Songs getrennt; quer ganze Breite in zwei Spalten, von unten. Metall bis an die runde Oberkante (`gear::metal_round`). Mini-Clips mit Kopfzeile. Zeiten in Ortszeit auf Android (`utc_offset`).

**Antwort auf die 5 Bilder (Besitzer, noch kein „so bauen“):** (1) Tasten wie SAVE in PROJECT und SONGS sehen unecht aus, müssen sauber werden. (2) Im Theme-Editor fehlt eine Möglichkeit, eigene Themes zu löschen. (3) Etwa drei gut lesbare, unterscheidbare Schriftarten zur Auswahl.

**„So bauen“ für Build 6 (Besitzer, 27.12.):** „keine serifen altertümlichen schriften nur passend modern und digital“; im Sample-Browser das Zuweisungsmenü für den Sample-Typ sauber als Blatt von unten, die Zuweisung muss klappen (Anzeige im Browser, Sample nimmt die Farbe an); „Anschließend bitte alles sauber bauen … nichts vergessen … Alles in einer apk. Und los“.
Umgesetzt: Tasten im Trog (`gear::raised` ohne Licht ist jetzt eine echte Kappe; `raised_key`, `key_row`, `trough` in `settings_tab/pages.rs`), auch in THEMES; DELETE für eigene Themes (`ProjectFiles::delete_theme`, `Desk::forget`); Schriften Standard, Studio (Barlow), Digital (Chakra Petch), Tech (Rajdhani) in `src/fonts.rs`, Einstellung `appFont`, Auswahl in THEMES unter FONT; `Sample type...` als Blatt (`PresetPicker::category_popup`), Ursache des Fehlers: auf der Startseite, in Suche und Filter wurde die Wahl verworfen, im Player zählte nur der Dateiname; `Move to...` im selben Design.
APK Build 6: Actions-Lauf 52114740310 (`ffb225d`), Rückmeldung offen.

**Wünsche für Build 7 (Besitzer, 27.12.):** Hüllkurve im Wellenfenster des Drum-Editors: Linien zwischen den Punkten sind beim Kick weiß, bei anderen schwarz und kaum zu sehen → **immer weiß**. Die Hüllkurven flackern ein wenig, wenn der Trigger durchläuft → ruhig. Der Lichtschein, der beim Abspielen durchläuft, darf etwas kräftiger sein. **Umgesetzt (noch nicht in einer APK):** `gear::wire` (Kontrast-Automatik lässt die Linie in Ruhe, Ursache auch des Flackerns), `PLAYED_REACH` mit Schweif.
**Fehler, für Build 7 vorgemerkt (Besitzer, 27.12.), offen:** Neues Drum Rack, leer oder mit nur einem Sample: Der Drum-Editor öffnet ganz hochgeschoben statt auf der kleinsten Höhe (eine Lane). Schaltet man den Sample-Editor (Block SAMPLE) dazu, springt er zurück auf klein. Soll: öffnet gleich so niedrig, wie die Lanes es brauchen, und springt beim Aufklappen des Blocks nicht. Ansatz: `Slots::home_h`, `Split` bei 0 und 1 Lane; Test für 0, 1 und 2 Lanes.
**Build 7, umgesetzt (Besitzer, 27.12.: „deutlich mehr schwarze Mulde als im Rest der App“):** Tasten in PROJECT, SONGS, SETTINGS, THEMES und im Blatt „Sample type“ haben eine schmale Fuge statt des breiten schwarzen Rands (`SEAT` 0,04 U in `settings_tab/pages.rs`).
**Build 7, neue Wünsche (Besitzer, 27.12.):** (1) Hüllkurven-Linien im Drum-Editor immer weiß, kein Flackern (nochmals betont, umgesetzt). (2) Audio-Editor SLICE: Slices heben sich nicht genug vom Hintergrund ab, eindeutiger, aber „sauber … nicht komisch oder extrem“. (3) Lampen im Spurkopf und im Kopf der Drum-Lanes fallen zu langsam, „passt nicht zum Sound“: reaktiver.
**Build 7, weitere Wünsche (Besitzer, 27.12.):** (4) Drag-and-drop: der Pfeil für die Einfügestelle ist veraltet, passend zum Gehäuse. (5) Der Audio-Editor öffnet nicht mehr so breit, dass das Sample genau ins Bild passt (Rückschritt, beheben). (6) Das rote Clipping-Licht in den Lampen bleibt zu lange an, auch wenn der Pegel längst gesenkt ist: kürzer.
**Build 7, Haptik (Besitzer, 27.12.):** (7) Sample-Liste (und Listen in der App): Beim Scrollen soll jede Zeile haptisch klicken, auch wenn die Liste nach einem Schnippen von selbst weiterrollt; zurzeit klickt sie dann nicht.
**Build 7, Drum-Editor (Besitzer, 27.12.):** (8) SWING öffnet noch das alte Swing-Fenster: Swing soll je Lane funktionieren und im Gehäusedesign dargestellt werden. (9) Im Sample-Fenster überlappen die Attack-/Decay-Zeiten oben in der Ecke mit der Hüllkurve: Zeiten ausblenden, „brauchen wir nicht“.
**Build 7, Clip-Rahmen (Besitzer, 27.12.):** (10) Der weiße runde Rahmen um den gewählten Clip wirkt „wie ein Rettungsring“: stattdessen ein Metallrahmen wie an den Editoren, angepasst für Clips.
**Build 7, Wavetable Osc (Besitzer, 27.12.):** (11) Voreingestellte Wavetables weg: nur noch ein Standard „Basic Shapes“, der durch mehrere Standardwellenformen fährt. Druck auf das Auswahlfeld öffnet direkt den Sample-Browser zum Laden eigener Wavetables. Die Pfeile schalten weiter durch, wenn man in einem eigenen Ordner ist. (12) Das Wavetable-Fenster sitzt eckig im Gehäuse: Ecken leicht runden, schöne Metallkante. Nachtrag: die Kante immer im Ton des Moduls/Themes, nicht hell auf dunkel.
**Build 7, Auswahlfelder (Besitzer, 27.12.):** (13) Die „Dropdowns“ app-weit (schwarz mit Pfeil) sind nicht schön und öffnen ohnehin ein Blatt von unten: eine allgemeine bessere Lösung für die ganze App finden. Zuerst passende Ideen als PNG zeigen, der Besitzer wählt.
**Build 7, Drum-Editor (Besitzer, 27.12.):** (14) Der Drum-Editor soll standardmäßig unten mit der Seite SAMPLE aufgehen.
**Build 7, Slicer-Fehler (Besitzer, 27.12.):** (15) Im Slicer läuft beim Triggern plötzlich wieder ein Playhead durch das Sample, und im Audio-Editor leuchten die Slices nicht mehr auf. Beides war schon einmal richtig: Aufleuchten statt Playhead wiederherstellen.
**Auswahlfelder, Antwort des Besitzers:** dunkle Mulde behalten, statt des Pfeils das Listenzeichen (drei Striche); Mulde schöner: runder Metallrahmen, sichtbare Vertiefung, saubere Unterkante (heute schwacher 3D-Effekt, unsaubere untere Kante). Satz endete mit „und dann als“ (nachgefragt, nichts ergänzt). **Gewählt: Variante 1, schmaler Rahmen** (0,07 U, Ecken 0,24 U, drei Striche in Spurfarbe), app-weit.
**Mulden und Rahmen (Besitzer, 27.12.):** Rahmen um das Osc-Fenster und die Auswahlfelder sollen nach **innen** gehen (eingelassen), nicht aufgesetzt wirken. Erst mehrere PNG-Versionen nur für diese beiden Stellen; ist der Effekt gut, soll er an mehrere Stellen der App. **Antwort:** „Weich eingedrückt“ in mehreren Tiefen zeigen, auch an anderen Mulden (Visualizer, Browser, Sample-Player, Drum Rack). Doppelte Kante gefällt auch, war in den Ecken stufig und unscharf. Danach überall hin (Modulfenster, Wertefelder, Tastenmulden, Editor/Browser), aber **erst die Stärke festlegen**; kleine Mulden evtl. flacher; Tastenmulden erst ansehen. **Entscheidung (27.12.):** Stärke überall fest „Tiefe 3 tief“ (große Fenster, kleine Felder, Tastenmulden). **Weiche Kante und doppelte Kante beide einbauen, im Theme-Editor wählbar** (nur die Kante, nicht die Stärke), überall sauber. Die gewählte/leuchtende Taste bekommt dieselbe Kante **nach außen**. Doppelte Kante in engen Reihen mit wenig Abstand sah komisch aus → dort lösen. Umgesetzt (`gear::sunk`, `gear::risen`, `Look::rim`), PNGs gezeigt. **Antwort:** Mulden gut, alle fertigen Themes **weich**. Bei „doppelt“ die gewählten Tasten außen **nicht doppelt**, sondern mit eigenem passendem Effekt. **Auch das Rack-Fenster**, in dem die Module sitzen, bekommt die Innenkante. Dazu: Rundungen nirgends kantig oder stufig; Tasten leicht vertieft in der Mulde. Umgesetzt (`gear::well`, `slab` mit weicher Kante, `risen`); nebenbei MSEG-Symbol im hellen Theme wieder sichtbar. **Bestätigt (27.12.): Tasten passen so, Innenkante überall.** Neu: Pegellampen im Mixer und Track-Kopf **einlassen wie im Drum Rack**. Vor dem Bau Ideen als PNG: **Knobs mit mehr Tiefe, Lichterkranz um Knobs und Slider besser sichtbar (Striche zu fein, vor allem auf hellem Gehäuse), Slider-Köpfe wirken unecht.** **Antwort auf 4 Entwürfe (27.12.):** Alles in den Theme-Editor, **einzeln wählbar: Knob, Knob-Leuchten, Slider-Kopf, Slider-Bahn mit Strichen, je drei gute hochauflösende Varianten**; die Vorschau im Editor muss alles zeigen, was man anpassen kann. Leuchtpunkte raus, Slider-Kopf mit Lichtfenster „geht gar nicht“, neue Striche zu dick: das alte Design war am besten, Striche nur einen Hauch sichtbarer. Feiner, eindeutig, wenige Effekte. **Nichts darf überlappen, egal welche Auswahl.** → **Umgesetzt** (`look.rs`: `KnobShape`, `KnobLights`, `CapShape`, `Track`; `gear.rs`: `knob_lights`, `knob_face`, `travel`, `cap_face`; neue Vorschau `theme_picture.rs`, quer neben den Seiten). **Bestätigt (27.12.): Knobs, Lichter, Slider-Köpfe, Bahnen und Vorschau passen so.**
**Build 7, Stand:** (1) bis (12), (14), (15) umgesetzt und lokal getestet: Slices in Spurfarbe mit dunkler Fuge, Lampen fallen mit 140 dB/s, Clipping-Licht 0,35 s, Einfüge-Zeiger (Metallkappe auf beleuchteter Fuge), Audio-Editor passt sich bei jedem Öffnen ein, Haptik beim Ausrollen, Swing je Drum-Zeile (`HDSw`, `Clip::pad_swing`), keine Zeiten im Sample-Fenster, Clip-Rahmen aus Gehäusemetall, Drum Rack öffnet auf einer Lane. Wavetable Osc: `Basic Shapes` (`wavetable_factory::basic_shapes`, Sinus, Dreieck, Säge, Rechteck, schmaler Puls), alte Tabellen spielen in alten Songs weiter, werden aber nicht mehr angeboten; Tippen öffnet den Sample-Browser, Ecke BASIC führt zurück, Pfeile nur bei eigener Datei. Slicer: Licht in den Wellenbalken zurück (`deck::Played`), war seit `6c4719e` durch einen Strich ersetzt. Drum-Editor geht auf SAMPLE auf. (13) umgesetzt: `gear::trough` + `gear::list_sign` in allen Auswahlfeldern (Module, Menüfelder, Einstellungen, STYLE/KEY bei GENERATE).
**Antworten 27.12. nachts (Besitzer):** Kacheln: Variante C (Symbole groß, 3 nebeneinander in der Mulde). Sting: „Passt so“. Piano Roll: „Vorher (links)“, also Feld der letzten APK, C3 lesbar. Track-Gruppe: „Passt aber die clips sehen abgeschnitten aus … sauber … nicht komische Form oder Effekte“. Wunsch: ALLE Änderungen von Build 6 eindeutig beschriftet als PNGs zusammenfassen.
**Antworten 27.12. spät (Besitzer):** Sting: „Feld zu hell“ + „Noten deutlicher“ (Höhe ohne Einwand). Modulauswahl: „Kacheln ändern“, „Sehen schlecht aus irgendwie nicht passend“ → neue Varianten als PNG. Track-Gruppe: „Clips ohne Noten“. Piano Roll: „Zeig nochmal piano roll als png vorher nachher“, noch nicht entschieden.
**Entwürfe 27.12. spät (gebaut, PNG geschickt, Antwort offen):** Sting genau ein Modul hoch (Knob-Reihe ganz zu sehen); Sting-Notenfeld mit Metallplatten wie der Drum-Editor; Modulauswahl als Fenster von unten im Rahmen des Sample-Browsers (`SidePanel::stand`), PASTE/RACK PRESET/INSTRUMENT als Tasten in einer Mulde, Suche als Taste im Kopf; Preset-, Drumset- und Akkord-Listen im selben Rahmen; eingeklappte Gruppe zeigt kleine Clips mit Kopf und Noten (`clips::paint_small`), Pfeil sitzt oben rechts im geschlossenen Kopf.
**Korrektur (27.12. abends):** Mit „Notenfeld im Gehäuse-Design wie der Drum-Editor“ meinte der Besitzer das **Notenfeld im Sting-Modul**, nicht die Piano Roll. Die Piano Roll ist schon umgebaut (er fand das Bild „Passt so“): nachfragen, ob sie so bleibt.
**Neu für Build 6 (27.12. abends):** (ee) Eingeklappte Track-Gruppe: Die Vorschau der Clips aus der Gruppe ist noch im alten Design → neues Clip-Design. (ff) Der Strich zum Aufklappen der Gruppe (unten rechts am geschlossenen Track-Kopf) überlappt mit der neuen Pegel-/Lautstärkeleiste → anderer Platz.
Entwürfe 27.12. abends (Besitzer: beides „Passt so“): Abspielstrich als Metallstab mit Metallkappe (Reglerkappe mit Lichtschlitz, rot bei REC); Notenfeld im Piano Roll wie der Drum-Editor (Metallfelder, Noten als Platten), C-Beschriftung auf dunklen Tasten wieder lesbar. Danach: Sting-Höhe, Instrumentenauswahl als Fenster von unten.
Querformat (27.12., geklärt): Die Bildvorlagen waren zu klein (erst 27 × 12,4 U, dann 32 × 14,7 U). Beim Besitzer passen quer 4 Step-Zeilen plus Platz für 1 bis 2, also rund 37 × 17 U (`phone_on_its_side`, 1870 × 864; aus der Beschreibung abgeleitet, ein Screenshot vom Handy quer fehlt noch). Vergleich mit dem Code von Build 5 bei gleicher Größe: Höhen und Zeilen im Drum-Editor sind identisch. Rack quer: Spalte und Modulrahmen enden oben und unten auf einer Linie (`SILL`). Lichtkante der Fenster ist jetzt eine durchgehende Linie ohne Stufen. Mixer und Drum-Editor sind quer **top, nichts daran ändern**. (z) Kopfzeile und Transport bleiben, das Rack steht **darunter** und überdeckt nichts; nur der Rack-Kopf (Modul-Zeichen, +, Menü, Schließen) steht links als Spalte, ein ganzes Modul passt. (cc) Drumpads: Strich-Lampe weg, Farbe im Namen („gut so“). (dd) Gestrichelte Loop-Linien enden an der letzten echten Spurzeile.
Stand (27.12.): (i) bis (n) und (p) bis (x) sind im Code fertig und getestet, Bilder an den Besitzer geschickt. Clip-Tippen jetzt: 1. Tipp wählt aus, 2. Tipp öffnet das Menü, 3. Tipp wählt ab, schneller Doppeltipp öffnet den Editor. Offen: (o) Querformat (Frage gestellt), Abspielposition, Sting-Höhe, Notenfeld, Instrument-Auswahl.
Stand: (a) bis (d) sind im Code behoben und getestet (`Split::housed` legt zwischen den Stufen nach der aktuellen Höhe aus, `MixerState::home` ist
die Höhe ohne Tasten, der Rahmen unten im Mixer läuft hinter den Transport), noch nicht in einer APK.

- Öffnungshöhe, Einrasten, Schließen, Drum-Editor: **passt** (nur Mixer siehe oben). Mixer-Griff gut; **Pegel der anderen Spuren hängen noch kurz, wenn man den MASTER-Fader bewegt**.
- Modul öffnen aus dem Mixer passt. **Das alte Leuchten um das Modul im Fokus beim Rack-Scrollen kann weg.** Rack-Kopf passt.
- **Namensschilder:** Mulde leicht dicker. **Symbole:** gut, Einzelnes kommt später.
- **Track-Einstellungen:** das Menü zum Zuweisen der Farbe ist noch das alte, an Design und Palette anpassen.
- **Browser:** Filter, Ziehen, Player passen. **Stern schwer treffbar** (Fingerfläche größer). **Große Schubladen der Startseite** wirken falsch, weil die schwarze Kante unten dicker ist.
- **Themes / Editor:** Rückmeldung später; Session Gray „sehr sehr nice“, Editor passt.
- **Doppeltipp-Reset** fehlt noch bei den Fade-Griffen oben auf der **SLICE-Seite** des Audio-Editors.

## GEHÄUSE-BUILD 3 (26.12.) – Vorgänger, mit der Rückmeldung dazu

Alle zehn Punkte der Liste „FREIGEGEBEN“ (unten bei Build 2) sind gebaut, Bilder 69–80 in `prototypes/midi`. APK: Actions-Lauf 51993990517 (`f006081`); Rückmeldung des Besitzers offen.
- **Tasten:** `gear::raised`, `gear::key_ink`. **Wellen:** `gear::wave_bar`, `WAVE_STEP`. **Parts:** `sections.rs`. **Schließen:** `leaving.rs`.
- **Höhen:** `Slots::home_h` (`views/mod.rs`), Magnet `split.rs` (`MAGNET_U`), Klick `haptics::Kind::Snap`.
- **Mixer:** `mixer/housed.rs` (die alte Ansicht bleibt nur für die Tests), Fader `gear::mix_fader`, Einbau `src/app.rs` (`mixing`). MASTER behält seine Spurfarbe (im Bild 80 war er grau).
- **Tempo:** `TempoEditor::plate` in `tempo.rs`, Platte `sheet::plate`.
- **Browser:** `preset_picker.rs` (`Drawer`, `start_page`, `factory_page`), `modules_browser/look.rs`.
- **Danach (erst Bilder):** EQ/Comp im Mixer, klarerer Audio-Ablauf, Theme-Editor; Universal-Osc, Ultimate Sampler (ersetzt Slicer), Sting als MIDI-Effekt; Vibration insgesamt neu bewerten; GENERATE zuletzt.

### Rückmeldung zu Build 3 (26.12., Freitext, Rest per Fragen-Panel; noch NICHT gebaut, erst Plan abstimmen)
- **Browser, Höhe ziehen:** Samples laden währenddessen sprunghaft nach (schlecht). Beim langsamen Verkleinern schieben sich die Dinge unten über und in den Player, unrealistische Überlappung.
- **Editor, Höhe ziehen:** ähnlicher Konflikt mit dem Lineal des Rasters.
- **Einrasten/Vibration:** im Audio-Editor top, in den anderen Editoren nicht so gut. Im Mixer Vibration gut, aber es **springt am Magnetpunkt stark hin und her**.
- **Mixer:** schick. Aber: (1) beim Verstellen der Lautstärke **hängen die Pegel manchmal fest**. (2) **Ganz hochgezogen geht die Optik gar nicht:** Modulvorschauen sind nur Text, nicht wie im Gehäuse. (3) Modul öffnen aus dem Mixer ist cool, aber das Rack scrollt noch sichtbar zum Modul, während es aufgeht: es soll **schon mit dem Modul im Fokus öffnen**. (4) Greifpunkt zum Herunterziehen im Vollbild zu klein, greift nicht zuverlässig (optisch gut). (5) **Namensschilder** wirken unrealistisch und fügen sich nicht ein.
- **Farben:** keine Neonfarben mehr, nur die matte Palette mit verschiedenen Farben und Tönungen; die alten Farben stehen noch zur Auswahl.
- **Clip:** Das Wiederholen-/Loop-Symbol sitzt manchmal nicht im Clip-Kopf, sondern ragt darüber hinaus.
- **Panel 1:** Tasten **passt**. Wellen **passt**. Parts passen im Aussehen, aber **Farben**: in der ganzen App nur noch die matte Palette mit **16 Farben** (auch für Parts), nirgends Neon; Drums behalten ihre Abstufungen der Farben.
- **Schließen (Panel 1):** Player des Browsers und Lineal des Audio-Editors werden auf den letzten Zentimetern unrealistisch übereinandergeschoben, das zerstört die physikalische Illusion.
- **Drum-Editor:** Öffnungshöhe gut, Block aufklappen schiebt hoch: top. **Zieht man dann die Transportleiste hoch, schiebt sich der Sample-Block über die Spuren, statt dass alles gemeinsam hochgeht.** Beim Aufklappen des Blocks öffnet es minimal zu niedrig und korrigiert sich nach einer Sekunde. **Die optimale Höhe zeigt nur die aktiven Spuren, ohne die Zeile „+ SOUND“** (die sieht man erst beim Scrollen).
- **Mixer:** Die Modulzeilen **ploppen ab einer gewissen Höhe plötzlich auf**: unrealistisch, muss fließend sein.
- **Tempo-Menü:** passt.
- **Browser-Startseite (Panel 2):** Schubladen etwas kleiner.
- **Browser, Zeilen:** Play-Taste im Player wirkt im Ruhezustand minimal unphysikalisch. Das kurze **Aufleuchten der Zeile beim Auswählen hat eine andere Form als der Rahmen** der gewählten Zeile: muss dieselbe sein. **Kerben der Zeilen unsymmetrisch** bei Auswahl: die obere sieht man, die untere wird vom Rahmen genau halb verdeckt.
- **Browser, Aufbau:** Schatten des Players geht bis ganz an den Rand, obwohl die Ecken rund sind (unecht). **Unter den Filtern scrollen Samples einfach durch:** oben dieselbe saubere Gehäusekante wie unten. **Tasten unten (SELECT, SORT, NEW FOLDER, Menü) nach oben in den Kopf integrieren**, dann ist der Player ganz unten.
- **Haptik:** Doppeltipp-Reset bei **allen Knobs** überall spürbar; **Doppeltipp auf einen Fade setzt ihn zurück**; Haptik auch für die Fade-Griffe. Ob die Fades jetzt an der richtigen Stelle sitzen, blieb unbeantwortet.
- CI zu `a5b23ba`: alles grün.
- **SLICE, Fade-Stellen, Halten-Zoom (Panel 3):** passt alles.
- **Rack-Kopf:** Schatten **ganz weg**; die Namen fahren einfach sauber unter die Kante (gilt sinngemäß auch für den Mixer, wo ein Schatten beim Scrollen erscheint).
- **Gesamt:** flüssig und stabil.
- **Mixer groß:** Module als **kleine Geräte** (Metallfront, Lampe, Mini-Anzeige). **Namensschilder:** drei Arten zeigen (Band in Mulde, dunkle Anzeige, graviert mit Farbstreifen).
- **PLAN nächster Build:** alle Verbesserungen oben + **Theme-Editor**. Einfach, aber tiefgreifend, viele Möglichkeiten, und **immer stimmig: man darf keinen unrealistischen Mist erzeugen können**. Vielseitige, abwechslungsreiche fertige Themes zum Anpassen, vielleicht **Materialien** für die Gehäuseflächen, schön und nicht übertrieben. Bestehende Themes bleiben; **„Session Gray“ ist schlecht** (ganz weiß, kaum Kontrast) und muss neu. **Alles zuerst als PNG, bauen erst nach „so bauen“.**
- **Rack-Höhe (Nachtrag):** Beim Öffnen muss es genau so hoch stehen, dass **ein Modul perfekt zu sehen** ist; magnetische Höhen erst beim Höherziehen, nie beim ersten Öffnen. Ursache: `src/ui/main_screen.rs` `rack_half` nimmt immer `HOME_SHARE` (63 %), dazu merkt sich `rack_half_open` „ganz offen“.
- **Eine Öffnungshöhe (Nachtrag 2):** Rack **und MIDI-Editor** öffnen genau so hoch wie **ein Modul in Standardhöhe** (`BLOCK` 13,35 U, mit Kopf = **15,85 U**). Alle anderen Höhen sind nur **Einrastpunkte zum Hochschnipsen**: zwei Module / ein doppeltes (`DOUBLE_BLOCK`, **29,55 U**), dann ganz. Doppelt hohe Module sind mittig sauber trennbar (Querformat). **Wavetable Osc** ist noch nicht darauf angepasst und muss nachgezogen werden. Mit der App gerendert (Bild 88), passt genau. In der Höhe darüber muss die Piano Roll mehr Reihen zeigen, keine Riesennoten.
- **ENTWÜRFE 81–88** (`prototypes/midi`, gezeichnet mit `draw29.py` = Baukasten mit Themes/Materialien, `draw30–34.py` = Blätter): 81 Mixer mit kleinen Geräten, 82 drei Namensschilder, 83 zwölf Themes, 84 Theme-Editor, 85 Browser, 86 Bewegung beim Ziehen/Schließen, 87 16 Farben, 88 Rack-Höhe. Gezeigt, Antworten stehen noch aus. **Noch nichts gebaut.**
- **ANTWORTEN zu 81–88, Teil 1:**
  - **Höhe (88):** die Standard-Modulhöhe gilt beim Öffnen auch für **Audio-Editor, Browser und Mixer** (also für alles). **Wavetable Osc** jetzt nur schön auf die Standardhöhe bringen; zum Universal-Osc wird er später umgebaut.
  - **Namensschild (82): A, Band in der Mulde.**
  - **Mixer-Geräte (81):** **ohne Blindblenden** (leere Plätze = dunkle Mulde). Die Symbole sind nicht gut: jedes Modul bekommt ein **schöneres, logisches Symbol in Farbe**; Modul aus = Symbol leuchtet nicht mehr (grau).
  - **Themes (83): andere Richtung.** Materialien sind **zu viel**, sollen nicht unrealistisch oder aufgeklebt wirken, sondern **echt und massiv**. Gemeint waren sinnvolle Theme-Richtungen. **Session Gray sieht schon echt gut aus**, insgesamt „schon ganz gut“.
- **ANTWORTEN zu 81–88, Teil 2:**
  - **Theme-Editor (84):** Aufbau passt, aber **mehr Möglichkeiten**.
  - **Browser (85):** sieht sehr gut aus. **Welle immer in der entsprechenden Farbe und wieder links, rechts der Name, daneben der Stern.** Filter im Gehäuse ist gut, aber zu allgemein: es braucht wieder **Kick, Snare usw.** Die **Startseite ist jetzt komisch**, neu zeichnen.
  - **Bewegung (86):** ja, **überall so** (nur die Liste wird kürzer, beim Schließen sinkt alles als ein Stück hinter die Leiste).
  - **Farben (87):** passt so, Auswahl wie im Sequencer. **Später** im Theme-Browser dieselbe Palette in anderen Voreinstellungen (Neon, Comic …), aber **immer nur eine Palette für die ganze App, nie gemischt**.
- **ENTWÜRFE Runde 2, 89–93** (`draw35.py` = Baukasten, `draw36/37.py` = Blätter): 89 zwölf massive Themes in vier Richtungen (Finish nur als Licht: matt, satin, fein gebürstet; Leisten, Knöpfe, Kappen mit eigenem Ton), 90 Mixer auf 15,85 U / Einrastpunkt / ganz (Fader wachsen bis zur vollen Länge, dann kommt das Rack hinter der Leiste hervor), 91 Modul-Symbole mit Farbe nach Art, 92 Browser, 93 Theme-Editor mit vier Seiten. Gezeigt, Antworten stehen aus. **Noch nichts gebaut.**
- **FREIGABE „so bauen“ (alles in EINER APK, ohne weitere Fragen bis zum Link):** Bilder 88–93 „passt so“. Dazu: **Modul-Symbole auch im Rack** (und in der Modul-Auswahl), **NEON als letzte Palette**. Wunsch: schneller bauen, aber nur ohne Qualitätsverlust.

## GEHÄUSE-BUILD 2 (26.12., „Ja, so bauen“) – Vorgänger, mit der Rückmeldung dazu

Alles aus A und B (Liste im nächsten Abschnitt) ist gebaut. APK: Actions-Lauf 51953841722 (`bc4b6b1`); Rückmeldung des Besitzers offen. Bilder der echten App: `target/preview/app_*.png`, `browser_*`, `menu_settings*`.
- **Metall:** `gear::metal/grain/sheen/joint/front` in `src/ui/widgets/gear.rs`; Farben `theme::MATTE`, `matte_swatch`, `RECORD_MATTE`.
- **Editor-Höhe:** `Split::fit_housed`, `Slots::fit_height` + `page_h`; Öffnen schließt die Klaviatur und klappt den Block zu (`src/app.rs`, `opening`, `fold_blocks`). Ursache des Vollbild-Fehlers: die offene Klaviatur ließ zu wenig Platz.
- **Audio-Editor:** Zeilen FADE und HITS `audio_editor/rows.rs`, Halten-Zoom `fine.rs`; Fade-Kurven `song/fades.rs` (als Form der Hüllkurvenpunkte, Chunk `HDSh` jetzt auch für Audio), Slice-Fades in `clip_edit.rs` (Anhang an `HDWp`), Treffer `slicer::Onsets::clear`.
- **Browser:** Sterne `Settings::favorite_folders`, Startseite `PresetPicker::start_page`, Schubladen `modules_browser/look.rs`. Zurück aus einem Lieblingsordner führt direkt zur Startseite.
- **Settings:** Schränke `settings_tab/pages.rs` (`CABINETS`). **Clip-Griffe:** `clips.rs` (`grips`). **Rack-Namen:** `rack/strip.rs` (`let_go`, `glide`). **Ticks:** `haptics::notch`.

### Rückmeldung zu Build 2 (26.12., Fragen-Panel; noch NICHT gebaut, erst Plan abstimmen)
- **Editor-Höhe:** Drum-Editor soll **nur so hoch öffnen, wie seine Samples brauchen**; öffnet man unten den Block, schiebt er sich genau auf die Höhe, die er dann braucht (gab es schon, ist verloren gegangen). Der Audio-Editor öffnet noch höher als nötig. **Wunsch: PNGs der verschiedenen Zustände, in denen es leicht magnetisch einrastet.**
- **Einrasten:** spürt nichts (kein Magnet, kein Klick), im Drum-Editor fehlt es ganz.
- **Klaviatur, Block schiebt hoch:** passt.
- **Sound-Browser:** Balken schön, aber fast alle Wellen sehen gleich aus; kleine Unterschiede und Eigenheiten der Samples müssen erkennbar sein.
- **Transport:** passt. **Schließen:** Das Rack schließt flüssig; Editor und Browser verschwinden auf den letzten Millimetern einfach. Alle Fenster sollen realistisch und weich schließen.
- **BPM oben:** passt. Das Tempo-Menü braucht später noch das Hardware-Design.
- **Metall und Fuge:** passt. **Aber die Tasten gefallen nicht mehr:** Metallflächen gut, der eingeschaltete Zustand mit dem kleinen Strich unten braucht Politur. **Erst PNGs mit überarbeiteten Tasten.**
- **Browser, ALL FOLDERS:** nicht gut: komisches Ordner-Symbol, auf der Startseite eine einzige lange Liste von Factory-Ordnern mit Zufallsfarben. Das Schubladen-Design selbst ist gut.
- **Matte Farben:** passt.
- **Fades:** Bedienung passt. Aber: (1) Im CLIP-Reiter liegen zusätzlich noch die Punkte mit den Kurven über der Welle, das ist unübersichtlich: weg damit. (2) **Fehler:** Der Fade lässt sich nicht an die richtige Stelle setzen, er stoppt bei Takt 2, obwohl die Slices woanders enden. (3) Im CLIP-Reiter sitzen die Fades am Ende des Samples; sind Slices gesetzt, sollen die Fades auch dort an den Slice-Stellen stehen.
- **SLICE:** HITS-Knob ist plötzlich bipolar (sinnlos) und viel zu empfindlich: minimale Drehung = schon 24 Slices. **Höchstens 32 Slices.** DECAY-Knob gut, zeigt sich aber nicht sauber in der Wellenform.
- **WARP:** Bedienung passt, Klang noch nicht getestet.
- **Halten-Zoom:** Wellenform beim Heranzoomen **höher auflösen, Balken-Optik behalten** ; der Zoom muss dabei flüssig bleiben und **nach dem Loslassen etwas schneller** zurückgehen als jetzt (1 s).
- **MODE, Clip-Griffe, S-Taste:** passt.
- **Parts (Sections):** färben das Raster nicht mehr, passt. Aber der Part selbst muss **immer seine Farbe zeigen**, auch wenn sein Anfang nicht im Bild ist, ohne unecht zu wirken; sonst erkennt man nicht, welche Section wo ist.
- **Favoriten, Settings:** passt. **Browser-Startseite: Drei Schubladen** FACTORY, MY SAMPLES, RECORDINGS; die langen Listen liegen erst darin.
- **Rack:** passt, aber der **Schatten am linken Rand** der Modulnamen ist zu stark. **Vibration** wird später, nach dem großen Umbau, insgesamt neu bewertet.
- **Gesamt:** flüssig und stabil.
- **Wort „Gehäuse-Theme“:** Sagt der Besitzer künftig „Gehäuse-Theme“, meint er: Etwas sieht aus wie ein Fremdkörper und folgt nicht unserem Metall-Gehäuse-Design; anpassen.
- **Tasten (eingeschaltet):** mehrere Varianten zeichnen, im Gehäuse-Theme bleiben.
- **PLAN nächster Build:** alle Verbesserungen oben + **Mixer im Gehäuse** + **Tempo-Menü** + **Browser komplett**. Alles zuerst als Bilder, bauen erst nach „so bauen“.
- **Antworten zu den Bildern 69–72:** Tasten **A Hinterleuchtet**. Höhen (Bild 70) **passen**. Wellen: **noch feiner, ohne Helligkeit nach Klang**, dunkler Hintergrund gut; feinere Stufen im Vergleich zeigen (Bild 73). Parts: **B Beschriftungsband**.
- **Antworten zu den Bildern 73–76:** Wellen **Stufe 2 „Feiner“** (Browser und Audio-Editor). **Mixer passt so.** Browser: FACTORY-Seite ok; **Ordnerseite: dunkel nur hinter der Wellenform**, nicht die ganze Liste; **Startseite noch nicht optimal**. Tempo-Menü: Rad sieht komisch aus, insgesamt zu viele Lichteffekte, die nicht echt wirken. Neue Entwürfe: 77 (Browser), 78 (Tempo).
- **Antworten zu 77/78:** Startseite **A (drei Schubladen nebeneinander, darunter Favoriten als Zeilen)**. Ordnerseite passt, aber **Balken ohne jeden Helligkeitsunterschied** (auch keine dunklen Spitzen, gilt für alle Wellen). **Vorschau-Player und Play-Taste stehen immer fest am unteren Rand**, als eigene Platte mit sauberer runder Gehäusekante; die Liste scrollt darunter durch, ohne halb abgeschnittene Samples. Tempo **A Skala**. Vor dem Bauen noch ein Bild mit den gewählten Arten (79, 80).
- **FREIGEGEBEN („Ja, so bauen“, 26.12.):** alles aus 79/80 + 75 in EINE APK, ohne weitere Fragen. Zusatz: **Schatten des Players dezent und realistisch.** Liste: (1) Höhen + spürbares Einrasten, (2) weiches Schließen aller Fenster, (3) Tasten A, (4) Wellen, (5) Parts B, (6) Audio-Editor (Punkte/Kurven weg, Fade-Grenze, Fades an Slices, HITS 1–32 unipolar, DECAY sichtbar, Rück-Zoom schneller), (7) Rack-Schatten links, (8) Browser, (9) Tempo-Platte, (10) Mixer.

## GEHÄUSE-BUILD (26.12., vom Besitzer mit „dann komplett alles so durch bauen“ freigegeben) – Vorgänger, mit der Rückmeldung dazu

**Stand 26.12. nachts:** Code fertig und gepusht (`bb307bf`), lokal alles grün (4911 Tests, Audio- und Integrationstests, Clippy, wasm). **APK hier gebaut und dem Besitzer im Chat geschickt**, weil GitHub weiter „Actions has been disabled for this repository“ meldet, obwohl Actions in den Einstellungen an war. Ursache war der bekannte Fork-Schalter (Abschnitt „Fallstrick“ unten: grüner Knopf auf der Actions-Seite, **nicht** in den Einstellungen); der Besitzer hat ihn am 26.12. gedrückt, Actions-Lauf 51923236863. Die CI (`ci.yml`) lief für diesen Stand noch nicht, sie startet mit dem nächsten Code-Push. Rückmeldung des Besitzers offen.
- **APK ohne GitHub bauen:** Umgebung „honeydew“ (erlaubt `dl.google.com`). Command-line-Tools nach `/opt/android-sdk/cmdline-tools/latest`, dann `sdkmanager 'platform-tools' 'platforms;android-36' 'build-tools;36.0.0' 'ndk;28.0.13004108'`, `cargo install cargo-ndk --version 4.1.2 --locked`, Rust 1.91.0 mit den Targets `aarch64-linux-android` und `armv7-linux-androideabi`, dann `RUSTUP_TOOLCHAIN=1.91.0 ANDROID_HOME=/opt/android-sdk tools/android-dist.sh --base`. Ergebnis: `target/honeydew-android-*-arm-base-debug.apk` (57 MB, gleiche Signatur wie die Actions-Builds). Mit SendUserFile schicken.

#### Rückmeldung zum Gehäuse-Build (26.12., Fragen-Panel; noch NICHT gebaut, erst Plan abstimmen)
- **Kopfplatte:** passt; **BPM-Menü in die Kopfplatte** (man braucht es selten).
- **Transport:** passt; Play-Dreieck: **Glow weg, nur grün**. Auf den frei werdenden Platz eine Taste **EDITOR**, die den aktuellen Editor öffnet oder schließt.
- **Parts/Loop/Lineal:** passt; Parts (Sections) wirken fremd, sie sollen **das Raster nicht färben**, nur oben sitzen.
- **KEYS:** passt; Fehler: Zieht man den Transport über die halbe Höhe (über einen Track), wird er plötzlich etwas schmaler und springt an einem Punkt hin und her.
- **Rahmen:** super. **FEHLER: Alle Editoren öffnen im Vollbild statt auf der gemeinsamen angenehmen Höhe** (Audio immer Vollbild), auch per Doppeltipp; das leichte Einrasten beim Ziehen (Drums) scheint weg. Öffnet man unten den Block (Reiter), soll sich das Drum-Fenster **mit nach oben schieben**.
- **Material:** Zwischen Transport und Editor sieht man einen Unterschied, als wäre es nicht dasselbe Metall; die Lichtkante wirkt nicht echt. Es soll überall wie echte Hardware aussehen.
- **Piano Roll:** passt. Die kleine Solo-Taste sieht wie Play aus: lieber ein **S**.
- **Drums:** passt. Die **gedämpften matten Farben** der Drums sollen überall gelten (Timeline-Clips, alles mit Spurfarbe), Neon raus, trotzdem genug Farben zur Auswahl.
- **Rack:** sieht echt gut aus. Spurname **mittig zwischen den beiden Mulden** im Kopf. Beim Durchscrollen der Modulnamen **haptische Ticks und leicht magnetisches Einrasten**; allgemein: Ticks beim Scrollen und ein befriedigendes Einrasten mit dezentem Klick, wenn Fenster ihre optimale Höhe erreichen.
- **Audio, SLICE/WARP:** Erkennung viel zu empfindlich (sofort sehr viele Slices). WARP ist nicht eindeutig zu bedienen und muss **einfacher** werden, mit Hardware-Gefühl. Die **Lupe** ist nützlich, sieht aber komisch aus und schwebt plötzlich frei: anders lösen.
- **Audio, Licht/Raster:** passt.
- **Fades:** funktionieren, sind aber zu kompliziert. Jeder Clip soll einfache, saubere, fein einstellbare Fades haben, die nicht wie Fremdkörper wirken; gerade bei Slices übersichtlich (Klicks vermeiden). **Überarbeiten.**
- **Clips in der Playlist:** Balken und Clip-Tasten gut; die **Griffe am Clip-Ende** sollen besser zum Hardware-Design passen.
- **Browser:** Wellen sind überall da; die **Ordner-Felder** sollen wie echte Metall-Teile aussehen.
- **Querformat:** nicht getestet. **Gesamteindruck (flüssig, stabil?):** nicht beantwortet.
- **PLAN (Besitzer, 26.12.): „Alles in einer APK“** – erst alle Bilder zu B abstimmen, dann A und B zusammen bauen, nichts vorher.
  - **A (ohne Bilder):** feste Höhe aller Editoren (Verdacht: offenes Keyboard lässt zu wenig Platz, `fit_housed` springt auf 0), Einrasten mit Klick, Block öffnen schiebt den Editor nach oben, Transport wackelt nicht, Play ohne Glow, BPM in die Kopfplatte, Taste EDITOR im Transport, Solo = S, Parts färben das Raster nicht, Spurname im Rack mittig, Ticks und Einrasten beim Scrollen, Slices weniger empfindlich. **Editor öffnen schließt das Keyboard.**
  - **B (erst Bilder):** Material/Lichtkante Transport–Editor, matte Farben überall, Parts, Clip-Griffe, Browser-Ordner als Metall, Fades, WARP mit eingebauter Lupe, **Settings im Metallplatten-Look**.
  - **Danach zeichnen:** Mixer und Browser im Gehäuse.
  - **Bilder zu B gezeichnet, warten auf Rückmeldung:** `prototypes/midi/` 52–63 (`draw16.py` Metall, Farben, Clip-Griffe; `draw17.py` Browser und Settings; `draw18.py` Fades und WARP).
  - **Antworten zu den Bildern:** Metall **A, feine Fuge**. Farben (und das meiste andere) „alles sehr sehr nice“. **Clip-Griffe aus Bild 54 abgelehnt** („sehen komisch aus“), neu in drei Varianten: Bild 64. Browser: **PLACES weg, dafür FAVORITES = Lieblingsordner** (nicht Samples), Bild 65. Auf einem Bild sei „ganz unten noch das alte Warp-Menü“ zu sehen, das darf nicht zurückkommen (klären, welche Tasten gemeint sind). Kopfplatte/Parts/EDITOR: nicht beantwortet, Annahme: wie gezeichnet.
  - **Weitere Antworten:** Clip-Griffe **C, fast unsichtbar** (zwei Verdickungen im hellen Rahmen, Wiederholen als Symbol im Titel). Browser Bild 65: **passt so**. BPM und Parts: **passt so**. **EDITOR muss links zu den Ansichten**, Reihenfolge logisch nach Hierarchie (Bild 66).
  - **Transport-Reihenfolge:** MIXER, SAMPLES, SONG, EDITOR, RACK. **Fades** (Bilder 60, 62): passt so. **Slices** (Bild 61): passt so.
  - **WARP:** Lupe weg, sie verwirrt. Dafür (Idee des Besitzers): **Warp- oder Slice-Griff 1 s still halten → zoomt flüssig auf eine angenehme Größe zum Feinjustieren; nach dem Loslassen (0,5–1 s) flüssig zurück** auf den alten Ausschnitt. Bilder 67, 68.
  - **FREIGEGEBEN („Ja, so bauen“):** Halten-Zoom 0,6 s rein, 1 s raus. WARP passt; **MODE in die Reiterzeile** (in allen drei Tabs am selben Platz, statt des Namens), Knobs über die ganze Breite. Settings passen. Alles aus A und B in eine APK; Mixer im Gehäuse danach zeichnen.

Maßstab: `DESIGN.md` und die Bilder `prototypes/midi/` 42–51. APK-Lauf: siehe `STAENDE.md` bzw. Actions; Rückmeldung des Besitzers offen.
- **Neu im Code:** Kopfplatte und Transport `src/ui/main_screen/deck.rs`; Gehäuse (Rahmen, Rand, Fenster, Reiter-Ende, gemeinsame Loop-Zeile `Head`) `src/ui/housing.rs`; Rack `Chrome::housed`, `housed_head` in `src/ui/rack.rs`; Höhe aller Editoren `split::HOME_SHARE`, Rack halb `Regions::rack_half`; Ziehen am Rand `split::pull`.
- Das neue Aussehen gilt, wenn `sheet::styled(cx)` wahr ist (in der App immer; Tests messen das klassische Layout, wenn `roomy_menus` aus ist). Beim ersten Start setzt `Settings::take_deck` die Höhen einmal neu.
- **Entfallen, Funktion am neuen Ort:** zweite Transportzeile (alles in Kopfplatte/MAP/Rack-Kopf), EDITOR-Schalter (Editoren stehen immer auf dem Transport), SOLO = Play-Taste in der Reiterzeile, Level/Pan/Speed-Kurven unter MORE. GENERATE hat keinen Reiter mehr, der Code bleibt (Seite 3).
- **Fehler behoben:** riesige Noten (Zoomgrenze aus negativer Höhe, `scroller::Axis::clamp_zoom`), Striche statt Wellen im Browser (mitgelieferte Sounds sind keine Dateien, `thumbs.rs`), fehlende Clip-Tasten.
- **Noch nicht im Gehäuse gezeichnet:** Mixer, Browser. Danach: Audio-Workflow, EQ/Comp im Mixer, Theme-Editor, GENERATE zuletzt.

## ÜBERGABE Tag 16 (22.12.) – Gruppen + Audio-Inspektor, Stand und was der Besitzer will

**Branch** `claude/elegant-hopper-7ava93`, letzter Code-Commit `3615677` (Build 3a), danach nur Doku. Alles gepusht. **Letzte APK:** Actions-Lauf 50670024702 (Artifact `honeydew-android-debug`; enthält Gruppen 2c + Audio 3a). Tests/Clippy/wasm waren grün; auf dem Handy getestet wurde nur das Folgende (Rückmeldung des Besitzers).

### Track-Gruppen (Build 2, 2b, 2c) – Rückmeldung
- **Gut / bleibt:** Gruppe = echter Submix-Bus (FX-Kanal, Mitglieder routen ihren Master-Send darauf; `.flm`-Chunk `HDGr`; `src/song/group.rs`), Gruppen-Kopf wie normaler Track, Falten per Tipp auf den kleinen Pfeil (untere rechte Ecke der Icon-Zelle), Vorschau-Balken der Mitglieder bei gefalteter Gruppe, Lang-Drücken-Menü mit Abschnitten und fein unterstrichenen Überschriften, rote Löschen-Einträge.
- **Funktioniert nicht auf dem Handy (Besitzer: „lassen wir erstmal damit“):** Track auf Gruppen-Kopf ziehen und halten (Lade-Ring, 1 s) = beitreten; Mitglied über den Kopf hinaus ablegen = austreten. Im Test (`app/tests/track_menu.rs`) klappt beides; auf dem Gerät nicht. Beitreten geht weiter über das Menü („Add to …“). Nicht weiter anfassen, bis der Besitzer es will.
- **Erledigt (Build 4):** Die „Hidden“-Leiste unter dem `+` ist weg; Unhide nur im Lang-Drücken-Menü.
- **Ungeklärt:** der „komische Button unter dem On/Off“ am Gruppen-Kopf (vermutlich die Mute-Pille jedes Tracks). Besitzer hat nicht geantwortet; nichts geändert.

### Audio-Inspektor (Build 3a) – vom Besitzer ABGELEHNT (Oberfläche entfernt, siehe Build 4 unten)
Gebaut war: Reiter CLIP/WARP/FADE/SLICE über der Sample-Zeile (`src/ui/sample_row.rs`, `Tab`, neue `Ctl`-Varianten, `RowAction::Tab/Detect/SliceClips/ClearMarks`), nicht-destruktive Fades als Rampen in der Level-Hüllkurve (`src/song/fades.rs`), Onset-Erkennung (`crates/audio/src/slicer.rs::detect`) mit Markern im Audio-Editor (`paint_slice_marks` in `src/ui/audio_editor/mod.rs`, `AudioEditor.marks`), `SLICE TO CLIPS` (`src/app/slicing.rs`, nutzt `clips::slice`), App-Felder `sample_tab`, `slice_sens`. **Urteil des Besitzers: „wirklich nicht gut geworden“.** Gründe: (1) Slicing ist nicht im Audio-Editor selbst wie bei Bitwig; (2) man kann nicht richtig warpen (keine Warp-Marker, keine Modi); (3) das Panel unten hat extrem kleine Slider, schwer bedienbar; (4) insgesamt nicht wie Bitwig („möglichst einfach, aber deep“). Die beiden ersten PNG-Entwürfe (Karten-Inspektor als eigener Bildschirm) hatte er schon vorher als falsch abgelehnt: es muss in den **bestehenden** Audio-Editor (`src/ui/audio_editor/`, Lanes VOL/PAN/SPEED) und die **bestehende** Zeile unter der Transportbar (`sample_row`) eingebettet sein.
- **Entscheidung offen:** den Build-3a-Code entweder zurückbauen (Commit `3615677` revertieren; `git revert`, nie Force-Push) oder als Ausgangsbasis umbauen. Der Besitzer hat „zurück auf den Stand davor“ nicht ausdrücklich gewählt; mit ihm klären.
- **Gewünschtes Konzept (mein Vorschlag, vom Besitzer noch nicht bestätigt):** erst PNG-Entwurf (`src/ui/snapshot.rs`), nicht bauen, bis „so bauen“. (a) Slicing im Audio-Editor: Marker auf der Wellenform, ziehbar/setzbar/löschbar, „zu Clips“ mit Fades pro Slice. (b) Warp-Marker auf dem Lineal, Dehnen pro Segment. (c) Unteres Panel mit großen Bedienelementen (≥ 2 U, große Wertefelder statt winziger Slider, weniger Controls pro Seite).
- **Technische Grenzen (wichtig):** Die Engine kennt pro Audio-Clip nur die Hüllkurven Level/Pan/Speed (Schlüssel ±1/±2/±3, `PointKey::Envelope(k)`), einen einzigen Stretch-Algorithmus (`STR1`, ganzer Clip, gerendert über `sample_cache::StretchJob`) und `pitch_semitones` als f64. **Warp-Modi und Warp-Marker (Dehnen pro Segment) und eine Pitch-Lane brauchen neue Engine-Arbeit** in `crates/audio` (Echtzeit-Thread: nicht allozieren, Test `tests/rt_alloc.rs`). „Gain“ als Lane wurde vom Besitzer abgelehnt (redundant zu Volume); er wünscht stattdessen sinnvolle neue Lanes wie Pitch-Automation.
- **Nicht gebaut:** Pitch-Lane, Warp-Modi, Warp-Marker, Fine (Cent), Slice zu Drum-Pads, Fade-Griffe auf dem Clip, Normalize-Knopf in der Zeile (Normalize gibt es im Region-Menü, `RegionOp::Normalize`).
- Entwürfe liegen als Test `the_audio_inspector_draft_is_written_as_pictures` in `src/ui/snapshot.rs` (Ausgabe `target/preview/draft_audio_*.png`), die Gruppen-Entwürfe in `the_track_group_draft_is_written_as_pictures`.

### Audio-Editor NEU: WARP und SLICE (Build 4, gebaut 22.12., vom Besitzer mit „So bauen: beides zusammen“ freigegeben; auf dem Handy noch ungetestet)
Branch `claude/exciting-johnson-fcsrtx`. Bilder der echten App: `cargo test --lib audio_tools` → `target/preview/tools_*.png`.
- **Entscheidungen (Fragen-Panel):** 3a-Oberfläche weg, Technik bleibt; WARP/SLICE in der linken Liste unter VOL/PAN/SPEED; große Felder statt Knobs; zwei Reihen, Panel nur im Audio-Editor ca. 10 U hoch; keine PITCH-Lane.
- **Rechnen:** `crates/audio/src/clip_edit.rs` (`ClipEdit`: Modus, Anschläge, Marker, Tighten, Swing, Slices; Positionen als Anteil 0…1, Gesamtlänge ändert sich nie), gerendert vorab in `Stretching::edited` (nie im Echtzeit-Thread). Bearbeitungen als reine Funktionen: `src/song/clip_ops.rs`. Datei: Chunk `HDWp` im Sample-Slot.
- **Oberfläche:** Seiten im Editor `src/ui/audio_editor/tools.rs`, untere Bedienelemente `src/ui/sample_row.rs` + `src/ui/widgets/field.rs`, Aktionen `src/app/slicing.rs`, Höhe `TOOLS_H` in `src/app/panel.rs`.
- **SLICE zeigt nur einen Vorschlag**, bis etwas getan wird; erst dann ändert sich der Song. Antippen = hören (nicht, während der Song läuft).
- **TO PADS** schreibt WAVs nach `My Samples/<Name> slices/`, höchstens 22 Pads, und schaltet den Audio-Clip stumm. Ein Undo-Schritt (die WAVs bleiben liegen).
- **Fades:** Griffe an den Clip-Enden auf der VOL-Seite (`song/fades.rs`).
- Die Einstellung „Clip-Editor unten“ gilt nicht für den Audio-Editor (sonst wären die Werkzeuge verdeckt).
- **Erledigt:** „Hidden“-Leiste unter dem `+` entfernt.
- **Korrektur (`0b7cf3c`):** Ein fertiger Stretch-Render, der mitten in einem Zug eintraf, teilte dessen Undo-Schritt (von der CI gefunden, zufällig). Der Engine-Neubau dafür ist kein Edit mehr und wartet das Ende des Zugs ab (`stretch_landed`, `History::in_gesture`).
- **Ideen für später:** Slices per Zufall auch umkehren/wiederholen (DICE-Varianten), Fine-Tune in Cent, Marker im laufenden Song setzen.

### BUILD „Alles aus einem Guss“ (24.12., APK von `b4e73a2`: Lauf 51596202066) – wartet auf die Rückmeldung des Besitzers
- Freigegeben mit „los gehts“: alle Module, Rack-Rahmen, Kanalzug, Modul-Köpfe und Drum-Editoren im Studio-Look (`src/ui/widgets/gear.rs`; `Panel.gear` ist jetzt Standard).
- **Höhen (Regel des Besitzers):** nur drei, in `src/panels/mod.rs`: `HALF_BLOCK` 6,5 U, `BLOCK` 13,35 U (passt ganz ins Querformat), `DOUBLE_BLOCK` 27,05 U (Sting, geladener Slicer, Snake groß). Neue Module nehmen eine davon.
- Drums: SAMPLE / GROOVE / VALUES als Reiter unten (`src/ui/step_seq/`, `src/ui/drum_grid/`), Tipp auf den offenen Reiter klappt zu.
- **Rack-Navigator entfernt, verwahrt** in `prototypes/archiv/rack_navigator/` (README erklärt den Wiedereinbau). EXPAND im Slicer entfällt (Wellenform immer hoch).
- Die Tests sind an Höhen und Look angepasst. Bekannter Rest: Fader „Reference“ im Tuner hat wenig Weg.
- Danach offen: Mixer EQ/Comp, Rack-Übersicht per Zwei-Finger-Zoom, Einrast-Plätze im Querformat, Editor klappt zu, wenn der angetippte Track keinen aktuellen Clip hat (`src/app.rs`).

#### Rückmeldung dazu und Plan (24.12., alles grün: 4859 Tests, CI, wasm; neuere APK `7cb4a39`: Lauf 51600631650)
- **Build 1 (gebaut, Rückmeldung offen):** Alles aus der Liste ist umgesetzt. Fundstellen: Lane-Farbe `lane_color`/`lane_title` in `src/ui/drums.rs`, gespeichert als Chunk `HDCl`; Menü „Color“ in `src/ui/step_seq/mod.rs`; Hüllkurve `envelope` und `envelope_points` in `src/ui/drums.rs`, Zeiten aus `crates/audio/src/drums.rs`; Wellenform `gear_wave` in `src/ui/graph_lane.rs`; Zoom `View::fitted`; Wert am Finger: `Control::value_text`. Zusätzlich: Snake Custom bekommt beim Mappen eine erste Welle und Amount +50 %, wenn beides noch neutral ist (Amount stand ab Werk auf 0 %, das war der Grund für „kein Effekt“). Entwürfe fürs neue Snake: `prototypes/snake/`.
  Rest zum Aufräumen: Die alten Mixer-Streifen im Drum-Editor (`show_strips`, `Fold`) sind in der App nicht mehr erreichbar, der Code und seine Tests stehen noch.
  1. Snake: leuchtende Lampe überlappt den Seitennamen.
  2. Drum-Sequencer: altes Aufklappen der Reihen-Köpfe weg; Kopf zeigt nur den Typ (Farbe wie die Kategorie im Browser), der volle Sample-Name steht unten rechts im Block-Kopf.
  3. Drum-Lanes mit eigener Farbe: automatisch die Farbe des Typs, ein zweiter gleicher Typ bekommt einen anderen Ton, von Hand per Lang-Drücken.
  4. SAMPLE-Seite: Wellenform schöner, Hüllkurve beginnt am echten Start und folgt der echten Zeit, größere Griffe. **Keine** eigenen Regler, **keine** neue Seite, Knobs **nicht** kleiner (passt sonst nicht).
  5. Wert am Finger weg, wo der Wert schon am Regler steht.
  6. Audio-Clips öffnen im Editor auf ganzer Breite (wie MIDI und Automation).
  7. Sting: Envelope noch immer nicht ganz sichtbar, der Attack fällt links heraus.
- **Rückmeldung zu Build 1 (25.12., `325ce7f`, APK-Lauf 51688394406, CI grün):** Lane-Farben und Kopf „Passt so“; Audio-Zoom und Wert am Finger „Beides gut“; Sting und Snake-Korrektur „Alles gut“, dazu „Weitere Änderungen im Freitext“ (Text noch nicht erhalten, nachfragen). SAMPLE-Hüllkurve **noch nicht gut**: Release auf 0 lässt den Punkt verschwinden, die Knobs darunter verschieben die Kurve, insgesamt hochwertiger, modern und einfach, ohne die UI umzubauen; Idee des Besitzers: ein Regler wird kurz zum Skew-Regler für den zuletzt angefassten Punkt (wie beim Wavetable Osc). Entwurf in `prototypes/drum_envelope/`.
- **Entscheidungen (25.12.):** Absturz beim Herunterziehen des Drum-Editors behoben (Test `the_drum_editor_draws_at_every_height`), als kleiner Build vorab. Hüllkurven-Entwurf „So bauen“, dazu: Decay und Sustain frei verschiebbar, Punkte dürfen eng beieinander liegen (nur nicht überlappen); Krümmung so einfach wie möglich, **ohne Knob und ohne Griffe** (Vorschlag: die Linie selbst ziehen, statt HOLD zu CURVE); Playhead läuft durch das Sample-Fenster, wenn das Sample spielt. Neues Snake: **Feld + MAP und DRAW**, kein FOOD, kein TWIN. Reihenfolge: **erst Bilder für Playlist + Transportleiste, dann ein großer Build** mit Hüllkurve und Snake.
- **Playlist (25.12.):** Leiste **B, eine Zeile mit Hochziehen**; Köpfe und Clips „Passt so“, PAN gewünscht; Klavier als Einstellung (hell/dunkel); Lineal, Raster und Loop-Marker schöner; weiter mit PNGs. Hüllkurve: Krümmung **doch über den Regler, der kurz zu CURVE wird** (der Vorschlag „Linie ziehen“ entfällt). Runde 2 in `prototypes/playlist/` (README mit den alten Antworten aus der Abstimmung), wartet auf Antwort. Absturz-Korrektur: APK-Lauf 51734286112.
- **GROSSER BUILD (freigegeben 25.12., eine APK), Reihenfolge:** (1) Drum-Hüllkurve: Punkte mit eigenem Platz, Decay/Sustain frei und eng, PITCH/STRETCH/SHIFT bewegen die Kurve nicht, HOLD wird nach dem Anfassen kurz zu CURVE (neue Krümmungen je Abschnitt in Engine und Slot), Playhead im Fenster; (2) Snake: Feld statt Knöpfe, sichtbare Schlange, MAP, bis drei Ziele, DRAW, eine feste Höhe; (3) Playlist: Lineal mit Song-Teilen, LOOP-Band und Schlägen, Raster **alle 4 Takte leicht hell/dunkel im Wechsel**, Köpfe mit PAN-Knopf, M, S, Schieber mit Pegel, schmal bei kleiner Skalierung, spielende Clips leuchten; (4) Leiste B (eine Zeile, Hochziehen); (5) Klavier hell/dunkel als Einstellung, Tonart zeigen. Überall schnelle, saubere Animationen (Skalieren, Ein- und Ausblenden) und sinnvolle Haptik. Alles aus Theme-Farben, mit mehreren Themes prüfen.
- **GROSSER BUILD: fertig gebaut (25.12., `33a3447`, APK-Lauf 51751439341), wartet auf den Handy-Test.** Fundstellen: Lineal-Kopf `song_head`, `paint_loop`, `ruler_corner`, `paint_track_rows` in `src/ui/main_screen.rs`; LOOP-Band `src/ui/loop_band.rs`; Teile-Zeile `parts` in `src/ui/sections.rs`; Taktzahlen und Playhead-Griff `song_marks`, `paint_handle` in `src/ui/timeline.rs`; Clip-Kopf und Leuchten `paint_clip` in `src/ui/clips.rs`; Köpfe `src/ui/mini_mixer.rs`; Klavierfarben `paint_piano` in `src/ui/keyboard.rs` (Einstellung `piano_keys`). Köpfe klappen bei weitem Herauszoomen selbst zu (`fold_far_out`). Bilder der ganzen App: `cargo test --lib the_playlist_is_written` nach `target/preview/app_playlist*.png` (auch mit drei anderen Skins).
  Danach, jeweils erst Bilder: Mixer mit EQ/Comp, Piano Roll und Audio-Editor (gleicher Playhead-Griff), Menüs und Browser, Theme-Editor („einfach, aber tiefgreifend").
- **RÜCKMELDUNG ZUM GROSSEN BUILD (25.12.; CI grün; nicht genannte Punkte „auf den ersten Blick ok“).** Köpfe, Lineal, Raster, Clips „Passt so“. Zu ändern:
  1. LOOP ganz links: der Rand wird minimal vom Track-Kopf abgeschnitten.
  2. Song-Teile: Idee super, sollen sich **verschieben** lassen und schöner sein (wirken „angebacken“).
  3. 4-Takt-Wechsel und Leuchten anpassen (Richtung erfragt), Lichtschweif dezenter.
  4. Haptik im Transport sofort beim Drücken, nicht erst danach.
  5. Schublade: Schließen ruckelt oder springt; Griff unauffällig und schwer zu greifen.
  6. Drum-Editor verkleinern: Knobs schrumpfen **nie**. Erst gehen Hüllkurve und Wellenform schnell und schön weg, danach klappt der Bereich von selbst ein.
  7. Runde Bildschirmecken schneiden Tasten an (Snap oben links, Menü oben rechts).
  8. Drum-Editor hat noch keine Querformat-Anpassung.
- **BUILD „Feinschliff und Querformat“ (freigegeben mit „Ja, so bauen“, gebaut 25.12.), wartet auf den Handy-Test.** Enthalten und Fundstellen:
  - LOOP und Clip-Rahmen schließen bündig am Track-Kopf (`beside_heads` in `src/ui/clips.rs`); Song-Teile erhaben und verschiebbar, nur der Teil, die Clips bleiben (`PartsRow` in `src/ui/sections.rs`); Lichtschweif dezenter; Haptik beim Drücken (`haptics::pressed`); Schublade (`src/app/panel.rs`).
  - Drum-Block: Knobs behalten ihre Größe, zuerst geht das Bild, dann klappt der Block zu (`Deck::wanted`/`tick` in `src/ui/step_seq/deck.rs`).
  - Pads neu (`src/ui/drums/pads.rs`): bis 8 als 4×2, bis 16 zwei Reihen, darüber Seiten zum Wischen. Steps „D“: ruhige Platten (`calm`, `hit_plate`).
  - Querformat: Raster links, rechts Reiter PADS | SAMPLE | GROOVE | VALUES, Rack-Taste oben neben dem Pfeil (`Deck::side`, `beside` in `src/ui/views/drum_editor.rs`).
  - Neue-Spur-Menü als Blatt von unten (`src/ui/add_channel_menu.rs`), Plugins in eigener Liste.
  - Runde Bildschirmecken (`src/corners.rs`, `HoneydewActivity.readCorners`, ab Android 12); auf dem Handy ungeprüft, die Cloud hat keine Ecken.
  - Leerer Clip öffnet groß (`fit_view` im Piano Roll); Tipp auf eine Spur ohne aktuellen Clip zeigt ihren ersten (`Clips::adopt_first`). Löschen des offenen Clips klappt den Editor weiter zu.
- **NÄCHSTER BUILD, vom Besitzer schon gesetzt (25.12.):** SAMPLE-Seite im Drum-Editor: Beim Triggern fährt am Handy kein Playhead durch das Sample. Gewünscht ist **kein weißer Balken**: Die Wellenform selbst leuchtet an der gespielten Stelle auf und zieht einen Schweif nach.
- **RÜCKMELDUNG zu „Feinschliff und Querformat“ (`6ca9be3`, Lauf 51769736378, CI grün):** Loop-Rand, Song-Teile, Transport, Drum-Block, Steps („wirklich sehr geil“), Pads, Klavier: „Passt so“. Zu ändern / dazu:
  1. Lichtschweif in der Playlist: sichtbare Stufen, Playhead einen Hauch zu dick.
  2. **Querformat im Drum-Editor kommt auf dem Handy gar nicht an** (Bedingung `beside` in `src/ui/views/drum_editor.rs`: Höhe < 20 U, außerdem nicht bei „Clip-Editor unten“).
  3. SAMPLE-Fenster: Startpunkt lässt sich weit vor das Sample schieben; Absicht und Wirkung klären, sonst sauber machen.
  4. Drum-Editor öffnet immer in der optimalen Höhe: alle Lanes perfekt im Bild, SAMPLE-Block ganz offen (3 Lanes = niedriger, 12 = Vollbild); das `+` muss dabei nicht sichtbar sein.
  5. `+` im Drum-Editor schöner ins Interface einbauen; `+` in der Timeline sitzt versetzt zum Magnet darüber, soll zentriert und eingefasst sein.
  6. Snake „funktioniert super“: Lanes wie Ratchet einzeln abschaltbar, Schlange dezenter, untere Auswahlmenüs etwas tiefer (gleichmäßiger Abstand).
  7. Nächstes Thema: **Menüs und Browser**, zusammen mit den Verbesserungen in einem Build (zuerst Bilder).
  8. Drum-Editor schnell per Wischen am Griff schließen: Block mit Knobs hängt nach, steht kurz außerhalb seines Containers und verschwindet dann. Beheben.
  Neue-Spur-Menü, leerer Clip, Editor bleibt offen, Bildschirmecken: „Passt so“.
  **Entscheidungen:** Querformat-Aufbau gilt auch bei „Clip-Editor unten“ (das war bei ihm an, daher unsichtbar). Startpunkt stoppt am Sample-Anfang, alte Songs behalten ihren Wert. Menüs: es stören Sound-Browser, Einstellungen und die kleinen Aufklappmenüs. **Erst Bilder** (Browser, Einstellungen, Aufklappmenüs, `+`, leuchtende Wellenform, Snake), nach „so bauen“ alles in eine APK.
- **BUILD „Menüs und Browser“ GEBAUT (`bbec8a7`, APK-Lauf 51791154444, alle Tests und CI-Lauf 51791161093 grün), wartet auf den Handy-Test.** Fundstellen: Blätter von unten `src/ui/sheet.rs` (Listen, Fragen, Spur-Menü; der Schalter `sheet::styled` ist in der App immer an, die alten Tests nutzen den alten Look), Meldungen `src/ui/views/message.rs`,
  Einstellungen `src/ui/settings_tab/pages.rs`, Browser `src/ui/modules_browser/look.rs` (Kopf, Leiste, Kacheln, halbe Höhe) mit `src/ui/modules_browser.rs`, Startseite `start_page` in `src/ui/preset_picker.rs`, kleine Wellenformen `src/ui/thumbs.rs` (eigener Thread, Dateien bis 16 MB),
  letzte Sounds `sample_tags::Recent` (`sample_recent.json` im Nutzerordner). Bilder: `cargo test --lib pictures` → `target/preview/browser_*.png`, `menu_*.png`.
- **RÜCKMELDUNG zu „Menüs und Browser“ (`bbec8a7`), Teil 1:** Snake „Alles gut“; App „Flüssig und stabil“; Lichtschweif ok. Zu ändern:
  1. Magnet und Plus stehen immer noch nicht genau übereinander.
  2. Playhead in der Playlist wieder so dick wie vorher (Schweif bleibt).
  3. Playhead in den Editoren ist noch der alte: kommt mit den MIDI-Editoren.
  **Nächstes Thema: Piano Roll + Audio-Editor**, zuerst nur Bilder. CI ganz grün.
  **Teil 2:** Einstellungen, Spur-Menü, Fragen: „Passt so“. Zu ändern:
  4. **Alle** Auswahllisten als Blatt von unten, auch die kurzen („deutlich besser, wie im Sound-Browser“).
  5. Wellenform im Browser-Player soll wie im Drum-Editor aufleuchten (Schweif, **ohne** Playhead-Strich).
  **Teil 3, Sound-Browser:** halbe Höhe, Liste, Kategorien, Player, Tasten und die anderen Browser: „Passt so“. Zu ändern:
  6. RECENT auf der Startseite ganz weg („sinnlos, macht es auch aufgeräumter“).
  **Teil 4, Drum-Editor:** Öffnungshöhe, Wisch, „+ SOUND“, Aufleuchten, START: „Passt so“. Zu ändern:
  7. **FEHLER, zuerst: Querformat zeigt auf dem Handy immer noch NICHT Raster und Seitenteil nebeneinander** (zweiter Anlauf; in den Testbildern ist es da). **Ursache gefunden und behoben** (noch in keiner APK): `beside` stand in `Slots` und ging bei jedem Song-Öffnen verloren (`SongEdit::Replaced` in `src/app.rs`). Test `an_opened_song_keeps_the_drum_editors_layout_on_its_side`. **Lehre:** App-Schalter, die nur `new` setzt, nie in `Slots` ohne Übernahme beim Laden; Bilder auch mit geladenem Song prüfen.
  8. Pfeil zum Schließen weiter nach außen.
  9. Beim Ziehen rastet die optimale Höhe leicht magnetisch wieder ein.
  10. Wellenform auf der SAMPLE-Seite aus Balken wie im Browser, Aufleuchten bleibt.
- **KORREKTUR-BUILD (freigegeben „Ja, so bauen“, 25.12.):** alle Punkte 1, 2, 4–10 von oben umgesetzt; Punkt 3 kommt mit den MIDI-Editoren. Fundstellen: `corner_keys`/`corner_rail` (`main_screen.rs`), `sheet::Kind` (alle Listen sind Blätter),
  `graph_lane::gear_wave` (Balken und Leuchten für SAMPLE-Seite **und** Browser-Player), Einrasten `split::magnet`/`split::held` (Pfeil) und `MainScreen::grab` (Balken bei „Clip-Editor unten“), Pfeil `split::ribbon_x`. RECENT ist ganz entfernt (`sample_recent.json` wird nicht mehr gelesen).
  **Code-Commit `889aa18`, APK-Lauf 51834001090.** Danach Rückmeldung zu jedem Punkt einholen.
- **ENTWÜRFE Piano Roll + Audio-Editor (nur Bilder, `prototypes/midi/`), warten auf die Meinung des Besitzers.** A: Block unter dem Raster wie im Drum-Editor (EDIT, VALUES, CREATE); B: großes Raster, Blatt nur bei Auswahl. Audio: CLIP, WARP, SLICE als Reiter unten, Wellenform aus Balken. Erst nach „so bauen“ umsetzen.
  **Antworten:** Aufbau **A**; Notennamen auf den Noten zeigen; Optik der Noten „noch zu spielzeugmäßig“ (neue Varianten `4_noten.png`); Block EDIT/VALUES/CREATE „Passt so“; Audio-Editor „Passt so“. Die Korrektur-APK testet er erst vor dem nächsten Build, dann Punkt für Punkt abfragen.
  **Noten-Look entschieden:** „Matt, aber mit leicht abgerundeten Ecken wie bei Metall“. **Tasten:** echte Klavierform, schmaler, ohne Blöcke/Lücken dazwischen; Tonleiter nur über hellere Zeilen (Lanes). Neues Bild `5_piano_roll.png`.
  **Tasten, nächste Runde:** Farben klassisch weiß/schwarz (Variante 2 aus Bild 5), jede Taste genau so hoch wie ihre Lane, weniger comichaft, professioneller, nach unseren Design-Regeln. Neues Bild `6_tasten.png`. „So bauen“ hat er noch NICHT gesagt (Frage übersprungen).
  **Antworten zu `6_tasten.png`:** Tasten **B, volle Zeile**. Gesamt „schon gut“, aber: (a) Block unten „optisch total off“, muss sich wirklich am Block des Drum-Editors orientieren; (b) **GENERATE wird ein Herzstück**: schnell Regeln festlegen, dann fast unendlich viele Sequenzen erzeugen; (c) Loop verschieben fehlt direkt in der Piano Roll, einmal **mit und einmal ohne** Loop-Zeile zeigen. Neue Bilder 7 und 8.
  **Antworten zu `7_block.png` / `8_generate.png`:** EDIT-Block „Ja, passt“. Loop **mit eigener Zeile**. GENERATE: gewählt nur „Kurve formen“ (Acht Ideen, EVOLVE/LOCK, Regeln als Blatt nicht angekreuzt), aber bei „was fehlt“: „Nichts, passt so“. Umfang deshalb noch einmal nachfragen. „So bauen“ steht noch aus.
  **Geklärt:** GENERATE **alles wie im Bild** (Kurve als Startansicht, acht Ideen, Regeln-Blatt, LOCK, EVOLVE). Entwürfe Piano Roll + Audio-Editor sind komplett. **Reihenfolge:** erst testet der Besitzer die Korrektur-APK (Lauf 51834001090), dann jede Änderung einzeln abfragen, Plan abstimmen, dann bauen.
  **Korrektur-APK getestet:** „brauchst nicht abfragen, ist alles gut soweit“. Als Nächstes Plan des Builds Piano Roll + Audio-Editor abstimmen.
  **BUILD FREIGEGEBEN: „Alles zusammen“** = Piano Roll (Bilder 6B/7), GENERATE (Bild 8) und Audio-Editor (Bild 2/3) in einer APK. In Schritten bauen, je ein Commit; APK erst am Ende.
- **BUILD „Piano Roll, GENERATE und Audio-Editor“ (gebaut 25.12.), wartet auf den Handy-Test.** Fundstellen: gemeinsamer Block `src/ui/block.rs` (über `step_seq/deck.rs`); Piano Roll `src/ui/piano_roll/{look,deck,generate_page,ideas}.rs`; Audio-Editor `src/ui/audio_editor/{deck,tools}.rs`; Tests `src/app/tests/blocks.rs`, `piano_roll/ideas/tests.rs`; Bilder `target/preview/app_roll_*.png`, `app_audio_*.png`.
  Eigene Entscheidungen, dem Besitzer nennen: EDIT hat eine achte Taste MORE; GENERATE hat die Taste 8 IDEAS/CURVE zum Umschalten; LOCK = Off/Rhythm/Notes/My notes; Regler ändern eigene Noten erst nach NEW IDEA; SLICE behält MUTE, RESET, REPEAT, DECAY (kein FADE, das kann die Engine nicht); WARP: CLIP BPM als vierter Regler und TO BEAT; LOOP im Audio-Editor = Song-Loop auf diesem Clip; Skala links an der Wellenform statt der Lane-Liste.
  **RÜCKMELDUNG (26.12., Handy, APK-Lauf 51859365748, CI grün), noch nichts davon gebaut, erst Bilder und Abstimmung:**
  *Fehler:* (1) Hochziehen öffnet den Piano Roll nicht in optimaler Breite und Höhe, Doppeltipp auch nicht („ohne Editor“ = Block zu). (2) Runter- und wieder Hochziehen: Noten kurz riesig. (3) Noch der alte Playhead im Editor. (4) Loop-Leiste endet nicht sauber am Rand, wenn sie aus dem Bild läuft; sie muss bis zum Rand gehen. (5) **Clip löschen geht nicht mehr.** (6) Browser: Wellenform links zeigt bei vielen Samples nur eine Linie. (7) Audio-Editor: kein Licht beim Abspielen, auch nicht beim Antippen eines Slices. (8) Altes Slice-Panel noch unter dem neuen Editor, wenn man hochzieht. (9) Ecken des Bildschirms schneiden teils wieder Tasten ab.
  *Gestaltung:* Lineal in Piano Roll und Audio-Editor niedriger. EDIT-Diagramm weg (nutzlos). Block nimmt viel zu viel Platz, Hierarchie stimmt nicht, „mit Minimalismus nichts mehr zu tun“; viele EDIT-Funktionen sind anders als bei den Drums nicht nötig. GENERATE „echt gut“. Timeline: Wellenform auch als Balken. Menü-Taste oben rechts wirkt wie ein Fremdkörper. FADE-IN/OUT-Tasten weg, stattdessen Kurvenpunkte am Rand (Punkte setzen bleibt). Audio-Editor: schwarzer Hintergrund unpassend, leichtes Raster wie die Timeline.
  *Transportleiste:* zu hoch; die ausziehbare zweite Zeile stört (klappt beim Hochziehen auf), aber **keine Funktion verlieren**; alle Tasten schreien gleich laut, keine logische Sortierung.
  *Später:* Audio-Workflow klarer machen; der Besitzer testet erst länger.
  **ANTWORTEN zu den Entwürfen `9_schlank`, `10_transport`, `11_audio` (`draw6.py`):** Piano Roll **alles wie im Bild**, dazu: ein geöffneter Block soll den Rest **nach oben schieben**, nicht darüber schweben. Audio-Editor **alles wie im Bild**; Balken sollen überall den Verlauf des Samples genau zeigen. Transport: A/B/C nicht gewählt, **mehr, gut durchdachte Vorschläge** gewünscht. Clip löschen: die Tasten über dem Clip erscheinen beim Antippen manchmal gar nicht.
  **RUNDE 2 (`12_transport`, `13_hochschieben`, `draw7.py`):** Transport = **D** (AUTO/MAP an der Timeline, KEYS/HIDE an der Klaviatur, SOLO am offenen Clip, REDO neben UNDO, SAMPLES als vierte Ansicht). Hochschieben **genau so**, für Piano Roll, Audio-Editor und Drums. Editor unten mit GENERATE: **„nicht mehr schön, etwas zu klein, komplett neu durchdenken und Ideen entwickeln“**. Rest (BACK/NEXT an der MAP und im Rack-Kopf, CONTROL lang auf AUTO, CPU und EDITOR ins Menü) noch nicht bestätigt. **Noch nicht bauen, erst weitere Bilder.**
  **RUNDE 3 (`14_generate`, `15_edit`, `draw8.py`):** GENERATE-Ideen **alle nicht gut, reißen aus dem Flow**. **GENERATE kommt vorerst raus und wird ganz ans Ende verschoben**, bis die Basics stimmen. Auch das aktuelle Panel im Piano Roll ist schlecht. **Leitgedanke: alles kohärent, für Muscle Memory** (gleiche Dinge an gleichen Stellen). EDIT-Form und VALUES im Raster: nicht beantwortet, also offen. Weiter mit PNGs, aber **übersichtlich: auf den Bildern ist immer zu viel los** (ein Handy pro Bild, wenig Inhalt).
  **RUNDE 4 (`16_gleiche_plaetze`, `17_piano_roll`, `18_audio`, `draw9.py`): MUSTER FREIGEGEBEN („Ja, genau so“), beide Bildschirme „gut“.** Regler 1 Lautstärke, 2 Pan, 3 Pitch, 4 Länge/Tempo, 5 Shift/Fade in, 6 Hold/Human/Fade out; Reiter 1 Klang, 2 Timing, 3 Einzelheiten (SAMPLE/NOTE/CLIP, GROOVE/GROOVE/WARP, VALUES/VALUES/SLICE). Als Nächstes zeichnen: GROOVE, VALUES, WARP, SLICE, Querformat, und **alle übrigen Punkte der Rückmeldung oben abarbeiten** („ich habe dir vorher noch ganz vieles mitgeteilt“).
  **RUNDE 5 (`19_groove` … `25_quer_audio`, `draw10.py`):** **Keine neuen Regler** (nur Funktionen, die es heute gibt; kein PAN je Slice, kein QUANT-Anteil/SWING/STRUM für Noten). Querformat **passt so**. Playlist **ja**, dazu: **Magnet auch raus, über dem Lineal kein Hardware-Design mehr**; das **Lineal** wirkt durch die Belichtung komisch, „ans Grid angebacken“ und etwas zu hoch. **Erst weitere Bilder**, noch nicht bauen.
  **Fehlerliste für den Build:** 1 Öffnen in perfekter Höhe/Breite, auch per Doppeltipp; 2 riesige Noten beim Ziehen; 3 neuer Playhead im Editor; 4 Loop bis zum Rand; 5 Clip-Tasten mit Delete erscheinen immer (Verdacht: `clip_button`-Reihe verschwindet, wenn sich `GridView` in `clips.rs` nach dem Antippen ändert); 6 Browser-Wellenform statt Strich; 7 Licht im Audio-Editor und beim Slice; 8 altes Slice-Panel weg; 9 Ecken; 10 Lineale niedriger; 11 nichts klappt ungewollt auf.
  **RUNDE 6 (`26_lineal` … `29_groove`, `draw11.py`): ABGELEHNT**, weg vom Design-Prinzip. Wörtlich: „der drum editor ist so gut gelungen wir wollen keine frei schwebenden leisten oder Buttons bitte nochmal **Header leiste ganz oben, darunter schmal die sections, darunter die loop Leiste, dann schmales Lineal**. Neue sinvolle Plätze für die Buttons finden auch für Magnet. Transportbar etc alles schön aus einem Guss nach unseren guidelines“. Kopf-Frage und GROOVE-Frage übersprungen = offen. Weiter nur Bilder.
  **RUNDE 7 (`30_playlist` … `33_audio`, `draw12.py`, `DESIGN.md`): DESIGN „Ja genau, das ist besser“.** Auflagen: **Transportleiste bleibt fest unten**; nur Spielflächen (Klaviatur, Pads) kommen darunter und schieben sie hoch; Editoren und alles andere setzen **oben** auf ihr auf. **Editoren schließen oben sauber ab: dünner, massiver Rahmen wie Hardware**, nicht dick und klobig. Bilder wieder **mit Erklärungen**. Plätze oben, Transport, Plätze im Editor: nicht beantwortet, Annahme: Vorschlag bleibt so.
  Danach hat er die **lange Rückmeldung vom Handy noch einmal vollständig geschickt**: Jeder Punkt muss abgedeckt sein. Bilder `34_regel` … `41_doppeltipp` (`draw13.py`) gehen darauf ein, Prüfliste im Chat geschickt. Dazu gehört auch: Doppeltipp öffnet mit geschlossenem Block; Editor rastet immer auf derselben Höhe ein; Audio-Ablauf später klarer machen, wenn er länger getestet hat.
  **RUNDE 8: Hierarchie „ja, das ist alles ziemlich gut“, Rahmen oben „echt gut, genau wie ich es gedacht habe“.** Neu: **Loop überall gelb** (auch das Wort), **mit leichten Griffen am Rand** statt Strichen, gut greifbar; **Rahmen und (geschlossene) Editor-Leiste aus demselben Metall und verbunden**. Plätze der alten zweiten Zeile und „wie weiter“ wieder nicht beantwortet, Annahme: Vorschlag bleibt.
  Umgesetzt in `42` bis `47` (`draw14.py`). Audio-Block: FADE-Knobs raus (er nannte sie überflüssig), an ihrer Stelle MODE wie im Reiter WARP; noch nicht bestätigt. `43_deine_liste` = alle 25 Punkte seiner Rückmeldung mit Status, Grundlage für den Build.
  **RUNDE 9:** Auf „So bauen?“ antwortete er: dasselbe Metallgehäuse **auch fürs Rack**, zeigen, Transport bleibt darunter, Rack-Kopf ans Design angepasst, Module sitzen im Gehäuse. Gezeichnet: `48_rack_nah` bis `51_rack_zu` (`draw15.py`). Rack-Kopf: Modulnamen und + in einer Mulde, Spurname, Menü und Schließen rechts an derselben Stelle wie in den Editoren; BACK/NEXT ersetzt der Tipp auf den Modulnamen.
  **FREIGABE (26.12.): „Das sieht alles ziemlich gut aus, jetzt noch das play button Dreieck grün leuchten lassen statt weiß und dann komplett alles so durch bauen“.** Gebaut wird nach `DESIGN.md`, Bilder `35`, `36`, `42` bis `51`, und der Fehlerliste `43_deine_liste`. GENERATE raus (Code bleibt).
- **BUILD „Menüs und Browser“ (FREIGEGEBEN 25.12. nach den Bildern `prototypes/menus/`, alles „so bauen“, eine APK).** Reihenfolge: (1) Drum-Editor: Querformat auch bei „Clip-Editor unten“, Wisch-Schließen, Startpunkt stoppt am Anfang, Wellenform glüht, öffnet **immer** passend hoch, Zeile „+ SOUND“; (2) Lichtschweif ohne Stufen, Playhead dünner, Magnet und Plus in einer Schiene; (3) Snake: Lampe je Lane, ruhigere Schlange, Auswahlfelder tiefer; (4) Spur-Menü als Blatt (A), kurze Listen am Knopf, lange Listen als Blatt mit Suche, Fragen mit großen Tasten; (5) Einstellungen: Startseite mit neun Themen, Suche, QUICK; (6) Sound-Browser: öffnet halb (A), hochziehen macht ihn voll (B), Startseite mit RECENT/PLACES/MY FOLDERS, Player unten.
- **Später auf den Plan:** Theme-Editor überarbeiten (heute „fummelig und unklar“; soll einfach, aber tiefgreifend sein; alte Skins bleiben).
- **Snake neu denken (erst Bilder):** Kern bleibt der bekannte Schlangen-Sequencer (4×4, Richtungen), dazu eigene kreative Ideen, ganz nach unseren Regeln. Custom: MAP-Knopf (Ziel antippen), Modulation am Zielregler sichtbar, nach dem Mappen sofort hörbar (heute sind alle Custom-Werte neutral, daher kein Effekt).
- **Höhen-Regel präzisiert:** nur noch halbe Höhe (eine Einheit) oder doppelte (zwei Einheiten, wie Sting, weil mehrere Seiten). Module, die abweichen, später mit Ideen verdichten, z. B. Wavetable Osc auf halbe Höhe.
- **Danach, jeweils erst Bilder:** (1) Playlist + Transportleiste, (2) Mixer mit EQ/Comp, (3) Piano Roll + Audio-Editor, (4) Menüs + Browser. An/Aus-Knopf bleibt, wie er ist.

### TESTBUILD „Neuer Sting + Rack zum Einrasten“ (24.12., vom Besitzer mit „So bauen“ freigegeben; auf dem Handy getestet: Notenfeld flüssig, Aufbau genau richtig, Look für ALLE Module, Rack super)
- Offen aus dem Feedback (24.12.): (1) FX-Knobs MIX 1–4 sind unklar (sie sind der Effekt-Anteil der Plätze 1–4, nach dem Effekt benennen); (2) obere Ecken des unteren Sting-Blocks: schwarze Eckchen hinter der Rundung, soll aus einem Guss sein; (3) Rack-Kopfzeile, Modul-Köpfe und Rest des Racks sind noch alt und sollen in den neuen Look; (4) danach alle Module.
- Entscheidungen: Farbe ist Funktion (`theme.rs`, `Accent`, gilt app-weit), Tasten in einer Schiene, Knobs mit Metallrand und Leuchtstrichen, Slider „Riffel“. Zeichen-Bausteine in `src/ui/widgets/gear.rs`; eine Karte bekommt sie mit `Panel::gear()`.
- Sting: `src/panels/fx/sting.rs` (Aufbau), `sting/roll.rs` (Notenfeld: Notenlänge seitlich ziehen, Tonhöhe hoch/runter ziehen, Ausschnitt passt sich an), `sting/pictures.rs` (Bilder). Kein EXPAND mehr (Param bleibt für alte Songs), feste Höhe aus zwei Blöcken.
- Rack im Hochformat: SONG / HALB / VOLL über die Kopfzeile (`rack.rs`: `Sheet`, `settle`, `half_place`; Ort in `Settings::rack_half_open`). Querformat unverändert 20 U rechts.
- Nächste Schritte nach dem Feedback: Drums (SAMPLE/GROOVE/VALUES in Reitern, Entwurf freigegeben), Effekte im gleichen System, Mixer EQ/Comp, kleiner Fehler: Editor klappt zu, wenn der angetippte Track keinen aktuellen Clip hat (`src/app.rs`).

### AKTUELLER STAND (zuerst lesen): App = alter Stand, DECK getrennt
Besitzer nach DECK-Build 1 und dem Entwurf „EIN BILDSCHIRM“: „Ich möchte den alten Stand der App komplett behalten ohne die Änderungen. Parallel möchte ich
dieses Experiment weiterführen.“ Er ist **verwirrt und überfordert** und weiß selbst nicht, wie guter Workflow für ihn aussieht.
- **App:** DECK ist komplett zurückgenommen, der Code gleicht `0b7cf3c` (APK Lauf 51155777609). Weiter an ihr nur auf ausdrücklichen Wunsch; nichts vom
  DECK (auch Regler-Look und Haptik) in die normale App.
- **Experiment:** DECK-Build 1 liegt im Verlauf bei `e3e09bd` (APK Lauf 51436985010), die Entwürfe in `prototypes/deck/`. Falls es weitergeht: als
  **eigene App neben Honeydew** (andere App-ID und Name), dafür eigener Branch, den der Besitzer erst erlauben muss. Der Vier-Builds-Plan ruht.
- **Umgang:** keine großen Fragen-Panels, keine neuen Entwurfsrunden von selbst, höchstens eine kleine Frage auf einmal. Angebot an ihn: beim normalen
  Benutzen einzelne Sätze schicken, was stört oder Spaß macht; hier unter „Beobachtungen“ sammeln und erst daraus etwas ableiten.
- **Beobachtungen:** (noch keine)
- **Neuer Auftrag:** App bleibt, aber Verbesserungen ohne Umbau suchen, gern mit PNGs. Fünf Vorschläge in `prototypes/polish/` (README dort), wartet auf Antwort; empfohlen ist, mit 1 und 3 anzufangen, ein Punkt pro Build. **Antwort 24.12.: 1 bis 4 gut, 5 nur ohne Verlust von Knöpfen (Pfeile bleiben); Runde 2 beantwortet (11 und 13 gestrichen), Runde 3 mit 6, 8, 10, 12, 14 neu und 16 bis 21, Runde 4 mit 22 bis 31 gezeichnet; der Besitzer hat abgestimmt. **Ergebnis und neue Richtung „Ein Guss“ (ein Bauplan für alle Module, Sting als Muster): `prototypes/gear/README.md`.** Stand: Runde 4 (`ton_*.png`), nichts gebaut, wartet auf Antwort.**

### DECK (23.12.) – vom Besitzer gelobt („extrem durchdacht"); Optik in Arbeit: `skin_2` (Anthrazit, weiche Kanten) ist die Grundlage, die Themes aus Runde 2 sind abgelehnt; **Build 1 gebaut, aus der App wieder entfernt**
Antwort des Besitzers nach der Auswahl: **keine Szenen** (Aufwand groß, Gewinn klein), nicht zwölf Wege für dasselbe. Gewünscht: fester
Kanalzug je Spur (Filter, EQ usw., immer am selben Ort), Pads statt Klaviatur (er spielt kein Keyboard) mit Sequencer, **P-Locks durch Halten
und Drehen** (hebt „alles ist Automation“ vom 10.12. auf, falls er DECK zustimmt), Noten leichter auswählen und mit Tasten hoch/runter, Module
ohne Scrollen, modulares Arbeiten ohne Verwaltung, Hardwaregefühl, wenig Knöpfe in der Leiste. Kein Totalumbau ohne Vorteil.
Entwurf mit Bildern, Risiken und Reihenfolge: `prototypes/deck/README.md`.

**BUILDPLAN (vom Besitzer freigegeben, „baue das mal so“):** vier Builds. **1:** Panel (8 Regler, Tastenreihen, 16 Pads), neue Optik und Regler auch in
bestehenden Modulen, PLAY / STEPS / EDIT, Regler seitenweise für jedes Modul, Ansichtstasten, Modulreihe, Spurwahl, neue Haptik; STRIP und MOD noch
ausgeblendet. **2:** P-Locks, MOD-Geste, Kanalzug. **3:** Modulkarten, Kette mit Vorhören, Notenauswahl. **4:** Shape, Capture, Motion, Querformat, Skins.
Entschieden: Pads **LEISTE**, Modulreihe als **einzelne runde Felder** (nicht wie in `skin_2`), Panel nach der Installation **sofort an**, in den
Einstellungen abschaltbar.

**Build 1, Stand:** APK https://github.com/ootomekkoo/honeydew/actions/runs/51436985010 (CI grün), Rückmeldung per Fragen-Panel offen. Code in `src/ui/deck/` (`mod.rs` Aufbau und Finger, `skin.rs` Farben und Flächen, `parts.rs` Tasten und Felder, `pages.rs` Reglerseiten je
Modul, `knobs.rs` was die Regler drehen, `steps.rs` Schritte), EDIT-Werkzeuge in `src/ui/piano_roll/tools.rs`, Tests und Bilder in `src/app/tests/deck.rs`
(`target/preview/deck_*.png`). Einstellung `Settings::deck` (an), nur Hochformat; „•••“ blendet die alte Leiste ein. Die Reglerseiten der Module mit selbst
gezeichneter Karte stehen von Hand in `pages.rs` (`OWN`): bei neuen Modulen dort ergänzen. Haptik hat jetzt eine Stärke je Impuls (`haptics::play_at`).
**RÜCKMELDUNG Build 1 (Besitzer): „insgesamt sehr enttäuscht“.** (1) Hybrid aus Alt und Neu, (2) die vielen Tab-Zeilen direkt unter dem Display verwirren
sehr, (3) die acht Regler wechseln ständig die Funktion und sind schwer auseinanderzuhalten, (4) unklar, ob der Workflow klickt. Vieles gefällt ihm
aber, er weiß nur nicht, wie er es bewerten soll. Panel, PLAY und STEPS hat er NICHT beantwortet (offen, keine Zustimmung). Build 2 wie geplant
ruht; Entwurf „EIN BILDSCHIRM“ gezeichnet (`prototypes/deck/one_*.png`, README dort), wartet auf Antwort, nichts bauen. Weniger Fragen-Panels zu Einzelteilen, lieber eine kleine Aufgabe zum Ausprobieren.
**Bewusst noch offen:** gehaltener Schritt wirkt nur auf die STEP-Seite (P-Locks: Build 2); SOUND zeigt die alte Rack-Karte (Build 3); BROWSE ist der alte Browser.

### AUSWAHL DES BESITZERS (23.12., 28 Karten) – noch NICHT bauen, erst kritisch weiterplanen
- **Will ich (10):** Szenen in der Playlist (erster Tipp wählt aus, zweiter spielt ab, synchron zum Loop-Ende), Rack im unteren Panel,
  Macros pro Spur („quasi ein Master-Strip für jeden Track, immer da"; muss klar sein, wo im Signalpfad es ansetzt und welche
  Module betroffen sind), acht Werte an fester Stelle, Motion, Capture, Shape, Spuren aufklappen, Tiefenmesser, Look (**GERÄT** am
  besten, „so wie heute" bleibt daneben).
- **Anders (1):** Eintauchen mit zwei Fingern: Idee gut, kollidiert aber mit dem Zoom der Timeline.
- **Später (5):** Szenen mit Eigenleben, Note-Seite, Punch, XY-Feld, Querformat für zwei Daumen.
- **Nein (12):** Fäden, Arten zuzuhören, Akkord ändern/alles folgt, Familie, Schichten, Orbit, Roll, Harmony, Glide, Build, Starter-Kits, DeX.
- **Sein Fazit:** viele coole Ideen, aber noch nicht überzeugt; der Kern des Problems ist nicht angegangen. Der DAW-Workflow ist gut
  genug; unterwegs ist eine Groovebox besser, um mal eben ein paar Sounds zusammenzuschrauben. Szenen-Ansicht findet er super.

### DEEP (Eintauchen, Fäden, Familie) und ABSTIMMSEITE – beantwortet, siehe oben
Vierter Entwurf `prototypes/deep`. Das Fragen-Panel war bei so vielen Bildern unpraktisch („jeden Screenshot einzeln vorlegen"),
darum gibt es eine private Seite „Ideen auswählen" (`prototypes/vote`, Artifact-Slug `cfc789a1-c82e-457d-83b7-62852d99c564`): 28 Karten, je Bild
plus Will ich / Später / Anders / Nein und Notiz. Sagt der Besitzer „fertig": Sammlung `answers` mit `db_list` lesen, auswerten, daraus
**einen** gemeinsamen Entwurf zeichnen. Nichts bauen vor „so bauen".

### PLAY (Spielflächen, CAPTURE, SHAPE, ORBIT, drei Looks) – VORSCHLAG, nichts gebaut
Dritter Entwurf: `prototypes/play` (README dort). Wunsch des Besitzers (23.12.): alle drei Ansätze (GROOVE, SESSION, PLAY) per
großem Fragen-Panel durchgehen und dann zu **einer** Version fusionieren. Antworten hier nachtragen.

### SESSION (Szenen in der Playlist, Rack im unteren Panel) – VORSCHLAG, nichts gebaut
Nachfolger von GROOVE, auf echten App-Bildschirmen gezeichnet: `prototypes/session` (README dort). Drei Ideen: Szenen statt
Zeit, Rack unten, Spuren aufklappen. Empfehlung: erst Rack unten, dann Szenen. Wartet auf die Auswahl des Besitzers.

### GROOVE (Groovebox-Startbildschirm) – ABGELEHNT (zu generisch, „App in der App", Spielzeug)
Besitzer (22.12.): Groovebox-Unmittelbarkeit wie Drambo / Groove Rider 2 fehlt, „keine Lust, die App zu benutzen“, toter Punkt; nicht fummelig, hoch/quer, DeX. Vorschlag mit Bildern: `prototypes/groove/README.md`. Empfehlung: vor FLUX und SHARD. Wartet auf Rückmeldung.

### SHARD (Effectrix + Beat Breaker, neues Modul) – NUR ENTWURF, nichts gebaut
Bilder und Funktionsweise: `prototypes/shard/README.md`. Auf Wunsch des Besitzers jetzt 30 Effekte auf bis zu acht freien Spuren. Nicht bauen, bis er „so bauen“ sagt. Offen: in Stufen bauen; S-Pen-Eingabe (am 30.11. gestrichen) zurück?

### FLUX („Continua“-Prototyp des Besitzers) – NUR ENTWURF, nichts gebaut
Am 22.12. wieder aufgenommen und auf acht Seiten ausgearbeitet: `prototypes/flux/README.md`. Kern: Quelle antippen, Feld ziehen = modulieren; GENES als Klang-Landkarte. Wartet auf Rückmeldung. Gemeinsame Zeichenteile: `prototypes/kit.js`.

### Weitere offene Punkte
- Workflow-Cleanup-Build 1 (REV spielt weiter, Pegel in der Icon-Zelle, Haptik am Ruler) ist gebaut (`1101c52`), Rückmeldung des Besitzers dazu steht aus.
- Der Besitzer hat die Original-APKs auf GitHub teils gelöscht: eine neue APK entsteht bei jedem Push auf `claude/**` (Workflow „Android debug APK“); Doku-Commits mit `[skip ci]`.
- Arbeitsregeln wie in `CLAUDE.md`: einfaches Deutsch, ein UI-Thema pro Testbuild, PNG-Vorschau zuerst, erst auf „so bauen“ pushen, Feedback per Fragen-Panel, `cargo test --workspace` braucht ~15 Min (im Hintergrund mit langem Timeout laufen lassen, nicht mit 10-Minuten-Limit).

## 0. Aktueller Stand (Tag 15, 19.12., Rücksprung `ae807c6`, APK-Lauf 50460018888) und ÜBERGABE

**Sting ist abgeschlossen** (Besitzer: „Passt Übergabe“) und aufgeräumt. Arbeitsbranch `claude/rack-architektur-1796416907` (einziger Arbeitsbranch neben `main`; die Alt-Branches und der Hilfsagent-Ordner `.claude/` sind gelöscht, siehe unten). Der Kreativ-Code ist komplett aus Motor, Params und Oberfläche entfernt.

Endstand Sting: FX-Seite mit 4 Plätzen für 4 Kategorien (Drive, Resonator, Shift, Space; Stapeln erlaubt, zweiter Knobsatz `FX_B0`), eigener FX-LFO (17 Ziele `FX_TARGETS`, Tiefen über `s::lfo2_amt(k)`), SOUND-LFO mit WAVE als 12. Ziel (`s::lfo_amt(k)`, Zusatztiefen in `LFO_AMT_X0`). Drive-LP/HP als Knobs, HP über `Part::inverted()` (0 % rechts). Eingeklappt (EXPAND aus) sind SOUND und FX `SEQ_HEIGHT` hoch mit Makro-Knobs. Raten-Wechsel-Fix (`last_rate`, Test `a_new_step_rate_keeps_the_sequence_playing`). LFO-Ring weiß, bei UNI mit echter Spanne. Hinweis: Das Param-Layout der FX-Seite wurde beim Entfernen von Kreativ enger; Songs aus den Test-Builds der letzten Tage verlieren dabei nur Werte des zweiten Knobsatzes und der neuen LFO-Ziele.

**Tag 15, Workflow-Cleanup Build 1 (Commit `1101c52`, APK-Lauf 50494879445):** REV während des Abspielens springt zum Startpunkt und spielt weiter (zweiter Druck am Startpunkt: Songanfang, weiter spielend); Pegelbalken im Track-Header bleiben immer in der Icon-Zelle (aufgeklappt unter dem Namen, kein Knob überlappt), roter Clip-Punkt 2 s nach Vollausschlag; Haptik beim Ziehen des Playheads im Ruler (Aufnehmen, Tick je Rasterlinie, Loslassen). Plan der nächsten Builds (Besitzer): Build 2 Track-Gruppen + Lang-Drücken-Menü + „Ausgeblendete anzeigen“; Build 3 Audio-Inspektor nach Bitwig-Vorbild (Gain/Pitch/Fine/Reverse, Fades + Clip-Gain-Kurve, Warp/Stretch-Modi, Slicen/Onset), erst PNG-Entwürfe. Prototyp Flux liegt geparkt in `prototypes/flux/`, Padlab wurde verworfen und gelöscht.
**Tag 16, Build 3a Audio (APK-Lauf 50670024702, ungetestet; enthält auch 2c, die alte APK 50653120517 wurde vom Besitzer gelöscht):** Reiter CLIP/WARP/FADE/SLICE über der Sample-Zeile (`ui/sample_row.rs`, CLIP = Zeile wie vorher, WARP = Speed + SYNC); FADE: nicht-destruktive Fades als Rampen in der Level-Hüllkurve (`song/fades.rs`, kein neuer DSP); SLICE: Sensitivity, DETECT (`slicer::detect`), Marker im Audio-Editor (`paint_slice_marks`), SLICE TO CLIPS schneidet per `clips::slice` und gibt jedem Slice 2 Ticks Fade. NICHT gebaut: neue Lanes (Pitch-Automation u. ä., braucht Engine-Parameter), Warp-Modi (nur ein Stretch-Algorithmus), Fine (Cent), Slice zu Drum-Pads, Fade-Griffe auf dem Clip, Normalize-Knopf (Region-Menü hat es).
**Tag 16, Build 2c (APK-Lauf 50653120517, ungetestet):** Falten per Tipp auf die Pfeil-Ecke (unten rechts in der Icon-Zelle, 1.1 U) des Gruppen-Kopfs, Wisch entfernt; Track auf Gruppen-Kopf halten (1 s, Ring) + loslassen = beitreten (Ursache vorher: Kopf rutschte beim Live-Umsortieren weg; jetzt bleibt die Reihenfolge, solange der Finger auf einem Kopf ruht); Mitglied über den Kopf hinaus ablegen = austreten (Ursache vorher: veralteter Kanal-Index nach set_playlist); Menü-Überschriften nur fein unterstrichen. Offen: Mute-Pille am Gruppen-Kopf; Build 3 Audio-Funktionen (Besitzer will sie komplett im nächsten Build, PNG-Entwürfe zuerst).
**Tag 16, Build 2b (APK-Lauf 50633255774, ungetestet):** Gruppen-Kopf wie normaler Track (kleiner Pfeil in der Icon-Zelle, keine Sonderfarbe), Klammer dünner (0.12 U); Falten per schnellem Wisch auf dem Gruppen-Kopf (hoch = falten, runter = aufklappen, ≤0.3 s, ≥0.8 U), Tippen öffnet die Spalte wie bei jedem Track; Track auf Gruppen-Kopf ziehen und 1 s halten (Lade-Ring), Loslassen = beitreten; Herausziehen nur über den Kopf hinaus; Ziehen innerhalb trennt die Gruppe nicht mehr; gefaltete Gruppe zeigt Vorschau-Balken der Mitglieder; Menü-Überschriften mit Linie und Farbband. Unklar: der „komische Button unter dem On/Off" des Gruppen-Kopfs (Mute-Pille?) wurde noch nicht entfernt, Rückfrage nötig.
**Tag 15, Workflow-Cleanup Build 2 (Commit `8944dba`, APK-Lauf 50506076473, noch nicht vom Besitzer getestet):** Track-Gruppen mit echtem Submix-Bus (Gruppen-Kopf = FX-Kanal, Mitglieder routen ihren Master-Send auf ihn; `.flm`-Chunk `HDGr`); Falt-Pfeil im Gruppen-Kopf, Klammer am Rand der Mitglieder; Ziehen eines Tracks zwischen Gruppen-Mitglieder nimmt ihn auf, Herausziehen entfernt ihn; Lang-Drücken-Menü in Abschnitte TRACK / GROUP / VIEW / CHANNEL (+ Notes/Audio/Drums), Löschen rot und zuletzt; „Show hidden tracks (n)" / „Unhide all" im Menü und als Leiste unter dem +. Offen: Gruppen-Kopf ziehen zeigt live nur den Kopf (Mitglieder folgen beim Loslassen). Danach Build 3 (Audio-Inspektor).

**Nächstes Thema (Besitzer, offen):** Track-Gruppen wie Logic Pro, aufgeräumtes Long-Press-Track-Menü, „Unhide all“ (Entwürfe und Details in `ROADMAP.md`, Abschnitt „Sting FX-Umbau“). Zurückgestellte Ideen ebenfalls dort (Crossfader/Morph, Pattern-Sounds, Granular-Oszillator).

**Vom Besitzer am Handy zu erledigen:** Die Alt-Branches auf GitHub (`ccr-1d5ac318-g1lelu`, `ccr-2eff231d-enz1hb`, `ccr-44e385ad-0sw9qz`, `ccr-f6419aa2-kpb7ju`, `claude/honeydew-fork-fortsetzung-izoi1j`, `claude/honeydew-fork-setup-b6pc8o`) ließen sich aus der Cloud-Umgebung nicht löschen (Proxy verbietet es). Löschen: GitHub-App oder Browser, Repository, Branches, Mülleimer-Symbol. Sie sind alle schon im Arbeitsbranch enthalten (bis auf Entwurfs-Commits zu Trance Gate und zwei Doku-Notizen, die längst umgesetzt sind).

**Für die neue Sitzung:** (1) `CLAUDE.md`, dann diese Datei, dann `ROADMAP.md` Abschnitt A. (2) Der Besitzer nennt das nächste Thema; vorher nichts bauen. (3) Cloud-Umgebung: `apt-get update` und `libasound2-dev libxkbcommon-dev libwayland-dev libclang-dev` installieren, `rustup target add wasm32-unknown-unknown`. (4) Vor jedem Push: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (Ausgabe in eine Datei, ~5 Minuten), `cargo check --workspace --target wasm32-unknown-unknown`. (5) Ein bewährter Build bekommt einen Eintrag in `STAENDE.md`.

## 1. Worum es geht

Der/die Besitzer:in (keine Programmierkenntnisse, arbeitet **nur auf dem Handy, Android, Hochformat**, spricht Deutsch)
entwickelt diesen Fork von Honeydew (Open-Source-DAW in Rust, Vorbild FL Studio Mobile, GPL-3.0) zur besten DAW für
Android („gibt dort keine vergleichbar gute"). Erster Arbeitsbereich: der **GM Synth**. Wünsche: modernes, touchfreundliches
Layout im Hochformat, grafische reaktive Vorschauen (Filter, Envelopes, LFO, Oszillatoren), frei mappbare Envelopes/LFOs mit
Modulationsanzeige am Knopf, Custom-Wellenformen (später Wavetable), ein Farbsystem im Stil von Bitwig/Massive X (eigene
Umsetzung, übertragbar auf andere Module, später ans Theme anpassbar). Der Grundstil der FL-Mobile-Optik soll nicht
zu weit verloren gehen.

## 2. Arbeitsweise (Kurzfassung, Details in CLAUDE.md)

- Branch: `claude/honeydew-fork-setup-b6pc8o` (nur dort pushen, nie `main`, keine PRs ohne Wunsch). Fork: `OoTomEKKoO/honeydew`
  (öffentlich; Original `daijro/honeydew`, Version 0.5.5, unverändert = Commit `ed8fb6c`).
- **Arbeitsablauf mit Builds:** Jeder Push auf `claude/**` startet CI und den Android-Debug-Build. Nach neuem Feedback den Plan einmal abstimmen,
  dann codieren, testen, pushen und bis zur APK durchziehen (Regel in CLAUDE.md). Doku-Commits mit `[skip ci]`.
- Erklärungen in einfachem Deutsch, für das Handy formuliert (GitHub im Browser, APK installieren). Claude sieht die App nicht:
  Screenshots und konkrete Beschreibungen des/der Besitzer:in sind die Grundlage für UI-Arbeit.
- Vor jedem Push lokal: `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
  (ALSA-Entwicklerpakete installieren: `apt-get install -y libasound2-dev libxkbcommon-dev libwayland-dev libclang-dev`).
- APK holen: Link zum Lauf (`gh api repos/OoTomEKKoO/honeydew/actions/runs`), Artifact `honeydew-android-debug` (ZIP mit APK),
  installiert sich als „Honeydew Debug" über die vorige (fester Debug-Schlüssel `android/debug.keystore`). Ein Build braucht
  etwa 8 Minuten.
- Vergleich mit dem Original: Actions → „Android debug APK" → Run workflow, Feld `ref` (gleiche App-ID und Signatur).
- **Fallstrick:** GitHub schaltet Workflows auf Forks von Zeit zu Zeit ab (Banner „Workflows on this fork have been disabled",
  `gh api … dispatches` antwortet „Actions has been disabled"): der/die Besitzer:in muss im Browser auf den grünen Knopf
  „I understand my workflows, go ahead and re-enable them" tippen (github.com/OoTomEKKoO/honeydew/actions). Danach Build mit
  `gh api -X POST repos/OoTomEKKoO/honeydew/actions/workflows/android-debug.yml/dispatches -f ref=claude/honeydew-fork-setup-b6pc8o`.
- Referenztabelle des GM-Synth-Panels (`REFERENCE` in `src/panels/inst/gm_synth.rs`) pinnt Rechtecke je Seite: nach
  Layoutänderungen Zeilen von Hand anpassen (Reihenfolge, Widget-Art, Ränder, Größenregeln, Tinte) und die Rechtecke mit
  `tools/harvest-gmsynth-reference.py` aus den Testmeldungen übernehmen (zweimal laufen lassen).

## 3. Wichtige Fundstellen (Kurzfassung des Archivs)

- **GM Synth** (`crates/audio/src/gmsynth.rs`, Panel `src/panels/inst/gm_synth.rs`): 77 Parameter (75/76 = POS A/B), Zusatzeinstellungen als
  feste Felder im `CSTM`-Blob (`src/panels/cstm.rs`, `grow()`, nur geschrieben wenn benutzt, alte Songs bleiben byte-gleich). Seiten:
  LEVEL, OSC, MOD, FILTER, EG, LFO, VOICES, FX (+ MATRIX). Zwei Tab-Leisten im Hochformat (nur pro Sitzung).
- **Mod-Matrix**: 4 Routen (Quelle LFO/EG, 19 Ziele, Betrag bipolar), `MOD_BASE` 66000; die LFO-/EG-Seiten haben zusätzlich eine feste Route
  (DEST+AMOUNT), sichtbar als Ring am Regler und Hinweis auf der MATRIX-Seite. Live-Werte im Analyse-Block: erst 96 Spektrum-Bänder
  (`live_bands`), dahinter die Zielwerte (`LIVE_TARGETS`).
- **Wavetables** (`crates/audio/src/wavetable.rs`, `wavetable_factory.rs`): 12 Werks-Tabellen + eigene per WAV-Import („Custom", Daten im Song als
  Chunk `HDWt`, Registry in `gmsynth.rs`), Position pro Stimme geglättet (kein Knistern). Oszillator-Menü mit Untermenüs (`SOURCE_GROUPS`).
- **P-Locks:** entfernt (Paket 31, 10.12.); Fundort `54521d8`, siehe Ideenfriedhof in `ROADMAP.md`.
- **Design**: Theme „Graphite" (Nr. 9) mit den Theme-Schaltern `knobArc` (massiver Bogen-Regler, Wert nur in der Drag-Blase), `keyShadow`,
  `roomyMenus` (größere abgerundete Popup-Menüs, `ui/popup.rs`). Farbsystem je Seite (`theme::Accent`). Tabs: gewählter Tab in Seitenfarbe.
- **Automation-Editor** (`src/ui/automation/mod.rs`, ~4200 Zeilen): Punkte setzen/ziehen/auswählen; **Zeichenmodus** (Schalter oben rechts im
  Raster, Glatt/Steps, Logik `points::drawn` in `src/song/points.rs`).
- **Referenztabelle** des GM-Synth-Panels (`REFERENCE` in `gm_synth.rs`): nach Layoutänderungen von Hand anpassen und
  `tools/harvest-gmsynth-reference.py` zweimal laufen lassen.
- **Bekannte Fallen**: (1) Der Echtzeit-Thread darf nicht allozieren (`tests/rt_alloc.rs`). (2) Neue Instrument-Parameter ändern die Parameterzahl:
  Tests zu Legacy-Presets/Picks zählen mit (zuletzt 77). (3) Ein Push auf `claude/**` baut sofort; `[skip ci]` im Commit-Text verhindert das.
  (4) Tags lassen sich über den Proxy nicht anlegen, darum `STAENDE.md`. (5) Die GUI lässt sich in der Cloud nicht ansehen.
- **Klang-Befund**: Zwei Saw-Wellen/FM klingen „kaputt", im Original-Honeydew bit-genau genauso; FL Mobile klingt sauberer (siehe 4.G).

## 4. Plan
Der Plan steht jetzt in **`ROADMAP.md`** (Kategorien: UI, neue Module, Klang, Automation und P-Locks, Routing, Import, kleine Tweaks, Projekt, Ideen-Parkplatz). Der alte, ausführliche Plan mit Recherche steht unverändert in `FORK_ARCHIV.md` (Abschnitt „Alter Plan bis 30.11.").

## 5. Bekannte Einschränkungen

- Die Oszillator-FM-Anzeige ist ein **Schnappschuss** (im Klang sieht jeder A-Zyklus einen anderen Teil von B); PITCH B springt in
  Halbtonstufen (FINE B ist stetig). Starke FM (x16) zeigt stauchende Spitzen – das ist der echte Verlauf.
- Envelope-Anzeige: Zeitachse nur grob proportional; Filter-Envelope (Seite FILTER: ATTACK/DECAY/AMOUNT) hat noch keine Anzeige.
- Ein-/Zwei-Seiten-Wahl ist nicht gespeichert. Push-Benachrichtigungen kamen beim Besitzer nicht an (Einstellung dort).
- Windows/macOS/iOS/Web: Code kompiliert weiter (CI Linux: wasm-Check), wird aber nicht getestet.
### Rückmeldung zum Sampler-Build (Umfrage 29.12., „Fertig“; Auftrag für den Aufräum-Build)

Auftrag des Besitzers (Karte „Was als Nächstes?“): **„Nur cleanup build. Und zwar vorher Übergabe an neue Sitzung. Sauber schreiben.“** Regeln und Designprinzipien sauber übergeben, überholte Altlasten raus, aber nichts einfach verwerfen: **Unklares erst absprechen.** Nach dem Build den Fork aufräumen.

**Passt (nichts tun):** Aufbau des Samplers („schon mal deutlich besser“), FILTER/SHAPER, Höhe der MOD-Fenster, Knob antippen = zuweisen, ENVELOPE, FM bei Notensequenzen, Farben der Modulatoren, Löschen mit Nachrücken, Import, Preset-Liste, gehaltenes Modul, CAPTURE SNAP. Alter Slicer: bleibt, „erst nach mehr Testen“.

**A. Bedienung der ganzen App (wichtigster Block)**
1. **Panels stapeln (r1 „Kaputt“, m3; dritte Meldung, bisherige Lösung reicht nicht):** Der Noten-Editor schließt immer noch das Rack bzw. öffnet nicht darüber, auch nicht mit offenem MOD. Verlangt: alles stapelt sich; Editor öffnet **vor** dem offenen Rack; sichtbare Teile des hinteren Panels bleiben bedienbar; nichts schließt sich ungefragt (auch ein offener Modulator nicht, wenn man den Browser öffnet). Tippt man die Taste eines Panels, das **hinten** offen ist, schließt es sich **im Hintergrund** und rückt nicht nach vorn; die Taste unten zeigt „an“, solange es offen ist.
2. **Berührungen gehen durch:** Rack ganz hoch, trotzdem reagiert manchmal die Section-Leiste (PARTS) dahinter.
3. **Alle Animationen ruckeln** beim Öffnen von Panels und Hinzufügen von Modulatoren (m4, r1).
4. **S26 Ultra wird warm**, CPU-Anzeige meldet 1 %. Klären, was sie misst; unnötiges Neuzeichnen finden. Hängt vermutlich mit 3 zusammen (nicht geprüft).
5. **Mehrere Finger überall:** Während eine Taste auf der Klaviatur gehalten wird: Knobs geben teils kein Haptik-Feedback (s10), Zoom im Sampler-Fenster geht nicht (s11), Würfel im Osc nicht bedienbar (w3). Soll überall funktionieren.
6. **Playhead** endet in der Timeline am unteren Ende der letzten Spur, nicht unendlich tief (m2).

**B. Sampler**
7. **Knackt/rauscht:** FORM von CYCLES, SPECTRAL (bei Akkorden, „viel“), SPECTRAL FORM, GRAINS FORM (s6, s7, s8, s10).
8. **GRAINS klingt „meistens nicht gut, egal was man einstellt“** (s9): komplett nachbessern. Bekannte gute Granular-Synths und -Effekte ansehen; einfach, eindeutig, viel Klangvielfalt, nicht nur für Pads. FORM besser füllen als mit Echo und Ähnlichem. Kornformen ändern bisher zu wenig.
9. **CYCLES** (s5): Fenster wie im Wavetable Osc (hintere Wellen werden sonst verdeckt); Charakter des Samples besser einfangen; POSITION begrenzt manchmal den Bereich, ohne dass man versteht, warum.
10. **SPECTRAL FORM** (s8): Knobs unklar, Effekte zu schwach; bei vollem ROBOT wirken die anderen kaum. Jeder Knob braucht deutliche Wirkung.
11. **SCAN/POSITION immer ganz links**, wo sinnvoll (GRAINS, CYCLES). SPEED bei GRAINS und CYCLES ist kompliziert gelöst, geht einfacher (s15).
12. **AMP** (s13): Name unklar, Kurve „richtig schlecht“, TOUCH unklar. Hüllkurve wie im Drum-Editor und im Wavetable Osc übernehmen, optisch sauber einpassen.
13. **SLICE** (s11, s12): Änderungen an einem Slice wirken erst beim nächsten Anschlag, sollen **bei gehaltener Note sofort** wirken. CUT AT HITS: Empfindlichkeit einstellbar, zu kleine Hits werden mitgenommen, Anzahl springt von 10 auf 16; CUT AT und Anzahl gleichzeitig sichtbar. START/END neben Endmarker und DECAY ist unübersichtlich: vereinfachen.
14. **GATE auf FORM (SAMPLE)** ist nicht sinnvoll: ersetzen (s4).
15. **Schiene der Griffe** (s3) so plastisch und vertieft wie im Audio-Editor. **Leeres Fenster** (s2): keine Metalltaste mitten im Fenster.

**C. Modulatoren und FM**
16. **LFO:** DEPTH ändert das Bild nicht (m3). **MSEG:** Der Besitzer findet den Loop gar nicht (m4): Loop sichtbar und auffindbar machen.
17. **FM** (m6, ausführlich): rechtes Bild springt, verwirrt, sieht aus wie ein Scope, ist aber keins: ruhig und ehrlich machen, Aufteilung klarer. **Klang unsauber, knackst**, etwas „blutet durch“, vor allem bei Wellen außer SINE; SAW klingt nicht wie eine saubere SAW (Phasen-Zufall? Anti-Alias auch mit Oszillator und Filter dahinter?). RATIO in **beide** Richtungen gleich weit (heute 16:1, aber nur 1:4). Etwas mehr „gritty“, trotzdem sauber, nicht alles glätten.

**D. Wavetable Osc**
18. **Reihenfolge** (w1): WT POS ganz rechts unten, LEVEL darüber, PAN links neben LEVEL, der Rest in logischer Reihenfolge. Lange Namen der WARP-Modi ragen aus dem Listenfeld.
19. **WARP-Modi** (w2): STEPS gefällt. Doppelte und ähnliche raus (PM mehrfach, PM ×5 nur stärker), dafür verschiedenere Effekte mit großem Bereich.
20. **Würfel** (w3): besser. **Frage:** fertige Liste oder wird bei jedem Tipp neu erzeugt? (Antwort geben.)

**E. Aussehen**
21. **Play-Taste im Browser** ans Gehäuse-Theme anpassen, Zustände wie andere Tasten (r3).
22. **Klaviatur/Pads** (r7): untere Ecken super; oben zu wenig Rand, kein schöner Gehäuserahmen. Unter den Drum-Pads ist der Rahmen grau/schwarz mit leichten Stufen, soll zum aktuellen Theme passen.

**Nicht beantwortet:** „Danach“ (p2), EDITOR ohne Clip (p3). Nicht als Zustimmung werten.
