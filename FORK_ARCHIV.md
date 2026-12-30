# FORK_ARCHIV.md – NUR IM NOTFALL LESEN

**Regel des Besitzers (29.12.): Diese Datei wird nicht zwischendurch gelesen**, sondern nur, wenn etwas Bestimmtes gesucht wird und weder in
`CLAUDE.md`, `FORK_STATUS.md`, `DESIGN.md`, `ROADMAP.md` noch im Code zu finden ist. Dann mit `grep` suchen und nur die Fundstelle lesen.

Alles hier ist **überholt**: Regeln, Pläne und „offen“-Vermerke gelten nicht mehr. Entwurfsbilder (`prototypes/…` außer `flux` und `shard`) liegen nur noch
im Git-Verlauf: `git show 3d36302:prototypes/<Pfad>`.

| Teil | Inhalt |
|---|---|
| A | Statusdatei bis 29.12. (Gehäuse-Builds 1–11, DECK, SESSION, PLAY, Sting, Gruppen, alle Rückmeldungen) |
| B | Roadmap bis 29.12. |
| C | Gestaltungsregeln bis 29.12. (Wortlaut vor dem Zusammenführen) |
| D | Älteres Archiv (November bis 12.12.) |

# Teil A: Statusdatei bis 29.12.

### FORK_STATUS.md – Stand, Entscheidungen und offene Punkte (Honeydew-Fork)

Übergabe zwischen Sitzungen. **Zuerst lesen, wenn eine neue Sitzung beginnt** (Abschnitt 0 genügt für den Start). `CLAUDE.md` hat die
Arbeitsregeln und die Architektur; diese Datei den Stand. Nach jedem Schritt hier nachtragen. Erledigtes und Überholtes liegt in
`FORK_ARCHIV.md` (nur bei Bedarf lesen). Stand: 19.12. (Tag 15), Rücksprung `ae807c6`.


#### GEHÄUSE-BUILD 7 (27.12., Besitzer: „Gesamtes Feedback mit dem neuen build nochmal als großes Feedback, erst bauen“)

**APK:** `a7285fe`, Lauf 52150131945 (fertig, noch nicht vom Besitzer getestet). Enthält alle gesammelten Wünsche seit Build 6 (`ffb225d`): eingelassene Kanten (weich/doppelt), Tasten in der Mulde, Knobs/Lichter/Slider zur Auswahl, neue Vorschau im Theme-Editor, Listenfelder, Hüllkurve, Slices, Swing je Drum-Zeile, Basic Shapes u. a.
**Danach: ein großes Feedback in Panels zu Build 5 (Reste), 6 und 7 zusammen, jede Änderung eine Frage.** Schon beantwortet: Themes löschen „funktioniert gut“.

##### Rückmeldung zu Build 7 (27.12., Freitext; noch NICHT gebaut: erst Umfrage mit Bildern, dann Plan)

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

#### GEHÄUSE-BUILD 4 (26.12., „so bauen in einer APK“) – ZUERST LESEN

Bilder 88–93 in `prototypes/midi`, alles gebaut. APK: Actions-Lauf 52020436318 (`0f0b056`); Rückmeldung des Besitzers offen.
- **Eine Höhe:** `split::ONE_U`/`TWO_U`, `places`, `pull_by`, `Split::housed`. Drum-Editor nach Inhalt.
- **Themes:** `src/theme/look.rs` (`Look`, `Skin`, `Palette`, `Tint`, `finished()`), IDs 9, 10, 20–31; die alte Graphite ist jetzt „Graphite Classic“. Neue Installationen starten mit Graphite (9). Lesbarkeit auf hellem Metall: `src/ui/contrast.rs`.
- **Theme-Seite:** `src/ui/main_menu/theme_desk.rs` (Galerie und Editor, Vorschau = echter Mixer). Die Transportleiste bleibt darunter bedienbar und räumt die Seite weg. Klassische Themes: EDIT öffnet den alten Theme creator. Ungespeichertes steht als „(not saved)“ in MY THEMES, bis die App schließt. Löschen eigener Themes gibt es noch nicht.
- **Browser:** `src/ui/modules_browser/deck.rs`. **Mixer:** `mixer/housed.rs`. **Symbole:** `rack/glyph.rs` (Rack, Mixer, Modul-Auswahl).
- **Farben:** jede Auswahl über `gear::swatches`; alte Songs bekommen die nächste matte Farbe (`Tint::of_hue`, `drums::lane_look`).
- **Kleinigkeiten:** Loop-Kerbe sitzt im Clip-Kopf, Doppeltipp setzt Knobs und Fades mit spürbarem Klick zurück, Fade-Griffe ticken an Rasterlinien.
- **Bilder der App:** `target/preview/themes_*.png`, `theme_*_mixer/rack.png`, `browser_*`, `modules_*`.
- **Danach (erst Bilder):** EQ/Comp im Mixer, klarerer Audio-Ablauf; Universal-Osc, Ultimate Sampler (ersetzt Slicer), Sting als MIDI-Effekt; weitere Paletten (Comic); Vibration insgesamt neu bewerten; GENERATE zuletzt.

##### Rückmeldung zu Build 4 (Freitext; noch NICHT gebaut: erst PNG und Plan abstimmen)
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

#### GEHÄUSE-BUILD 3 (26.12.) – Vorgänger, mit der Rückmeldung dazu

Alle zehn Punkte der Liste „FREIGEGEBEN“ (unten bei Build 2) sind gebaut, Bilder 69–80 in `prototypes/midi`. APK: Actions-Lauf 51993990517 (`f006081`); Rückmeldung des Besitzers offen.
- **Tasten:** `gear::raised`, `gear::key_ink`. **Wellen:** `gear::wave_bar`, `WAVE_STEP`. **Parts:** `sections.rs`. **Schließen:** `leaving.rs`.
- **Höhen:** `Slots::home_h` (`views/mod.rs`), Magnet `split.rs` (`MAGNET_U`), Klick `haptics::Kind::Snap`.
- **Mixer:** `mixer/housed.rs` (die alte Ansicht bleibt nur für die Tests), Fader `gear::mix_fader`, Einbau `src/app.rs` (`mixing`). MASTER behält seine Spurfarbe (im Bild 80 war er grau).
- **Tempo:** `TempoEditor::plate` in `tempo.rs`, Platte `sheet::plate`.
- **Browser:** `preset_picker.rs` (`Drawer`, `start_page`, `factory_page`), `modules_browser/look.rs`.
- **Danach (erst Bilder):** EQ/Comp im Mixer, klarerer Audio-Ablauf, Theme-Editor; Universal-Osc, Ultimate Sampler (ersetzt Slicer), Sting als MIDI-Effekt; Vibration insgesamt neu bewerten; GENERATE zuletzt.

##### Rückmeldung zu Build 3 (26.12., Freitext, Rest per Fragen-Panel; noch NICHT gebaut, erst Plan abstimmen)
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

#### GEHÄUSE-BUILD 2 (26.12., „Ja, so bauen“) – Vorgänger, mit der Rückmeldung dazu

Alles aus A und B (Liste im nächsten Abschnitt) ist gebaut. APK: Actions-Lauf 51953841722 (`bc4b6b1`); Rückmeldung des Besitzers offen. Bilder der echten App: `target/preview/app_*.png`, `browser_*`, `menu_settings*`.
- **Metall:** `gear::metal/grain/sheen/joint/front` in `src/ui/widgets/gear.rs`; Farben `theme::MATTE`, `matte_swatch`, `RECORD_MATTE`.
- **Editor-Höhe:** `Split::fit_housed`, `Slots::fit_height` + `page_h`; Öffnen schließt die Klaviatur und klappt den Block zu (`src/app.rs`, `opening`, `fold_blocks`). Ursache des Vollbild-Fehlers: die offene Klaviatur ließ zu wenig Platz.
- **Audio-Editor:** Zeilen FADE und HITS `audio_editor/rows.rs`, Halten-Zoom `fine.rs`; Fade-Kurven `song/fades.rs` (als Form der Hüllkurvenpunkte, Chunk `HDSh` jetzt auch für Audio), Slice-Fades in `clip_edit.rs` (Anhang an `HDWp`), Treffer `slicer::Onsets::clear`.
- **Browser:** Sterne `Settings::favorite_folders`, Startseite `PresetPicker::start_page`, Schubladen `modules_browser/look.rs`. Zurück aus einem Lieblingsordner führt direkt zur Startseite.
- **Settings:** Schränke `settings_tab/pages.rs` (`CABINETS`). **Clip-Griffe:** `clips.rs` (`grips`). **Rack-Namen:** `rack/strip.rs` (`let_go`, `glide`). **Ticks:** `haptics::notch`.

##### Rückmeldung zu Build 2 (26.12., Fragen-Panel; noch NICHT gebaut, erst Plan abstimmen)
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

#### GEHÄUSE-BUILD (26.12., vom Besitzer mit „dann komplett alles so durch bauen“ freigegeben) – Vorgänger, mit der Rückmeldung dazu

**Stand 26.12. nachts:** Code fertig und gepusht (`bb307bf`), lokal alles grün (4911 Tests, Audio- und Integrationstests, Clippy, wasm). **APK hier gebaut und dem Besitzer im Chat geschickt**, weil GitHub weiter „Actions has been disabled for this repository“ meldet, obwohl Actions in den Einstellungen an war. Ursache war der bekannte Fork-Schalter (Abschnitt „Fallstrick“ unten: grüner Knopf auf der Actions-Seite, **nicht** in den Einstellungen); der Besitzer hat ihn am 26.12. gedrückt, Actions-Lauf 51923236863. Die CI (`ci.yml`) lief für diesen Stand noch nicht, sie startet mit dem nächsten Code-Push. Rückmeldung des Besitzers offen.
- **APK ohne GitHub bauen:** Umgebung „honeydew“ (erlaubt `dl.google.com`). Command-line-Tools nach `/opt/android-sdk/cmdline-tools/latest`, dann `sdkmanager 'platform-tools' 'platforms;android-36' 'build-tools;36.0.0' 'ndk;28.0.13004108'`, `cargo install cargo-ndk --version 4.1.2 --locked`, Rust 1.91.0 mit den Targets `aarch64-linux-android` und `armv7-linux-androideabi`, dann `RUSTUP_TOOLCHAIN=1.91.0 ANDROID_HOME=/opt/android-sdk tools/android-dist.sh --base`. Ergebnis: `target/honeydew-android-*-arm-base-debug.apk` (57 MB, gleiche Signatur wie die Actions-Builds). Mit SendUserFile schicken.

###### Rückmeldung zum Gehäuse-Build (26.12., Fragen-Panel; noch NICHT gebaut, erst Plan abstimmen)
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

#### ÜBERGABE Tag 16 (22.12.) – Gruppen + Audio-Inspektor, Stand und was der Besitzer will

**Branch** `claude/elegant-hopper-7ava93`, letzter Code-Commit `3615677` (Build 3a), danach nur Doku. Alles gepusht. **Letzte APK:** Actions-Lauf 50670024702 (Artifact `honeydew-android-debug`; enthält Gruppen 2c + Audio 3a). Tests/Clippy/wasm waren grün; auf dem Handy getestet wurde nur das Folgende (Rückmeldung des Besitzers).

##### Track-Gruppen (Build 2, 2b, 2c) – Rückmeldung
- **Gut / bleibt:** Gruppe = echter Submix-Bus (FX-Kanal, Mitglieder routen ihren Master-Send darauf; `.flm`-Chunk `HDGr`; `src/song/group.rs`), Gruppen-Kopf wie normaler Track, Falten per Tipp auf den kleinen Pfeil (untere rechte Ecke der Icon-Zelle), Vorschau-Balken der Mitglieder bei gefalteter Gruppe, Lang-Drücken-Menü mit Abschnitten und fein unterstrichenen Überschriften, rote Löschen-Einträge.
- **Funktioniert nicht auf dem Handy (Besitzer: „lassen wir erstmal damit“):** Track auf Gruppen-Kopf ziehen und halten (Lade-Ring, 1 s) = beitreten; Mitglied über den Kopf hinaus ablegen = austreten. Im Test (`app/tests/track_menu.rs`) klappt beides; auf dem Gerät nicht. Beitreten geht weiter über das Menü („Add to …“). Nicht weiter anfassen, bis der Besitzer es will.
- **Erledigt (Build 4):** Die „Hidden“-Leiste unter dem `+` ist weg; Unhide nur im Lang-Drücken-Menü.
- **Ungeklärt:** der „komische Button unter dem On/Off“ am Gruppen-Kopf (vermutlich die Mute-Pille jedes Tracks). Besitzer hat nicht geantwortet; nichts geändert.

##### Audio-Inspektor (Build 3a) – vom Besitzer ABGELEHNT (Oberfläche entfernt, siehe Build 4 unten)
Gebaut war: Reiter CLIP/WARP/FADE/SLICE über der Sample-Zeile (`src/ui/sample_row.rs`, `Tab`, neue `Ctl`-Varianten, `RowAction::Tab/Detect/SliceClips/ClearMarks`), nicht-destruktive Fades als Rampen in der Level-Hüllkurve (`src/song/fades.rs`), Onset-Erkennung (`crates/audio/src/slicer.rs::detect`) mit Markern im Audio-Editor (`paint_slice_marks` in `src/ui/audio_editor/mod.rs`, `AudioEditor.marks`), `SLICE TO CLIPS` (`src/app/slicing.rs`, nutzt `clips::slice`), App-Felder `sample_tab`, `slice_sens`. **Urteil des Besitzers: „wirklich nicht gut geworden“.** Gründe: (1) Slicing ist nicht im Audio-Editor selbst wie bei Bitwig; (2) man kann nicht richtig warpen (keine Warp-Marker, keine Modi); (3) das Panel unten hat extrem kleine Slider, schwer bedienbar; (4) insgesamt nicht wie Bitwig („möglichst einfach, aber deep“). Die beiden ersten PNG-Entwürfe (Karten-Inspektor als eigener Bildschirm) hatte er schon vorher als falsch abgelehnt: es muss in den **bestehenden** Audio-Editor (`src/ui/audio_editor/`, Lanes VOL/PAN/SPEED) und die **bestehende** Zeile unter der Transportbar (`sample_row`) eingebettet sein.
- **Entscheidung offen:** den Build-3a-Code entweder zurückbauen (Commit `3615677` revertieren; `git revert`, nie Force-Push) oder als Ausgangsbasis umbauen. Der Besitzer hat „zurück auf den Stand davor“ nicht ausdrücklich gewählt; mit ihm klären.
- **Gewünschtes Konzept (mein Vorschlag, vom Besitzer noch nicht bestätigt):** erst PNG-Entwurf (`src/ui/snapshot.rs`), nicht bauen, bis „so bauen“. (a) Slicing im Audio-Editor: Marker auf der Wellenform, ziehbar/setzbar/löschbar, „zu Clips“ mit Fades pro Slice. (b) Warp-Marker auf dem Lineal, Dehnen pro Segment. (c) Unteres Panel mit großen Bedienelementen (≥ 2 U, große Wertefelder statt winziger Slider, weniger Controls pro Seite).
- **Technische Grenzen (wichtig):** Die Engine kennt pro Audio-Clip nur die Hüllkurven Level/Pan/Speed (Schlüssel ±1/±2/±3, `PointKey::Envelope(k)`), einen einzigen Stretch-Algorithmus (`STR1`, ganzer Clip, gerendert über `sample_cache::StretchJob`) und `pitch_semitones` als f64. **Warp-Modi und Warp-Marker (Dehnen pro Segment) und eine Pitch-Lane brauchen neue Engine-Arbeit** in `crates/audio` (Echtzeit-Thread: nicht allozieren, Test `tests/rt_alloc.rs`). „Gain“ als Lane wurde vom Besitzer abgelehnt (redundant zu Volume); er wünscht stattdessen sinnvolle neue Lanes wie Pitch-Automation.
- **Nicht gebaut:** Pitch-Lane, Warp-Modi, Warp-Marker, Fine (Cent), Slice zu Drum-Pads, Fade-Griffe auf dem Clip, Normalize-Knopf in der Zeile (Normalize gibt es im Region-Menü, `RegionOp::Normalize`).
- Entwürfe liegen als Test `the_audio_inspector_draft_is_written_as_pictures` in `src/ui/snapshot.rs` (Ausgabe `target/preview/draft_audio_*.png`), die Gruppen-Entwürfe in `the_track_group_draft_is_written_as_pictures`.

##### Audio-Editor NEU: WARP und SLICE (Build 4, gebaut 22.12., vom Besitzer mit „So bauen: beides zusammen“ freigegeben; auf dem Handy noch ungetestet)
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

##### BUILD „Alles aus einem Guss“ (24.12., APK von `b4e73a2`: Lauf 51596202066) – wartet auf die Rückmeldung des Besitzers
- Freigegeben mit „los gehts“: alle Module, Rack-Rahmen, Kanalzug, Modul-Köpfe und Drum-Editoren im Studio-Look (`src/ui/widgets/gear.rs`; `Panel.gear` ist jetzt Standard).
- **Höhen (Regel des Besitzers):** nur drei, in `src/panels/mod.rs`: `HALF_BLOCK` 6,5 U, `BLOCK` 13,35 U (passt ganz ins Querformat), `DOUBLE_BLOCK` 27,05 U (Sting, geladener Slicer, Snake groß). Neue Module nehmen eine davon.
- Drums: SAMPLE / GROOVE / VALUES als Reiter unten (`src/ui/step_seq/`, `src/ui/drum_grid/`), Tipp auf den offenen Reiter klappt zu.
- **Rack-Navigator entfernt, verwahrt** in `prototypes/archiv/rack_navigator/` (README erklärt den Wiedereinbau). EXPAND im Slicer entfällt (Wellenform immer hoch).
- Die Tests sind an Höhen und Look angepasst. Bekannter Rest: Fader „Reference“ im Tuner hat wenig Weg.
- Danach offen: Mixer EQ/Comp, Rack-Übersicht per Zwei-Finger-Zoom, Einrast-Plätze im Querformat, Editor klappt zu, wenn der angetippte Track keinen aktuellen Clip hat (`src/app.rs`).

###### Rückmeldung dazu und Plan (24.12., alles grün: 4859 Tests, CI, wasm; neuere APK `7cb4a39`: Lauf 51600631650)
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

##### TESTBUILD „Neuer Sting + Rack zum Einrasten“ (24.12., vom Besitzer mit „So bauen“ freigegeben; auf dem Handy getestet: Notenfeld flüssig, Aufbau genau richtig, Look für ALLE Module, Rack super)
- Offen aus dem Feedback (24.12.): (1) FX-Knobs MIX 1–4 sind unklar (sie sind der Effekt-Anteil der Plätze 1–4, nach dem Effekt benennen); (2) obere Ecken des unteren Sting-Blocks: schwarze Eckchen hinter der Rundung, soll aus einem Guss sein; (3) Rack-Kopfzeile, Modul-Köpfe und Rest des Racks sind noch alt und sollen in den neuen Look; (4) danach alle Module.
- Entscheidungen: Farbe ist Funktion (`theme.rs`, `Accent`, gilt app-weit), Tasten in einer Schiene, Knobs mit Metallrand und Leuchtstrichen, Slider „Riffel“. Zeichen-Bausteine in `src/ui/widgets/gear.rs`; eine Karte bekommt sie mit `Panel::gear()`.
- Sting: `src/panels/fx/sting.rs` (Aufbau), `sting/roll.rs` (Notenfeld: Notenlänge seitlich ziehen, Tonhöhe hoch/runter ziehen, Ausschnitt passt sich an), `sting/pictures.rs` (Bilder). Kein EXPAND mehr (Param bleibt für alte Songs), feste Höhe aus zwei Blöcken.
- Rack im Hochformat: SONG / HALB / VOLL über die Kopfzeile (`rack.rs`: `Sheet`, `settle`, `half_place`; Ort in `Settings::rack_half_open`). Querformat unverändert 20 U rechts.
- Nächste Schritte nach dem Feedback: Drums (SAMPLE/GROOVE/VALUES in Reitern, Entwurf freigegeben), Effekte im gleichen System, Mixer EQ/Comp, kleiner Fehler: Editor klappt zu, wenn der angetippte Track keinen aktuellen Clip hat (`src/app.rs`).

##### AKTUELLER STAND (zuerst lesen): App = alter Stand, DECK getrennt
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

##### DECK (23.12.) – vom Besitzer gelobt („extrem durchdacht"); Optik in Arbeit: `skin_2` (Anthrazit, weiche Kanten) ist die Grundlage, die Themes aus Runde 2 sind abgelehnt; **Build 1 gebaut, aus der App wieder entfernt**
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

##### AUSWAHL DES BESITZERS (23.12., 28 Karten) – noch NICHT bauen, erst kritisch weiterplanen
- **Will ich (10):** Szenen in der Playlist (erster Tipp wählt aus, zweiter spielt ab, synchron zum Loop-Ende), Rack im unteren Panel,
  Macros pro Spur („quasi ein Master-Strip für jeden Track, immer da"; muss klar sein, wo im Signalpfad es ansetzt und welche
  Module betroffen sind), acht Werte an fester Stelle, Motion, Capture, Shape, Spuren aufklappen, Tiefenmesser, Look (**GERÄT** am
  besten, „so wie heute" bleibt daneben).
- **Anders (1):** Eintauchen mit zwei Fingern: Idee gut, kollidiert aber mit dem Zoom der Timeline.
- **Später (5):** Szenen mit Eigenleben, Note-Seite, Punch, XY-Feld, Querformat für zwei Daumen.
- **Nein (12):** Fäden, Arten zuzuhören, Akkord ändern/alles folgt, Familie, Schichten, Orbit, Roll, Harmony, Glide, Build, Starter-Kits, DeX.
- **Sein Fazit:** viele coole Ideen, aber noch nicht überzeugt; der Kern des Problems ist nicht angegangen. Der DAW-Workflow ist gut
  genug; unterwegs ist eine Groovebox besser, um mal eben ein paar Sounds zusammenzuschrauben. Szenen-Ansicht findet er super.

##### DEEP (Eintauchen, Fäden, Familie) und ABSTIMMSEITE – beantwortet, siehe oben
Vierter Entwurf `prototypes/deep`. Das Fragen-Panel war bei so vielen Bildern unpraktisch („jeden Screenshot einzeln vorlegen"),
darum gibt es eine private Seite „Ideen auswählen" (`prototypes/vote`, Artifact-Slug `cfc789a1-c82e-457d-83b7-62852d99c564`): 28 Karten, je Bild
plus Will ich / Später / Anders / Nein und Notiz. Sagt der Besitzer „fertig": Sammlung `answers` mit `db_list` lesen, auswerten, daraus
**einen** gemeinsamen Entwurf zeichnen. Nichts bauen vor „so bauen".

##### PLAY (Spielflächen, CAPTURE, SHAPE, ORBIT, drei Looks) – VORSCHLAG, nichts gebaut
Dritter Entwurf: `prototypes/play` (README dort). Wunsch des Besitzers (23.12.): alle drei Ansätze (GROOVE, SESSION, PLAY) per
großem Fragen-Panel durchgehen und dann zu **einer** Version fusionieren. Antworten hier nachtragen.

##### SESSION (Szenen in der Playlist, Rack im unteren Panel) – VORSCHLAG, nichts gebaut
Nachfolger von GROOVE, auf echten App-Bildschirmen gezeichnet: `prototypes/session` (README dort). Drei Ideen: Szenen statt
Zeit, Rack unten, Spuren aufklappen. Empfehlung: erst Rack unten, dann Szenen. Wartet auf die Auswahl des Besitzers.

##### GROOVE (Groovebox-Startbildschirm) – ABGELEHNT (zu generisch, „App in der App", Spielzeug)
Besitzer (22.12.): Groovebox-Unmittelbarkeit wie Drambo / Groove Rider 2 fehlt, „keine Lust, die App zu benutzen“, toter Punkt; nicht fummelig, hoch/quer, DeX. Vorschlag mit Bildern: `prototypes/groove/README.md`. Empfehlung: vor FLUX und SHARD. Wartet auf Rückmeldung.

##### SHARD (Effectrix + Beat Breaker, neues Modul) – NUR ENTWURF, nichts gebaut
Bilder und Funktionsweise: `prototypes/shard/README.md`. Auf Wunsch des Besitzers jetzt 30 Effekte auf bis zu acht freien Spuren. Nicht bauen, bis er „so bauen“ sagt. Offen: in Stufen bauen; S-Pen-Eingabe (am 30.11. gestrichen) zurück?

##### FLUX („Continua“-Prototyp des Besitzers) – NUR ENTWURF, nichts gebaut
Am 22.12. wieder aufgenommen und auf acht Seiten ausgearbeitet: `prototypes/flux/README.md`. Kern: Quelle antippen, Feld ziehen = modulieren; GENES als Klang-Landkarte. Wartet auf Rückmeldung. Gemeinsame Zeichenteile: `prototypes/kit.js`.

##### Weitere offene Punkte
- Workflow-Cleanup-Build 1 (REV spielt weiter, Pegel in der Icon-Zelle, Haptik am Ruler) ist gebaut (`1101c52`), Rückmeldung des Besitzers dazu steht aus.
- Der Besitzer hat die Original-APKs auf GitHub teils gelöscht: eine neue APK entsteht bei jedem Push auf `claude/**` (Workflow „Android debug APK“); Doku-Commits mit `[skip ci]`.
- Arbeitsregeln wie in `CLAUDE.md`: einfaches Deutsch, ein UI-Thema pro Testbuild, PNG-Vorschau zuerst, erst auf „so bauen“ pushen, Feedback per Fragen-Panel, `cargo test --workspace` braucht ~15 Min (im Hintergrund mit langem Timeout laufen lassen, nicht mit 10-Minuten-Limit).

#### 0. Aktueller Stand (Tag 15, 19.12., Rücksprung `ae807c6`, APK-Lauf 50460018888) und ÜBERGABE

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

#### 1. Worum es geht

Der/die Besitzer:in (keine Programmierkenntnisse, arbeitet **nur auf dem Handy, Android, Hochformat**, spricht Deutsch)
entwickelt diesen Fork von Honeydew (Open-Source-DAW in Rust, Vorbild FL Studio Mobile, GPL-3.0) zur besten DAW für
Android („gibt dort keine vergleichbar gute"). Erster Arbeitsbereich: der **GM Synth**. Wünsche: modernes, touchfreundliches
Layout im Hochformat, grafische reaktive Vorschauen (Filter, Envelopes, LFO, Oszillatoren), frei mappbare Envelopes/LFOs mit
Modulationsanzeige am Knopf, Custom-Wellenformen (später Wavetable), ein Farbsystem im Stil von Bitwig/Massive X (eigene
Umsetzung, übertragbar auf andere Module, später ans Theme anpassbar). Der Grundstil der FL-Mobile-Optik soll nicht
zu weit verloren gehen.

#### 2. Arbeitsweise (Kurzfassung, Details in CLAUDE.md)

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

#### 3. Wichtige Fundstellen (Kurzfassung des Archivs)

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

#### 4. Plan
Der Plan steht jetzt in **`ROADMAP.md`** (Kategorien: UI, neue Module, Klang, Automation und P-Locks, Routing, Import, kleine Tweaks, Projekt, Ideen-Parkplatz). Der alte, ausführliche Plan mit Recherche steht unverändert in `FORK_ARCHIV.md` (Abschnitt „Alter Plan bis 30.11.").

#### 5. Bekannte Einschränkungen

- Die Oszillator-FM-Anzeige ist ein **Schnappschuss** (im Klang sieht jeder A-Zyklus einen anderen Teil von B); PITCH B springt in
  Halbtonstufen (FINE B ist stetig). Starke FM (x16) zeigt stauchende Spitzen – das ist der echte Verlauf.
- Envelope-Anzeige: Zeitachse nur grob proportional; Filter-Envelope (Seite FILTER: ATTACK/DECAY/AMOUNT) hat noch keine Anzeige.
- Ein-/Zwei-Seiten-Wahl ist nicht gespeichert. Push-Benachrichtigungen kamen beim Besitzer nicht an (Einstellung dort).
- Windows/macOS/iOS/Web: Code kompiliert weiter (CI Linux: wasm-Check), wird aber nicht getestet.

# Teil B: Roadmap bis 29.12.

### ROADMAP.md – Plan des Forks, nach Kategorien (Stand 12.12.; Abschnitt 4 und „Erledigt am 12.12.“ aktuell)

Der Besitzer sortiert hier; Claude trägt nach jedem Build nach. Kurzfassung: **was schon da ist**, **was als Nächstes kommt**,
**was später kommt**, und **Ideen ohne Termin** (Parkplatz). Die ausführlichen alten Pläne mit Recherche stehen in
`FORK_ARCHIV.md` (Abschnitt „Alter Plan bis 30.11."). Die Kennungen (A1, B3, C1 …) stammen aus diesem alten Plan. Entschieden am 30.11.: Kategorien passen so; **S-Pen/Stifteingabe ist gestrichen** (nicht auf der Roadmap, nicht im Parkplatz).

Aufwand: **S** klein, **M** mittel, **L** groß.

#### Erledigt am 12.12. (Übersicht)
Arc-Knobs in allen Themes plus „Legacy knobs“, vier neue Themes (Session Gray, Console Blue, Rack Green, Dark), Settings-Kategorien eingeklappt, Haptik in Timeline und Sample-Browser, Doppeltipp auf Navigator-Pille, Automation-Paket (Abschnitt 4).

#### Nächste Schritte (Stand 29.12., nach dem Korrektur-Build)
1. **Korrektur-Build** (neuer Sampler mit FORM, Modulatoren, Wavetable Osc, Panels in Tipp-Reihenfolge): fertig, wartet auf den Handy-Test. **Danach offen:**
   - Effekte je Slice im Audio-Editor, mehr FLIP-Effekte. ZONES im Sampler nur, falls gewünscht (alte Songs damit spielen weiter).
   - Slicer aus dem Menü, sobald der Sampler „wirklich gut geworden ist“.
   - FM auf weitere Ziele.
   - **MOTION, LENGTH als Auswahl**: AUTO, 1/2 Beats, 1/2/4/8 Takte, auch nach der Aufnahme.
2. Preset-Menü im Stil des Sound-Browsers, für alle Module.
3. EQ/Comp im Mixer, Sting als MIDI-Effekt, Continua-Synth, weitere Paletten, eigener Name und eigenes Symbol, GENERATE ganz zuletzt.
Erledigt aus der Liste darunter: Wavetable Osc neu (Teil von „Universal-Osc“), FM über MOD.

#### NACH DER MODERNISIERUNG (Besitzer, 25.12.) – nur gemerkt, erst planen und Bilder, dann bauen
Reihenfolge: Osc, dann Sampler, dann Sting.
1. **Universal-Osc:** der Wavetable Osc wird komplett auf die neue Architektur umgebaut (Höhe, Look). Ein Modul mit umschaltbaren Modi (Wavetable, Granular, später mehr). Erst ein gemeinsames Design festlegen; jeder Modus fügt sich in dieselben Plätze ein, damit das Modul vorhersehbar bleibt. Ersetzt den Einzelplan „Granular Osc“ in Abschnitt A.
2. **Sampler:** großes Sampler-Modul, Vorbild Bitwig 6.1, nach unseren Design-Regeln, tiefe Funktionen, gute Steuerung. **Löst den Slicer ab.** Aus dem Slicer übernehmen: z. B. den Sample-Import. Nicht übernehmen: UI; Slice-Marker und Slice-Ende sind dort nur teilweise gut. Vorher genau absprechen. Alte Songs mit Slicer müssen weiter laden.
3. **Sting als MIDI-Effekt:** Vorbild Sting 2.2 für Ableton, mit Modi usw.

#### Als Nächstes (Stand 26.12.)
Der vierte Gehäuse-Build (eine Öffnungshöhe, zwölf massive Themes mit Theme-Editor, eine Palette, Modul-Symbole, neuer Browser, Mixer mit kleinen Geräten) wartet auf den Handy-Test. Danach, jeweils erst Bilder: EQ/Comp im Mixer, klarerer Audio-Workflow; dann Universal-Osc, Ultimate Sampler (ersetzt Slicer), Sting als MIDI-Effekt; Vibration insgesamt neu bewerten.
**Ganz ans Ende verschoben (Besitzer, 26.12.):** GENERATE im Piano Roll. Der Code (`piano_roll/ideas.rs`, `generate_page.rs`) bleibt verwahrt, wird aber aus der Oberfläche genommen, bis die Grundlagen stimmen.

#### Noch offen aus der Abstimmung (24.12., Artefakt `2f6df103`), Kurzfassung der Antworten
- **1 Drums (ja):** Pads statt Waben, aber Lösung für mehr als 8 Sounds; Step-Raster kaum erkennbar, flach und leblos. **2 Neue-Spur-Menü (ja). 3 Leerer Clip öffnet groß (ja). (1 bis 3 gebaut am 25.12.)**
- **4 Spur im Rack wechseln (Idee ja, Entwurf nein):** bei großen Projekten zu viel Scrollen. **6 Rack:** Kette oben, klare Symbole je Modul, Wet und Volume zugeklappt; Scrollen darf keine Regler verstellen.
- **7 Melodie-Pads (ja):** mit Oktave hoch/runter. **8 Noten schieben (später):** Tasten mit Pfeilen zum Ziehen; Länge folgt dem Raster, ohne Snap stufenlos. **9 KEEP (ja):** auch für Automation, darf keinen Platz fressen. **10 Drum-Reihe füllen (ja):** in das GROOVE-Panel, nicht doppelt.
- **12 Mixer (ja):** unten Kanalzug mit EQ, Analyser (nur aktiv, wenn sichtbar), Sends mit +. Offene Frage: man muss sehen, wo ein Wert versteckt den Klang ändert.
- **16 CONTROL = letzter Regler (ja):** mit KEEP und Modulation zusammendenken, keine fünf ähnlichen Funktionen. Modulation ist uneinheitlich und füllt das Rack.
- **19 Samples als halbe Seite (anders):** auf dem heutigen Browser aufbauen, kein Herz. **21 Ein Stil (ja). 28 Einstellungen (anders):** übersichtlich, kein Funktionsverlust. **31 Querformat:** sehr durchdacht ausarbeiten, ein Modul muss ganz hineinpassen.
- **Später:** 17 Songs als Karten, 18 Projekt-Seite, 20 Undo-Verlauf, 23 Noten mit Namen. **Nein:** 22, 24, 25, 26, 29.

#### DECK (Besitzer, 23.12.) – ruht, Experiment getrennt von der App (siehe `FORK_STATUS.md`)
- [x] **Build 1:** Panel mit acht Reglern, Tastenreihen und 16 Pads, PLAY / STEPS / EDIT, Reglerseiten je Modul, neue Regleroptik, Haptik nach Stärke (gebaut, aus der App wieder entfernt, Commit `e3e09bd`).
- [ ] **Build 2:** P-Locks (Schritt halten, Modulregler drehen), MOD-Geste, fester Kanalzug je Spur.
- [ ] **Build 3:** Modulkarten für das Display, Kette mit Vorhören, Noten leichter auswählen.
- [ ] **Build 4:** Shape, Capture, Motion, Querformat, Skins.

#### A. AKTUELLER PLAN (Besitzer, 4.12.) – Modulares Rack. Alles andere unten ist zurückgestellt.

**Der komplette frühere Plan (Kategorien 0 bis 9 unten) ist ZURÜCKGESTELLT.** Vieles davon ist durch das modulare Rack überholt. Wir sehen ihn uns erst wieder an, wenn dieser Plan durch ist (Track-Stacks, MAP/Routing im GM Synth, Wavetable-Import, Filter-Ausbau u. a. liegen dort). Nichts davon jetzt anfangen.

**Arbeitsweise:** Schritt für Schritt, jedes Modul einzeln abstimmen, **mit so vielen Fragerunden (Fragen-Panel) wie nötig**: welche Funktion und welche UI-Teile aus dem GM Synth wiederverwendet werden. Neue Module sollen klein sein und nur richtig eingebettet werden müssen (das Rack übernimmt Bus, Reihenfolge, Sperrregel). Vor jedem Bau neuer UI gibt es **gemeinsame Bausteine mit festen Namen** (Knob klein/mittel/groß, Slider, Button klein/groß, Dropdown, Anzeige); ohne U, „pro Reihe" oder „Zeile".

**Reihenfolge (Stand 4.12.):**
1. **UI-Standards: ENTFÄLLT (Besitzer, 4.12.).** Entscheidung: gar kein Standard. Jedes neue Modul wird einzeln gestaltet; alte Karten bleiben unverändert. (Die Größentabelle aller Elemente war nicht zielführend: 100 Knob- und 58 Slider-Größen.) `UI_BAUSTEINE.md` und Maßstab-Blatt werden nicht angelegt.
2. **Kleiner Test (Claude, `crates/audio`, kein App-Umbau):** zwei einfache Test-Oszillatoren und der Spuren-Bus: FM Stimme für Stimme, ohne Allokation, plus Worst-Case- und CPU-Vergleich mit dem GM Synth.
3. **Modul „Wavetable Osc" abstimmen** (Fragerunden): welche Funktion und welche UI aus dem GM Synth, danach bauen.
4. **Modul „Mod"** abstimmen und bauen (Ring, FM, Sync, Arp-Schalter).
5. Später: Stimmen-Module (Filter, Hüllkurve, Gain, Waveshaper) und weitere Module nach Bedarf. Nicht alle Teile des GM Synth herauslösen, nur die, die der Besitzer auswählt.

**Modul „Granular Osc" (geplant, Besitzer, 5.12.; nur Planung, erst nach dem Mod).** Kopie des Wavetable Osc, ein Granular-Oszillator, der Samples lädt. Layout, Reglerzahl, Kopfzeilen-Felder und Level-ADSR bleiben. Anzeige: Sample-Wellenform, Positions-/Scan-Marke und aktive Grains. Zuordnung: WT Pos → Position, PHA → Reverse (oder Spray), Warp 1 → Grain Size (5–500 ms), Warp 2 → Spray, Blend → Density, MODE links → Grain-Hüllkurve (Hann/Triangle/Perc/Flat), MODE rechts → Scan-Modus (Free/Freeze/Pitch-Track/Random). Kopfzeile: OCT SEM FIN UNI (Grain-Stimmen) RAN (Tonhöhen-Jitter), dazu Detune, Spread, Pan, Level. Overlays angepasst. Vorgehen: erst PNG Stück für Stück. Offene Punkte: Sample im Song speichern oder nur Pfad, Grain-/Stimmen-Obergrenze (CPU), Zuordnung der Overlays, Modulation der Position sichtbar machen.

**Architektur kurz:**
- **Rack = Synth, Signalfluss nur von oben nach unten, kein freies Routing.** Der GM Synth und alle alten Instrumente und Effekte bleiben unverändert und laufen auf dem alten Weg (der neue Weg schaltet sich nur ein, wenn ein neues Modul im Rack steht; Test mit identischem Audio vor und nach dem Umbau).
- **Modultypen:** (1) `Wavetable Osc` (ein Oszillator, mit Hüllkurve und Lautstärke pro Stimme), (2) `Mod` (Ring, FM, Sync, später mehr), (3) Stimmen-Module (später), (4) normale Effekte (Delay, Reverb, …: arbeiten auf der Mischung, hinter den Oscs), (5) Noten-Effekte (Arp, Snake: wirken wie heute auf die Instrumente darunter), (6) Modulatoren (MSEG: wirken auf jedes Modul, einen Block später, nicht pro Stimme).
- **Routing:** Zwei Oscs ohne Mod werden summiert. `Osc 1 – Mod – Osc 2`: Osc 1 = Modulator (stumm, optional Regler „Modulator-Pegel" am Mod), Osc 2 = Carrier; Ketten von oben nach unten.
- **Zwischen Modulator und Carrier** nur Mod und Stimmen-Module; normale Effekte dort **ausgegraut und überbrückt** (Zustand wird beim Bauen aus der Reihenfolge berechnet, der Ein/Aus-Schalter bleibt unberührt). Keine Zustandszeilen, keine Klammern, keine Effekte pro Stimme.
- **Noten-Effekte am Mod:** Schalter „Arp wirkt auf beide / nur Carrier / nur Modulator". Verschiedene Noten für Modulator und Carrier: alle Modulator-Stimmen werden zu einem Signal gemischt, das jede Carrier-Stimme hört; gleiche Noten: Stimme für Stimme.
- **Technik:** Spuren-Bus pro Kanal (eine Spur je Stimme: Audio, Phase, Vermerke wie Taste, Anschlag, gedrückt), fest angelegt beim Bauen der Engine; ein Thread pro Kanal, keine Locks, keine Allokation im Audio-Thread (`tests/rt_alloc.rs` wird erweitert). Die Engine löst die Reihenfolge beim Bauen in feste Regeln auf (`generators::build`, `process_rack`, `Instrument` bekommt optionale Bus-Methoden). Unison-Kopien einer Stimme werden vor dem Bus zu einem Signal gemischt.
- **CPU:** Man bezahlt nur, was im Rack steht (Schätzung, nicht gemessen: bei gleichem Funktionsumfang 5 bis 20 % mehr als der GM Synth, bei kleinem Rack deutlich weniger). Stimmen- und Unison-Obergrenzen kommen aus dem Worst-Case-Test.
- **Später, nicht jetzt:** „Stimme klingt noch nach" im Bus (kurzes Stimmen-Delay), Stimmen-Varianten von Distortion und Delay, Warp-Modi im Osc. Reverb pro Stimme ist nicht vorgesehen.
- **Paket A verworfen** (Balance, FM/Ring im GM Synth): zwei lokale Commits `2227cd6`, `41ec320` auf dem lokalen Branch `claude/gmsynth-modulation-1796410004`, nicht gepusht. Erkenntnisse für den neuen Osc: Equal-Power-Balance (`cos`/`sin`), FM/Ring ohne direkt hörbaren Modulator, weicher Übergang statt harter Schwelle bei Osc.-Mod.


#### 0. (ZURÜCKGESTELLT, siehe A) Als Nächstes
1. **Neue Sitzung, neues Thema:** der Besitzer nennt es zu Beginn (der Slicer-Umbau ist abgeschlossen, Rücksprung-Punkt `de7327d` in `STAENDE.md`).
2. Danach nach Absprache aus den Kategorien unten. Zurückgestellte Punkte und Slicer-Erweiterungen liegen im Ideen-Parkplatz (Kategorie 9), nicht hier.

#### 1. Oberfläche und Bedienung (UI)
**Offen**
- **Automation direkt in der Zeitleiste** (L, B1/B2): Zeile aufklappen und anzeigen, dann Punkte setzen/ziehen, zeichnen, Auswahl und Zwischenablage; Voraussetzung ist die gemeinsame Zeit- und Wertgeometrie von Playlist und Editor.
- **Marker-Spur mit Text** (S bis M, D2; `Section` gibt es schon).
- **Gestaltung weiter** (M, F): Kartenkopf sparen, Theme-Akzente, VOICES- und FX-Seite im neuen Stil, Ein-/Zwei-Seiten-Wahl speichern, auf andere Module übertragen.
- **MIDI-Controller** (S bis M, D7): erst klären, was fehlt (MIDI-Learn überall, Presets, Pitchbend, USB-OTG, Bluetooth-MIDI).
- **Latch/Touch-Schalter** für die Automationsaufnahme im Transport (S bis M; Kern in `app/auto_record.rs` vorhanden).
- **Track-Stacks (Ordnerspuren)** (L, Idee des Besitzers vom 4.12., noch nicht abgestimmt; Details im nächsten Abschnitt):
  - Eine übergeordnete Spur fasst mehrere Spuren zusammen. Jede Unterspur behält ihr eigenes Channel-Rack. Die Ordnerspur bekommt ebenfalls ein Rack, das nur Audio-Effekte laden kann, keine Instrumente.
  - Das Audio aller Unterspuren läuft automatisch zuerst über das Send-Menü in die Ordnerspur. Der Master-Send der Unterspuren wird automatisch stumm geschaltet, solange sie im Stack liegen.
  - Ordnerspuren bekommen im Spur-Header ein eindeutiges Symbol.
  - **Anlegen:** den ersten Track lang drücken und im Menü „Add Trackstack" wählen. Weitere Tracks werden automatisch aufgenommen, wenn man sie per Drag zwischen zwei Tracks zieht, die schon im Stack sind.
  - **Einklappen:** Prüfen, ob das heutige Einklappen von Tracks nur optisch ist oder auch funktional (Audio, Auswahl).
  - **Ausblenden aufräumen:** Das lange Drücken auf den Header eines Stacks hat schon „Hide tracks", aber keine Funktion zum Wieder-Einblenden, ausgeblendete Tracks sind „verschwunden". Das wird zusammen mit dem Stack konsolidiert (Einblenden ergänzen).
  - **Gesten:** Auf dem Stack-Header schnell nach unten wischen klappt die Tracks aus, schnell nach oben wischen blendet alle aus.
  - Offene Punkte zum Klären, wenn das Thema drankommt: Verschachtelung (Stack in Stack?), Dateiformat (neue Felder, Lesen alter Songs bleibt kompatibel), Mixer-Darstellung, Solo/Mute des Stacks, Automation und Latenzausgleich im Routing.

**Erledigt (auf dem Handy bestätigt oder getestet)**
- Playlist: Navigator-Leiste (Ziehen, Zoom mit zwei Fingern, Ein/Aus im Transport), Loop-Griffe am Clip-Ende (oben wiederholt, unten verlängert; Polymeter), schwebende Clip-Leiste als runde Karte mit größerer Schrift, Insert-Menü als Karte.
- Track-Köpfe: Pan/Level als Knobs, zugeklappt 2 U, aufgeklappt mit Name oben in der bunten Zelle.
- Farbmenü mit drei Paletten (Vivid, Pastel, Earth).
- Editoren auf halber Höhe, Rack-Menüs, Transport mit Sample-Browser-Knopf, Browser blendet sich beim Ziehen aus.
- Haptik: kräftiger Tick bei Fenstern und Play/Stop/Rec, feiner Tick pro angezeigtem Reglerschritt, abschaltbar.
- Themes (Graphite, Bogen-Regler, Modulationsring mit Live-Punkt).

#### 2. Neue Module (Instrumente und Effekte)
**Offen**
- **Wavetable-Filter** (L, Vorbild: *Filtertable* von Kilohertz, neu, ganz oben): ein Effekt, der aus einer **Wavetable einen Filter berechnet** und auf das Audiosignal des Racks anwendet. Wavetables laden und durchmorphen, die gewählte Tabelle wirkt als Filterkurve. Grundlage: die Filter-Basis des GM Synth (mit Zusatztypen und DRIVE), als Panel in den vorhandenen Filter-Effekt eingebaut (`src/panels/fx/filter.rs`, `crates/audio`); Wavetable-Laden und Morphen wie beim GM-Synth-Oszillator (`gm_waveshapes`, Wavetable-Import per WAV).
- **Arpeggiator-Update** (L, C3): eigene Muster pro Schritt (Pitch, Velocity, Länge, Wahrscheinlichkeit), polyrhythmische Spuren.
- **Modulator: mehr LFO-Formen, Grafik, MSEG** (L, A3).
- **EQ mit mehr Bändern und Analyser** (M, D4).
- **Trance Delay aufwerten** (M): 3/16-Timing, moderne Oberfläche.

**Erledigt**
- **Playlist, Transport, Köpfe, Klavierfarben, Drum-Hüllkurve, Snake neu** (25.12., großer Build, wartet auf den Handy-Test).
- **Audio-Editor: WARP und SLICE** (22.12., Build 4, wartet auf den Handy-Test): Warp-Marker mit Lupe, Tighten, Swing, Modi; Slices mit eigenen Reglern, Umsortieren, Dice, To Clips, To Pads; Fade-Griffe; große Felder unter der Transportbar.
- **Slicer-Umbau** (1.12., bestätigt, `de7327d`): Marker von Hand/Raster/Notenwerte, Zoom mit Scrollbalken und FOCUS, ZERO-Einrasten, Slice-Einstellungen live (Gain, Pan, Pitch/Fine, Attack/Decay als S-Kurve, Start/End, Mode, Reverse, NORM), Playheads, Anhören beim Antippen, Drag and Drop bis in den Slicer, neues Sample setzt auf Standard.
- GM Synth mit Wavetable-Oszillatoren (12 Tabellen, POS A/B, 3D-Vorschau), Mod-Matrix, Hüllkurven mit Zeitachse, Filter mit Zusatztypen und DRIVE, Spektrum, LFO-Notenwerte.
- Custom-WAV und Single-Cycle-Import (A2).
- Modulator-Modul (Hüllkurve, LFO, Zufall) mit Zielwahl.

#### 3. Klang
**Offen**
- **Warp-Modi für Wavetables** (M, A1).
- **Mehr Hüllkurven/LFOs im GM Synth** (S bis M, A4; EG/LFO pro Stimme, freie Hz-Rate).
- **Hüllkurven-Punkte mit dem Finger ziehen** (M).
- **Oszillator-Qualität** gegen FL Mobile messen und verbessern (Interpolation, Aliasing) und **Filter „steril"** (Sättigung, Resonanz).

#### 4. Automation (P-Locks sind entfernt, siehe Ideenfriedhof)
**Offen**
- Snake-Map-Knopf und Lane abschalten; der Knob zeigt unter Snake-Modulation keine Bewegung.

**Erledigt**
- Automation-Aufnahme (Touch/Latch/Write, ein Clip je Parameter, Gleiten zurück, Take über mehrere Clips wird ein Clip), gehaltener Regler spielt allein, kein Sprung beim Anfassen, A-Knopf klappt Lanes auf/zu, Combine für Automation-Clips (12.12.).
- Zeichenmodus im Automations-Editor (Punkte/Zeichnen, glatt/Stufen).
- (P-Locks Stufe 1 im Piano Roll: gebaut und wieder entfernt, 10.12.)

**Gestrichen (Besitzer, 12.12.)**
- Automation im MIDI-Clip-Editor ansehen/bearbeiten (Ghost-Noten, Lane-Tabs), Automation am MIDI-Clip befestigen, Kurve direkt in der Timeline bearbeiten, „Automation im Piano Roll zeichnen“.

#### 5. Routing, Rack und Sequencing
**Offen**
- **Rack-Zweige** (L, C1): Instrument plus eigene Effektkette, eigene Note-Quelle je Zweig; Skizze vorher abstimmen.
- **Drum-Sends** (M, C2): Drum-Rack-Sequenzen an Synths per MIDI-Sends.
- **Modulares Rack** (L): steht seit 4.12. als **Aktueller Plan** ganz oben (Abschnitt A).

**Erledigt**
- Drum-Editor: Sample auf ein Pad ziehen, neues Pad durch Ziehen unter die letzte Zeile, Autoscroll am Rand.
- Clip-Schleife frei auf dem Raster (Polymeter in der Playlist).

#### 6. Import, Dateien und Ablegen
**Offen**
- **mp3 im Mehrfachimport** klappt nicht (S bis M).

**Erledigt**
- Ablegen von außen auf Android (Dateimanager im Mehrfenstermodus/DeX), Mehrfach- und Ordner-Import, Browser blendet sich beim Ziehen aus, Importieren im Hintergrund.

#### 7. Kleine Tweaks
- **DEST Off als Menüeintrag** statt Schalter (S bis M; größerer Umbau).
- Name im aufgeklappten Track-Kopf wird bei langen Namen auf 2 U gekürzt: bei Bedarf Schrift/Aufteilung nachbessern.
- Haptik: eigener Tick fürs Einrasten (Raster, Snap), falls gewünscht.

#### 8. Projekt und Veröffentlichung
- Upstream-Änderungen von `daijro/honeydew` gezielt übernehmen (cherry-pick; Repo mit `add_repo` anhängen).
- **Eigene Identität (Besitzer, 27.12.; dran, wenn die Modernisierung komplett durch ist):** sauber vom ursprünglichen Projekt (`daijro/honeydew`) abgrenzen, alles korrekt
  nach GPL-3.0. Eigener Name, eigenes Symbol, eigene Texte und Farben, eigene Android-App-ID (dann eine neue App neben der alten: vorher Songs und Einstellungen
  mitnehmen!), eigener Update-Weg statt des Upstream-Links. Bleiben muss: Lizenz GPL-3.0-or-later, alle Copyright-Hinweise und `THIRD_PARTY_NOTICES.md`, Sound-Credits,
  gut sichtbar „basiert auf Honeydew von daijro“, Hinweis auf eigene Änderungen und Link zum vollständigen Quellcode. Vorher: Namen auf Verwechslung prüfen, keine
  FL-Studio-Bezüge in der Werbung, Vorschläge für Namen und Symbole als Bilder.
  Dabei auch aufräumen: Java-Teil der alten App-Updates (`installApk`, `HoneydewUpdate`, Recht zum Installieren von Apps); die Sound-Bibliothek kommt noch aus den Releases von `daijro/honeydew`.
- Vor einer Veröffentlichung: GPL-Pflichten, Name/Branding prüfen (siehe `CLAUDE.md`), FL-Mobile-Kompatibilität der Songs prüfen.
- Später: **Desktop-/DeX-Modus** (L, E1): Tastenkürzel, Hover, Mausrad, Rechtsklick-Menüs, dichtere Skalierung.

#### 9. Ideen (Parkplatz, keine Zusage und kein Termin)
Hier landen Gedanken, die nicht auf der Roadmap stehen sollen, aber nicht verloren gehen dürfen. Neue Einträge: Datum, ein Satz, Herkunft.
- **Ideenfriedhof: P-Lock-System** (gebaut 27.11. bis 8.12., entfernt 10.12., Besitzerentscheid: „alles ist Automation“). Es hatte drei Schichten: (1) Piano Roll: Lock-Lane mit drei Tabs, Lock-Menü Modul → Parameter, Locks folgen Noten (Kopieren, Verschieben, Teilen), Datenmodell `Lock` im Clip, Chunk `HDLk`, Engine `audio_engine/locks.rs`; (2) Drum-/Step-Sequencer: Lock-Lane mit Tabs, Drum-Hits mit Locks in der Engine; (3) Step-Pads: 4×4-Pad-Panel, Halten eines Steps und Knob drehen, CLEAR, SHIFT, dynamische Lock-Tabs. Fundort des letzten Standes: Commit `54521d8` (Branch `claude/rack-architektur-1796416907`); zurückholen: `git show 54521d8` ansehen oder per `git revert` dieses Rückbaus. Lehre: Der Lock hing am Step/an der Note, Automation hängt an der Zeit; zwei Systeme für dasselbe machten die App unübersichtlich und hielten den Regler beim Halten auf allen Steps hörbar. Die Ideen daraus (Step halten und Regler drehen schreibt Automation, Pad-Panel mit Sample-Namen) können später in die Automation einfließen.
- **Sample-Browser-Umbau** (M bis L, zurückgestellt 1.12., Besitzer denkt noch darüber nach): **Kategorien-Leiste** oben im Theme; **automatischer Index** (neue User-Samples werden selbst eingeordnet; Cache im Nutzerordner, Neu-Einlesen bei Änderungen). Grundlage: `ui/preset_picker.rs`, `ui/views/sample_picker.rs` (`show_browser`), `ui/search_bar.rs` (Suche und Walk), `ui/file_drag.rs`. Dazu die Projekt-Sample-Crate (unten).
- **Clips manuell einfärben** (S, D1, zurückgestellt 1.12.).
- **Snake** (L, MDD Snake aus Ableton als Notiz-Effekt, zurückgestellt 30.11.): Stufe 1 Noten/Gates/Velocities, Stufe 2 „Custom" als Modulation auf Parameter nachfolgender Module. Entwurf: neuer Notiz-Effekt (Id aus Honeydews eigenem Bereich, die Bereichsprüfungen `47..=51` erweitern), Parametertabelle (4 Seiten × 16 Schritte plus Direction, Speed, Steps, Shift, Shape, Fundamental, Scale), Grundlage Arpeggiator (`crates/audio/src/note_effects.rs`, `src/panels/fx/arpeggiator.rs`) und Zielwahl des Modulators (`audio_engine/modulation.rs`). **Später (Besitzer, 11.12.): einzelne Lanes des Snake abschaltbar** (nicht benutzte Lanes deaktivieren, wie bei Redjets und anderen Notiz-Effekten); Ziele des Snake künftig per blinkendem Map-Knopf wählen (wie beim MSEG).
- **Slicer-Erweiterungen** (1.12., aus der Funktionsliste nach dem Umbau, keine Zusage): **Griffe für Fades und Kürzungen** direkt im Wellenform-Fenster ziehen; **Choke-Gruppen** (ein Slice schneidet andere ab); **Filter je Slice** (Tief-/Hochpass, braucht neue DSP); **Marker live setzen** (per Knopf an der Playhead-Stelle, während das Sample läuft); **Einstellungen kopieren/einfügen** (Slice auf Slice oder auf alle); **Loop-Crossfade** im Loop-Modus; **Warp/Tempo-Sync** (Time-Stretch ans Song-Tempo, großer Umbau der Audio-Engine); **Mischen und Umsortieren** der Slices; **Export** als einzelne Samples oder Drum-Kit.
- **Schrittlänge pro Pad im Drum-Sequencer** (Polymeter im Step-Sequencer, 30.11.): wurde gebaut und wieder zurückgebaut (Griff ließ sich nicht ziehen, Bedienung umständlich). Der Weg wäre ein neues, einfacheres Konzept; die Datenfelder und der Engine-Teil waren fertig und getestet (Git-Verlauf, Commit `645b7a7`).
- **Rack-Scrollleiste mit Einrasten** (D5): als Griff gebaut, dann entfernt (schwer zu greifen, verstellte Knobs). Neu denkbar als ruhige Randleiste.
- **Zweiter Finger bedient die Oberfläche, während der erste zieht** (J): geht mit egui nicht allgemein; nur pro Widget möglich (die Transportleiste wurde probiert und entfernt, nicht gewünscht).
- **Level per Halte-Geste im zugeklappten Track-Kopf, Mute-Schalter dort**: probiert, störte das Verschieben der Tracks; entfernt.
- **UI-Idee: Projekt-Sample-Crate** (30.11., Besitzer): ein Symbol am rechten Rand einer Sample-Zeile markiert das Sample; pro Projekt eine Crate (im Song gespeichert, Pfade, fehlende Dateien ausgegraut) mit **Mini-Browser** nur für die markierten Samples, mit Vorhören und Drag and Drop; erreichbar als **dritter Punkt im Insert-Menü einer Audiospur** (neben „New Clip" und „Paste", `ui/insert.rs`), später auch als Reiter im Sample-Browser oder aus dem Slicer. Beachten: die Griffzone der Scroll-Leiste liegt am rechten Rand der Liste; beim ZIP-Export entscheiden, ob Crate-Samples mitgehen. Der Besitzer will zuerst den normalen Browser optimieren.

##### Modul "SHARD" (Entwurf vom 22.12., wartet auf „so bauen“)
Ring-Puffer-Slicer mit Effekt-Rampen pro Slice, Generator und Pattern-Slots. Bilder in `prototypes/shard/`, offene Fragen in `FORK_STATUS.md`.

##### Synth "FLUX" (Entwurf vom 22.12., wartet auf „so bauen“)
Morph-Synth mit Zieh-Modulation, XY-Pads und Klang-Landkarte. Bilder, Funktionsweise und Stufen in `prototypes/flux/README.md`.

##### Modul "Wavetable Osc" – Beschlüsse (Besitzer, 4.12.)
- Klangquelle: **eine Welle mit Position** (wie Serum), keine A/B-Mischung.
- Stimmung: Oktave, Halbton, Feinstimmung; Start-Phase / Key-Sync; **Phase-Random-Knob: ganz heruntergedreht = immer gleiche Phase**.
- Unison: Anzahl + Verstimmung + Stereo (Kopien werden pro Stimme zu einem Signal summiert).
- Oberfläche: Wavetable-Auswahl als Liste, Pegel-Regler im Osc. Orientierung am **Serum-Oszillator** (Screenshot folgt vom Besitzer).
  Wavetable-Anzeige oben links im Modul, größer als bisher (ein Osc weniger auf dem Panel), Bedienelemente darunter und rechts daneben,
  Knob-Größe wie bisher, Rest Schritt für Schritt. Anzeige wie bei Serum: hochauflösend, schräg von oben (3D-Wellenstapel) mit Rahmen.
- Offen: Screenshot abwarten, dann Layout und Anzeige abstimmen; danach bauen.
- **Abgestimmt nach Serum-Screenshot (4.12.):** Kopfzeile (Ein/Aus, Name) + Tabellen-Zeile mit Liste und Pfeilen; OCT/SEM/FIN (ohne CRS);
  Unterleiste mit Phase + RAND; Knobs Unison, Detune, Blend, Pan, Level, WT POS; **2 Warp-Slots wie Serum** mit Modi **Sync, Bend+/-, PWM** (weitere später);
  **3D-Anzeige gleich wie Serum**; **Klang + Oberfläche in einem Build**, kleine Commits, Zwischenstände, nur ein Push am Ende.
- **Stand 5.12.:** Wavetable Osc läuft (Engine, Tests, Karte mit 3D-Anzeige, Tabellen-Menü in der Anzeige, ein Warp-Slot sichtbar, zweiter nur in der Engine).
  Besitzer ist unsicher, ob der neue Weg (modulares Rack) sich lohnt. **Entscheidung (5.12.): Osc mit 1–2 Screenshot-Runden auf guten Stand bringen, dann entscheiden**,
  ob Mod-Modul und Rack-Konzept weiterverfolgt werden oder zurück zum GM Synth. Bis dahin kein Mod-Modul.

##### Nächster Build (abgestimmt 13.12., noch nicht gebaut)
- **Gestrichen (Besitzer):** „Sting-Pattern als Clip speichern“ und Trance-Gate-Presets.
- **Neu:** Gleitende Animationen appweit etwas beschleunigen (kürzere Dauern, einheitlich).
- **Neu:** Scrubber im Sting in der Kanalfarbe (statt fester Akzentfarbe).
- Weiter offen: OTT-Presets prüfen, Projekt-Sample-Crate, Dualfilter-/Wavetable-Visualiser, Branch-Aufräumen, `STAENDE.md` (bewährt: `42ec84a`; Sting/Delay-Build `22002db`, Lauf 49164850275).

##### Sting-Perfektionsbuild (Plan, Feedback Tag 14.12., noch nicht gebaut; weiteres Feedback folgt)
- **Slides schöner:** geschwungene, verjüngte Linie statt eckiger Strecke; Noten laufen sichtbar ineinander über.
- **Modulationspunkt:** der Mod-Ring der LFO-Ziele bekommt den Live-Punkt (der Engine-Wert des LFO geht über die Analyse an die Karte, `Modulation.now`).
- **Expand-Animation app-weit:** Inhalt bleibt während der Höhenanimation sichtbar (`shown` in `ui/rack.rs` blendet ihn bisher aus), Feder mit leichtem Überschwingen (Material-3-expressive-Gefühl), Inhalt wird auf die Kartenhöhe geclippt.
- **FILL:** sichtbar machen (Knopf leuchtet bis zum Fill-Takt, Marker in der Roll) und den Fill hörbarer machen.
- **Automation:** alle Sting-Parameter und alle Scrubber automatisierbar (Scrubber ins Automations-Menü).
- Optional: Ratchet-Reihe unter TIE (selbst wählen, welche Steps ratschen).

##### Sting FX-Umbau (Besitzer, Tag 14, 18.12.) – gebaut im Build nach `d6a3000`
- 4 Plätze für 4 Kategorien (Drive, Resonator, Shift, Space; Stapeln erlaubt): erster Scrubber je Zeile wählt die Kategorie, Reihenfolge = Platzfolge. Eigener FX-LFO (17 Ziele, alle FX-Knobs), SOUND-LFO mit WAVE als Ziel. Drive: LP/HP als zwei Knobs (je 0 % außen). **Creative wurde auf Wunsch des Besitzers (Tag 14) wieder entfernt** (klang schlecht); der Code ist vollständig entfernt. Eingeklappt (EXPAND aus) sind SOUND und FX so niedrig wie SEQ und zeigen nur Makro-Knobs.
- **Danach (übernächster Build): Track-Gruppen wie in Logic Pro** (Entwurf als PNG schon abgesprochen): Gruppen-Kopfzeile mit Name, Einklapp-Pfeil und Submix-Regler; Tracks einer Gruppe stehen immer zusammen (Klammer in der Gruppenfarbe); Track zwischen zwei Gruppen-Tracks ziehen = in die Gruppe; Lang-Drücken → „Zur Gruppe hinzufügen“ (Track rutscht an die Gruppe). **Lang-Drücken-Menü aufräumen** (Abschnitte Track / Gruppe / Channel / Ansicht, Löschen rot und unten im Abschnitt) und **„Ausgeblendete anzeigen“** ergänzen (heute gibt es „Hide track“, aber keinen Weg alle zurückzuholen; `src/ui/track_menu.rs`).
- **Ideen-Parkplatz (eingefroren):** Crossfader/Morph A↔B im Sting (LOG-A/LOG-B-Fader, bei diskreten Parametern Doppel-Render mit Überblendung), Sound pro Pattern, weitere SEQ-Tricks, Granular-Oszillator, Wobble-Erweiterungen. **Verworfen (Besitzer):** WAVE-Sweet-Spots, Änderungen an der Resonanz.
- **Weitere Creative-Ideen (noch nicht gebaut):** Freeze, Tape-Stop, Reverse-Hall, Shimmer, Octaver, Tilt-EQ, Stereobreite, Auto-Pan.


# Teil C: Gestaltungsregeln bis 29.12.

### Gestaltungsregeln (Maßstab: der Drum-Editor)

Vor jedem neuen Bild und jeder UI-Änderung lesen. Der Besitzer nennt den Drum-Editor „so gut gelungen“; alles andere sieht aus wie er.
(Stand 26.12., vierte Runde: Bilder `prototypes/midi/` 88–93, vom Besitzer freigegeben und gebaut. „**Gehäuse-Theme**“ nennt der Besitzer dieses Design; sagt er das zu einem Bildschirm, wirkt der wie ein Fremdkörper und muss angepasst werden.)

#### Bauteile
1. **Platte:** graues, mattes Metall, von Rand zu Rand, leicht gerundete Ecken. Jede Leiste ist eine Platte. Nichts schwebt frei darüber. **Überall dasselbe Metall** mit feiner Körnung und Licht von oben; zwei Platten trennt nur eine dünne dunkle Fuge mit heller Unterkante (`gear::metal`, `gear::joint`).
2. **Mulde:** dunkle, flache Vertiefung in der Platte. **Jede Taste sitzt in einer Mulde**, zusammengehörige Tasten teilen sich eine.
3. **Taste:** in Ruhe nur Schrift oder Symbol in der Mulde. **Nur was an oder gewählt ist, ist erhaben: eine hellere Metallkappe, deren Schrift oder Symbol von hinten in der Spur- oder Zustandsfarbe leuchtet** (`gear::raised`, `gear::key_ink`). **Kein Strich, kein Streifen, kein Schein drumherum.** Einzige Ausnahme: PLAY ist immer erhaben, sein Dreieck ist grün, ohne Schein. So schreit nicht alles gleich laut.
4. **Anzeige:** dunkles Feld für alles, was man sieht statt drückt (Lineal, Loop, Parts, Wellenform, Raster). Ohne Lichtverlauf, durch eine dunkle Fuge vom Raster getrennt. **Wellenformen** sind feine Balken in **einer** Farbe und **einer** Helligkeit, mit echtem Ausschlag nach oben und unten (`gear::wave_bar`). Unterschiede zeigt nur die Form.
5. **Knob:** Metallrand, Striche außen leuchten, Name oben, Wert unten.
6. **Farbe** nur für Werte, Licht und Spurfarbe. **Eine Palette mit 16 Farben für die ganze App** (`theme::Tint`): Spuren, Clips, Parts, Mixer, Module, jede Farbauswahl. Drums haben zusätzlich helle und dunkle Töne davon. Nie feste Farben in den Code schreiben: `gear::tint(cx, …)` oder `gear::hue(…)`, Auswahl immer mit `gear::swatches`. Das Theme bestimmt, in welcher Palette alles steht (MATT, WARM, COOL, SOFT, DEEP, NEON), **nie zwei gemischt**. Normal ist MATT: kein Pastell, kein Neon, kein tiefes Schwarz, keine harten Kanten.
7. **Schrift:** Großbuchstaben für Tasten, nie überlappend. Name der Sache rechts auf der Platte in Spurfarbe.
8. **Feste Plätze** (Muskelgedächtnis): gleiche Aufgabe, gleiche Stelle in jedem Editor. Keine zweite Leiste, die von selbst aufklappt. Keine Funktion verlieren.

9. **Transportleiste bleibt fest unten.** Nur Spielflächen (Klaviatur, Pads) liegen darunter und schieben sie hoch. Editoren, Mixer, Rack und Browser setzen oben auf ihr auf.
10. **Rahmen:** Jeder Editor und das Rack haben einen dünnen, massiven Metallrahmen mit runden oberen Ecken und Lichtkante, unten schließt er bündig an die Transportleiste an. Nicht dick, nicht klobig. Der Rahmen oben ist zugleich der Griff zum Ziehen. **Rahmen und Block (auch zugeklappt) sind ein Stück Metall ohne Naht**; Loop, Lineal und Raster liegen darin wie in einem Fenster.
11. **Loop ist immer gelb** (Band, Griffe und das Wort LOOP), in jedem Bildschirm. An beiden Enden sitzt ein kleiner Griff mit Rillen, breit genug für den Finger; die Trefferfläche ist größer als das Bild.

12. **Schrank und Schublade:** Listen aus Ordnern oder Einstellungen stehen als Front in der Platte (`gear::front`), Zeilen durch Fugen getrennt, Symbole in einer kleinen Mulde. Die Startseite des Browsers hat drei Schubladen nebeneinander (FACTORY, MY SAMPLES, RECORDINGS), darunter die Favoriten als Zeilen. Dunkel ist eine Liste nur hinter der Wellenform, nicht als Ganzes. **Der Player steht fest am unteren Rand** als eigene Platte mit runder Kante und dezentem Schatten; die Liste ruht immer auf ganzen Zeilen.
13. **Griffe** sind Teil des Rahmens: am Clip zwei kaum sichtbare Verdickungen, Wiederholen als kleine Taste im Titel. In den Zeilen FADE und HITS sitzen Metallgriffe. Die Fingerfläche ist immer viel größer als das Bild.
14. **Genau arbeiten:** Griff 0,6 s still halten zoomt weich heran, kurz (0,3 s) nach dem Loslassen geht es zurück. Keine Lupe, kein schwebendes Fenster.
15. **Eine Höhe:** Alles öffnet genau **ein Modul hoch** (`split::ONE_U`, 15,85 U): Rack, Editoren, Mixer, Browser. Nur der Drum-Editor öffnet so hoch wie seine Spuren. Die Klaviatur macht dafür Platz, ein aufgeklappter Block schiebt den Editor nach oben. Zwei Module (`TWO_U`, 29,55 U) und ganz sind nur leichte Einrastpunkte beim Höherziehen (`split::places`, `pull_by`), nie die Höhe beim Öffnen. **Beim Kleinerziehen wird nur Liste oder Raster kürzer**, Player und Leisten bleiben unten stehen, nichts schiebt sich übereinander.
16. **Parts** sind mattes Beschriftungsband mit dunkler Schrift; der Name bleibt am linken Rand stehen, solange der Part im Bild ist.
17. **Schließen:** Jedes Fenster sinkt **als ein Stück** hinter die Transportleiste (`Split::housed`, `src/ui/leaving.rs`), nichts verschwindet auf den letzten Millimetern.
18. **Lichteffekte sparsam:** Nur was es an echter Hardware gibt. Lieber keiner als ein unechter.
19. **Mixer** steht im selben Gehäuse wie die Editoren: halb offen über dem Song, ganz hochgezogen zeigt er zusätzlich die Rack-Module. MASTER steht links fest.
20. **Kleine Menüs** (Tempo) sind Platten, die hinter der Transportleiste hochkommen; der Song wird dabei nicht abgedunkelt.
21. **Symbole:** Jedes Modul hat ein eigenes Symbol in der Farbe seiner Art (`rack/glyph.rs`): Rack, Mixer, Modul-Auswahl. Modul aus = Symbol grau.
22. **Menüs (Build 5):** Alles, was von unten kommt, ist eine Metallplatte mit feinem Rahmen und dunklem Griffschlitz in der Mitte. Tasten sind Metallkappen in einer dunklen Mulde (`gear::seated` in `gear::glass`), leere Plätze schließt eine Blindplatte; Gewähltes leuchtet und hat ein Lämpchen (`gear::lamp`). Kleine Menüs am Clip oder an Noten sind dieselbe Bauart im Kleinen (`gear::pod`). **Löschtasten haben überall rote Schrift** (`PopupItem::red`, `sheet::deletes`). Der gewählte Clip hat einen Metallrahmen direkt an seiner Kante (`gear::rim`).
23. **Pegel** sind überall kleine Lampen (`gear::lamps`), Fader haben überall die Metallkappe des Mixers, auch quer im Spurkopf.
24. **Arbeitsfläche im Gehäuse:** Der Rahmen läuft rundherum und geht oben in den Kopf über (`housing::field`), keine Fuge, die im Metall endet.
22. **Themes:** Massive Themes bestehen aus einem `theme::look::Look` (Metall, Glas, Licht, Kappen, Kanten, Palette). Alles wird über `gear` gezeichnet, dann passt es in jedem Theme. Auf Metall schreiben mit `gear::engraved`, im Glas mit `gear::ink`. Auf hellem Metall dreht `src/ui/contrast.rs` Schrift und Zeichen selbst ins Dunkle. Neue Bildschirme immer in einem dunklen **und** einem hellen Theme ansehen (Graphite, Silver Deck).
23. **Kein Schatten an Scrollkanten:** Was scrollt, fährt sauber unter eine Gehäusekante.

- **Tasten, die etwas auslösen** (SAVE, DELETE, EDIT …): immer eine Metallkappe in einer dunklen Mulde (`settings_tab::text_key`), mehrere nebeneinander teilen sich eine Mulde (`key_row`). Nie nur ein Umriss, nie nur ein Wort im Glas; flache Wörter im Glas gibt es nur bei Umschaltern, von denen eine Kappe leuchtet.
- **Schriften:** vier zur Wahl (`src/fonts.rs`), modern und technisch, keine Serifen. Neue Schriften müssen so breit laufen wie die erste, sonst passen Beschriftungen nicht (Test in `fonts.rs`).
- **Farbe eines Sample-Typs:** überall dieselbe (`modules_browser::tag_color`): Liste, Player, Blatt „Sample type“, neue Spur.

- **Reihen über einer Timeline (Build 8):** PARTS und LOOP sind Rinnen in einer durchgehenden Metallplatte (`gear::milled_row`), ihre Namen darauf gedruckt, kein eigenes Feld, das wie eine Taste aussieht. Der Playhead endet oben in einem schmalen Metallgriff (`timeline::paint_grip`).
- **Automation:** Punkte nur im Editor, als flache Metallscheiben (`gear::grip`), gewählt in Spurfarbe; Linien fein, darunter feine Balken. Die Skala links ist dunkel, ihre Striche stehen auf einer Metallkante.
- **Gruppen:** Das Metall des Gruppenkopfs läuft als Rahmen neben und unter den Spuren der Gruppe weiter, mit einer feinen Linie in Gruppenfarbe. Kein zweiter Farbbalken.
- **Wiederholtes** (Spurlänge, Loop im Drum-Raster) liegt versenkt und dunkler, das Ende markiert ein Metallpfosten.
- **Plattenkanten**, unter die etwas fährt oder auf die etwas folgt: `gear::shelf`.

#### Tasten an und aus, MOD-Leiste (Besitzer, 28.12., gilt vor Regel 3)

- **Aus = Metallkappe, an = dunkle Mulde mit farbiger Schrift** (`Keys::Inverted`, Standard). Die anderen Arten stehen im Theme-Editor. Immer über `gear::key_cap` + `gear::key_ink` zeichnen, nie selbst.
- **MOD-Leiste** (`ui/mod_bar.rs`): eine Platte zwischen Rack und Transport. Jede Quelle ist eine Taste mit kleinem Fenster. Zettel stehen auf der Leiste. Jede Quellenart hat ihre feste Farbe (`mod_bar::color`), auch am Ring des Knobs.

#### Aufbau von oben nach unten
Kopfplatte → Parts (schmal) → Loop (schmal) → Lineal (schmal) → Raster → Editor (wenn offen) → Transportplatte → Klaviatur oder Pads (wenn offen).
Editor: Loop → Lineal → Raster → Block (Reiterzeile, Knobs, eine Tastenreihe).

#### Plätze
| Wo | Was |
|---|---|
| Kopfplatte links | Magnet mit Rasterwert (Tipp = an/aus, Halten = Wert), + TRACK |
| Kopfplatte Mitte | BPM (Tipp = Tempo-Menü) und Songname in einer Anzeige |
| Kopfplatte rechts | AUTO, MAP, KEYS (Tipp = Klaviatur zeigen/verstecken, Halten = Einstellungen; ersetzt HIDE), Menü |
| Transportplatte | MIXER SAMPLES SONG EDITOR RACK, REWIND PLAY REC, UNDO REDO |
| Editor, links neben Loop und Lineal | Magnet mit Rasterwert des Clips |
| Reiterzeile des Blocks, rechts | Name (im Audio-Editor MODE), Clip allein anhören (**S**), Editor schließen |
| Rack-Kopf (Teil des Rahmens, oben) | Modulnamen und + in einer Mulde, Spurname mittig zwischen den Mulden, Menü, Schließen; Module darunter im Fenster mit schmaler Fuge |
| Block, Reiter | 1 Klang, 2 Timing, 3 Einzelheiten |
| Block, Knobs | Lautstärke, Pan, Pitch, Länge/Tempo, Shift, Hold/Human (Audio: Fades in der Zeile FADE unter dem Lineal, Marker in der Zeile HITS) |

#### Felder, die eine Liste öffnen (Besitzer, 27.12.)

Überall gleich: `gear::trough` (dunkle Mulde, nach innen eingelassen, siehe unten) und rechts `gear::list_sign` (drei Striche in Spurfarbe) statt eines Pfeils. Felder, die beim Tippen nur weiterschalten, bleiben Tasten ohne Zeichen. In Modulen zeichnet das `widgets/pick.rs` (`pick::pick`): kleiner Name oben, Wahl darunter, Zeichen rechts.

#### Bilder im Modul (Besitzer, 29.12.)

- Ein Modul ist **genau ein Block hoch** (`panels::BLOCK`), auch die Modulatorfenster. Mehr Inhalt = Reiter, nie mehr Höhe.
- Die Wirkung eines Knobs zeigt sich **im Klang oder direkt an der Wellenform**. Kein Vorschaufenster, kein erfundenes Bild. Ausnahme, wo es wirklich nützt (Envelope): dann **exakt maßstäblich**.
- Samples als Balken, Körner als leuchtende Balken in der Welle, Wavetables als Linien-Landschaft (Balken dort verworfen).

#### Kanten: Fenster und Mulden nach innen, gewählte Tasten nach außen (Besitzer, 27.12.)

- Jedes Fenster und jede Mulde ist **in die Platte eingelassen, nie aufgesetzt**: das Metall fällt zur Mulde hin ab, oben im Schatten, unten ein Hauch Licht, im Ton des Moduls oder Themes. Alles läuft über `gear::glass` und `gear::trough`; ein Fenster mit eigenem Hintergrund nimmt `gear::sunk_hole` und `gear::sunk_rim`.
- Die Stärke ist fest (Tiefe 3) und bei kleinen Mulden etwas geringer. Sehr schmale Streifen (Pegellampen) haben keine Kante.
- Die Fenster des Gehäuses (Rack, Editoren, Mixer, Browser) haben dieselbe Innenkante (`gear::well`).
- Die gewählte Taste (`gear::raised`) **sitzt leicht vertieft in ihrer Mulde**: ringsum eine dunkle Fuge, oben der Schatten der Muldenkante, nie weit herausstehend. Bei `SOFT` gerundet, bei `DOUBLE` mit einer einzelnen gefrästen Schräge, nie doppelt.
- Auch Pegellampen und schmale Schlitze sind weich eingelassen.
- **Knobs und Slider** (Theme-Editor, je drei Varianten, einzeln wählbar): Knob `SMOOTH/SEATED/KNURLED`, Lichter um den Knob `FINE LINES/LIGHT RING/SEGMENTS`, Slider-Kopf `SCOOPED/RIBBED/BEVELLED`, Slider-Bahn `FINE LINES/LIGHT BAR/SEGMENTS`. Voreinstellung: glatt, feine Striche, Griffmulde. Alle Varianten bleiben im selben Platz (Lichter höchstens 0,5 des Durchmessers), damit nie etwas überlappt. Licht auf hellem Metall leuchtet immer aus einem dunklen Schlitz. Keine Leuchtpunkte, kein Kopf mit Lichtfenster, keine dicken Striche.
- **Die Vorschau im Theme-Editor zeigt alles, was man dort ändern kann** (`theme_picture.rs`): Neues im Editor dort ergänzen.
- **Rundungen sind immer glatt**, nie kantig oder stufig: Flächen nur über `gear::slab` zeichnen, das über den letzten Pixel weich ausläuft.
- Im Theme-Editor wählbar (`RIM OF WINDOWS AND KEYS`): `SOFT` weich eingedrückt oder `DOUBLE` mit einer Stufe. In engen Reihen dürfen sich die Stufen nie berühren.

# Teil D: Älteres Archiv

### FORK_ARCHIV.md – Erledigtes und Überholtes (Honeydew-Fork)

Verlauf der ersten vier Tage, aus `FORK_STATUS.md` ausgelagert, damit diese Datei kurz bleibt. **Nur bei Bedarf lesen**
(zum Beispiel wenn man wissen will, warum etwas so gebaut wurde). Alles hier ist erledigt oder durch spätere Entscheidungen
überholt; maßgeblich sind `CLAUDE.md`, `FORK_STATUS.md` und der Code. Zeitangaben wie „lokal, noch nicht gebaut" in den
Überschriften sind historisch: **alles in diesem Archiv ist gebaut** (bis Commit `748ffc6`).

#### 3. Erledigt (alles im GM Synth, auf dem Handy getestet, soweit nicht anders vermerkt)

- **Zusatzfilter EXTRA** (Off/BP/Notch/Comb) – `crates/audio/src/gmsynth.rs` (`FILTER_EXTRA` 16300, `ladder`, `CombLines`).
- **FM RANGE** x1/x4/x8/x16 (`FM_RANGE` 32100, x1 = Original) – der Besitzer bestätigt: bringt hörbar etwas (Serum-artig körniger).
  Das „FM" des GM Synth ist Phasenmodulation (A bei φ_A + (B+1)·m·scale gelesen).
- **Speicherung kompatibel:** Zusatzeinstellungen im CSTM-Blob **hinter** den ersten 20 Bytes, nur wenn benutzt (`panels/cstm.rs`
  `GMSYNTH`, `grow()`); Songs ohne sie bleiben byte-gleich. *Ungeprüft:* ob FL Studio Mobile Songs mit eingeschaltetem
  EXTRA/FM RANGE fehlerfrei öffnet.
- **Zwei Tab-Leisten / zwei Seiten gleichzeitig** im Hochformat (`PartKind::Pager`, `build::pager`,
  `PanelState::{tab, tab2, dual_tabs, pick_tab}`, untere Leiste = Control-ID `LOWER_TABS` 1, Karte 18 U `GMSYNTH_PORTRAIT`,
  eine Seite 11 U `GMSYNTH_SINGLE`, Umschalter „One page"/„Two pages" im ≡-Menü der Karte, **nur pro Sitzung**, nicht gespeichert).
  Tab-Reihenfolge: **LEVEL, OSC, MOD, FILTER, EG, LFO, VOICES, FX** (Seitenindex 0..7).
- **Tabs auch mit zweitem Finger** (während eine Taste gehalten wird): `widgets/list.rs` `item_list_index` (Muster Issue #68).
- **Alle Slider im GM Synth sind Knobs.** Kompakte Menüs (`Leaf::compact`, `paint_compact` in `widgets/spinner.rs`: einzeilig,
  sonst Beschriftung über dem Wert, nie überlappend), `text_toggle` für KBD/VEL/MONO/AUTO, Menüs/Schalter in einer **Spalte am
  rechten Rand** (`with_side`), Knobs unten, Anzeigen oben (`picture`, `knobs`, `page`, `line` in `gm_synth.rs`).
- **Oszillator-Anzeigen** (OSC-Seite, A und B nebeneinander): Auswahlfeld per Tippen auf die Anzeige (`widgets::tap_picker`,
  Spinner mit `.draw`), ganzer Zyklus mit seitlichem Rand, pixelfein, A zeigt Ring/FM/Sync-Modulation (`curve_a`, B um die
  Mitte des A-Zyklus gelesen), B mit PHASE B, BALANCE als Deckkraft/Vorzeichen.
- **Filter-Anzeige** (FILTER-Seite): Frequenzgang log 20 Hz–20 kHz, −30…+24 dB, Cutoff-Linie und Resonanz-Ring, **Ziehen setzt
  CUTOFF (x) und RES (y)** (`gmsynth::filter_response`, per Zeitbereichstest gegen den echten Filter geprüft, auch mit Resonanz).
- **Envelope-Anzeigen** auf LEVEL, EG, MOD (`gmsynth::envelope_preview`: echte Exponentialkurven stufenweise, Breite je Stufe
  logarithmisch nach Zeit, echte Zeiten als Beschriftung, gegen die echte `Envelope` geprüft) und **LFO-Anzeige** (`lfo_preview`),
  nur Anzeigen. *Letzter Test steht aus:* bewegt sich die Envelope-Anzeige sichtbar mit den Knöpfen (war einmal zu starr).
- **Dunkle Popup-Menüs** (`ui/popup.rs`: `menuFill`-Panel, Labels `label_ink`, aktueller Eintrag `background`-Balken).
- **Farbsystem v1** (`theme::Accent`, `Ink::Accent`, `build::tint`): Osc gelb, Mod orange, Filter cyan, Level blau, Envelope grün,
  LFO violett, FX magenta; VOICES Kanalfarbe. Färbt Knob-Bogen/-Zahl, Menüwerte, Kurven. Kontrasttest. *Meinung des Besitzers steht aus.*
- Infrastruktur: Android-Debug-Workflow (`android-debug.yml`, mit optionalem `ref`), Windows/macOS-CI nur manuell, GPL-Merkzettel,
  Fork öffentlich, Commits als „Claude" ohne E-Mail, Link zur Sitzung in den Commit-Texten (Besitzer ok damit).

#### 3b. Gebaut (Tag 2): Spektrum, bewegter Filter, LFO-Notenwerte (in APK `92b3eb3`)

- Kleine Korrekturen aus dem Feedback zur APK `3587d86`: (1) Envelope-Anzeige: eine Stufe mit der Zeit 0 ist jetzt senkrecht
  (`env_weight` ab 0, feste Gesamtbreite, danach flache Linie), Breite folgt der Zeit; (2) OSC-Anzeige: bei langsamem B öffnet
  sich das Fenster auf bis zu 4 Zyklen von A (`curve_a`, `MAX_A_CYCLES`), weil ein tiefer Modulator über viele Zyklen läuft
  (Ursache für „kaum Einfluss": ein Zyklus sah fast unmoduliert aus); (3) LFO-Seitenspalte: Menüs oben, AMOUNT-Knopf unten.
- **Punkt A erledigt:** `Instrument::analysis()`, `InstrumentModule::analysis`, `audio_engine/mod.rs` `analysis()` liefert für
  Instrumente; `crates/audio/src/spectrum.rs` (`SpectrumProbe`, FFT 4096, 64 Bänder, allokationsfrei); GM Synth meldet
  `LIVE_LFO`, `LIVE_PHASE`, Spektrum (`LIVE_BANDS`); Filter-Anzeige zeichnet das Spektrum hinter der Antwortkurve, LFO-Anzeige
  einen laufenden Punkt (`panels::live_analysis`, sichtbar `pub(crate)`).
- **Punkt B erledigt:** LFO-Modi (`LFO_MODE` 65100: Shape/S&H/Note, `LFO_LOW` 65200, `LFO_HIGH` 65300) im CSTM-Blob ab Byte 28
  (`grow()` füllt Lücken mit Standardwerten), Engine in `gmsynth.rs` (globaler LFO: S&H neuer Wert bei jedem Zyklus, Note neuer
  Wert bei jeder Note), LFO-Seite mit MODE-Menü und LOW/HIGH-Knöpfen (nur bei Zufallsmodi sichtbar), Anzeige mit Band und Stufen.
  *Noch nicht gebaut:* Sync-Modi über das vorhandene tempo-synchrone RATE hinaus (freie Hz-Rate), LFO pro Stimme.

#### 3c. Feedback zur APK `a053c5b` und Umsetzung (erledigt, in APK `92b3eb3`)

- LFO-Seite: AMOUNT-Knopf winzig -> AMOUNT steht jetzt in der Knopfreihe unten (mit KEY, LOW, HIGH), die Seitenspalte hat 5 Menüs
  (MODE, SHAPE, DEST, RATE, SYNC) bei ~1.1 U Höhe (Abstand der Seitenspalte 0.06 U).
- Spektrum feiner und reaktiver: `spectrum.rs` FFT 2048, Hop 512, 96 Bänder, schnellere Glättung, schmale Bänder interpoliert;
  Anzeige als einzelne Balken mit hellerer Kappe (`filter_display`), Neuzeichnen alle 16 ms (`live_analysis_fast`).
- Filter bewegt sich mit der Modulation: `LIVE_CUTOFF` (mittlerer echter Cutoff der klingenden Stimmen inkl. Envelope, LFO,
  KBD), zweite, hellere Kurve und Linie in der Anzeige; die Kurve des Knopfwerts bleibt als Referenz.
- Envelope-Beschriftung überlappte bei kurzen Zeiten -> eine Zeile „A … D … S …% R …".
- LFO-Rate: neues Menü SYNC (`LFO_SYNC` 65400: Orig., 1/32, 1/16T, 1/16, 1/8T, 1/16., 1/8, 1/4T, 1/8., 1/4, 1/2, 1 Bar, 2/4/8 Bars;
  `Orig.` = das bisherige RATE-Menü, dessen Stufen in Viertelschlägen beschriftet waren: „1/4" = ein Viertelschlag = 1/16)
  und Schalter KEY (`LFO_KEYSYNC` 65500: jede Note startet den LFO-Zyklus neu, auch beim laufenden Song). CSTM-Felder ab Byte 40/44.

> Regel seit Tag 3: Pushen und Bauen ist erlaubt. Nach Feedback einmal den Plan abstimmen, dann bis zur APK durchziehen.

#### 3d. Mod-Matrix (Tag 3, erledigt, in APK `9115dd9`)

- Engine (`crates/audio/src/gmsynth.rs`): 4 freie Routen (Quelle LFO oder EG, Ziel aus 17 weichen Reglern, Betrag
  bipolar, Mitte = 0). Die Routen wirken auf eine Kopie der Parameter pro 32-Sample-Block (keine Speicher-Allokation,
  kaum CPU). Der EG liefert den Wert der neuesten klingenden Stimme. Die alten Einzelziele (`LFO Dest`, `EG Dest`) bleiben.
- Datei: 12 neue CSTM-Felder ab Byte 48 (`MOD_BASE` 66000), nur geschrieben, wenn benutzt (alte Songs unverändert).
- Oberfläche: neue Seite MATRIX (nach LFO) mit 4 Zeilen FROM / TO / AMOUNT. Prototyp.
- Schritt 2 (gebaut, Tests grün): Modulationsring am Regler (Bogen in LFO-/EG-Farbe vom Reglerwert um den Betrag,
  `widgets/knob.rs`), Inspektor per Langdruck → "Modulate…" (`src/panels/modulation.rs`: Quelle Off/LFO/EG, Betrag
  bipolar, Fertig), und DRIVE-Regler auf der FILTER-Seite (CSTM `FILTER DRIVE`, Byte 96, Einstellung 16400; Verstärkung
  vor dem Filter, Ausgang gibt die Wurzel zurück). Der Ring zeigt die Reichweite, bewegt sich noch nicht live mit der
  Modulation (Live-Punkt wäre der nächste Schritt).
- Noch offen: Live-Punkt am Ring, EG-Quelle pro Stimme, mehr Quellen/Ziele, Charakter-Modi des Filters, P-Locks.

#### 3e. Parameter-Locks, Stufe 1 (gebaut, Tests grün)

- Modell: `Lock { tick, key, target, value }` je Noten-Clip (`ClipFileState.locks`), Datei: Honeydew-Chunk `HDLk`
  (20-Byte-Einträge), nur geschrieben wenn benutzt; FL Studio Mobile überspringt ihn. Kollaborations-Liste kennt das Feld.
- Wiedergabe (`src/audio_engine/locks.rs`): je gelockter Note zwei geplante Parameter-Schreibungen: Wert beim Notenstart,
  gespeicherter Reglerwert beim Notenende. Nur Noten-Lanes, nur Instrument-Parameter (nicht Kanalregler, keine Drum-Hits).
  Grenzen: überlappende Noten geben den Parameter beim Ende der ersten zurück; ein automatisierter Parameter fällt am
  Notenende auf den gespeicherten Wert, nicht auf die Automation.
- Bedienung: Piano Roll, Grafikstreifen, dritter Eintrag **Lock**. Kopfzeile antippen → Parameterliste des Instruments
  (nur Regler, keine Menüs) und "Clear locks". Mit dem Finger über Noten malen setzt deren Lock-Wert; Noten ohne Lock zeigen
  eine dünne Linie auf dem Reglerwert. Ein Malzug ist ein Undo-Schritt.
- Noch offen: Locks folgen verschobenen/kopierten Noten (bisher bleibt der Lock an Zeit+Taste; Verschieben löst ihn von
  der Note), Drum-Editor/Step-Sequencer, Kanalregler, mehrere Parameter gleichzeitig sichtbar, Wert-Anzeige beim Malen.

#### 3f. Feedback zur APK `45d52a7` und Umsetzung (Tag 3, gebaut, Tests grün)

- Filteranzeige: die senkrechte Hilfslinie läuft nicht mehr mit, die bewegte Kurve behält die Filterfarbe.
- DRIVE: deutlich stärker (Eingangsverstärkung bis 30x in einen weichen Clip vor dem Filter, Ausgang gibt Pegel zurück).
- MATRIX: Ziel-Menü hat "Off" als erstes Element (Dateiwerte der Test-APK verschieben sich um eins), Routen als 2x2-Raster mit
  großen AMOUNT-Reglern.
- Modulate-Panel im Dialog-Design (wie Fine tune): Quelle als drei solide Buttons, bipolarer Slider, Wert als Text; Tipp auf den
  Wert öffnet das Eingabefeld (Tastatur) für Prozent; "Done" schließt.
- Doppeltipp zum Zurücksetzen funktioniert auch mit zweitem Finger, während der erste eine Taste hält (`other_finger`).
- P-Locks: Locks werden vor den Noten geplant, damit der Wert springt statt zu gleiten; Header mit drei soliden Tabs
  (Parametername zentriert, zweiter Tipp auf den gewählten Tab öffnet die Liste), Lane im Look des Drum-Editors (Balken über
  der Note; mittig startende Balken für Pan/Pitch-artige Parameter).

#### 3g. Später auf der Liste: Trance Delay aufwerten

Wunsch des Besitzers (Tag 3): Das Trance Delay ordentlich aufpimpen. Sehr wichtig: Timing in **3/16** (dotted eighth bzw.
drei Sechzehntel), außerdem eine übersichtlichere, modernere Oberfläche im eigenen Farbthema. Erst nach den P-Locks.

#### 3h. Stand Ende Tag 3 (APK `9ef5e41`, Build erfolgreich, 76 Test-Gruppen grün)

Fertig und zum Testen auf dem Handy: Mod-Matrix (4 Routen, Off-Ziel), Modulationsring, Modulate-Dialog (Tipp auf Wert =
Tastatur), Filter-DRIVE, P-Locks im Piano Roll (3 Tabs, Drum-Editor-Look, Wert springt), Doppeltipp-Reset mit zweitem Finger,
**Wavetable-Oszillatoren** (`crates/audio/src/wavetable.rs`, `wavetable_factory.rs`; 12 Werks-Tabellen, POS A/B als Parameter 75/76,
3D-Vorschau `ridge` in `panels/inst/gm_synth.rs`, Matrix-Ziele Table Pos A/B).

Nächste Schritte (Reihenfolge nach Feedback des Besitzers):
1. Feedback zur Wavetable-APK abwarten (3D-Ansicht lesbar? Morphen glatt? 7 Regler auf OSC-Seite noch bedienbar?).
2. **WAV-Import für Wavetables** (Dateiauswahl wie 3x-Osc-Custom-Welle, Daten im Song speichern; vorher mit Fragen-Panel klären).
3. **P-Locks**: Locks folgen verschobenen/kopierten Noten; Drum-Editor/Step-Sequencer; Kanalregler; Wert-Anzeige beim Malen.
4. Modulationsring: Live-Punkt; EG-Quelle pro Stimme.
5. Filter-Charakter-Modi (nach DRIVE-Feedback).
6. **Trance Delay** aufwerten (3/16-Timing, moderne UI im Farbthema), siehe 3g.
7. Upstream-Check (`daijro/honeydew`) vor größeren Vorhaben, Änderungen gezielt übernehmen.

#### 3i. Design im Stil moderner Wavetable-Synths (Tag 4, Schritt 1, erledigt, Feinschliff in APK `7162300`)

Auftrag des Besitzers (Referenz: Pigments-Screenshot): die ganze App soll diesem Design folgen: dunkle Tastatur, neu gestaltete
Regler. Entscheidungen: Umfang "Theme + Regler + Keyboard", Regler-Look nur im neuen Theme (Theme-Schalter), Build erst nach dem
Wavetable-Test des Besitzers; inzwischen gebaut. Regler-Stil seit Tag 4 (Nachmittag): massiver Körper, Wert nur in der Drag-Blase (siehe 3k).

- Neues Built-in-Theme **Graphite** (Nr. 9): dunkle Graphit-Flächen (`#17181B` bis `#33373D`) mit **unserer üblichen Akzentfarbe**
  (nur Farben und Zeichenstil, kein Layout), dunkle Tastatur (weiß `#8B9097`, schwarz `#15171A`, gedrückte Tasten in der Kanalfarbe)
  mit leichtem 3D-Schatten (`keyShadow`: Verlauf auf den Tasten, Schatten der schwarzen auf den weißen), `knobArc` an.
- Neuer Theme-Schalter `knobArc` (`ThemeOptions.knob_arc`, JSON `knobArc`, Standard aus): Regler als dünner Wertebogen um einen
  dunklen Körper mit hellem Zeiger statt des klassischen Rings (`ui/widgets/knob.rs`, `paint_arc_knob`). Bogen vom Ruhepunkt
  (unipolar: Anfang, bipolar: Mitte) zum Wert in der Kanal-/Akzentfarbe, Spur dunkel; der Modulationsring liegt außerhalb.
  Gilt für Regler, Strip-Regler und Graph-Regler (alle laufen durch `dial`). Eigene Themes können `"knobArc": true` setzen.
- Offen für die nächsten Design-Schritte (vom Besitzer noch nicht beauftragt): abgerundete Karten mit dünnem Rand, Titelzeilen in
  Großbuchstaben mit Akzent, Tabs mit farbiger Unterlinie, Wert unter dem Regler statt im Ring, Modulationsquellen-Leiste.

#### 3j. Korrekturen nach dem Wavetable-Test (Tag 4)

- Knistern beim schnellen Durchsweepen: Die Position sprang pro Steuerblock/UI-Bild. Jetzt gleitet sie je Stimme über etwa 4 ms
  (`POSITION_SMOOTHING`, ein neuer Ton startet direkt auf der Position). Test `a_jumping_table_position_glides_instead_of_clicking`.
- "Modulation hängt nach": Die Matrix schaltet sauber ab (Test für alle 19 Ziele, CSTM-Speichern an/aus getestet). Wahrscheinlicher
  Grund: die **LFO-Seite hat ihre eigene feste Route** (DEST und AMOUNT), die mit allen Matrix-Routen aus weiterläuft. Das Modulate-
  Fenster nennt sie jetzt ("The LFO page also drives this knob (+40 %)"). Falls es weiter auftritt: genauen Ablauf erfragen.

#### 3k. Regler im Bogen-Stil überarbeitet (Tag 4, Nachmittag, lokal, noch nicht gebaut)

Rückmeldung: der weiße Strich überdeckte manchmal die Zahl; der Wert muss nicht in der Mitte stehen, im Original steht er in einer
kleinen abgerundeten Blase am Finger (Honeydew #171, `widgets/bubble.rs`). Umsetzung: Der Bogen-Regler hat einen massiven Körper
(`menu_fill` mit weichem Licht von oben und dunklem Rand, Zeiger kurz und rund, Wertebogen außen) und zeigt **keinen Wert auf dem Regler**
mehr; beim Ziehen zeigt die vorhandene Blase den Wert (Einstellung "Show value while dragging" gilt). Klassische Regler unverändert.
Aufgeräumt: `PanelState.inspect` ohne ungenutzte Position, `page_lfo_on` durch `page_range` ersetzt (Hinweis für LFO- und EG-Seite).

#### 3l. Paket 6, Teil 1: Design-Feinschliff nach dem Screenshot (Tag 4, Nachmittag, lokal gebaut, noch nicht als APK)

Rückmeldung zum Screenshot der APK `f9471bc` und Umsetzung:
- **Festhängende Spektrum-Bänder in den Höhen**: eigener Fehler. Die Live-Werte der Regler-Ringe liegen im selben Datenblock direkt hinter den 96
  Bändern, die Filteranzeige zeichnete sie als zusätzliche Balken. Jetzt `gmsynth::live_bands` (genau die Bänder), Test dagegen.
- **OSC-Seite**: POS A und POS B stehen unter ihrem Oszillator-Bild, darunter die fünf übrigen Regler.
- **Tastatur** (Graphite): Tasten einzeln abgerundet (untere Ecken) mit schmalem Spalt dazwischen (0,09 U), ohne den hellen Rand/Fuß der Tasten.
- **Tabs**: der gewählte Tab zeigt Text und Unterlinie in der Farbe seiner Seite (Level blau, Osc gelb, Mod orange, Filter türkis, EG grün, LFO/Matrix lila,
  Voices blau, FX pink), die anderen blass in der Textfarbe (`ItemList.accents`).
- **Menüs**: neuer Theme-Schalter `roomyMenus` (an in Graphite): abgerundete Ecken, höhere Zeilen (1,6 U), größere Schrift (12 pt, Überschriften 14 pt),
  abgerundete eingerückte Bänder für aktuellen und berührten Eintrag. Gilt für alle Popup-Menüs der App (gemeinsamer Code `ui/popup.rs`); die anderen
  Themes behalten die alten Menüs.
Offen in Paket 6: WAV-Import, Zeichenmodus im Automations-Editor.


#### 3m. Paket 6, Teil 2: WAV-Import und Zeichenmodus (Tag 4, Abend)

- **WAV-Import für Wavetables**: Eintrag „Custom“ in der Wellenform-Auswahl, eigene Tabellen liegen im Song (`HDWt`), Engine-Register, Bild und Name im Panel.
- **Zeichenmodus im Automations-Editor**: Schalter oben rechts im Raster (`Points` / `Draw`). Im Zeichenmodus zeichnet auch der Finger eine Kurve statt zu verschieben; zweiter Schalter `Smooth` (glatt, Standard) / `Steps` (Treppe, Schrittweite = Snap-Raster). Ein Strich ersetzt die Punkte darunter und ist ein Undo-Schritt. Logik in `src/song/points.rs` (`drawn`, `thin`), Tests dazu.
- Nächster Schritt: Automation direkt in der Timeline bearbeiten (zunächst nur Punkte).

#### 4b. Plan: Parameter-Locks (Elektron-Stil) im Piano-Roll-Grafikstreifen

Stand: nur Plan, noch nichts gebaut. Ausgangslage im Code: `src/ui/graph_lane.rs` zeigt unter dem Raster eine Liste
(`Vel`/`Pan`, `Prop`) und malt eine Eigenschaft der Noten. `Event::Note` (`src/song/lane.rs`) hat nur `velocity`, `pan`,
`slide`. Automationsziele (`AutomationTarget{instance_id,param}`) gibt es schon, aber nur als eigene Lane mit Kurve.

Idee: Ein P-Lock ist ein Wert für einen Modul-Parameter, der nur für eine Note (Schritt) gilt.
1. Bedienung: Im Streifen ein "+"-Eintrag unten in der Liste. Tippen öffnet die Parameterliste des Kanal-Instruments
   (Name aus `src/params`). Der gewählte Parameter wird ein neuer Listeneintrag (Farbe wie sein Modul-Akzent).
2. Wert setzen: wie bei Vel - Balken pro Note mit dem Finger malen oder ziehen. Noten ohne Lock zeigen den
   Basiswert des Reglers als dünne Linie; Lock = gefüllter Balken.
3. Speicherung: neue Liste `locks: Vec<(instance_id, param, value)>` je Note. Kompatibilität: `.flm` kennt das nicht -
   Variante A (empfohlen): in einem eigenen Honeydew-Chunk speichern (unbekannte Chunks bleiben erhalten), Variante B:
   unsichtbare Automation-Lane je Parameter mit Stufen. B ist file-kompatibel, aber unscharf bei überlappenden Noten.
4. Wiedergabe: Der Sequencer setzt beim Notenbeginn den Parameter über die bestehende Parameter-Queue
   (`audio_link`), bei Notenende zurück auf den Basiswert. Erst nur für Parameter, die live änderbar sind (Cutoff usw.).
5. Schritte: (a) Datenmodell + Test, (b) Wiedergabe + Test, (c) UI-Liste mit "+", (d) Malen/Ziehen, (e) Undo über
   `SongEdit::Final`. Jeder Schritt ein Commit; UI-Prototyp (c) zuerst mit dem Handy prüfen.
Erkenntnisse nach Code-Lesen (Tag 3), Entscheidung für den Bau:
- Automations-Lanes (Variante B) liegen als eigene Lanes mit eigenen Clips im Song; Noten und Lock-Werte würden beim
  Verschieben/Kopieren/Loopen von Noten auseinanderlaufen. Das wäre eine Fehlerquelle über die Zeit.
- Besser (Variante A, empfohlen): Locks hängen **an der Note im selben Clip**: `Clip.locks: Vec<Lock>` mit
  `Lock { note_pos, key, target: AutomationTarget, value }`; beim Verschieben/Löschen/Kopieren von Noten werden die Locks
  mitgeführt (ein einziger Ort: die Noten-Bearbeitungsfunktionen). Datei: eigener Honeydew-Chunk im CLIP (ungewohnte
  Chunks bleiben erhalten). Wiedergabe: beim Notenstart setzt der Sequencer den Parameter über denselben Weg wie
  Automation (`set_parameter` im Engine, `src/audio_engine/mod.rs`), nach Notenende zurück auf den Basiswert (oder wie bei
  Drambo bis zum nächsten Trigger halten, als Option).
- Reihenfolge: (1) Datenmodell + Test, (2) Datei-Chunk lesen/schreiben + Test, (3) Wiedergabe + Test, (4) Grafikstreifen-UI
  mit "+" und Malen. Jeder Schritt ein Commit; erst Schritt 4 braucht dein Feedback am Handy.

Offene Frage an den Besitzer (mit obiger Empfehlung A beantwortet, falls er nichts anderes sagt): nur Piano Roll oder auch Drum-Editor/Step-Sequencer.

> Entscheidung Tag 3: FL-Mobile-Kompatibilität nur noch beim Lesen; Schreiben darf neue Felder/Parameter nutzen.

#### 4c. Plan: Wavetable-Oszillatoren (vorgezogen, Entscheidungen des Besitzers von Tag 3)

Entscheidungen: eine gemeinsame Auswahlliste (29 Shapes + Wavetables) pro Oszillator; die Position als echte Parameter
(Pos A, Pos B: Automation, Mod-Matrix, LFO/EG, P-Locks gehen darauf); erster Build mit WAV-Import; alles Bestehende (FM,
Ring, Sync, Choir, Filter) bleibt.

Ausgangslage: Ein Shape ist heute ein `Wavetable` aus 512 Tabellen (je Oberwellenzahl) zu 1024 Punkten, gelesen ohne
Interpolation mit Dither (`gm_waveshapes.rs`). Das bleibt für die 29 Shapes bit-genau erhalten.

Technik (neu, `crates/audio/src/wavetable.rs`):
- `FrameTable`: N Frames (bis 256) zu je 2048 Punkten, je Frame per FFT in Oberwellen zerlegt und in ~10 Oktav-Stufen
  bandbegrenzt gespeichert (kein Aliasing, wenige MB). Lesen: linear zwischen Punkten, Position blendet zwischen zwei
  Frames (flüssig, ohne Sprünge).
- Quelle pro Oszillator: `Shape(slot)` oder `Table(index)`; FM/Ring/Sync lesen über dieselbe Lese-Funktion.
- Werks-Tabellen (rechnerisch erzeugt, eigene Entwürfe): Morphs (Sinus-Saw-Square), PWM, Formant/Vokale, FM-Sweep,
  Harmonik-Sweep, Digital u. a.
- WAV-Import: Datei in Frames zu 2048 Punkten teilen (Serum-Konvention), auf Pegel normieren; Pfad/Daten wie bei der
  3x-Osc-Custom-Welle.
- UI: 3D-Vorschau (Frames als hintereinander gestaffelte Linien in Schrägansicht, aktuelle Position hervorgehoben, Ziehen
  setzt die Position), Position als Regler, Auswahlliste mit Tabellen unter den Shapes.
- Schritte (je ein Commit): (1) FrameTable + Lesen + Tests, (2) Werks-Tabellen, (3) Einbau in GMSynth (Quelle + Pos-Parameter,
  Datei/CSTM), (4) UI mit 3D-Vorschau, (5) WAV-Import, (6) Matrix-Ziele Pos A/B.


#### 4e. Paket 5 (Tag 4, mit dem Besitzer abgestimmt): Verfeinerung + P-Lock-Folgen + WAV-Import, ein gemeinsamer Build

Entscheidungen im Fragen-Panel: zuerst planen, dann alles zusammen bauen; ins Paket kommen **P-Locks folgen Noten** und
**WAV-Import für Wavetables**; die Modulations-Kachelleiste im Pigments-Stil kommt **nicht** (die Ringe am Regler reichen). Auf die
Frage zum LFO-Nachhängen antwortete der Besitzer: AMOUNT auf der LFO-Seite steht nicht in der Mitte, also ist es die feste
Route der LFO-Seite (DEST + AMOUNT), nicht die Matrix.

**Teil A: Graphite-Feinschliff und Modulationsanzeige (klein, klar)**
- A1 Tastatur invertiert: die großen (weißen) Tasten dunkel, die kleinen (schwarzen) hell (Theme-Farben `whiteKey`/`blackKey`
  vertauschen, Beschriftungsfarben prüfen). Schatten **von oben auf dem Tastenfeld** (ein Verlauf am oberen Rand des
  Keyboard-Panels, als läge es unter dem Transport-Panel, leicht). Der Schatten der schwarzen Tasten entfällt. Die Verläufe auf den
  einzelnen Tasten beim Test bewerten (bleiben nur, wenn sie gefallen).
- A2 Fehler: Im Bogen-Stil wurde der Modulationsring nicht gezeichnet (`dial` kehrte vor `paint_modulation` zurück). Beheben und
  testen.
- A3 Live-Punkt: Die Engine meldet je Matrix-Ziel den aktuell modulierten Wert (Analyse-Slab `LIVE_*`, erweitert), die Regler
  zeichnen einen Punkt in der Quellenfarbe, der mit der Modulation läuft, zusätzlich zum Bogen für die Reichweite.
- A4 Die feste Route der LFO-Seite (und die des EG: DEST + AMOUNT) wird sichtbar: gleicher Ring am betroffenen Regler (LFO- bzw.
  EG-Farbe) mit Live-Punkt, ein Hinweis-Streifen auf der MATRIX-Seite ("LFO-Seite: AMOUNT +40 % auf FLT") mit Knopf "Aus", und im
  Modulate-Fenster ein Knopf "Clear page route". Später (offen): die feste Route ganz in die Matrix überführen.

**Teil B: P-Locks folgen den Noten**
- Locks hängen an (Tick, Taste); jede Notenänderung muss sie mitführen. Vorgehen in Stufen: (1) Operationen, die jede Note 1:1 abbilden
  (Ziehen, Länge ändern, Transponieren, Quantisieren, Humanize, Verschieben mit den Tasten): vor dem Sortieren alt/neu je Note
  zuordnen und die Lock-Schlüssel umschreiben; (2) Löschen (Locks fallen weg), Kopieren, Ausschneiden, Einfügen, Duplizieren (die
  Zwischenablage trägt die Locks); (3) Clip-Operationen in der Playlist (Teilen, Kopieren, Schleifen): Locks gehören zum Clip und
  werden mit ihm geteilt oder kopiert. Je Operation ein Test. Aufwand M bis L, weil das Piano Roll viele Pfade hat; vorher alle
  Stellen auflisten, die `events` ändern (`src/ui/piano_roll/`, `src/ui/clips.rs`).

**Teil C: WAV-Import für Wavetables und Single-Cycles**
- C1 Daten: pro Oszillator ein freier Eintrag "Custom" im Menü (Item hinter den Werks-Tabellen); die Frames liegen im Song (neuer
  Honeydew-Block im Modul, 16-Bit je Punkt, bis 256 Frames × 2048 = 1 MB), damit der Song allein genügt.
- C2 Laden: Dateiauswahl wie bei der 3x-Osc-Custom-Welle (Sample-Picker), Decodieren mit dem vorhandenen Sample-Cache auf dem App-
  Thread, Schneiden in Frames zu 2048 Punkten (Länge ein Vielfaches davon) oder als **Einzelzyklus** (eine kurze Datei = 1 Frame);
  Bandbegrenzung und Lautstärke wie bei den Werks-Tabellen (`FrameTable::from_cycles`). Bei mehrdeutiger Länge ein Menü für die
  Framegröße (Auto, 256, 512, 1024, 2048).
- C3 Engine: neue Quelle "Custom" im `Source`-Typ, geteilte Tabelle über eine Registry (Schlüssel aus dem Inhalt), Audio-Thread nimmt
  nur die gebaute Tabelle (kein Bauen oder Allokieren im Echtzeit-Thread).
- C4 Tests: WAV-Bytes (synthetische Frames) → Tabelle, Speichern/Laden im Song, altes Song ohne Block lädt unverändert, kaputte/zu
  kurze/zu lange Dateien, Echtzeit-Allokationstest.

**Reihenfolge im Paket:** A (klein, sofort), dann B (Zuverlässigkeit), dann C (größter Brocken), ein Build am Ende; nach jedem Teil
Tests, Clippy und lokaler Commit (Push erst am Ende, damit nur ein Build entsteht).

**Stand Paket 5:** Teil A (Graphite invertiert mit Schatten von oben, Ring im Bogen-Stil, Live-Punkt, Seiten-Routen sichtbar, Hinweis auf
der MATRIX-Seite) und Teil B (Locks folgen verschobenen/transponierten/quantisierten Noten und fallen beim Löschen weg, `locks::reconcile`)
sind gebaut. Kopien (Einfügen, Duplizieren, Doppeln) und Clip-Operationen in der Playlist (Teilen) tragen die Locks noch nicht mit.
**Dazu (Wunsch des Besitzers, Tag 4):** das Oszillator-Menü ist jetzt ein Menü mit Untermenüs (Gruppen: Basic, Keys & Strings, Voices, Rough & Digital und die drei Tabellen-Gruppen; `SOURCE_GROUPS` in `gm_synth.rs`, `grouped_popup` in `widgets/spinner.rs`, die Indizes im Song bleiben gleich). Die Zuordnung der 29 Shapes zu Gruppen ist meine Einschätzung nach den Namen und kann nach dem Hören umsortiert werden.
Teil C (WAV-Import) folgt als eigener Schritt: die Auswahl läuft wie bei der 3x-Osc-Custom-Welle über den Sample-Picker
(`actions.module_sample`, `picks::load_pick`); der GM-Synth-`CSTM` hat nur feste Felder, deshalb braucht der Pfad der Tabelle einen
eigenen Honeydew-Block im Modul (nicht im `CSTM`), den Sample-Cache beim Bauen der Engine und die Bündelung beim Export.

---

### Anhang: ursprüngliche Roadmap-Texte (Tag 1/2, zur Nachvollziehbarkeit)

#### Roadmap (vereinbart mit dem/der Besitzer:in, Android-Hochformat im Fokus)

Jeder Schritt = eigener Build zum Testen auf dem Handy, danach Rückmeldung. UI muss zum Stil von FL Mobile/Honeydew
passen (Farben, Schriften, Abstände der bestehenden Panels; nichts Überlappendes, touchfreundliche Flächen).
**Entscheidung: alles direkt im GM Synth, das Modulator-Modul (Typ 1005) wird vorerst nicht angefasst.** Die
GM-Synth-Stimmen haben ihre eigenen Envelopes: Envelopes starten bei jedem Anschlag neu und gelten pro Stimme.

1. **GM-Synth-Layout im Hochformat.** `KIND`/`EXTRA` überlappen (Spinner-Beschriftung vs. Pfeile, EXTRA-Zeile zu eng:
   Reihe auf FILTER hat 3 Zeilen in 6.24 U) – reparieren. Neu: **zwei Tabs gleichzeitig übereinander** anzeigen
   (z. B. MOD + OSC oder zwei beliebige), welche beiden sichtbar sind, lässt sich durchschalten/wählen. Karte im
   Hochformat entsprechend höher (Vorbild: `SOUNDFONT_PORTRAIT` in `src/ui/rack.rs`; `ui_height(type_id)` ist bisher
   nur pro Typ statisch, `card_height(module)` bekommt das Modul).
2. **Wellenform-Vorschau pro Oszillator (A und B), hochwertig und reaktiv** (folgt Auswahl, später Custom-Welle, Pitch/
   Phase B/Balance), im Stil des Moduls (Display via `.draw(fn)` wie in `src/panels/inst/three_osc.rs`; Daten aus
   `crates/audio/src/gm_waveshapes.rs`). Vorbereitung für späteren Wavetable-Einbau.
3. **Grafische Vorschau für die vorhandenen Envelopes** (Level, Filter, Mod, EG) und den LFO, **mit Fingerbedienung**:
   Punkte (Attack, Decay, Sustain, Release) direkt ziehen statt Slider. Eine `Draw`-Funktion darf Params ändern und
   melden (`src/panels/mod.rs` `Draw`), das geht also ohne Formatänderung.
4. **Neuer Tab für frei mappbare Envelopes und LFOs** im GM Synth (wie 3x Osc, mit ziehbaren Punkten): mehrere
   Envelopes (starten bei jedem Anschlag) und LFOs, jeder mit Ziel-Parameter (aus den GM-Synth-Parametern) und Amount.
   LFO-Formen auch **Sample & Hold**, mit Sync-Modi (1/16 usw.) und Trigger-Modi (frei / bei jeder Note neu).
   Entschieden: zum Testen **je 1 Envelope und 1 LFO** (später per Kopie erweiterbar); Ziele: Cutoff, Resonanz, Pitch,
   Osc-B-Pitch, Balance, Noise, Mod-Amount, Level, Pan. Neue Daten brauchen Platz im Song: Params
   hinter Index 74 (Vorvorbild: Honeydew-eigene SoundFont-Player-Params 6–11 in `src/params/instruments.rs`) – vorher
   prüfen, wie FLM-Laden/Speichern mit zusätzlichen Params umgeht. Engine: `crates/audio/src/gmsynth.rs`, ein LFO ist
   bisher global.
5. **Custom-Wellenformen aus WAV-Dateien** für Osc A und B (Vorbild: `three_osc::osc::Wave::custom`; Welle auf dem
   App-Thread bauen wie `gmsynth::prepare_setting`; Pfad im Song speichern; in ZIP-Export aufnehmen).
6. **Klang des Filters** (wirkt „steril"): Drive/Sättigung vor dem Filter, Resonanzverhalten, minimale analoge
   Unregelmäßigkeiten; nach Gehör des/der Besitzer:in.

Erledigt: GM Synth `EXTRA`-Filter (Off/BP/Notch/Comb), Android-Debug-Build per GitHub Actions.
Schritt 1 (Layout) auf dem Handy getestet: UI gut; Wunsch nach zwei Tab-Leisten umgesetzt (`PartKind::Pager` +
`build::pager`, `PanelState::{tab, tab2, dual_tabs, pick_tab}`, untere Leiste `LOWER_TABS` = Control-ID 1,
`GMSYNTH_PORTRAIT` 16 U in `src/ui/rack.rs`), FILTER mit 7 Spalten (EXTRA eigene Spalte). Wartet auf Handy-Test.
Schritt 2 gebaut, wartet auf Handy-Test: Wellenform-Vorschau pro Oszillator auf der OSC-Seite (`wave_a`/`wave_b` in
`src/panels/inst/gm_synth.rs`, Daten `gmsynth::preview_cycle`; folgt Shape-Auswahl, BALANCE-Anteil, PHASE B).
Klang-Befund: Besitzer:in meldete, zwei Saw-Wellen im GM Synth (Regler ziehen) klingen „kaputt". Bit-genauer Vergleich
(Original ed8fb6c vs. Fork, über `SongAudioEngine` und direkt, alle Osc-Mod-Arten × 3 Filter, Saw/Saw bei vielen
FINE-B/BALANCE-Werten, EXTRA Off) ist identisch; die unveränderte Original-Debug-App und die Original-Honeydew-App klingen
genauso, **FL Studio Mobile klingt dort sauberer**. Also ein bestehender Unterschied zum Vorbild, kein Fehler des Forks.
Das GM-Synth-„FM" ist Phasenmodulation (A wird bei φ_A + (B+1)·m gelesen). Vergleichsbuild eines beliebigen Commits:
Actions → Android debug APK → Run workflow, Feld `ref` (gleiche App-ID und Signatur, installiert über die Debug-App).

Rückmeldung zu Schritt 2 (Screenshot): Tabs funktionieren; Wellen-Vorschau als Entwurf ok, soll hochauflösender, zentriert,
ohne Anstoßen am Rand sein und auf FM reagieren; Layout verschwenderisch. Umgesetzt: `gmsynth::FM_RANGE` (CSTM 32100,
x1/x4/x8/x16, x1 = Original), Vorschau mit Pixelauflösung und `curve_a` (Ring/FM/Sync).
Schritt A (Knobs, Wellen-Auswahl per Tippen, Ein-/Zwei-Seiten-Schalter) auf dem Handy getestet: „sieht gut aus".
Offene Wünsche daraus: Platz besser nutzen (Knobs größer, Pfeil-Menüs kompakter), Header sparen, Filter-Vorschau, Envelopes/LFOs.
Schritt A2 gebaut (wartet auf Handy-Test): kompakte Menüs (`Leaf::compact`/`.compact()`, `Control::compact`,
`paint_compact` in `src/ui/widgets/spinner.rs`: Kasten mit Label über Wert, Tippen irgendwo öffnet die Liste), niedrige
Menü-Reihe (`MENUS` = 2 U) unter größeren Knobs; FILTER-Seite mit Frequenzgang-Anzeige (`gmsynth::filter_response`,
per Zeitbereichsmessung des echten Filters geprüft; Ziehen setzt CUTOFF (x) und RES (y)); Envelope-Anzeigen auf LEVEL,
EG und MOD (`gmsynth::envelope_preview` lässt die echte `Envelope` mit 1 kHz laufen) und LFO-Anzeige (`lfo_preview`),
alle nur Anzeige (Punkte ziehen und freies Mapping noch offen, siehe Roadmap 3 und 4). Karte 18 U.
Rückmeldung zum Test: FM RANGE bringt hörbar etwas; die Auswahlmenüs (Popups) waren hell/weiß und passten nicht zur UI ->
in `src/ui/popup.rs` jetzt `menuFill`-Panel mit `text`-Labels (Honeydew-Änderung, FL Mobile ist invertiert), der aktuelle Eintrag
ein `background`-Balken unter vollem `text`; Hilfen `popup::panel_fill` und `popup::label_ink` (Tests nutzen sie).
Hinweis: Die A-Vorschau bei starker FM (x16) wirkt „gestaucht" – das ist der echte FM-Verlauf (B ist spitz), kein Zeichenfehler.
Entschieden: Modulationsanzeige am Knob = farbiger Ring, der sich mit dem Amount bewegt und von der Grundstellung abhebt
(kommt mit Schritt B, den Envelopes/LFOs und dem Mapping). Header (CARD_HEADER 1.5 U, global) noch nicht verkleinert.

Feedback Tag 2 (Screenshot FILTER/OSC): (1) Tab-Reihenfolge logisch: LEVEL, OSC, MOD, FILTER, EG, LFO, VOICES, FX
(umgesetzt, Seitenindex 0..7 in dieser Reihenfolge). (2) FILTER: Anzeige höher, Knobs größer, Menüs/KBD klein in einer
Zeile (umgesetzt: einzeilige kompakte Menüs `paint_compact`, `text_toggle` für KBD/VEL/MONO/AUTO, `MENUS` = 1.4 U);
Resonanz der Anzeige per Zeitbereichstest gegen den echten Filter geprüft (stimmt, war nur zu flach: Bereich jetzt
−30…+24 dB). WUNSCH OFFEN: Spektrum-Analyser als Hintergrund der Filter-Anzeige, der auf den Filter reagiert (der
Analyzer-Effekt existiert; Instrumente liefern bisher keine Analyse: `AudioRenderer::analysis` ist für Instrumente leer,
`device.rs` `Visual`-Slab pro Meter, Größe je Effekttyp; für den GM Synth bräuchte es `Instrument::analysis()` + Anbindung
in `audio_engine/mod.rs` und `live_analysis`). (3) OSC: Anzeige beschneidet an den Rändern, ruckelt bei kleiner Frequenz von
B, Knobs größer (umgesetzt: genau ein ganzer Zyklus pro Anzeige, seitlicher Rand; Ruckeln kommt von den Halbtonstufen
von PITCH B). (4) MOD/LEVEL/EG: Anzeige höher; Attack wurde erst ab ~20 % sichtbar (umgesetzt: `envelope_preview` rechnet die
echten Exponentialkurven stufenweise mit festen Breitenanteilen A 22 %/D 30 %/Halten 13 %/R 35 %, echte Zeiten als Label,
gegen die echte `Envelope` geprüft). WUNSCH OFFEN LFO: Sample & Hold, Sync-Modi, „bei jeder Note neuer Zufallswert" mit frei
einstellbaren Grenzen, laufender Punkt auf der Kurve synchron zur Modulation (braucht die LFO-Phase aus der Engine, siehe
Analyse-Anbindung oben). WUNSCH OFFEN Farbsystem: übersichtliche, zum Theme passende, vordefinierte Kontraste (Vorbild
Massive X von Native Instruments), damit die Module nicht monoton wirken, ohne die FL-Mobile-Optik ganz zu verlieren.

7. **Oszillator-Klangqualität im GM Synth angleichen an FL Mobile** (später): Hypothesen, noch ungeprüft: der Tabellen-
   lesezugriff `gm_waveshapes::read` nimmt den nächsten Tabellenwert plus Dither (1024 Punkte) statt zu interpolieren;
   Aliasing der bandbegrenzten Tabellen bei hohen Tönen und starker FM; Detune zweier Saw-Wellen. Vorgehen: Spektrum/
   Rauschabstand offline messen (Test rendert Saw/Saw), Verbesserungen (Interpolation, mehr Tabellenpunkte,
   Oversampling bei FM) einzeln mit Messung und Hörtest des/der Besitzer:in.



#### 3n. Paket 7 und sein Feedback (Tag 4, 29.11.; aus FORK_STATUS Abschnitt 0 hierher verschoben)

Paket 7 (Commit `a396909`, Lauf 46246008498): Navigator-Leiste, Pan/Level als Regler im Track-Kopf, Rack-Scrollleiste, Channel-Farbmenü mit Paletten, Popup „New Clip" rund,
Sample-Browser-Button, Drag auf Drum-Zeilen. Feedback des Besitzers (alles in Paket 8 umgesetzt, außer D, I, J, siehe FORK_STATUS 4g):

- **Feedback zu Paket 7 (Besitzer, Tag 4, alles eingetragen, noch nichts davon gebaut):**
  - **A. ABSTURZ (kritisch):** Ist die Rack-Scrollleiste eingeblendet und man öffnet das Instrumentenpanel (Rack), stürzt die App ab. Vermutete Ursache: `thumb_h.clamp(min, max)` in
    `ui/rack.rs::scroll_bar` mit min > max bei kleiner Panelhöhe (f32::clamp paniert). Mit Test nachstellen, alle `clamp`s dort und im Navigator absichern.
  - **B. Navigator:** etwas höher; **Multi-Touch-Zoom:** ein Finger zieht die Leiste/den Bildausschnitt, ein zweiter Finger zieht horizontal und zoomt dabei die Timeline horizontal.
  - **C. Track-Köpfe:** die Knöpfe skalieren dynamisch mit der Zeilenhöhe (überlappen sonst); senkrechtes Ziehen am zugeklappten Kopf zeigt dasselbe am Finger klebende Wertefenster wie ein Knopf,
    dezent in der Trackfarbe; zugeklappter Kopf etwas breiter mit **Ein/Aus-Schalter (Mute) am unteren Rand**, Track-Symbol kleiner; Level-Ziehen nur nach **kurzem Gedrückthalten**; zugeklappte Köpfe
    leicht abgerundet.
  - **D. Haptik für die ganze App (neues großes Feature):** kurze Ticks beim Einrasten, je nach Aktion unterschieden (Knöpfe, Panel öffnen, Rack-Leiste …), in den Einstellungen abschaltbar.
  - **E. Rack-Scrollleiste:** nicht über die ganze Höhe; kleiner Griff in **Pillenform mit Rillen**; überlappt die Instrumente nicht; durchsichtiger, wenn nicht benutzt; Haptik beim Einrasten.
  - **F. Farbmenü:** Layout größer (Touch-Ziele), **Namen der Paletten weglassen**, Neon und Pastell sind fast gleich: **neue, sinnvolle dritte Palette** wählen.
  - **G. Clip-Menüs:** die Menüs, die beim Antippen eines Clips aufgehen, an die Optik von „New Clip" anpassen (Größe und Form); das More-Menü passt schon.
  - **H. Sample-Browser-Icon:** unteren Strich entfernen, Wellenform zentriert.
  - **I. Drum-Drop:** beim Ziehen unter die letzte Zeile ein **neues Pad** anlegen; am oberen/unteren Rand des Sequencers beim Ziehen **automatisch scrollen**.
  - **J. Multi-Touch beim Ziehen in der ganzen App (großes Thema):** den Rest der Oberfläche mit einem zweiten Finger bedienen können, während die Drag-Aktion gehalten wird.
  - **K. Navigator-Schalter im Transportpanel:** Button zum Ein- und Ausblenden rechts unten, gespiegelt zum Sample-Browser-Symbol, mit eigenem Symbol.
  - Navigator-Leiste sieht gut aus, Tippen/Ziehen geht; Popup „New Clip" gefällt; Regler im Kopf gut bedienbar.

#### Alter Plan bis 30.11. (aus FORK_STATUS Abschnitte 4 bis 4g hierher verschoben; maßgeblich ist jetzt `ROADMAP.md`)

##### 4. Offen

**C. Envelope-Punkte mit dem Finger ziehen** (Anzeigen in `gm_synth.rs`; `Draw` darf Params ändern: Beispiel `filter_display`).
 Die Zeit-Parameter-Gesetze sind exponentiell (`attack_rate`, `decay_rate`), Umkehrfunktion nötig.
**F. Gestaltung weiter:** Header sparen (`CARD_HEADER` 1.5 U ist global), Übertragung des Systems auf andere Module, Theme-Ableitung der
 Akzente (`Accent::color(&ThemeColors)`), VOICES- und FX-Seite im neuen Stil, Ein-/Zwei-Seiten-Wahl speichern, abgerundete Karten mit dünnem Rand.
**G. Klang:** (1) Oszillator-Qualität vs. FL Mobile. Hypothesen: `gm_waveshapes::read` nimmt den nächsten Tabellenwert plus Dither (1024 Punkte)
 statt zu interpolieren, Aliasing bei hohen Tönen/starker FM. Vorgehen: Rauschabstand offline messen, Verbesserungen einzeln mit Messung und
 Hörtest. (2) Filter klingt „steril": Drive/Sättigung, Resonanzverhalten. Level-Spitzen zweier Saw-Wellen liegen um 1,5.
**H. Sonstiges:** Upstream-Änderungen von `daijro/honeydew` gezielt übernehmen (cherry-pick; Repo mit `add_repo` anhängen); der Workflow
 `lemon-effects.yml` des Originals läuft wöchentlich auf `main`; Veröffentlichung später: GPL-Pflichten, Name/Branding prüfen (CLAUDE.md);
 FL-Mobile-Kompatibilität der Songs prüfen; P-Locks bei Kopieren/Einfügen/Clip-Teilen mitführen, P-Locks im Drum-/Step-Editor und für Kanalregler;
 Trance Delay aufwerten (3/16-Timing, moderne Oberfläche im Farbthema); mehr als ein EG/LFO im GM Synth; Modulations-Live-Punkt pro Stimme.

##### 4d. Feature-Liste des Besitzers (Tag 4), geordnet und geplant (Planung; A2 und die Zeichenmodus-Hälfte von B3/B4 sind inzwischen gebaut)

Quelle: Liste des Besitzers vom Morgen von Tag 4. Zuerst der Abgleich mit dem, was schon im Code steht, dann die
Themen-Gruppen mit Aufwand (S klein, M mittel, L groß), Abhängigkeiten, Recherche und der empfohlene Ablauf.

##### Abgleich der als erledigt markierten Punkte ([X] in der Liste)

| Punkt | Stand im Code | Offen davon |
|---|---|---|
| GM Synth Wavetable (zwei Tabellen, Pitch, Morph, FM) | Gebaut (Tag 3): 12 Werks-Tabellen, POS A/B, 3D-Vorschau, FM/Ring/Sync bleiben. Noch nicht auf dem Handy getestet. | **Warp-Modi** (siehe A1), WAV-Import (A2) |
| GM Synth Envelopes frei mappbar | Matrix mit LFO/EG als Quelle, bis 4 Routen, Ring am Regler, Inspektor. | Mehr als ein EG (pro Stimme), mehr Quellen (Velocity, Key, Zufall) |
| LFO-Upgrades (Random, S&H, Grafik, freies Mapping) | S&H, Note-Random, Tempo-Sync, Grafik, freie Ziele über die Matrix: gebaut. | Mehr LFOs (2+), freie Hz-Rate, LFO je Stimme |
| Drum-Sequencer-Automation (Zeilen, Pro-Schritt) | **Nur teilweise:** P-Locks gibt es im Piano Roll, nicht im Drum-/Step-Editor. | P-Locks im Drum-Editor und Step-Sequencer (A3/B), Rückfrage an den Besitzer: war mit [X] "geplant" oder "aus dem Original" gemeint? |

##### Gruppen und Reihenfolge

**A. Klang und Synth** (Aufbau auf der frischen Wavetable-Engine)
- A1 *Warp-Modi für Wavetables* (M). Recherche: Serum bietet Sync (1/2 und voll, auch "Window"), Bend ±, Asym ±, PWM,
  Flip, Mirror, Quantize, FM, AM, RM. Plan: pro Oszillator ein Warp-Menü plus Warp-Regler (Parameter, damit mappbar), gerechnet
  beim Lesen der Phase (Phasenverzerrung ist billig und aliasarm, Quantize/Mirror brauchen Bandbegrenzung der Tabelle).
  Die Warp-Wirkung zeigt die 3D-Vorschau mit. Vorher mit dem Besitzer klären, welche 6 bis 8 Modi zuerst.
- A2 *(ERLEDIGT, Build 748ffc6)* *Single-Cycle- und Wavetable-Import per WAV*: Datei in Frames zu 2048 Punkten, Einzelzyklus = 1 Frame.
  Speicherung der Daten im Song und Dateiauswahl wie bei der 3x-Osc-Custom-Welle. Vorher Fragen-Panel.
- A3 *Modulator-Modul*: zusätzliche LFO-Formen, Grafik für LFO und MSEG (mehrstufige Hüllkurve) (L). Baut auf der Anzeige-
  Technik der GM-Synth-LFO-Seite auf; MSEG braucht einen Punkte-Editor (Vorlage: Automations-Editor `src/ui/automation`).
- A4 *Mehr Hüllkurven/LFOs im GM Synth* (S bis M): Matrix-Quellen erweitern (EG 2, LFO 2, Velocity, Key).

**B. Automation 2.0 und P-Locks** (ein zusammenhängendes Großthema, das Fundament für P-Locks "für alle Parameter")
Reihenfolge innerhalb, weil jeder Schritt auf dem vorigen aufbaut:
1. B1 *Gemeinsame Skalierung und Einrasten* (Zeit und Wert) zwischen Automations-Lane und Projekt-Zeitleiste (M). Zuerst
   die Geometrie vereinheitlichen (ein Zeitachsen-Objekt für Playlist und Editoren; `ui/automation/geom`, `ui/timeline`).
2. B2 *Lane-Oberfläche wie bei Ableton* (L): klare Parameterbeschriftung an der Lane, direktes Bearbeiten in der Zeitleiste,
   Lanes mit dem Song mitskalieren. Plan: Lane-Kopf mit Name "Parameter : Modul", Farbe des Moduls, Auswahl per Tipp.
3. B3 *Automation direkt im Piano Roll zeichnen* (L): derselbe Zeichnen-Editor als Streifen unter den Noten (Grafikstreifen
   existiert; die Lock-Lane ist die Vorstufe). Hier laufen P-Locks (pro Note) und Kurven (pro Zeit) zusammen.
4. B4 *S-Pen-Unterstützung* (M): flüssiges Zeichnen von Kurven plus Stepped-Modus. Recherche: Android liefert Stylus als
   `TOOL_TYPE_STYLUS` mit Druck, Neigung und vielen Zwischenpunkten pro Frame (`getHistorical…`), dazu gibt es Bibliotheken
   für niedrige Latenz und Bewegungsvorhersage. Risiko: Das vendorte `winit` reicht den Stift nur als `Touch` mit optionalem
   `force` durch, die Zwischenpunkte kommen nicht an. Vermutlich braucht es einen kleinen Java-Teil in `HoneydewActivity`, der
   Stylus-Punkte per JNI (Muster wie `onMic`/`onHeadphones` in `src/android.rs`) an die Automation liefert. Erst prüfen, ob
   `force` und die Touch-Rate reichen (billig), sonst die JNI-Variante.
5. P-Lock-Reste : Locks folgen Noten, Drum-/Step-Editor, Kanalregler.

**C. Sequencing, Routing, Instrumente**
- C1 *MIDI-Note steuert eigenen Synth im selben Rack* und *Effekte nur einem Synth zuweisen* (L, hängt zusammen). Heute hat
  jeder Kanal ein Rack mit Instrumenten und Effekten, die alle denselben Kanal hören; `midi_sends` verbindet Kanäle. Plan:
  Rack in "Stimmen/Zweige" gliedern (Instrument + seine Effektkette), jeder Zweig mit eigener Note-Quelle (Notenspur, Drum-Pad,
  Arp). Das ist eine Änderung am Datenmodell (`Rack`) und an `audio_engine`, also gründlich testen. Vorher Fragen-Panel mit
  Skizze, weil es die Bedienung des Racks stark verändert.
- C2 *Drum-Rack-Sequenzen an Synths per MIDI-Sends* (M): auf C1 aufbauen oder vorher als Zwischenlösung die vorhandenen
  Sends für Drum-Pads erlauben.
- C3 *Arpeggiator-Update* (L): eigene Muster pro Schritt (Pitch, Velocity, Länge, Wahrscheinlichkeit, Transposition),
  Parameter-Steuerung, Zwei-Arp-Zusammenspiel. Recherche: Ableton hat dafür das Step Arp (Sequencers-Pack, Max for Live) mit sechs
  Spuren (Velocity, Länge, Chance, Transposition …), jede mit eigener Schrittzahl und Richtung; "Snake"-artige Ideen stammen
  von LFO-Phasen-Sequenzern (z. B. LF-ARP); Dual-Arp-Geräte gibt es nach dem Vorbild von Reason. Plan: neuer Arp-Modus
  "Pattern" mit Spuren und eigener Länge je Spur (polyrhythmisch), Anzeige wie die Drum-Editor-Lane. Vorlage im Code:
  `crates/audio/src/sequencer.rs` (Arpeggiator) und `src/panels/fx/arpeggiator.rs`.
- C4 *Slicer: manuelle Regler für Länge, Start und Ende der Slices* (M): Die Slicer-Karte hat heute Sensitivity, Pitch,
  Attack, Decay. Plan: Wellenform-Ansicht mit ziehbaren Slice-Markern (Vorlage: Audio-Editor `ui/audio_editor`) und Start/Ende-Regler pro Slice.

**D. Arbeitsfluss und Oberfläche**
- D1 *Clips manuell einfärben* (S): Kanal hat `hue`; ein Clip bekommt optional eigene Farbe (neues Feld im Clip, eigener
  Honeydew-Chunk, Menü "Farbe" im Clip-Menü).
- D2 *Marker-Spur mit Text* (S bis M): Es gibt bereits `Section` (benannte Bereiche, `src/song/section.rs`). Plan: Marker als
  Punkt-Markierungen mit Text auf einer eigenen Spur über der Zeitleiste, Sections bleiben Bereiche.
- D3 *Sample-Browser Drag & Drop* auf die Zeitleiste und in Drum-Sequencer-Lanes (M). Ansatz da: der Modul-Browser kennt
  schon "Lang drücken, dann ziehen" (`ui/file_drag`, `modules_browser.rs`). Ziel-Erkennung in Playlist und Drum-Lanes ergänzen.
- D4 *EQ: mehr Bänder und Analyser direkt im EQ* (M): Der Equalizer hat 4 Bänder; mehr Bänder heißt mehr Parameter (Honeydew-
  eigene, wie beim GM Synth), die Anzeige zeigt dann das Spektrum der Wavetable-/Filter-Anzeige-Technik (`SpectrumProbe`
  im Audio-Crate) direkt hinter der Kurve.
- D5 *Rack-Scrollleiste mit Klick und Hervorhebung* (M): Die Leiste schnappt je Modul ein (wie die App-Schublade bei Android), das
  Modul skaliert kurz leicht hoch. Braucht Haptik (D6) für den "Klick".
- D6 *Haptik* (M, danach überall einsetzbar): Recherche: Android bietet `VibrationEffect` mit vordefinierten Stärken (CLICK,
  TICK, LOW_TICK, jeweils skalierbar, älter als "Composition-Primitives" mit Skalierung und Verzögerung). Die Geräte-
  Unterstützung ist unterschiedlich (`Vibrator.arePrimitivesSupported` prüfen). Hinweis aus der Doku: viele Ticks hintereinander
  addieren sich in der Wahrnehmung, also kalibrieren. Plan: ein kleines Haptik-Modul (Rust → Java über JNI wie `src/android.rs`)
  mit wenigen benannten Ereignissen (Regler-Raster, Tab-Wechsel, Menü-Auswahl, Rastpunkt der Scrollleiste, Drücken) statt
  einer langen Vibration; jedes Ereignis mit eigener Stärke/Länge und zeitlich an die Animation gekoppelt; Schalter und
  Stärke in den Einstellungen. Vorher das Gerät des Besitzers erfragen (Samsung-Haptik-Motor kann feiner sein).
- D7 *MIDI-Controller-Unterstützung* (S bis M): Im Code ist MIDI-Eingabe/-Ausgabe schon da (`src/midi`, MIDI-CC-Links pro
  Kanal). Unklar, was fehlt: **Rückfrage** (Fragen-Panel): MIDI-Learn auf jeden Regler, Controller-Presets, Pitchbend/Aftertouch,
  USB-OTG am Handy, oder Bluetooth-MIDI?


**E. Für später (vom Besitzer am Tag 4 auf die Liste gesetzt, noch nicht begonnen)**
- E1 *Desktop-Layout und DeX-Modus* (L): Wenn der Besitzer die App über Samsung DeX nutzt, soll ein Modus die Oberfläche für
  Desktop-Skalierung und Mausbedienung optimieren, mit Tastenkürzeln und Desktop-Funktionen, möglicherweise auch mit
  Anpassungen für Fenstergröße und Einrasten (Snapping) wie unter Windows. Ausgangslage im Code: Tastenbelegungen als JSON
  (`assets/content/keymaps/windows.json`, `mac.json`, `src/keymap.rs`), UI-Skalierung als Einstellung (`ui_scale`), Maus- und
  Hover-Verhalten in den Widgets (Rechtsklick öffnet schon das Parametermenü). Plan: (1) DeX/Desktop-Modus erkennen
  (`Configuration`-Änderungen, Fenstergröße und Zeigergerät über JNI, Muster `src/android.rs`), (2) eine Android-Tastenbelegung mit
  den üblichen Kürzeln, (3) Hover-Hinweise, Mausrad-Zoom und Scrollen, Rechtsklick-Menüs überall, (4) dichtere Desktop-
  Skalierung der Bedienelemente, (5) Fenster-Größenänderung und Snapping sauber durchreichen (kein Neustart der Engine).
  Vorher klären: welche Kürzel zuerst, welcher Bildschirm und welche Skalierung in DeX.
- E2 *Sampler umbauen* (L): mehr Regler wie Start- und Endpunkt, Loop-Funktion und mehr; als Basis dient der **Slicer** (er hat
  schon Wellenform-Ansicht und Slice-Marker, `src/panels/inst/slicer.rs`; der DW Sampler `dw_sampler.rs` bleibt für Zonen).
  Dazu **Drag and Drop aus dem Dateimanager direkt in den Sampler**. Ausgangslage: Datei-Ablage für Desktop gibt es
  (`src/app/file_drop.rs`, `ui/file_drag`); unter Android kommt das Ablegen aus dem Dateimanager als `DragEvent` mit URIs in der
  Activity an und braucht einen kleinen Java-Teil, der die Datei in den App-Speicher kopiert und der App den Pfad meldet (Muster
  wie die Mikrofon-Rückmeldung). Passt zusammen mit C4 (Slicer-Regler) und D3 (Browser-Drag-and-Drop); sinnvoll als ein Paket.

##### Empfohlener Ablauf (zur Bestätigung durch den Besitzer)
1. *(erledigt)* APK-Tests, WAV-Import. Offen davon: Lock-Folge-Verhalten bei Kopien (B5).
2. **Automation 2.0** (B1 bis B4): größter Hebel, trägt P-Locks, Wavetable-Position, Arp-Muster und Modulator.
3. **Routing im Rack** (C1, C2) mit Skizzen-Abstimmung; danach Arp (C3) und Slicer (C4).
4. **Klang-Ausbau** (A1 Warp, A3 Modulator/MSEG, A4) und Trance Delay.
5. **Arbeitsfluss** (D1 bis D7), in kleinen Paketen zwischen den großen Themen eingestreut (D1, D2 sind schnell fertig).
6. Haptik (D6) früh anfangen, weil sie viele andere Punkte (Scrollleiste, Regler) verbessert.
7. Zum Schluss, auf Wunsch des Besitzers erst später: Sampler-Umbau mit Dateimanager-Drop (E2) zusammen mit C4/D3, danach der Desktop-/DeX-Modus (E1).

##### Quellen der Recherche
- Android-Stift: [Stylus input](https://developer.android.com/develop/ui/views/touch-and-input/stylus-input/advanced-stylus-features)
  (Druck, `TOOL_TYPE_STYLUS`, Zwischenpunkte `getHistorical…`, Low-Latency- und Motion-Prediction-Bibliotheken).
- Android-Haptik: [Custom haptic effects](https://developer.android.com/develop/ui/views/haptics/custom-haptic-effects) und
  [Constants and primitives](https://source.android.com/docs/core/interaction/haptics/haptics-constants-primitives).
- Warp-Modi: [Serum-Warp-Menü (Kurs)](https://phoenix.creativelive.com/class/xfer-serum-synthesizer-sound-design-music-production-tomas-george/lessons/warp-menu),
  [Wavetable Wave & Warp Effects (Minimal Audio)](https://support.minimal.audio/articles/29407564499739-wavetable-wave-and-warp-effects).
  Vital: dazu keine verlässliche Quelle gefunden, erst beim Bauen genauer ansehen.
- Arpeggiator: [Step Arp, Sequencers-Pack](https://www.ableton.com/en/packs/sequencers/),
  [DualArpPlus (Max for Live)](https://maxforlive.com/library/device/10150/dualarpplus).
  Ein Gerät, das "Snake" und Dual-Arp zugleich bietet, wurde nicht gefunden; "MDD Snake" bleibt für den Besitzer zu erklären.


##### 4f. Plan: Automation (Stand nach dem Zeichenmodus)

Wunsch des Besitzers: Automation direkt im Zeitleisten-Fenster bearbeiten, ähnlich wie bei Ableton Live.

**Erledigt (Build 748ffc6):** Zeichenmodus im geöffneten Automations-Editor (Schalter Points/Draw, Glatt/Steps; Finger zeichnet auch, keine Stift-Erkennung nötig).
Ein Strich ersetzt die Punkte darunter, ist ein Undo-Schritt. Optional später: Historienpunkte des Stifts durchreichen (vendorter `winit`
reicht Zwischenpunkte nicht durch; `android-activity` 0.6.1 prüfen).

**Als Nächstes: Teil 3, Automation direkt in der Zeitleiste, zunächst nur mit Punkten.** Entscheidung des Besitzers; Zeichnen in der Zeitleiste später.
- Ausgangslage: Automations-Lanes sind Playlist-Zeilen mit Clips (`LaneKind::Automation`), der Clip hält die Punkte, eine Miniatur der Kurve ist sichtbar.
  Voraussetzung ist die gemeinsame Zeit- und Wertgeometrie von Playlist und Editor (Punkt B1 in 4d): ein Zeitachsen-Objekt, gleiche Zoomstufen und Einrasten.
- Die Automations-Zeile lässt sich **aufklappen** (höher, etwa 4 U) und zeigt die Kurve groß; aufgeklappt arbeitet derselbe Editor **in der Zeile**
  (Punkte setzen und ziehen, mit den Gesten des Editors, auf dem Maßstab der Zeitleiste). Setzen **außerhalb eines Clips** legt einen Clip an oder verlängert ihn.
- Zeilenkopf: „Parameter : Modul" in der Modulfarbe, Tippen öffnet die Parameterwahl.
- Risiko: Der Editor ist ein eigener Bildschirm (Scroller, Auswahl, Zwischenablage); als Teil der Playlist muss er zu einer Komponente mit eigener
  Fläche und geteiltem Scroller werden. Darum in Stufen: (a) Zeile aufklappen und nur anzeigen, (b) Punkte setzen/ziehen, (c) Zeichnen, (d) Auswahl und
  Zwischenablage. Je Stufe Tests, ein Commit; **vorher Skizze/Plan mit dem Besitzer abstimmen** (Fragen-Panel).

**Danach: Latch (Aufnahme).** Während der Wiedergabe schreibt ein bewegter Regler Automation; Latch hält den letzten Wert bis zum Stopp, Touch springt zurück.
Kern in `src/app/auto_record.rs` vorhanden; offen ist ein sichtbarer Schalter (Aus, Touch, Latch) im Transport. Eigener Schritt, vorher absprechen.

##### 4g. Gesamtplan, neu sortiert nach Bereich (Tag 4 Abend; maßgeblich, die Abschnitte 4, 4d, 4f bleiben als Details)

Korrektur: Der Spektrum-Analyser hinter der Filter-Anzeige ist **schon gebaut** (`live_bands`); Filter-Zusatztypen BP/Notch/Comb und DRIVE auch; farbige Tabs und Bogen-Regler auch.

**0. Nächster Build (oberste Stelle, Besitzer):** D Haptik für die ganze App; I Drum-Drop erweitern (neues Pad, Autoscroll); J Multi-Touch beim Ziehen. Dazu die Verbesserungen aus dem Feedback zu Paket 8.
**1. Import und Drag and Drop** (neu, Besitzer Tag 4 Abend; Details unten): (a) beim Ziehen aus dem Browser den Browser ausblenden, damit man die Ablage-Stelle sieht
 (er kommt zurück, wenn man abbricht); (b) Ablegen von außen (Dateimanager) auf Android mit Ablegelinie schon vor dem Drop, Import im Hintergrund;
 (c) Mehrfach- und Ordner-Import. Ausgangslage: `ui/file_drag.rs` (Vorhang, Ablegelinie, `Place`), `app/file_drop.rs` (Kopie nach `My Samples`, Decodieren auf dem
 Worker, Ladebildschirm „Importing..." nur wenn es länger als ein Bild dauert), `ui/modules_browser.rs`/`preset_picker.rs` (Lang drücken, dann ziehen). Auf Android fehlt
 das Ablegen von außen: `HoneydewActivity` hat keinen Drag-Listener; nötig ist `View.setOnDragListener` (ENTERED/LOCATION/DROP, `requestDragAndDropPermissions`, URIs in den
 App-Speicher kopieren, Position und Pfad per JNI nach Rust, Muster `src/android.rs`). Geht nur, wenn die Quell-App ein Drag anbietet (Samsung „Eigene Dateien" im Mehrfenstermodus,
 DeX); nicht in der Cloud testbar. Für Mehrfach/Ordner: `ACTION_OPEN_DOCUMENT` mit `EXTRA_ALLOW_MULTIPLE` und `ACTION_OPEN_DOCUMENT_TREE` sind in der Activity für andere Zwecke schon da.
**2. Automation:** B1 gemeinsame Geometrie; Automation in der Zeitleiste (a anzeigen, b Punkte, c Zeichnen, d Auswahl/Zwischenablage); B3 Automation im Piano Roll; B4 S-Pen; P-Lock-Reste
 (Locks folgen Kopien/Verschieben/Teilen, Drum-/Step-Editor, Kanalregler); Latch/Touch mit Schalter im Transport.
**3. Zeitleiste und Oberfläche:** Navigator-Leiste über dem Transport; Track-Köpfe mit Level/Pan als Regler und Tracklevel eingeklappt; D1 Clipfarben; D2 Marker-Spur; D5 Rack-Scrollleiste; D6 Haptik;
 D7 MIDI-Controller (Rückfrage); F Gestaltung (Header sparen, abgerundete Karten, Theme-Akzente, VOICES/FX neu, Ein-/Zwei-Seiten speichern, auf andere Module übertragen).
**4. Routing, Instrumente und Module:** **Snake** (MDD Snake als Notiz-Effekt, später, siehe Abschnitt 0); C1 Rack-Zweige, C2 Drum-Sends, C3 Arpeggiator-Muster, C4 Slicer-Regler; E2 Sampler-Umbau (mit D3 Browser-Drag, siehe 1).
**5. Klang:** A1 Warp-Modi, A3 Modulator/MSEG, A4 mehr EG/LFO (inkl. EG/LFO pro Stimme, freie Hz-Rate), Hüllkurven-Punkte ziehen, Oszillator-Klang (messen), Filter „steril", Trance Delay, EQ mehr Bänder (D4),
 Custom-WAV-FRAME-Wähler (Fallback).
**6. Später:** E1 DeX/Desktop-Modus; H Sonstiges (Upstream, FL-Kompatibilität, GPL/Branding).

#### Pakete 26 bis 36 (aus FORK_STATUS Abschnitt 0 hierher verschoben, 12.12.)

Die Berichte der Builds MSEG, Modulares Rack, P-Locks (entfernt), Aufnahme-Kern und Automation. Wortlaut unverändert.

- **Paket 36 (Tag 10, 12.12., Cleanup-Build):** Aus dem Feedback zu Paket 35: (1) Themes 10–12 stark verändert (Session Gray hell/Amber, Console Blue Navy/Cyan, Rack Green Wald/Lime) und neues Theme 13 „Dark“ (fast AMOLED-schwarz); (2) Doppeltipp auf eine Pille im Rack-Navigator minimiert/maximiert das Modul (`rack_navigator::show` gibt `(Pille, doppelt)` zurück); (3) **entfernt:** Automation-Ansicht im MIDI-Clip-Editor (`views/midi_automation.rs`, Ghost-Noten, `AppCtx.automation_view/recent_control`, `Clips.a_view`) – der A-Knopf bleibt als Lane-Toggle. **Entschieden gestrichen:** Automation am MIDI-Clip befestigen, Kurve direkt in der Timeline bearbeiten. Danach: Roadmap/Fork aufräumen, Übergabe.
- **Paket 35 (Tag 9, 11.12., lokal, wird gebaut): „letzter großer Build".** Aus dem Feedback zu Paket 34: (1) **Knob-Sprung behoben**: `hide_automation` stellte im Druck-Frame den Basiswert wieder her, weil `take_touches` erst danach `recent` setzt; jetzt schaut es auf die schwebende Berührung (`pending`) und lässt den Kurvenwert stehen (Test `touching_an_automated_control_…`); (2) Haptik: Timeline (`Clips::show` Wrapper mit `Feel`, Lineal), jeder `widgets::button`-Klick, Sample-Browser (`modules_browser`, `picker_preview`); `haptics::tick` verschluckt Fine nach jedem Tick im selben Frame; (3) Neue Arc-Knobs in allen Themes (`knob_arc` für alle Built-ins) plus Setting „Legacy knobs“ (`Settings::legacy_knobs`, wirkt in `Settings::theme()`); (4) Settings-Kategorien starten zu (`opened_sections`); (5) Tabs im MIDI-Clip-Automation-Editor entfernt, es zeigt die Lane des zuletzt berührten Reglers (`AppCtx::recent_control`); (6) drei neue Themes 10–12 (Session Gray, Console Blue, Rack Green). Offen: Automation am MIDI-Clip befestigen, Kurve direkt in der Timeline, Snake-Map-Knopf, FM Mod universell. Übergabe an eine neue Sitzung folgt.
- **Paket 34 (Tag 9, 11.12., lokal, wird gebaut): Automation-Großbuild (Besitzer: „ein großer Build mit allem").** Aus dem Feedback zu Paket 33: (1) kleine Knob-Beschriftungen VOL/PAN im alten Header (`mini_mixer::strip`, Band unter dem Dial); (2) Live-Kurve: Automation-Clips zählen nicht mehr als Live-Balken (`live_takes`), sie zeichnen sich selbst; Loop-Wrap: beim Wrap geht der letzte Wert erst bis zum Loop-Ende, der neue Durchlauf startet mit demselben Wert (`HoneydewApp::auto_record`); (3) Stift in der Transportleiste verschwindet bei offenem Rack (`transport_slots(.., pen, ..)`, `rack_shown`); (4) REC-Modusliste: Haptik und 0,8 s Nachlaufzeit (`rec_close_at`); (5) **A-Knopf** (`TransportSlots::auto`, gezeichnetes A, `MainScreen::a_view`, `a_unfolded`; `HoneydewApp::toggle_automation_view`: klappt die Spuren des gewählten Kanals auf/zu); Tippen auf Notenclip öffnet im A-Modus den Editor (`Clips::a_view`); (6) **MIDI-Clip-Editor im A-Modus** (`src/ui/views/midi_automation.rs`): Tabs links je Automation-Lane, `AutomationEditor` rechts mit **Ghost-Noten** (`AutomationEditor::ghosts`), legt bei Bedarf einen Clip unter dem Notenclip an. **Nicht gebaut / offen:** Automation am MIDI-Clip befestigen (Datenmodell), Glide-Back, Bearbeiten direkt in der Timeline (Doppeltipp öffnet den Editor), Snake-Map-Knopf, FM Mod universell, Sample-Browser. **Ungeklärt:** Knob springt auf Maximum, wenn der Parameter schon eine gefüllte Lane hat (im Test nicht nachstellbar; Verdacht: `moved` zählt auch automationsgetriebene Wertänderungen).
- **Paket 33 (Tag 8, 11.12., lokal, wird mit dem Aufnahme-Kern gebaut): Aufnahme-Kern + Header zurück.** Besitzer-Entscheid nach Paket 32: der neue Track-Header kam komplett zurück (Stand wie vor `8b9daf9`; `MainScreen::active`/`overlay` bleiben für die spätere A-Ansicht), Scrubber und REC-Hold-Liste von Paket 32 entfallen. **Aufnahme neu** (`src/app/auto_record.rs`): eine Lane und ein Clip pro Parameter (`choose`: aufgenommener Clip, sonst Clip unter dem Playhead der aktuellen/ersten Lane des Ziels, sonst neuer Clip, sonst neue Lane; kein Lane-Spam beim Loop-Wrap), **Bereichs-Überschreiben** (`sweep`: pro Frame wird der vom Playhead überstrichene Bereich der Kurve ersetzt, davor und danach bleibt alles, gerade/flache Läufe werden bis auf die Enden ausgedünnt, `thin_last`), **drei Modi wie Logic Pro** (`RecMode` in `main_screen.rs`: Touch = nur solange der Regler gehalten wird (`recent_held`), Latch = ab der ersten Berührung bis Stop (`AutoRecord::held`), Write = ab Take-Start der zuletzt berührte Regler ohne Berührung); die Moduslisten-Karte ist jetzt eine eigene `egui::Area` (Tippen auf Latch/Write kam vorher nicht an). **Klang beim nächsten Durchlauf:** `HoneydewApp::auto_record` baut die Engine neu (`Handover::Edit`), wenn ein Regler losgelassen wird, beim Loop-Wrap und höchstens einmal pro Sekunde beim Schreiben (ponytail: ein Live-Automations-Command an die Engine wäre sauberer). Zeitauflösung: pro UI-Frame (~16 ms), nicht sample-genau. Tests: neue `sweep`-/`choose`-Tests, drei Modus-Tests in `tests/recording.rs`. **Noch offen aus dem Plan:** (2) A-Knopf in der Transportleiste, (3) Editor mit Lane-Tabs und Ghost-Noten, (4) Bearbeiten in Timeline/Editor, dazu Automation am MIDI-Clip, Glide-Back, Snake-Map-Knopf, FM Mod universell, Sample-Browser.
- **Paket 32 (Tag 8, 11.12., gebaut, vom Besitzer getestet, teilweise zurückgenommen):** Der neue Header und der Scrubber wurden zurückgebaut (siehe Paket 33). Geblieben: dunkle Automation-Clips mit hellerer Kurve, Wavetable Osc im "+"-Menü, Modul-Browser mit Kategorie MODULATION.
- **Paket 31 (Tag 7, 10.12., gebaut, wartet auf Test): P-Lock-System komplett zurückgebaut (Besitzerentscheid).** Raus: die Step-Pads (Knopf, Panel, Halten, CLEAR, SHIFT-Platz), die Lock-Lane im Step-Sequencer und im Piano Roll samt Lock-Menü, der Lock-Typ im Song-Modell (`Lock`, `Clip::lock/set_lock/remove_lock`, `ClipFileState::locks`), die Lock-Engine (`audio_engine/locks.rs`) und das Lesen/Schreiben des Chunks `HDLk` (alte Songs laden weiter, der Chunk bleibt als unbekannter Block erhalten und wird ignoriert; keine Umwandlung, der Besitzer hat keine Songs mit Locks). Die Liste der ansteuerbaren Parameter (Snake, MSEG-Ziele) lebt weiter in `src/ui/targets.rs` (`target_modules`, früher `lockable_modules`). Bleibt: GROOVE entfernt, SEQ-Leiste, DICE, Chance, Haarlinien der Pad-Zyklen, alles seit 4.12. Fundort des alten Systems (Ideenfriedhof, siehe `ROADMAP.md`, Abschnitt 9): Commit `54521d8`. Nächster Plan: die bestehende Automation ausbauen (Touch-Aufnahme, ein Clip pro Parameter, Anzeige im Clip-Editor), Locks gehen darin auf.
- **Paket 30 (Tag 6/7, gebaut, wartet auf Test): Step-Pads (Build 1), GROOVE raus.** Neuer Knopf in der Transportleiste (`IconId::StepPads`, `TransportSlots::pads`, zweite Reihe nach dem Clip-Editor-Knopf; einreihig nach Browser/Stift) schaltet das Setting `stepPadsBelow`: die **Step-Pads** (`src/ui/step_seq/pads.rs`, 4×4, Seiten zu je 16 Steps) ersetzen die Tastatur (`MainScreen::editor_below` wird dafür mitgesetzt, nie zusammen mit `clipEditorBelow`; nur auf Drum-Kanälen). Sie zeigen die im Step-Sequencer gewählte Zeile (`StepSeqView::selected`) desselben Clips: Tipp setzt/löscht und spielt den Step an, **langer Druck hält den Step fest** (Einrasten, weil egui nur einen Finger als Zeiger kennt; erneuter Tipp lässt los). Solange gehalten: **jeder im Rack bewegte Parameter wird auf diesen Step gelockt** (Host `drum_editor::show_step_pads`: Vergleich der Rack-Werte mit `Held::shown`, `Clip::set_lock`; ein auf den Standardwert zurückgesetzter gelockter Parameter verliert den Lock = Doppeltipp auf den Knopf; beim Loslassen kommen die gespeicherten Werte zurück). Neue Knöpfe **CLEAR** (entfernt alle Locks des gehaltenen Steps) und **SHIFT** (links neben Undo, noch ohne Funktion). Lock-Lane: Tabs entstehen automatisch je gelocktem Parameter (+ „+“-Tab, seitlich scrollbar). GROOVE (SWG/GRV, `StepAction::RowSwing`, `edit::row_swing*`) ist wieder entfernt. Bekannt/offen: Build 2 = Sample-Pads per langem Druck auf den Pads-Knopf (Popup Sequence/Pads), Vorhören mit springenden Reglern bei stehender Wiedergabe; Locks klingen laufend erst nach dem Loslassen (Engine-Neuaufbau, `song_edited(true)`); `focus::interact` für CLEAR/SHIFT störte die Editor-Tasten-Tests, deshalb plain `ui.interact`.
- **ÜBERGABE (Ende MSEG, Tag 6, 4.12., Rücksprung `f67060f`, APK-Lauf 47381203572):** Der MSEG ist fertig und vom Besitzer getestet (Builds 7–15). Zusätzlich nach Paket 29: **Free-Loop in Hz** (Trigger-Eintrag `Free`, nur bei Loop; 0,01–50 Hz; Rate-Dropdown ausgegraut), **fünfter Regler** = Threshold (Audio) / Hz (Free) / Rate-Multiplikator x 1/8–x 4 (sonst), **wartende Punkte** (Envelope/One-Shot im Leerlauf zeigen Playhead und Ring-Punkt am Start, das Ziel hält das Ende), **Envelope+MIDI startet bei jeder Note**, die bei den Instrumenten ankommt (auch Arp-Schritte, `note_hits` in `src/audio_engine/`). Technik: `Modulation` hat ein Feld `slot` (MSEG-Seite), Songformat `HDM2` (alt `HDMd` wird weiter gelesen), MSEG-Modul hat 1 + 3×63 Parameter (`crates/audio/src/mseg.rs`: `page_base`, `MsegBank`). README hat einen Abschnitt „Fork additions: MSEG modulator". **Nächste Schritte (Vorschläge, mit dem Besitzer abstimmen):** mehr als 16 Punkte, mehrere Ziele je Seite, alte Modulationssysteme (Modulator, Snake, Mod-Matrix) angleichen. **Arbeitsregel neu (Besitzer):** nach jedem Build immer den Link zur APK nennen (https://github.com/ootomekkoo/honeydew/actions/runs/<Lauf-ID>) und eine Push-Nachricht senden.
- **Paket 29 (MSEG Builds 7–12, bewährt, Rücksprung `5ad4a12`):** Kurve sauber bei dichten Punkten, Mindestabstand (0,2 % bei Raster aus), Lupe (wie Analyzer), Stift (Freihand), Reset-Wort, drei MSEG-Seiten (Tabs 1 2 3, Off-Wort, eigene Farbe/Ziel je Seite, 10 Farben), Seitenfarbe auf Reglern, Copy/Paste pro Seite, Ring-Punkt auch ohne Transport. Songformat: neuer Abschnitt `HDM2` (mit Seite). Alte MSEG-Testsongs laden nicht. Offen: README-Notiz, Angleichen der alten Modulationssysteme, evtl. mehr Punkte / mehrere Ziele je Seite.
- **Paket 28 (MSEG Builds 4–6, bewährt, Rücksprung `acd480b`):** Build 6 vom Besitzer getestet: Amount/Ring/Haptik/Modi/Trigger ohne Transport gut. Offen für Build 7: (1) Kurve bei eng liegenden Punkten (Grid 1/32) nicht sauber, Screenshot folgt vom Besitzer, (2) Trigger-Dropdown: nicht wählbare Einträge ausgrauen statt zurückspringen, (3) später Freihand-Zeichnen.

- **Paket 27 (MSEG Build 2, gepusht, APK läuft):** Skew pro Segment statt Bezier, neue Regler Smooth/Phase/Skew, Farbe wählbar (Standard Grün), Dreieck als Standardkurve, Kurvenfenster über volle Breite, Dest als Dropdown (zwei Dropdown-Reihen), Raster mit waagerechten Linien, Fläche per Mesh. Alte MSEG-Module aus Paket 26 passen nicht mehr (neu anlegen). Danach: Trigger-Build (Noten starten die Kurve, Audio/MIDI moduliert auch gestoppt).

- **Paket 26 (Tag 6, 3.12., gebaut, wartet auf Test): MSEG-Modul (Id 1010) und eingeklappte Modul-Kategorien.** Neuer Plan des Besitzers (ersetzt den Link-Plan): **ein schlankes Modul, eine Seite, keine Popups, keine Tabs, genau ein Ziel**; drei LFOs/Hüllkurven = drei MSEG-Module hintereinander im Rack, jedes mit **eigener Farbe nach Rack-Reihenfolge** (violett, grün, orange, cyan; `panels::fx::mseg::accent`, Flag `MSEG_SLOT`). Das Link-System (`ModLink`, `HDMx`, Link-Popup aus Paket 25) wurde **zurückgebaut** (Commit `fa1ca9f`, kein Force-Push; Snake Stufe 2 aus Paket 24 bleibt). Gebaut:
  - **DSP** `crates/audio/src/mseg.rs`: Kurve aus bis zu 16 Punkten mit **kubischen Bezier-Segmenten** (vier Griff-Zahlen a, b, c, d je Segment, y als Funktion von x gelöst mit festen Newton-Schritten, keine Allokation); Mode **Loop (LFO) / One-Shot (Envelope)**; Trigger **Sync** (Phase = Song-Beat) und **Audio** (Transient über dem Threshold startet den Zyklus neu); Rate 4 Bars bis 1/32 plus Triolen; **Amount −100…+100 %, Polarity Unipolar/Bipolar** (Bipolar: Amount × (2y−1)). Die Kurve liegt in den **Modul-Params** (Punkte, Griffe), daher hört man jede Änderung sofort ohne Engine-Neuaufbau. Registrierung wie der Modulator (`lib.rs`, `analysis::mseg` liefert Wert und Phase fürs Panel).
  - **Panel** `src/panels/fx/mseg.rs` im EG-Layout des GM Synth: Kurve oben über die Breite, rechts schmale Dropdown-Spalte (Mode, Trigger, Rate, Grid), unten Knobs (Amount, Polarity, Threshold nur bei Audio). Bedienung: **Tippen auf leere Fläche setzt einen Punkt** (Raster-Snap in x), **Ziehen** bewegt Punkte (Enden bleiben bei x = 0 und 1), **Doppeltipp** löscht, der gewählte Punkt zeigt seine **Bezier-Griffe**; Leiste unter der Kurve: Shapes **Duck, Down, Up, Gate** und **DEST** (öffnet das Zielmenü des Racks wie beim Snake, **jedes Modul des Kanals**, zeigt den Zielnamen). Playhead und Punkt laufen mit dem Audio.
  - **Ring am Ziel-Regler** in der Farbe des MSEG, Länge = Amount (negativ nach unten), Punkt = Stand des Reglers (`ui::rack::rings`, `PanelState::rings`, `Control::modulation`). Single Source of Truth: Ziel in `file.modulations` (`HDMd`), Amount/Polarity nur im Modul; der Ring liest beides von dort.
  - **Modul-Auswahlfenster:** Kategorien starten **zugeklappt** mit kleinem Pfeil, ein Tipp klappt auf (`ModulesBrowser::fold_all`, `RowKind::Group`, `Entry::Section`); die Suche zeigt weiter alle Treffer.
  - **Feedback zu Paket 26 (Besitzer, 3.12.), noch nicht umgesetzt, Screenshot und weitere Anpassungen im Freitext folgen:** (a) Layout passt nicht: die **Kurve soll oben die ganze Breite der Karte füllen**, mit einem **Expand-Knopf wie im Slicer**; (b) **Bezier-Griffe kleiner als die Segmentpunkte, Segmentpunkte einen Hauch kleiner** als jetzt; (c) die **Shape-Knöpfe (Duck/Down/Up/Gate) sind überflüssig**, sie nehmen nur Platz; (d) **DEST-Knopf darf außerhalb des Fensters (der Kurve) liegen**; (e) **One-Shot und MIDI-Trigger sollen auch bei gedrückter Note laufen** (heute bekommt das Modul keine Noten: Engine-Verdrahtung wie beim Snake-Trace nötig); (f) **Fehler: beim Audio-Trigger läuft der MSEG (Anzeige), moduliert aber den Zielparameter nicht**. Vermutung zu (f), noch ungeprüft: die Engine moduliert Ziele **nur bei laufendem Transport** (`audio_engine/modulation.rs`, `modulate(on, ..)`), der Audio-Trigger läuft dagegen auch gestoppt. Zu klären: Test mit Transport an; falls es dann geht, ist es ein Verhaltenspunkt, kein Fehler (Entscheidung des Besitzers, ob der Audio-Trigger auch gestoppt modulieren soll).
  - **Plan für Build 2 des MSEG (mit dem Besitzer abgestimmt, 3.12.; wartet auf sein Go und auf weitere Freitext-Anmerkungen, vor allem zu DEST):**
    - **Layout (Screenshot des Besitzers):** Kurvenfenster über die ganze Kartenbreite mit kleinem Rand, **Expand-Knopf wie im Slicer**; darunter **eine Reihe mit allen Dropdowns** (Mode, Trigger, Rate, Grid, Polarity, DEST noch offen) im bekannten kompakten Dropdown-Design, nur so breit wie nötig; ganz unten **eine Reihe Knobs in GM-Synth-Größe**. Shape-Knöpfe weg (Ziel steht im Kartenkopf).
    - **Kein Bezier mehr** („zu fummelig“): die Griffe fallen weg, die Segmentparameter werden zu **Skew pro Segment**. Knobs: **Amount, Skew, Smooth, Phase/Offset** (+ Threshold bei Audio). **Skew wirkt auf das angetippte Segment** (ohne Auswahl auf alle); Punkte bleiben ziehbar, Punkte einen Hauch kleiner.
    - **Raster:** auch **horizontale Linien**, Punkte rasten in x und y ein; ein Grid-Dropdown für beide Richtungen.
    - **Farbe:** Grün wie der EG des GM Synth als Standard (`Accent::Envelope`), **Farbe je MSEG wählbar** (Dropdown); der Ring am Ziel nutzt dieselbe Farbe.
    - **Darstellung:** Fläche unter der Kurve immer sauber gefüllt (Fehler: `convex_polygon` bei gekrümmter Kurve; stattdessen senkrechte Streifen); der laufende Punkt so klein wie im EG des GM Synth.
    - **Trigger (Build 3 danach):** Noten des Kanals an den MSEG (wie Snake-Trace): **jede Note startet die Kurve neu**; One-Shot läuft durch und hält das Ende, Loop läuft bis die letzte Note los ist. **Audio-Trigger (und MIDI) wirken auch bei gestopptem Transport** (Engine moduliert sonst nur bei laufendem Transport, `modulate(on, ..)`; das war die Ursache des „moduliert nicht“-Fehlers).
    - **Danach:** Fullscreen-Editor über den Expand-Knopf (Hochformat nur auf die Breite skaliert), Freehand-Zeichnen zuletzt; Ring genauer (bipolar beidseitig, am Basiswert verankert); Altsysteme angleichen; README/RELEASE_NOTES.
  - **Noch offen (nächste Builds):** (1) **MIDI-Trigger** (Neustart bei Note-On; Audio-Module bekommen heute keine Noten, braucht Engine-Verdrahtung wie beim Snake-Trace; bis dahin läuft „MIDI“ wie Sync), (2) **Fullscreen-Editor** (Erweitern-Knopf, im Hochformat nur auf die Breite skaliert), (3) **Freehand-Zeichnen** (wie im Automation-Panel, zuletzt), (4) Ring genauer (Bipolar zeigt nur eine Seite, Bogen hängt am angezeigten statt am Basiswert), (5) Altsysteme angleichen. Der alte Modulator bleibt daneben.
  - **Umgebung:** Für `cargo` in der Cloud `apt-get update` und `libasound2-dev libxkbcommon-dev libwayland-dev libclang-dev` installieren, `rustup target add wasm32-unknown-unknown`.
- **AKTUELLER PLAN (Besitzer, 4.12.) – bitte zuerst `ROADMAP.md` Abschnitt A lesen:** Modulares Rack (Wavetable Osc, Mod, später Stimmen-Module, Signalfluss von oben nach unten, Spuren-Bus). **Der komplette frühere Plan und die Snake-/GM-Synth-Wünsche weiter unten sind zurückgestellt.** Reihenfolge: (1) Besitzer sucht UI-Bausteine per Screenshot aus und nennt die Größen (Einheiten offen, kein U); danach `UI_BAUSTEINE.md`; (2) Claude macht den kleinen Bus-Test in `crates/audio` (FM Stimme für Stimme, ohne Allokation, CPU-Vergleich); (3) Modul „Wavetable Osc" in Fragerunden abstimmen; (4) Modul „Mod". Immer mit Fragen-Panel, so viele Runden wie nötig. Arbeitsbranch: `claude/rack-architektur-…`.
- **ÜBERGABE für die nächste Sitzung (Besitzer, 2.12.): ein Punkt offen (Nr. 2), Nr. 1 ist erledigt.**
  1. **Erledigt (Besitzer, 2.12.): Die Modulationsanzeige an den Zielreglern funktioniert**, der Punkt ist abgehakt. Er ließ sich im Code nicht nachstellen; die Tests `a_snakes_target_on_the_gm_synth_card_follows_the_engine` und `every_effect_knob_in_view_follows_a_snakes_modulation` bleiben als Absicherung. Merke: Ein Regler am Anschlag kann nur in eine Richtung ausschlagen (die Modulation wird auf 0 bis 1 begrenzt).
  2. **Der zweite Punkt kommt vom Besitzer im Freitext zu Beginn der Sitzung** (er hat ihn noch nicht genannt).
  **Update (4.12.):** Der zweite Punkt war die Idee **Track-Stacks (Ordnerspuren)**. Sie steht in `ROADMAP.md` (Kategorie 1, UI), noch nicht abgestimmt oder gebaut. Der Besitzer überlegt sich den nächsten Build noch.
  **Update (4.12., später): Neue Richtung „Modulares Rack"** (Entwurf in `ROADMAP.md`, Kategorie 5, abgestimmt, noch nichts gebaut): Wavetable Osc + Mod + später Stimmen-Module, Signalfluss von oben nach unten, Spuren-Bus pro Kanal, Zwischenregel „nur Mod und Stimmen-Module zwischen Modulator und Carrier, Effekte dort ausgegraut", Arp-Schalter am Mod-Modul, Altes bleibt unverändert. **Paket A (Balance, FM/Ring im GM Synth) wurde verworfen**: zwei lokale Commits (`2227cd6`, `41ec320`) liegen nur auf dem lokalen Branch `claude/gmsynth-modulation-1796410004`, nicht gepusht; die Erkenntnisse (Equal-Power-Balance mit `cos`/`sin`, FM/Ring ohne direkt hörbaren Modulator, weicher Übergang statt harter Schwelle) fließen in den neuen Osc. Die früheren Wünsche zum GM Synth (MAP/Routing, Tabs, Wavetable-Import, Filter-Ausbau) bleiben als Ideen, bis klar ist, ob sie im Rack-Modul statt im GM Synth landen. Arbeitsbranch: `claude/rack-architektur-…` (von `claude/honeydew-fork-fortsetzung-izoi1j`).
  Danach offen bei Snake: Ziele 2 und 3 mit Tabs, Glättung zwischen Schritten, live gespielte Tasten durch Snake (laufen heute unverändert durch).
- **Paket 24 (Tag 5, getestet, Rücksprung-Punkt `90f9c5b`): Snake Stufe 2, Modulation durch die Custom-Seite (ein Ziel).** Feedback: Aufleuchten, Button-Zeile, Speed, ausgeblendete Schritte, Scale-Einrasten und Haptik passen; Ziel-Popup und Name funktionieren, nur die Anzeige an den Zielreglern (siehe Übergabe). Die 16 Custom-Werte steuern pro Schritt einen Parameter eines Moduls **hinter** Snake im Rack: Offset `(2v − 1) · M.Amount` (neuer Parameter `snake::MOD_AMOUNT`, ersetzt auf der Custom-Seite den Swing-Regler, heißt dort „M.Amount"). Technik: `SnakeStep::offset` im Trace → Slab (4 Werte) → `audio_engine/modulation.rs` (Snake ist eine Quelle wie der Modulator; `Modulation` im Kanal, `wired`/`runs` nehmen SNAKE). Ziel wählen: **langer Druck auf „Custom"** → Flag `SNAKE_TARGET` → `RackPanel::snake_menu` (erst Module hinter Snake, dann Parameter, wie das Lock-Menü; `Clear target`). Die Seite zeigt den Parameternamen statt „Custom", wenn er in den Container passt (`SNAKE_TARGET_TEXT`); der Kartenkopf nennt das Ziel wie beim Modulator; der Regler am Ziel bewegt sich mit. Dazu: Aufleuchten nur solange der Ton klingt (`SnakeFlash`), Button-Zeile über die ganze Breite (Random All links über den Seiten), Speed ohne „n", Schritte hinter Steps ausgeblendet (`snake::active_cells`), Notes-Regler rasten auf die Tonleiter (`snake::snap_value`), Haptik (Tippen, Buttons, Seitenwechsel, Notenwechsel). **Offen für später:** Ziele 2 und 3 mit Tabs, Glättung zwischen Schritten, Live-Tasten durch Snake.
- **Paket 23 (Tag 5, in Arbeit): Snake-Oberfläche nach dem Feedback.** Raster-Knöpfe sind jetzt die App-Bogen-Regler (`widgets::paint_arc_dial`, aus `paint_arc_knob` herausgelöst); der **spielende Schritt** wird im Raster markiert (`NoteEffectTrace::Snake`, `analysis::snake`, `snake::SnakeStep`: die Engine meldet wie beim Arpeggiator die Position nach dem Transport-Beat); Seiten-Liste als **dunkler Container** links, bündig mit dem Raster; flache Buttons ohne Rahmen in der obersten Zeile (Random, Reset, Random All, Reset All) plus Erweitern-Knopf; Dropdowns im kompakten App-Stil; Steps, Shift, Octave, Range, Gate, Swing in **einer** Reihe kleiner Regler; **zwei Größen**: kompakt (Standard, 20 U) und erweitert (26,5 U) über den neuen Parameter `LAYOUT` (`snake::LAYOUT`, `fx::snake::height`, `rack::card_height`). Snake-Songs ohne `LAYOUT` laden (fehlende Parameter bekommen Standardwerte). Nachbesserung nach dem ersten Test: Der spielende Schritt blieb unsichtbar, weil Snake im Engine-Meter-Verzeichnis fehlte (`audio_engine/mod.rs`, `traced`); ausgeschaltete Schritte sind ganz dunkel; Button-Schrift 10 pt; Dropdown-Reihen niedriger (kompakt 19,2 U, erweitert 25,6 U).
- **Paket 23 (Tag 6, in Arbeit, noch nicht bestätigt): Step Sequencer – SEQ-Streifen, Polyrhythmus, Chance; Bounce-Ordner.** (1) Pad-Längen neu und einfacher: `ClipFileState::pad_cycles` (`PadCycle {pad, len_ticks, offset_ticks}`, Chunk `HDLn`), die Pads laufen **freilaufend** ab Clip-Start (`Clip::drum_plays`, Engine `drums::played`; ein 7er-Pad in einem 16er-Pattern zählt über die Durchläufe weiter). Raster zeigt Wiederholungen blass (`edit::display_cells`), Taps auf Wiederholungen bearbeiten das Muster (`fold_cells`). (2) SEQ-Streifen `src/ui/step_seq/strip.rs` (LANE LEN/OFS, EUCLID HIT/ROT/SET, RANDOM DEN/VAR/ROLL/MUT, SHIFT </>/CLR), Reiter „SEQ“ neben dem Graph-Reiter, Platz über `GraphLane::reserve`. (3) `Event::Drum.chance` (0–100 %, EVN2 @19 = 100−chance), Graph-Lane-Eintrag „Chance“, Entscheidung beim Aufbau (`Event::chance_plays`, Hash, nichts im Audio-Thread). (4) Bounce landet in `My Recordings/<Songname>/`. **Runde 2 (Feedback):** Streifen höher/größer (`STRIP_H` 2.9), seitlich scrollbar, Haptik, Reiter mit eigenem Versatz (`SeqStrip::tab_shift`, nicht gespeichert), Live-Vorschau HIT/ROT/DEN (`final_edit`), Würfel `StepAction::RandomProp` (folgt dem Graph-Lane-Reiter), Raster/Timeline zeigen Wiederholungen (`display_cells`, `plays_to_draw` über `drum_plays`), `unlink_loop` schreibt Zyklen aus. Bekannt: Clip-Teilen (`slice`) kennt die Zyklen noch nicht. **Noch offen:** P-Locks (Rack-Parameter) für Drum-Treffer im Velocity-Panel (Engine `locks.rs` nur für Notizen-Lanes; Lock-Lane wie im Piano Roll samt `reconcile`), Rahmen um den klingenden Schritt (nach dem Test), Lane-FX.
- **Paket 22 (Tag 5, in Arbeit, noch nicht bestätigt): Snake (Stufe 1).** Neuer Notiz-Effekt `honeydew_audio::snake::SNAKE` (Id **1009**; 1006 gehört dem De-esser) nach dem MDD Snake von Ableton: 6 Seiten × 16 Schritte (Notes, Gates, Velocities, Custom, Chance/Wahrscheinlichkeit, Ratchets) plus 16 Schritt-Schalter, Direction (forwards, backwards, pendulum, random), Speed, Steps, Shift, Shape (8 Pfade über das 4×4-Raster), Fundamental, Scale (12), Octave, Range, Gate Length, Swing. Verhalten (Besitzer): **eigener Sequencer, Noten absolut**; eine gehaltene Note startet die Folge auf dem Taktraster (erste Rasterlinie danach), mehrere gehaltene Tasten sind eine Folge. Wichtige Stellen: Kern `crates/audio/src/snake.rs`, Einbindung `note_effects.rs` (`is_note_effect` ersetzt alle `47..=51`-Prüfungen), Parameter `src/params/snake.rs`, Panel `src/panels/fx/snake.rs` (eigenes 4×4-Raster: Ziehen setzt den Wert, Tippen schaltet den Schritt aus/an, Random/Reset/Random All/Reset All), Menü `modules_browser.rs` (Gruppe NOTE EFFECT), Höhe `rack.rs` (27 U). **Grenzen:** live gespielte Tasten laufen unverändert durch (Snake wirkt nur beim Abspielen von Clips); die Custom-Seite speichert nur Werte (Stufe 2: Modulation auf Parameter nachfolgender Module); kein Live-Playhead im Raster.
- **Paket 20 (Tag 5, getestet, Rücksprung-Punkt `f9121f0` in `STAENDE.md`): Clip-Editor unten, P-Locks, Stift.** Feedback: Aufblitzen, Zoom und Pads sind sauber; die Treppe erschien nicht (zu wenig Platz in der Leiste), deshalb Paket 21: **langer Druck auf den Stift öffnet ein Popup mit „Stepped“** (Treppenknopf und `IconId::Stairs` entfernt; ein Punkt auf dem Stift zeigt Stepped; `PenTap::Stepped`, `MainScreen::pen_menu`); P-Lock-Bedienung bleibt wie sie ist (Besitzer: „so lassen“). Neues Thema der Sitzung. Gebaut:
  - **Clip-Editor statt Tastatur** (Setting `clipEditorBelow`): Knopf mit MIDI-Clip-Symbol (`IconId::MidiClip`) in der oberen Transportleiste, rechts neben den Keyboard-Settings (`TransportSlots::clip_editor`). Der Editor des aktuellen Clips wird in die Tastaturfläche (`regions.keyboard`) gezeichnet, die Playlist/das Rack behalten oben alles (`app.rs`: `wanted`/`below`/`closing`; `MainScreen::editor_below`/`below_wanted`). Eingeklapptes/verstecktes Panel schließt den Editor nicht (kein Aufblitzen, Zoom bleibt); keine Drum-Pads darüber (`drum_editor::after_chrome(.., editor_below)`). Der Knopf in der Einstellungsleiste ist wieder entfernt.
  - **Automation: Stift und Treppe** in der Transportleiste (`IconId::Pencil`, `IconId::Stairs`; `MainScreen::pen`, `PenTap`): der Stift steht neben dem Sample-Browser, solange ein Automation-Clip offen ist; im Zeichenmodus kommt die Treppe (Stufen) daneben. Die Chips auf dem Raster sind weg; der Editor startet immer im Punkte-Modus. Die Knöpfe erscheinen nur, wenn Platz bis REC ist.
  - **P-Locks B:** Das Lock-Menü hat zwei Ebenen (Module des Racks, dann Parameter; `locks::lockable_modules`, `Menu::LockParam`); auch Effekte lassen sich locken (`audio_engine/locks.rs` nimmt jedes Rack-Modul).
  - **P-Locks C:** Einfügen und Duplizieren tragen die Locks der Noten mit (`locks::locks_of`/`carry`, Lock-Zwischenablage); Clip-Teilen und -Kopieren behalten sie (Test in `region.rs`). Verschieben/Löschen ging schon über `reconcile`.
  - **Zurückgestellt (Besitzer):** gleichzeitiges Bedienen von Synth-Regler und Editor mit zwei Fingern (Multitouch).
- **Bestätigt (Besitzer):** `11a131c` (Paket 10, in `STAENDE.md`). Paket 11 (`7b5c907`): Loop-Griffe funktionieren wie gedacht; Rest siehe unten.
- **Neuester Build = Paket 12, vom Besitzer getestet und bestätigt** (Header gefällt; Eintrag in `STAENDE.md`) (Commit siehe `git log`, Branch `claude/honeydew-fork-setup-b6pc8o`). Korrekturen zu Paket 11:
  - **Pad-Schrittlängen komplett zurückgebaut** (Menü, Linie, Griff, Abdunklung, Pad-Linien, Engine `pad_clips`, Feld `pad_loops`): Der Griff ließ sich nicht ziehen, und der Drum-Sequencer ruckelte, besonders beim Hinzufügen von Steps (Besitzer: „sauber rückabwickeln"). Der Loop-Griff in der Playlist bleibt. Der Chunk `HDLp` bleibt (nur noch das Flag „Schleife von Hand gesetzt"); Songs aus den Builds 10/11 mit Pad-Längen laden, die Pad-Längen werden ignoriert.
  - **Track-Kopf:** Die bunte Zelle bleibt 2 U breit; aufgeklappt steht der **Name in einer Zeile oben in der Zelle**, das Symbol darunter (Name dunkel auf der Farbe des aktuellen Tracks, sonst in der Trackfarbe; gekürzt auf die 2 U). Die aufgeklappte Spalte ist wieder 8,25 U breit.
  - Ob das Ruckeln im Drum-Sequencer damit weg ist, muss der Besitzer testen. Wenn nicht, ist die Ursache woanders (nicht im Pad-Umbau); dann gezielt suchen (Profil, `step_seq::show`, Engine-Neuaufbau bei jedem Schritt).
- **Erledigt: Ruckeln im Drum-Sequencer** (Besitzer, 30.11.): Es lag **nicht an der App**, sondern an den Bluetooth-Kopfhörern des Besitzers (die Verzögerung kam im Original genauso). Es ist nichts zu ändern.
- **Pushen (Besitzer wünscht weniger GitHub-Mails):** nur einmal pro Build und erst nach `cargo fmt --check`, Clippy, Tests und wasm-Check; Android-only-Code (`cfg(target_os = "android")`, `src/android.rs`, Java) nach jeder Änderung an den Aufrufstellen gegenlesen (lokal nicht prüfbar). Reine Doku-Commits mit `[skip ci]`.
- **Sitzungen:** nach jedem fertigen Build (Test, APK, Feedback) eine neue Sitzung starten; die Übergabe steht in diesem Abschnitt 0. Das Kontextfenster war nach Paket 9 bis 12 in einer Sitzung zu 57 % voll.
- **Verschoben auf später (Besitzer):** **Snake** (MDD Snake, Notiz-Effekt, mit Modulation) gehört jetzt in die Kategorie **Neue Module** (`ROADMAP.md`, Kategorie 2), nicht mehr in die nächsten Builds. Entwurf: neuer Notiz-Effekt (Id aus Honeydews eigenem Bereich, die Bereichsprüfungen `47..=51` erweitern), Parametertabelle (4 Seiten × 16 Schritte plus Direction, Speed, Steps, Shift, Shape, Fundamental, Scale), Grundlage Arpeggiator (`crates/audio/src/note_effects.rs`, `src/panels/fx/arpeggiator.rs`), Oberfläche nach dem Bild des Besitzers; Stufe 2: „Custom" als Modulation auf Parameter nachfolgender Module (Zielwahl wie beim Modulator, `audio_engine/modulation.rs`).
- **Slicer-Umbau abgeschlossen (Besitzer, 1.12.: „alle Features passen"; Rücksprung-Punkt `de7327d` in `STAENDE.md`).** Was er kann (Pakete 13 bis 19): Marker von Hand, Raster und Notenwerte, Zoom mit Scrollbalken und FOCUS, ZERO-Einrasten, Slice-Einstellungen live ohne Stopp (Gain, Pan, Pitch/Fine, Attack/Decay als S-Kurve, Start als Marker, End, Mode, Reverse, NORM), Playheads, Anhören beim Antippen, Drag and Drop vom Browser und aus Audio-Clips bis in den Slicer (Track-Kopf, Rack-Button), neues Sample setzt Zoom und Werte auf Standard. Technik: `HDSl` (`src/audio_engine/slicer_data.rs`, Version 2), `SliceSettings` + `SliceField` (`crates/audio/src/slicer.rs`), Panel `src/panels/inst/slicer.rs`, `src/ui/file_drag.rs`, `src/app/file_drop.rs`. Kompakte Dropdowns sind in der ganzen App etwas heller (`COMPACT_LIFT`).
  - Die Umbenennung in „Nectar" wurde abgebrochen (es gibt schon eine App dieses Namens); alles bleibt Honeydew (zentral: `APP_NAME` in `src/lib.rs`; Android-`namespace` und Java-Paket müssen wegen der fest verdrahteten JNI-Namen `dev.daijro.honeydew` bleiben, nur `applicationId` ließe sich ändern).
- **Als Nächstes:** neue Sitzung mit einem neuen Thema (der Besitzer nennt es zu Beginn). Slicer-Erweiterungen (Griffe, Choke, Filter, Warp …), Sample-Browser-Umbau, Clips einfärben und Snake stehen **nicht** auf der Roadmap, sondern im Ideen-Parkplatz (`ROADMAP.md`, Kategorie 9).
- **Bekannt:** mp3 im Mehrfachimport klappt nicht; DEST Off bleibt ein Schalter.
- **Arbeitsregeln (CLAUDE.md):** Feedback zu jeder Änderung einzeln im Fragen-Panel (je vier Fragen, vier Antworten, Freitext); nach der Runde erst abstimmen, dann bauen; am Ende jedes Builds den Restplan als kurze Liste nennen; Kontext sparen (gezielt lesen, Testausgaben in Dateien).

#### Archiv: früherer Abschnitt 0 (Tag 10, 12.12.)

##### Aktueller Stand (Tag 10, 12.12., Rücksprung-Punkt `5df93f9`) und ÜBERGABE

**Zuerst lesen: Dieser Abschnitt reicht für den Start.** Alle früheren Paket-Berichte (26 bis 36) liegen im Archiv (`FORK_ARCHIV.md`, letzter Abschnitt).

**Zuletzt gebaut und vom Besitzer getestet (12.12.):** Branch `claude/rack-architektur-1796416907`, Commit `5df93f9` (APK-Lauf 48944727980, CI grün). Inhalt der letzten Builds:
- **Automation:** Aufnahme-Kern (ein Clip je Parameter, Touch/Latch/Write im REC-Menü, Bereichs-Überschreiben, Gleiten zurück auf die alte Kurve, Take über mehrere Clips wird ein langer Clip), gehaltener Regler spielt allein (`override_wanted`/`without_overridden`), kein Knob-Sprung beim Anfassen (`hide_automation` schaut auf die schwebende Berührung), A-Knopf klappt die Lanes auf und zu, Combine für Automation-Clips.
- **Oberfläche:** Bogen-Knobs in allen Themes, Schalter „Legacy knobs“ (`Settings::legacy_knobs`, wirkt in `Settings::theme()`); Settings-Kategorien starten zu; Haptik in Timeline (`Clips::show` mit `Feel`), Lineal, jedem `widgets::button` und im Sample-Browser; Rack-Navigator: Doppeltipp auf eine Pille klappt das Modul zu/auf.
- **Themes:** 14 eingebaute (0–13); neu: Session Gray (hell, Amber), Console Blue (Navy, Cyan), Rack Green (Wald, Lime), Dark (fast schwarz).
- **Entfernt/gestrichen (Besitzer, 12.12.):** Automation-Ansicht im MIDI-Clip-Editor mit Ghost-Noten, Automation am MIDI-Clip befestigen, Kurve direkt in der Timeline bearbeiten.

**PLAN Tag 10 (Besitzer, 12.12., abgestimmt; Reihenfolge, je ein Build):** (1) **Browser-Modernisierung**, (2) **FM Mod universell** (zwischen allen Instrumenten), (3) **OTT als neues eigenes Modul** (Multiband bleibt), (4) **Trance Delay aufwerten** (3/16, moderne Oberfläche), (5) **Trance Gate** (16-Schritt-Muster). **Sample-Browser-Wünsche:** Kategorien-Leiste oben (mehrere Filter grenzen ein, plus Wortsuche), automatischer Index mit Tags aus dem Sample-Namen (Cache im Nutzerordner), farbige Kacheln, Kategorie schnell von Hand änderbar, größere Zeilen, **Halten und Ziehen scrollt durch die Samples und spielt jedes sofort vor**, Sterne (Favoriten), Ordner erstellen/verschieben für User-Samples. Nicht überladen. **Modul-Browser:** Suche direkt in der Zeile oben, Kategorien klarer (kein MISC), Kacheln, Zuletzt benutzt und Favoriten. Entwürfe (PNG) waren abgestimmt; Schrift ist die App-Schrift (Open Sans SemiCondensed), Optik im Theme (runde Bänder, Kreis-Buttons).
**Paket 37 (Tag 10, Build 1 von Browser, in Arbeit): Modul-Browser Teil 1.** Neue Kategorien statt SYNTH/ECHO/LEVEL/FILTER/MISC: INSTRUMENTS, MODULATORS (jetzt mit dem Effekt „Modulator“), DYNAMICS, EQ & FILTER, DISTORTION, REVERB & DELAY, MOVEMENT, STEREO, PITCH & TIME, NOTE EFFECTS, TOOLS, LEMON STUDIO (`SECTIONS` in `src/ui/modules_browser.rs`; kein Modul fehlt, jede Id steht in genau einer Kategorie). Farbstreifen links am Kategorie-Band (`section_hue`, aus den Pastell-Tönen des Themes). Suchzeile steht beim Öffnen schon da (`SearchBar::show_idle`), die Tastatur kommt erst beim Antippen; Escape/Zurück schließt den Browser sofort, solange die Zeile unberührt ist (`SearchBar::idle`), ein Tipp auf „Search“ gibt der Zeile den Fokus. **Noch offen für Teil 2:** Kacheln, Zuletzt benutzt, Favoriten (Stern), Anzahl pro Kategorie. Danach Sample-Browser.
**Feedback zu Paket 37 (Besitzer, 12.12.; APK-Lauf 48956582986, Commit `2f8da70`) und Auftrag für den nächsten Build:** Kategorien „viel klarer“; **Snake gehört zu NOTE EFFECTS** (kein Modulator); Farbstreifen/Pastell **nicht gut** (Farben doppelt, zu flach): zwölf **eindeutige, kräftige** Farben, und die Farbe auch an den **Suchergebnissen**; **Kacheln** wie im Entwurf; die **Lemon-Module (Lemon Reverb, Lemon Limiter) nur unter LEMON STUDIO**; der **Clear-Knopf** der Suche soll **abgerundet** sein; der Search-Knopf links stört (Suche ist die Zeile oben); **die Suche öffnet noch das Eingabe-Overlay** (Android: `HoneydewActivity.editText` öffnet einen `AlertDialog`, `src/android_text.rs`): der Besitzer will **direkt oben in der Zeile tippen**, ohne Overlay (braucht eine Java/JNI-Lösung mit lebendem Text, nur per APK testbar, vorher abstimmen). Der Besitzer sagt, ich hätte das **alte Theme mit unseren PNGs vermischt**: das Ergebnis soll **genau dem abgestimmten PNG-Entwurf** folgen. **Der Sample-Browser soll im selben (nächsten) Build kommen**, nicht erst danach. Neue Regel (CLAUDE.md): erst **PNG-Vorschau aus der echten App** (`src/ui/snapshot.rs`) schicken, **nicht pushen/bauen**, bis der Besitzer „so bauen“ sagt; den APK-Link immer nennen.
**Paket 38 (Tag 10, Browser-Build, in Arbeit, noch nicht gepusht): Modul- und Sample-Browser nach dem ersten PNG-Entwurf.** Entscheidungen des Besitzers: genau der erste Entwurf (volle Farbkacheln, kleine Schrift, kleiner runder Farbbalken links, Pille rechts); Text auf Farbe nicht schwarz (`search_bar::ink_on`: dieselbe Farbe, dunkel); Chips ganz in der Farbe; **keine Favoriten/Zuletzt**; Live-Tippen in der Suchzeile (Schalter `Classic text input dialog` = altes Overlay); Vorhören per Halten und Ziehen, Kategorie von Hand ändern und Ordner anlegen/verschieben kommen **im nächsten Build**. **Gebaut:** Modul-Browser (`src/ui/modules_browser.rs`): Startseite mit 2 Kacheln je Zeile (`RowKind::Tile`), Tipp öffnet die Kategorie (`ModulesBrowser::open`, Zurück-Pfeil, Kopf `Modules | Dynamics`), Suche/A-Z flach mit Balken und Kategorie-Pille (`Mark::Pill`), Palette `section_color` (feste 12 Farben, Snake bei NOTE EFFECTS, Lemon Reverb/Limiter nur unter LEMON STUDIO), Search-Knopf weg (`SideButton::SearchLine`), Suchzeile als Pille mit rundem Clear, immer sichtbar (`SearchBar::show_idle`/`always`/`idle`). Sample-Browser (`src/ui/preset_picker.rs`, `with_tags()` im Sample-Picker): Tag-Chips (`src/ui/sample_tags.rs`: Kick, Snare, Hat, Perc, Bass, Synth, Vocal, FX aus dem Dateinamen; dazu One-shot/Loop; beide Gruppen schränken gemeinsam ein), Balken und Pille am Sample, Chip-Reihe (`Chrome::chips`, Tipp kommt als `PanelClick::Button(buttons.len()+i)`). Live-Tippen: Java `HoneydewActivity.editTextLive` (unsichtbares 1x1-Fenster, `onTextLive`), Rust `android_text::edit_inline`; **nur per APK testbar**. Vorschau-Bilder: `cargo test --lib is_written_as_pictures` (`target/preview/modules_*.png`, `samples_*.png`).
**Branch-Hinweis:** Die Sitzung startete fälschlich auf einem alten `ccr-…`-Branch (184 Commits zurück); der Besitzer hat entschieden: gearbeitet wird auf `claude/rack-architektur-1796416907` (nur `claude/**` löst den APK-Build aus). Alte Branches später aufräumen (Besitzer hat keinen Überblick).

**Offen (siehe `ROADMAP.md`):** Snake-Map-Knopf und Lane abschalten, FM Mod universell, Sample-Browser-Ausbau, veralteter Lane-Name „Soundfontplayer“ (nicht nachgestellt), Knob zeigt unter Snake-Modulation keine Bewegung, Lücke in der Transportleiste (Screenshot nötig), Granular Osc, Stimmen-Module.

**Für die neue Sitzung:** (1) `CLAUDE.md`, dann diese Datei, dann `ROADMAP.md` Abschnitt A. (2) Der Besitzer nennt das nächste Thema; vorher nichts bauen. (3) Cloud-Umgebung: `apt-get update` und `libasound2-dev libxkbcommon-dev libwayland-dev libclang-dev` installieren, `rustup target add wasm32-unknown-unknown`. (4) Vor jedem Push: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (Ausgabe in eine Datei, ~5 Minuten), `cargo check --workspace --target wasm32-unknown-unknown`. (5) Ein bewährter Build bekommt einen Eintrag in `STAENDE.md`.



# Aufräum-Build (29.12.): Ursachen, Messungen, Entscheidungen

## Fundstellen und Ursachen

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

## Prüfung vom 29.12. (gemessen auf dem Cloud-Rechner, nicht am Handy)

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

## Entschieden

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


# Aufräum-Build (29.12.): Auftrag, wie er gebaut wurde

## 2. Aufräum-Build: gebaut, Rückmeldung steht aus

Alle 22 Punkte unten, dazu 23 neuer Filter („Filter One“, Typ 1019), 24 CAPTURE mit 2 Minuten, Akku und Haptik in den Einstellungen. Ursachen, Messwerte und die Entscheidungen dazu stehen im Archiv
unter „Aufräum-Build“. **Nächster Schritt:** Antworten der Umfrage lesen, sichern, Nachbesserungen abstimmen.

**Von Claude selbst entschieden (dem Besitzer gemeldet):**
- Mixer und Editor liegen nie nebeneinander sichtbar: der Editor wartet unter dem Mixer, seine Taste leuchtet. SONG schließt alles.
- Der alte Dual Filter steht nur noch in alten Songs, nicht mehr im Browser.
- FM rechnet neu mit 4x Anti-Alias, alte Songs mit 2x bekommen auch 4x. Bei MONO, GLIDE und Arpeggiator teilen sich die Tasten einen Modulator.
- Sampler: das alte PUNCH unter VOLUME heißt HIT. SLICE öffnet mit den deutlichen Treffern. SPRAY ist am Anfang feiner. SCAN steht in der Mitte.
- ODD/EVEN: bis zur Mitte gehen die geraden Obertöne weg, danach die ungeraden (eine Oktave höher).

**Offen, bewusst nicht gemacht:** Das allererste Öffnen des Racks kann noch kurz haken (Cloud-Testbuild 182 ms, danach 13 ms). Vorher am Handy mit der FPS-Anzeige messen lassen.

**Neue Rückmeldung (29.12., nach dem Go, erst im nächsten Build):** Fades im Audio-Editor: SLOW und FAST wirken beim Fade-out vertauscht. „Slow hat den steilsten Abfall und fast den schwächsten, vermutlich
weil es gleich benannt ist wie beim Fade-in.“ Stelle: `src/song/fades.rs`.

**Fragen an den Besitzer:** Was kommt danach (`ROADMAP.md`)? Alter Slicer aus dem Menü?

## Die 22 Punkte (Kürzel in Klammern = Karte der Umfrage)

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



# Ausgelagert am 30.12. (großer Build vom 29.12., Entwürfe Room One)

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

- **Entwurf 1 gezeigt (30.12.), wartet auf Rückmeldung:** „Room One“ (`prototypes/room/`, Bilder und `entwurf.patch`). Eine Karte, vier Seiten: ECHO, LOOP FX (zwei Plätze, 12 Effekte im Feedbackpfad), ROOM (AFTER ECHO / BESIDE / IN THE LOOP), DUCK + OUT. Fenster: was ein Schlag hinterlässt, über die Takte, links oben, rechts unten; Echos in Spurfarbe, Raum blaugrau, Griffe für Zeit und Länge.
- **Rückmeldung zu Entwurf 1 (30.12.):** Fenster „sieht erstmal gut aus“. Erst das ganze Room One als ein Modul; **später ein eigenes Convolution Reverb**. Effekte gut, aber: „muss sauber sein und sich cool kreativ einbringen lassen, sodass es nicht sofort messy ist, sondern Ear Candy. Trotzdem stark genug für Glitch.“ Jeder Effekt braucht sinnvolle eigene Knobs („nicht nur on off“), die Vorschaubilder sollen eindeutiger und sinnvoll sein. Reverb: „richtig einfach, gute Einstellungen zu finden“. **10 nützliche Presets** als Startpunkte. Hörproben: noch nicht beantwortet.
- **Entwurf 2 gezeigt (30.12.), wartet auf Rückmeldung:** je Effekt drei eigene Knobs und eine Reihe, welche Echos ihn bekommen (ALL / 2ND / BUILD / DICE); ROOM mit LENGTH, DISTANCE, BRIGHT, MOTION, CLEAR und fünf Arten direkt antippbar; klarere Effektbilder mit einem Satz; 10 Presets mit Bild; SWING im Echo wurde TONE; GATE wurde STUTTER.
- **Hörproben** (er wollte sie): https://claude.ai/artifact/LUeAxRpeqp6z6w1Ur3Yurt (Slug `9db99fc9-c5af-4363-b612-e716d73bfbf5`), zehn Karten alt/neu oder ohne/neu. Klangkern und Beispiele: `prototypes/room/sound.rs` (`rustc --edition 2024 -O`), nur Skizze, noch ohne WIDTH, L-R und die übrigen Effekte. Gemessen: alter Drive bei 30 % läuft etwa 30 dB hoch, der neue nicht.
- **Rückmeldung zu Entwurf 2 und Hörproben (30.12.):** „Gefällt alles schon sehr sehr gut!“ Fragt, ob es genug Hall-Arten sind, und will ein Bild mit **mehr Farben** statt alles in der Spurfarbe, für mehr Übersicht. (Alte Delays/Reverbs nur aus der Auswahl nehmen: noch nicht beantwortet.)
- **Entwurf 3 mit Farben gezeigt (30.12.), wartet auf Rückmeldung:** feste Farben aus der 16er-Palette, in jeder Spur gleich: ECHO Orange, ROOM Sky, DUCK + OUT Green (im Fenster: was das Ducking wegnimmt); Effekte in vier Familien, je eine Reihe der Liste: Red (TUBE, TAPE, CRUSH), Teal (FILTER, PHASER, CHORUS), Violet (PITCH, SHIFT, BLUR), Ochre (REVERSE, GRAINS, STUTTER); Knobs und Echos im Fenster tragen die Farbe ihres Effekts. ROOM hat jetzt **neun Arten** in einer Bildliste: ROOM, CHAMBER, PLATE, HALL, SPRING, CLOUD, SHIMMER, GATED, REVERSE.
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

