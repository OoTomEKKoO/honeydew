# FORK_STATUS.md – Stand und Auftrag (2.1.)

Kurz halten: nur, was jetzt gilt. Ist ein Auftrag erledigt und vom Besitzer bestätigt, wandert er ins `FORK_ARCHIV.md` (dort gilt: nur im Notfall lesen).

## 0. Auftrag: der nächste Build, FLIP und COMP (Übergabe vom 2.1.)

**Wer das liest, baut C und D.** A und B hat die Sitzung vom 2.1. gebaut (unten abgehakt; fmt, clippy 1.91, wasm, Audio, Integration und alle Unit-Tests grün; noch **nicht am Handy**, denn eine APK davon gibt es noch nicht). Ablauf wie in `CLAUDE.md`: durchziehen, kleine Commits, Zwischenstände mit `[skip ci]` sichern, alles in **eine** APK, danach Push-Nachricht, Link, Umfrage-Seite. Keine eigene APK nur für A und B (Besitzer, 2.1.): Reparaturen, FLIP und COMP kommen zusammen in eine. Sein „So bauen“ im Starttext ist das Wort dafür.

**Ausgangspunkt:** Zweig `claude/exciting-johnson-fcsrtx`. Letzte APK: 2.1., Lauf 53259822570 auf `7551397` (ohne A und B). ★ Klang-Referenz bleibt `2bc7d7e` (`STAENDE.md`). Alle Hörseiten und Umfragen sind beantwortet.

**Reihenfolge:** (1) C1 ORIGINAL, (2) C2 Slice im Fokus, (3) D Datenmodell und Datei mit Tests, (4) D Engine, (5) D Bedienung, (6) alle Prüfungen, `RELEASE_NOTES.md`. Nach jedem Punkt Bilder ansehen und sichern.

**Entschieden im Fragen-Panel (2.1.):** EQ-Zoom nur über das Lineal · OTT „C Voll“ ab Werk, „B Dicht“ als Preset · STAIRS folgen dem Raster und der Länge · Reparaturen in der alten Sitzung, neue Funktionen in einer neuen.

### A und B. Erledigt am 2.1. (in die Umfrage zur nächsten APK, je eine Karte)

| Was | Ergebnis | Test |
|---|---|---|
| Analyzer fiel aus, LEVEL leer | Die Seite läuft jetzt wie ein Parameter (`set_setting`) | `the_analyzer_goes_on_while_a_finger_turns_its_knobs` |
| SPECTRUM: Balken in Stille, springende Höhen | Misst jetzt bis −120 statt −90 dB (`view::QUIET`); TILT hob vorher einen Rest aus dem Nichts hoch | `the_highest_bands_say_what_is_there` |
| PHASE | Ein Achtel Vorlauf vor dem Schlag. Gemessen: Höhe, Zeit und SHIFT beider Wellen stimmen, beide im selben Maßstab | `phase_draws_both_waves_as_they_are` |
| SCOPE ZOOM | War wirklich ein Fehler: Beim Zoomen während der Wiedergabe blieb es leer oder grob bis zum nächsten Durchlauf. Der ganze Abschnitt bleibt jetzt in voller Auflösung | `the_scope_is_zoomed_while_it_sounds` |
| ☰-Menüs nach unten geschoben | Verschwinden hinter Transport und Tasten (galt für alle Module) | `the_menu_goes_down_behind_the_transport_and_the_keys` |
| DECAY, RELEASE, SKEW | Linie läuft gleichmäßig von Punkt zu Punkt. In Wavetable Osc und FM **nur das Bild**; bei gebogenen MSEG-Wegen auch der Verlauf, mit gleicher Mitte wie vorher | `a_bent_way_has_no_wall`, `a_bent_fall_is_drawn_without_a_wall` |
| STAIRS | Eine Stufe je Rasterschritt, folgt SNAP und LENGTH (4 bis 64) | `stairs_have_a_step_for_each_cell` |
| Sting GATE und DECAY | War richtig: GATE bestimmt allein die Länge, DECAY allein, wie schnell das Filter schließt, auch mit Akzent | `a_short_gate_and_a_long_decay_go_together` |
| EQ One | Zoom nur auf dem Lineal (hoch/runter zoomt, seitlich verschiebt, Doppeltipp zurück); DYNAMIC „Mittel“ 4/90/6 ms | `the_scale_brings_the_window_closer` |
| OTT | „C Voll“, DEPTH ab Werk 100 %, Preset „Whole Beat“ = B. Knobs so groß wie in Filter One. **Alte Songs mit OTT werden lauter** (das alte war etwa 9 dB leiser als der Eingang) | `a_beat_comes_out_about_as_loud_as_it_went_in` |
| Haptik | Buttons 16 statt 48 ms, Play 14+20, Stop 20, Langdruck 22 (`chosenHaptic`). Nur am Handy zu beurteilen | – |
| Drum-Browser | Der Griff über dem Editor ist frei; neue Trommel kommt sicher in Sicht | `the_editor_behind_the_browser_goes_with_its_handle` |
| Eigene Sounds im Drum-Editor | Name und Farbe wie im Browser, auch eine selbst gewählte Art | `a_lane_is_titled_by_its_kind`, `every_lane_of_a_kit_has_a_colour_of_its_own` |

Die Limiter-Presets („klingen zu ähnlich“) sind zu E gewandert: Sie hängen am Klang, über den er erst entscheidet.

### C. FLIP

Code: Seite `src/ui/audio_editor/flip.rs`, Daten `src/song/flips.rs`, Würfel `clip_ops::flip`, Tipps `src/ui/audio_editor/tools.rs`, Ausführung `src/app/slicing.rs` (`Ctl::Flip`, `FlipAgain`, `Take`, `Keep`), Zoom `src/ui/audio_editor/fine.rs`, Datei `HDFl` in `src/flm/`. Bedient wird es im Test `flip_makes_takes_of_a_loop` (`src/app/tests/blocks.rs`).

**C1. ORIGINAL immer da und zurückholbar** („non-destruktiv“, wichtig).
- Ein festes Feld ORIGINAL vor den vier Feldern (Bild `draft_comp_flip.png`, Maße in `lower()` von `comp_draft.rs`). Ein Tipp spielt es. Der zweite Tipp auf ein Feld tut nichts mehr außer spielen.
- `Flips::base` **ist** das ORIGINAL und wird nur noch gesetzt, wenn es keinen Take gibt oder auf SLICE neu geschnitten wird (CUT AT, HITS, CUT STEP, RESET, neues Sample). Heute überschreibt `follow` es bei jeder Handänderung: das ist der Fehler.
- **Änderung von Hand** (SLICE-Seite), während Take k spielt: sie gehört zu Take k, sein Feld zeigt sie, KEEP bleibt. Während ORIGINAL spielt: sie wird ein neuer Take im nächsten freien Feld, ORIGINAL bleibt. Sind alle vier gehalten: sie gilt im Song, kein Feld leuchtet (wie heute), ORIGINAL bleibt.
- Datei: kein neues Format nötig, `base` wird schon gespeichert (Feld-Nummer über 3). Alte Songs: ihr `base` ist das ORIGINAL.
- Tests: zehnmal FLIP, Handänderung, Speichern und Laden, Undo; ORIGINAL ist danach Bit für Bit das von vorher.

**C2. Slice antippen, Zoom auf den Slice, nur ihn ändern.** Bild: `target/preview/draft_flip_slice.png` (Test `comp_is_drawn_for_the_owner`).
Ein Gedanke trägt alles: **dieselbe Seite, dieselben Knobs, nur gilt alles für einen Slice.**
1. **Hinein:** Tipp auf einen Slice (Seite FLIP und Seite SLICE). Er spielt einmal, wie heute, und kommt in den Fokus: die Ansicht fährt in 0,3 s heran, bis er 70 % der Breite hat, links und rechts bleibt ein Stück der Nachbarn zu sehen, abgedunkelt. Sehr kurze Slices: so nah, wie der Zoom erlaubt.
2. **Anzeige:** Rechts neben den Reitern, wo auf den anderen Seiten MODE steht, leuchtet die Taste `SLICE 7`.
3. **Ändern:** Auf FLIP würfelt FLIP nur diesen Slice neu, im Take, der gerade spielt; alle anderen bleiben. Die Knobs gelten nur für diesen Wurf. Dabei:
   - Ausgangspunkt ist immer der Slice an dieser Stelle im ORIGINAL, damit sich nichts aufschaukelt.
   - Jeder Tipp bringt etwas anderes als jetzt: so lange würfeln, bis es sich unterscheidet (höchstens 64-mal). Stehen alle Knobs auf 0, ist die Taste aus.
   - ORDER heißt hier: ein anderer Slice des ORIGINALs kommt als **Kopie** an diese Stelle, auf genau dieselbe gewarpte Länge geschnitten (`warped`/`unwarped`), sonst verschieben sich alle dahinter. TRIPLET braucht den Nachbarn und entfällt.
   - Spielt gerade ORIGINAL oder ein mit KEEP gehaltener Take, entsteht daraus ein neuer Take im nächsten freien Feld, mit nur diesem Slice anders. Ist keins frei, ist FLIP aus.
   - ORIGINAL im Fokus holt **nur diesen Slice** zurück. Die vier Felder zeigen weiter ganze Takes; ein Tipp wechselt den Take, der Fokus bleibt auf derselben Stelle.
   - Auf SLICE gelten Knobs, M, SPLIT, JOIN, REV für ihn, wie heute. Nach SPLIT liegt der Fokus auf dem ersten Teil, nach JOIN auf dem ganzen.
4. **Weiter:** Tipp auf einen Nachbarn: die Ansicht gleitet hinüber. Tipp auf denselben Slice: er spielt noch einmal.
5. **Zurück:** Tipp auf `SLICE 7`, die Zurück-Geste von Android, oder Reiterwechsel zu CLIP/WARP/COMP: genau die Ansicht von vorher, in 0,3 s. Zwischen FLIP und SLICE bleibt der Fokus. Zoomt man selbst mit zwei Fingern, gilt diese Ansicht; der Slice bleibt gewählt, bis man die Taste tippt.
6. **Halten bleibt**, wie es ist: auf FLIP Schloss, auf SLICE abheben (dabei fährt die Ansicht zurück, damit man ablegen kann).
7. Undo: ein Schritt je Wurf. Läuft der Song, läuft er weiter; die Ansicht folgt der Nadel im Fokus nicht.
- **Achtung:** Schlösser (`Flips::locks`) merken sich den Anfang im Sample. Mit Kopien ist das nicht mehr eindeutig: auf die Stelle in der Reihe umstellen, alte Dateien beim Lesen übersetzen.
- **Bauen:** neuer Zustand `focus: Option<usize>` in `Tools` mit der Ansicht für zurück; `fine.rs` hat schon Fahrt (`Trip`, `between`) und Rückweg (`home`), der feine Griff an Schnitten muss auch im Fokus gehen. Neue Funktion `clip_ops::flip_one(edit, original, i, by, seed)`.
- **Tests:** mit echtem Finger hinein, FLIP, Nachbar, zurück zur selben Ansicht; `flip_one` ändert nur den einen, alle `places()` bleiben gleich (auch mit Warp-Markern), Kopie am Ende des Samples; Reihenfolge Undo/Redo.
- **Mit COMP:** Der Fokus gilt für die gewählte Lane; die Zeitachse ist für alle gleich, die anderen Lanes zoomen also mit und sind dunkler. Auf der Seite COMP gibt es keinen Fokus, dort wischt man.
- **Von Claude entschieden, in der Umfrage fragen:** FLIP im Fokus ändert den spielenden Take statt ein neues Feld zu füllen; der Zoom gilt auch auf SLICE.

### D. COMP im Audio-Editor (Entwurf abgenommen: „Passt so. Muss ich dann erstmal testen.“)

Für Frage-und-Antwort-Sequenzen. Bilder: Test `src/app/tests/comp_draft.rs` zeichnet `target/preview/draft_comp_{ask,flip,two,three}.png`. **Zuerst ansehen**, genau so bauen.
- **Zweites Sample in den Editor ziehen:** Blatt von unten mit vier Bildern: COMP (eigene Lane), MIX (sauber zu einem Audio verschmolzen), ADD TO END, REPLACE.
- **Lanes A/B/C** (höchstens 3) teilen sich die Höhe, jede mit eigener Farbe und Taste links. CLIP, WARP, SLICE und FLIP gelten für die gewählte Lane.
- **Seite COMP:** CUT und FADE fallen weg, die Lanes werden höher. Wischen holt den Teil in diese Lane. Raster ist das oben links. Die Zeile PLAYS zeigt das Ergebnis; es kommt immer nur eine Audiospur heraus.
- **Muster:** TRADE, ANSWER (B, wo A Pause macht), 3 + 1, FILL END, HALVES. Dazu DICE, vier Felder und KEEP wie bei FLIP; Felder lassen sich auf die Timeline und in den Sampler ziehen.
- B wird beim Reinziehen an Tempo und Länge von A angepasst; die Nähte blenden kurz und ohne Klick.
- Die übrigen Reiter bleiben auf der COMP-Seite antippbar, ein Tipp führt dorthin zurück.
- Neues Speicherformat mit Test für alte Dateien, Undo in einem Schritt, kein Allozieren im Audio-Thread.
- Der Entwurfs-Test `comp_draft.rs` kommt weg, sobald echte Tests da sind.

**So am saubersten zu bauen (Vorschlag aus der Sitzung vom 2.1., im Code nachgesehen):**
- **Engine:** nichts Neues im Audio-Thread. Ein bearbeiteter Clip wird schon heute vorher fertig gerechnet (`clip_edit::Render`, aufgerufen in `src/sample_cache.rs`, Schlüssel dort: Datei, Stretch, Pitch, `ClipEdit::bits`). COMP rechnet jede Lane für sich wie heute und setzt daraus **einen** Klang nach Plan zusammen, an den Nähten mit kurzer Blende (gleiche Lautheit, 5 bis 10 ms, höchstens die halbe Teillänge). Der Plan und die Schlüssel aller Lanes gehören in den Schlüssel des fertigen Klangs, sonst spielt er nach einer Änderung den alten.
- **Daten:** am Slot des Clips ein `Option<Box<Comp>>` (Vorbild `slot.file.flips`): die weiteren Lanes (je Sample-Pfad, `ClipEdit`, `Flips`, Lautstärke), die gewählte Lane, der Plan als Liste (bis wohin, welche Lane), vier Takes mit KEEP. Lane A bleibt der Slot selbst: Songs ohne COMP ändern sich nicht, und eine alte App spielt A.
- **Datei:** eigener Chunk neben `HDWp` und `HDFl` (`src/flm/write.rs` um Zeile 1034, Lesen in `read.rs`). Die Samples der weiteren Lanes müssen überall mit, wo Samples eines Songs gesammelt werden: ZIP-Export, „fehlt“-Anzeige, Ersetzen, Löschen ungenutzter. Dafür alle Fundstellen von `file.path` der Slots durchgehen und mit einem Test sichern.
- **Aussehen in der Timeline:** Der Clip zeigt die Welle des Ergebnisses, wie bei Slices.
- **Reinziehen:** Ziehen läuft über `src/ui/file_drag.rs`. Liegt ein Sound über dem Editor eines Audio-Clips, der schon ein Sample hat, kommt beim Loslassen das Blatt mit den vier Bildern; Blätter von unten: `src/ui/sheet.rs`. Länge und Tempo von B: wie `load_clip_sample`/`sync` in `src/ui/views/sample_picker.rs`, dann auf die Länge von A.
- **MIX** schreibt einen neuen Klang in My Samples (wie ein herausgezogener Take), **ADD TO END** verlängert den Clip, **REPLACE** ist das heutige Verhalten.
- **Undo:** eine Wischbewegung, ein Wurf, ein Reinziehen sind je ein Schritt; die Lane-Wahl ist keiner.
- **Tests:** Plan quer durch eine Naht ohne Klick (größter Sprung zwischen zwei Samples nicht größer als in den Lanes selbst), gleiche Länge wie A, Speichern/Laden/ZIP, alte Datei ohne Chunk, Undo, und der ganze Weg mit dem Finger in `src/app/tests/`.

### E. Nicht in diesem Build

- **Limiter, Klang, Presets und Bild:** Die Presets „klingen zu ähnlich“. Er hört den alten Limiter (Legacy) lieber. Sein Bild: Legacy-Aufbau gut, der Visualizer nimmt die ganze Höhe und sitzt in der Mitte, denn senkrechte Auflösung zählt mehr als waagerechte. Erst Hörseite „Legacy gegen Limiter One“ und PNG, dann bauen.
- **Automations-Build (danach dran):** Sehr viele neue Knobs und Buttons sind nicht automatisierbar. Alles durchgehen und als Ziele führen, auch sinnvolle Buttons der Module und des Gehäuses; erst Liste zeigen. Automation in der Timeline übersichtlicher (erst PNG).
- **Leistung:** Er baut ein Projekt mit 16 Spuren zum Test und meldet sich. Bisher 40 % bei 5 normalen Spuren mit 3 bis 5 Modulen.

### Passt (Umfrage 2.1., 25 von 26 beantwortet)

Pin-Fenster, Knobs des Limiters, FLIP-Effekte, FLIP speichern und ziehen, Browser-Filter, Stufen greifen (bis auf STAIRS), GATE auf SOUND, Export-Menü. Der im Freitext angekündigte Screenshot kam nicht an.

## 1. Für später (nicht bauen, erst abstimmen)

- **Hörproben zuerst:** Limiter (siehe E), DROPS („Rest des Sounds überlagert den Klang des Drops“), Würfel im Wavetable Osc (mehr Überraschungen, hinten in der Tabelle „Müll“), Room One: kleiner Raum und kräftigerer Hall, Drums, Einzelstücke (gezupfte Saite, Sub, Flanger, AIR).
- Presets für alle Plugins (Hörseite, Behalten/Weg), **Drum Synth** in Richtung Baby Audio Tekno, aber besser bedienbar, Convolution Reverb, Filter aus Sample oder Wavetable.
- **Gruppen:** Solo auf einer Gruppe schaltet alle Tracks darin mit solo.
- **Freeze:** Änderungen sperren, bis er auftaut, mit Option in den Settings.
- **Zwei Modulatoren auf einem Knob:** Farbe des zuletzt berührten.
- **Knackser bei größerem Puffer** (müsste umgekehrt sein): Ursache suchen.
- Sampler: Slice-Doppeltipp und Löschen gingen am 30.12. nicht; ob das noch so ist, im Test nachstellen. Spur mit Sampler zeigt zuerst das Rack (abstimmen). Reverb 2 zurück in die Liste (Wunsch vom 30.12.).
- CAPTURE: mehr als vier Fächer, mehrere zusammen herausziehen (freie Idee vom 1.1.).

**Nicht wieder vorschlagen:** PRINT, LINE, GRAB, Sting-Karte in der MOD-Leiste, Multieffekt mit gemalter Stärke (er meldet sich), zweiter Klang je Akzent, LOOP, Saiten und Metall in Sting, PUNCH in Distortion One, 3D im Analyzer, RING, ENHANCE, Lemon Limiter, Vocoder. **FM klingt, wie es klingt: nichts ändern.**

**Umgang:** Der Besitzer achtet auf Zeit und Kontingent: vor großen Arbeiten Dauer nennen. „Der Sound ist heilig“: keine Einsparung auf Kosten des Klangs, aber auch nicht wieder 10 % Akku und warmes Handy. Keine neuen Namen für Standardfunktionen.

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
